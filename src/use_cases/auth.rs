use crate::db::AppPool;
use crate::http::error::AppError;
use crate::store::users;
use bcrypt::{hash, verify, DEFAULT_COST};
use crate::utils::timestamp;

/// Request for user login
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Result of successful login
pub struct LoginResult {
    pub user_id: String,
    pub user_email: String,
}

/// Request for user registration
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

/// Result of successful registration
pub struct RegisterResult {
    pub user_id: String,
    pub user_email: String,
}

/// Authenticate a user with email and password
pub async fn login(
    pool: &AppPool,
    request: LoginRequest,
) -> Result<LoginResult, AppError> {
    // Get user from database
    let user = users::find_user_by_email(pool, &request.email)
        .await
        .map_err(|e| AppError::internal(&format!("Database error: {}", e)))?
        .ok_or_else(|| AppError::validation("Invalid email or password"))?;

    // Verify password
    let password_valid = verify(&request.password, &user.password)
        .map_err(|_| AppError::internal("Password verification failed"))?;
    
    if !password_valid {
        return Err(AppError::validation("Invalid email or password"));
    }

    Ok(LoginResult {
        user_id: user.id,
        user_email: user.email,
    })
}

/// Register a new user
pub async fn register(
    pool: &AppPool,
    request: RegisterRequest,
) -> Result<RegisterResult, AppError> {
    // Check if email already exists
    let exists = users::user_exists_by_email(pool, &request.email)
        .await
        .map_err(|e| AppError::internal(&format!("Database error: {}", e)))?;

    if exists {
        return Err(AppError::validation("Email already registered"));
    }

    // Hash password
    let hashed_password = hash(&request.password, DEFAULT_COST)
        .map_err(|e| AppError::internal(&format!("Failed to hash password: {}", e)))?;

    // Generate user ID and timestamps
    let now = timestamp::now();
    let user_id = format!("user_{}", now);

    // Create user
    users::create_user(
        pool,
        &user_id,
        &request.name,
        &request.email,
        &hashed_password,
        now as i64,
        now as i64,
    )
    .await
    .map_err(|e| AppError::internal(&format!("Failed to create user: {}", e)))?;

    Ok(RegisterResult {
        user_id,
        user_email: request.email,
    })
}

