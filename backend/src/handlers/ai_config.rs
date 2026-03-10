use axum::{
    extract::{Extension, Path, State},
    Json, Router,
    routing::{get, post, put, delete as delete_handler},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, ColumnTrait};
use chrono::Utc;

use crate::db::Db;
use crate::error::AppError;
use crate::models::ai_config;
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/ai-configs", get(list).post(create))
        .route("/api/ai-configs/:id", get(get_by_id).put(update).delete(delete_handler))
}

async fn list(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
) -> Result<Json<ApiResponse<Vec<ai_config::Model>>>, AppError> {
    let configs = ai_config::Entity::find()
        .filter(ai_config::Column::UserId.eq(user_id))
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: configs }))
}

async fn create(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Json(payload): Json<CreateAiConfigRequest>,
) -> Result<Json<ApiResponse<ai_config::Model>>, AppError> {
    let active_model = ai_config::ActiveModel {
        user_id: sea_orm::ActiveValue::Set(user_id),
        name: sea_orm::ActiveValue::Set(payload.name),
        provider: sea_orm::ActiveValue::Set(payload.provider),
        api_key: sea_orm::ActiveValue::Set(payload.api_key),
        base_url: sea_orm::ActiveValue::Set(payload.base_url.unwrap_or_default()),
        is_enabled: sea_orm::ActiveValue::Set(payload.is_enabled.unwrap_or(false)),
        created_at: sea_orm::ActiveValue::Set(Utcnow()),
    };

    let model = active_model.insert(&db).await.map_err(AppError::Database)?;
    Ok(Json(ApiResponse { data: model }))
}

async fn get_by_id(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<ai_config::Model>>, AppError> {
    let model = ai_config::Entity::find_by_id(id)
        .filter(ai_config::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("AI config not found".to_string()))?;

    Ok(Json(ApiResponse { data: model }))
}

async fn update(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateAiConfigRequest>,
) -> Result<Json<ApiResponse<ai_config::Model>>, AppError> {
    let existing = ai_config::Entity::find_by_id(id)
        .filter(ai_config::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("AI config not found".to_string()))?;

    let mut active_model: ai_config::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active_model.name = sea_orm::ActiveValue::Set(name);
    }
    if let Some(provider) = payload.provider {
        active_model.provider = sea_orm::ActiveValue::Set(provider);
    }
    if let Some(api_key) = payload.api_key {
        active_model.api_key = sea_orm::ActiveValue::Set(api_key);
    }
    if let Some(base_url) = payload.base_url {
        active_model.base_url = sea_orm::ActiveValue::Set(base_url);
    }
    if let Some(is_enabled) = payload.is_enabled {
        active_model.is_enabled = sea_orm::ActiveValue::Set(is_enabled);
    }

    let model = active_model.update(&db).await.map_err(AppError::Database)?;
    Ok(Json(ApiResponse { data: model }))
}

async fn delete_handler(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let existing = ai_config::Entity::find_by_id(id)
        .filter(ai_config::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("AI config not found".to_string()))?;

    let active_model: ai_config::ActiveModel = existing.into();
    active_model.delete(&db).await.map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: () }))
}

fn Utcnow() -> chrono::NaiveDateTime {
    chrono::Utc::now().naive_utc()
}

#[derive(serde::Deserialize)]
pub struct CreateAiConfigRequest {
    name: String,
    provider: String,
    api_key: String,
    base_url: Option<String>,
    is_enabled: Option<bool>,
}

#[derive(serde::Deserialize)]
pub struct UpdateAiConfigRequest {
    name: Option<String>,
    provider: Option<String>,
    api_key: Option<String>,
    base_url: Option<String>,
    is_enabled: Option<bool>,
}
