use axum::{
    extract::{Extension, Path, State},
    Json, Router,
    routing::{get, post, put, delete as delete_handler},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, ColumnTrait};
use chrono::Utc;
use serde_json::json;

use crate::db::Db;
use crate::error::AppError;
use crate::models::novel;
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/novels", get(list).post(create))
        .route("/api/novels/:id", get(get_by_id).put(update).delete(delete_handler))
}

async fn list(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
) -> Result<Json<ApiResponse<Vec<novel::Model>>>, AppError> {
    let novels = novel::Entity::find()
        .filter(novel::Column::UserId.eq(user_id))
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: novels }))
}

async fn create(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Json(payload): Json<CreateNovelRequest>,
) -> Result<Json<ApiResponse<novel::Model>>, AppError> {
    let now = Utc::now().naive_utc();
    let active_model = novel::ActiveModel {
        user_id: sea_orm::ActiveValue::Set(user_id),
        title: sea_orm::ActiveValue::Set(payload.title),
        description: sea_orm::ActiveValue::Set(payload.description),
        settings: sea_orm::ActiveValue::Set(payload.settings),
        created_at: sea_orm::ActiveValue::Set(now),
        updated_at: sea_orm::ActiveValue::Set(now),
        ..Default::default()
    };

    let model = active_model.insert(&db).await.map_err(AppError::Database)?;
    Ok(Json(ApiResponse { data: model }))
}

async fn get_by_id(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<novel::Model>>, AppError> {
    let model = novel::Entity::find_by_id(id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    Ok(Json(ApiResponse { data: model }))
}

async fn update(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateNovelRequest>,
) -> Result<Json<ApiResponse<novel::Model>>, AppError> {
    let existing = novel::Entity::find_by_id(id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let mut active_model: novel::ActiveModel = existing.into();
    if let Some(title) = payload.title {
        active_model.title = sea_orm::ActiveValue::Set(title);
    }
    if let Some(description) = payload.description {
        active_model.description = sea_orm::ActiveValue::Set(Some(description));
    }
    if let Some(settings) = payload.settings {
        active_model.settings = sea_orm::ActiveValue::Set(settings);
    }
    active_model.updated_at = sea_orm::ActiveValue::Set(Utc::now().naive_utc());

    let model = active_model.update(&db).await.map_err(AppError::Database)?;
    Ok(Json(ApiResponse { data: model }))
}

async fn delete_handler(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let existing = novel::Entity::find_by_id(id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let active_model: novel::ActiveModel = existing.into();
    active_model.delete(&db).await.map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: () }))
}

#[derive(serde::Deserialize)]
pub struct CreateNovelRequest {
    title: String,
    description: Option<String>,
    settings: Option<serde_json::Value>,
}

#[derive(serde::Deserialize)]
pub struct UpdateNovelRequest {
    title: Option<String>,
    description: Option<String>,
    settings: Option<serde_json::Value>,
}
