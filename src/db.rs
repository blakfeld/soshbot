use sqlx::{Sqlite, SqlitePool};
use std::fmt::Debug;

/// Application database pool abstraction
/// This allows us to easily switch between SQLite and PostgreSQL in the future
#[derive(Clone)]
pub enum AppPool {
    Sqlite(SqlitePool),
    // Postgres(PgPool), // Add when supporting PostgreSQL
}

impl AppPool {
    /// Create a new AppPool from a SQLite connection string
    pub async fn connect_sqlite(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = SqlitePool::connect(database_url).await?;
        Ok(AppPool::Sqlite(pool))
    }

    /// Create a new AppPool from an existing SqlitePool
    /// Useful for tests and migrations
    pub fn from_sqlite(pool: SqlitePool) -> Self {
        AppPool::Sqlite(pool)
    }

    /// Get a reference to the underlying SQLite pool
    /// This is a SQLite-specific escape hatch for migrations and SQLite-specific operations
    pub fn as_sqlite(&self) -> &SqlitePool {
        match self {
            AppPool::Sqlite(pool) => pool,
        }
    }

    /// Begin a transaction
    /// Returns a SQLite transaction for now, but can be extended to support other databases
    pub async fn begin(&self) -> Result<sqlx::Transaction<'_, Sqlite>, sqlx::Error> {
        match self {
            AppPool::Sqlite(pool) => pool.begin().await,
        }
    }

    /// Get a reference to the underlying pool for use in store functions
    /// This method abstracts away the database backend from store layer
    /// Currently returns SQLite pool, but can be extended for other databases
    /// 
    /// Note: This is crate-internal and should only be used by the store layer
    pub(crate) fn inner(&self) -> &SqlitePool {
        match self {
            AppPool::Sqlite(pool) => pool,
        }
    }
}

// Implement Debug for AppPool
impl Debug for AppPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AppPool")
    }
}

