use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::CookieJar;
use super::auth::get_current_user_id;

pub async fn require_auth(
    cookies: CookieJar,
    mut request: Request,
    next: Next,
) -> Response {
    match get_current_user_id(&cookies) {
        Some(user_id) => {
            // Add user_id to request extensions for handlers to access
            request.extensions_mut().insert(user_id.clone());
            request.extensions_mut().insert(axum::extract::Extension(user_id));
            next.run(request).await
        }
        None => Redirect::to("/login").into_response(),
    }
}

#[cfg(test)]
mod tests {
    use axum_extra::extract::cookie::{Cookie, CookieJar};

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_current_user_id_from_cookie(_pool: sqlx::SqlitePool) -> anyhow::Result<()> {
        use crate::http::auth;

        // Test with valid session cookie
        let mut jar = CookieJar::new();
        let cookie = Cookie::new("session_id", "user_123");
        jar = jar.add(cookie);

        let user_id = auth::get_current_user_id(&jar);
        assert_eq!(user_id, Some("user_123".to_string()));

        // Test without session cookie
        let jar = CookieJar::new();
        let user_id = auth::get_current_user_id(&jar);
        assert_eq!(user_id, None);

        Ok(())
    }
}
