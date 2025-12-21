use crate::db::AppPool;
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::warn;

/// Health status of the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Ready,
    Starting,
    Error,
}

impl HealthStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            HealthStatus::Ready => "ready",
            HealthStatus::Starting => "starting",
            HealthStatus::Error => "error",
        }
    }
}

/// Database connectivity status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseStatus {
    Connected,
    Disconnected,
    Error,
}

impl DatabaseStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            DatabaseStatus::Connected => "connected",
            DatabaseStatus::Disconnected => "disconnected",
            DatabaseStatus::Error => "error",
        }
    }
}

/// Migration status
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MigrationStatus {
    Complete,
    Pending,
    Error,
}

impl MigrationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            MigrationStatus::Complete => "complete",
            MigrationStatus::Pending => "pending",
            MigrationStatus::Error => "error",
        }
    }
}

/// Health check response
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub database: String,
    pub migrations: String,
    pub timestamp: i64,
}

/// Check database connectivity
pub async fn check_database_connectivity(pool: &AppPool) -> DatabaseStatus {
    match sqlx::query("SELECT 1")
        .execute(pool.inner())
        .await
    {
        Ok(_) => DatabaseStatus::Connected,
        Err(e) => {
            warn!("Database connectivity check failed: {}", e);
            DatabaseStatus::Error
        }
    }
}

/// Check if database migrations are complete
/// 
/// sqlx creates a `_sqlx_migrations` table to track applied migrations.
/// We check if the table exists and has the expected number of migrations.
pub async fn check_migrations_status(pool: &AppPool) -> MigrationStatus {
    // First check if migrations table exists
    let table_exists: Result<i64, sqlx::Error> = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='_sqlx_migrations'"
    )
    .fetch_one(pool.inner())
    .await;

    let table_exists = match table_exists {
        Ok(count) => count > 0,
        Err(e) => {
            warn!("Failed to check migrations table existence: {}", e);
            return MigrationStatus::Error;
        }
    };

    if !table_exists {
        return MigrationStatus::Pending;
    }

    // Count applied migrations
    let count: Result<i64, sqlx::Error> = sqlx::query_scalar(
        "SELECT COUNT(*) FROM _sqlx_migrations"
    )
    .fetch_one(pool.inner())
    .await;

    match count {
        Ok(count) => {
            // Expected migration count (update this if migrations are added)
            // Current migrations: 0001, 0002, 0003, 0004, 0005, 0006, 0007, 0008, 0009, 0010 = 10
            const EXPECTED_MIGRATIONS: i64 = 10;
            
            if count >= EXPECTED_MIGRATIONS {
                MigrationStatus::Complete
            } else {
                warn!("Migrations incomplete: {} of {} expected", count, EXPECTED_MIGRATIONS);
                MigrationStatus::Pending
            }
        }
        Err(e) => {
            warn!("Failed to check migrations status: {}", e);
            MigrationStatus::Error
        }
    }
}

/// Perform comprehensive health check
pub async fn perform_health_check(
    pool: &AppPool,
    is_ready: bool,
) -> HealthResponse {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    // If not ready, return starting status immediately (fast path)
    if !is_ready {
        return HealthResponse {
            status: HealthStatus::Starting.as_str().to_string(),
            database: DatabaseStatus::Disconnected.as_str().to_string(),
            migrations: MigrationStatus::Pending.as_str().to_string(),
            timestamp,
        };
    }

    // Perform actual checks
    let database_status = check_database_connectivity(pool).await;
    let migrations_status = check_migrations_status(pool).await;

    // Determine overall status
    let overall_status = match (database_status, migrations_status) {
        (DatabaseStatus::Connected, MigrationStatus::Complete) => HealthStatus::Ready,
        (DatabaseStatus::Error, _) | (_, MigrationStatus::Error) => HealthStatus::Error,
        _ => HealthStatus::Starting,
    };

    HealthResponse {
        status: overall_status.as_str().to_string(),
        database: database_status.as_str().to_string(),
        migrations: migrations_status.as_str().to_string(),
        timestamp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_as_str() {
        assert_eq!(HealthStatus::Ready.as_str(), "ready");
        assert_eq!(HealthStatus::Starting.as_str(), "starting");
        assert_eq!(HealthStatus::Error.as_str(), "error");
    }

    #[test]
    fn test_database_status_as_str() {
        assert_eq!(DatabaseStatus::Connected.as_str(), "connected");
        assert_eq!(DatabaseStatus::Disconnected.as_str(), "disconnected");
        assert_eq!(DatabaseStatus::Error.as_str(), "error");
    }

    #[test]
    fn test_migration_status_as_str() {
        assert_eq!(MigrationStatus::Complete.as_str(), "complete");
        assert_eq!(MigrationStatus::Pending.as_str(), "pending");
        assert_eq!(MigrationStatus::Error.as_str(), "error");
    }
}

