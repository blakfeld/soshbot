use crate::types::User;
use crate::db::AppPool;
use anyhow::Error;
use sqlx::Row;

/// Find a user by email
pub async fn find_user_by_email(pool: &AppPool, email: &str) -> Result<Option<User>, Error> {
    let sqlite_pool = pool.inner();
    let row = sqlx::query(
        "SELECT id, name, email, password, created_at, updated_at FROM users WHERE email = ?",
    )
    .bind(email)
    .fetch_optional(sqlite_pool)
    .await?;

    if let Some(row) = row {
        Ok(Some(User {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            email: row.try_get("email")?,
            password: row.try_get("password")?,
            created_at: row.try_get::<i64, _>("created_at")? as u64,
            updated_at: row.try_get::<i64, _>("updated_at")? as u64,
        }))
    } else {
        Ok(None)
    }
}

/// Check if a user with the given email exists
pub async fn user_exists_by_email(pool: &AppPool, email: &str) -> Result<bool, Error> {
    let sqlite_pool = pool.inner();
    let row = sqlx::query("SELECT id FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(sqlite_pool)
        .await?;
    Ok(row.is_some())
}

/// Create a new user
pub async fn create_user(
    pool: &AppPool,
    id: &str,
    name: &str,
    email: &str,
    password_hash: &str,
    created_at: i64,
    updated_at: i64,
) -> Result<(), Error> {
    let sqlite_pool = pool.inner();
    sqlx::query(
        "INSERT INTO users (id, name, email, password, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(name)
    .bind(email)
    .bind(password_hash)
    .bind(created_at)
    .bind(updated_at)
    .execute(sqlite_pool)
    .await?;
    Ok(())
}

