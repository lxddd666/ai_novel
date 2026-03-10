use axum::{
    extract::{Extension, State},
    Json, Router,
    routing::{get, post},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, ColumnTrait};
use std::sync::Arc;
use bcrypt::{hash, verify};
use chrono::Utc;

use crate::config::{Config, JwtConfig};
use crate::db::Db;
use crate::error::AppError;
use crate::models::user;
use crate::auth::jwt::create_token;
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
}

#[derive(serde::Deserialize)]
pub struct RegisterRequest {
    username: String,
    email: String,
    password: String,
}

#[derive(serde::Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

#[derive(serde::Serialize)]
pub struct AuthResponse {
    token: String,
    user: UserInfo,
}

#[derive(serde::Serialize)]
pub struct UserInfo {
    id: i64,
    username: String,
    email: String,
}

async fn register(
    State(db): State<Db>,
    Extension(config): Extension<Arc<Config>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let password_hash = hash(&payload.password, 10).map_err(|e| AppError::Internal(e.to_string()))?;

    let now = Utc::now().naive_utc();
    let active_model = user::ActiveModel {
        username: sea_orm::ActiveValue::Set(payload.username.clone()),
        email: sea_orm::ActiveValue::Set(payload.email),
        password_hash: sea_orm::ActiveValue::Set(password_hash),
        created_at: sea_orm::ActiveValue::Set(now),
        updated_at: sea_orm::ActiveValue::Set(now),
        ..Default::default()
    };

    let user_model = active_model.insert(&db).await.map_err(AppError::Database)?;

    let token = create_token(user_model.id, &user_model.username, &config.jwt)?;

    Ok(Json(ApiResponse {
        data: AuthResponse {
            token,
            user: UserInfo {
                id: user_model.id,
                username: user_model.username,
                email: user_model.email,
            },
        },
    }))
}

async fn login(
    State(db): State<Db>,
    Extension(config): Extension<Arc<Config>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let user_model = user::Entity::find()
        .filter(user::Column::Username.eq(&payload.username))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::InvalidCredentials)?;

    let valid = verify(&payload.password, &user_model.password_hash)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if !valid {
        return Err(AppError::InvalidCredentials);
    }

    let token = create_token(user_model.id, &user_model.username, &config.jwt)?;

    Ok(Json(ApiResponse {
        data: AuthResponse {
            token,
            user: UserInfo {
                id: user_model.id,
                username: user_model.username,
                email: user_model.email,
            },
        },
    }))
}

async fn me(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
) -> Result<Json<ApiResponse<UserInfo>>, AppError> {
    let user_model = user::Entity::find_by_id(user_id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("User not found".to_string()))?;

    Ok(Json(ApiResponse {
        data: UserInfo {
            id: user_model.id,
            username: user_model.username,
            email: user_model.email,
        },
    }))
}
