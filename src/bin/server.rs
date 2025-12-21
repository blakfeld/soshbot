use dotenv::dotenv;
use tokio::net::TcpListener;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use soshbot::{db, http, services};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    dotenv().ok();

    serve_ui().await?;

    Ok(())
}

async fn serve_ui() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize readiness state (false until all services are ready)
    let readiness = Arc::new(AtomicBool::new(false));

    // Get database URL from environment or use default
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./soshbot.db".to_string());

    // Create database pool
    let pool = db::AppPool::connect_sqlite(&database_url).await?;
    info!("Connected to database: {}", database_url);

    // Run migrations
    sqlx::migrate!("./migrations").run(pool.as_sqlite()).await?;
    info!("Database migrations completed");

    // Initialize storage backend
    let storage_config = services::file_storage::load_config_from_env()
        .map_err(|e| format!("Failed to load storage configuration: {}", e))?;
    let storage_backend = services::file_storage::create_storage_backend(storage_config).await
        .map_err(|e| format!("Failed to create storage backend: {}", e))?;
    info!("Storage backend initialized: {}", 
          if std::env::var("STORAGE_BACKEND").unwrap_or_else(|_| "local".to_string()) == "s3" {
              "S3"
          } else {
              "Local filesystem"
          });

    // Start scheduler service
    let scheduler_pool = pool.clone();
    services::scheduler::start_scheduler(scheduler_pool).await;
    info!("Scheduler service started");

    // All initialization complete - mark as ready
    readiness.store(true, std::sync::atomic::Ordering::Relaxed);
    info!("Application is ready to serve traffic");

    let listen_addr = std::env::var("UI_LISTEN_ADDR")
        .unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("UI_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .unwrap_or(3000);

    let app = http::ui::routes(pool, storage_backend, readiness);

    // Serve over HTTP (nginx will handle HTTPS/TLS termination)
    // For production, bind to 127.0.0.1 instead of 0.0.0.0 for security
    let listener = TcpListener::bind(format!("{listen_addr}:{port}")).await?;
    info!("HTTP server listening on http://{listen_addr}:{port}");
    info!("Note: Use nginx reverse proxy for HTTPS (see nginx-setup.md)");
    axum::serve(listener, app).await?;

    Ok(())
}

