use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use axum::extract::Extension;
use std::sync::Arc;
use crate::config::JwtConfig;
use crate::auth::jwt::verify_token;
use crate::error::AppError;

pub async fn auth_middleware(
    Extension(config): Extension<Arc<JwtConfig>>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok());

    match auth_header {
        Some(header) if header.starts_with("Bearer ") => {
            let token = &header[7..];
            match verify_token(token, &config) {
                Ok(claims) => {
                    let mut request = request;
                    request.extensions_mut().insert(claims.user_id);
                    Ok(next.run(request).await)
                }
                Err(_) => Err(AppError::Unauthorized("Invalid token".to_string())),
            }
        }
        _ => Err(AppError::Unauthorized("Missing token".to_string())),
    }
}
