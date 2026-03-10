use axum::{
    extract::{Extension, Path, State},
    Json, Router,
    routing::{get, post, put, delete as delete_handler},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, ColumnTrait, Order};
use chrono::Utc;

use crate::db::Db;
use crate::error::AppError;
use crate::models::{chapter, novel};
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/novels/:novel_id/chapters", get(list).post(create))
        .route("/api/chapters/:id", get(get_by_id).put(update).delete(delete_handler))
        .route("/api/chapters/:id/generate-outline", post(generate_outline))
        .route("/api/chapters/:id/generate-content", post(generate_content))
}

async fn list(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<chapter::Model>>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let chapters = chapter::Entity::find()
        .filter(chapter::Column::NovelId.eq(novel_id))
        .order_by(chapter::Column::ChapterNumber, Order::Asc)
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: chapters }))
}

async fn create(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
    Json(payload): Json<CreateChapterRequest>,
) -> Result<Json<ApiResponse<chapter::Model>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let now = Utc::now().naive_utc();
    let active_model = chapter::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        chapter_number: sea_orm::ActiveValue::Set(payload.chapter_number),
        title: sea_orm::ActiveValue::Set(payload.title),
        content: sea_orm::ActiveValue::Set(None),
        outline_id: sea_orm::ActiveValue::Set(None),
        status: sea_orm::ActiveValue::Set(0),
        word_count: sea_orm::ActiveValue::Set(0),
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
) -> Result<Json<ApiResponse<chapter::Model>>, AppError> {
    let model = chapter::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Chapter not found".to_string()))?;

    let _ = novel::Entity::find_by_id(model.novel_id)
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
    Json(payload): Json<UpdateChapterRequest>,
) -> Result<Json<ApiResponse<chapter::Model>>, AppError> {
    let existing = chapter::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Chapter not found".to_string()))?;

    let _ = novel::Entity::find_by_id(existing.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let mut active_model: chapter::ActiveModel = existing.into();
    if let Some(title) = payload.title {
        active_model.title = sea_orm::ActiveValue::Set(title);
    }
    if let Some(content) = payload.content {
        active_model.content = sea_orm::ActiveValue::Set(Some(content.clone()));
        active_model.word_count = sea_orm::ActiveValue::Set(content.chars().count() as i32);
    }
    if let Some(status) = payload.status {
        active_model.status = sea_orm::ActiveValue::Set(status);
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
    let existing = chapter::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Chapter not found".to_string()))?;

    let _ = novel::Entity::find_by_id(existing.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let active_model: chapter::ActiveModel = existing.into();
    active_model.delete(&db).await.map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: () }))
}

async fn generate_outline(
    State(_db): State<Db>,
    Extension(_user_id): Extension<i64>,
    Path(_id): Path<i64>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    Ok(Json(ApiResponse { data: serde_json::json!({"message": "Outline generation not implemented yet"}) }))
}

async fn generate_content(
    State(_db): State<Db>,
    Extension(_user_id): Extension<i64>,
    Path(_id): Path<i64>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    Ok(Json(ApiResponse { data: serde_json::json!({"message": "Content generation not implemented yet"}) }))
}

#[derive(serde::Deserialize)]
pub struct CreateChapterRequest {
    chapter_number: i32,
    title: String,
}

#[derive(serde::Deserialize)]
pub struct UpdateChapterRequest {
    title: Option<String>,
    content: Option<String>,
    status: Option<i8>,
}
