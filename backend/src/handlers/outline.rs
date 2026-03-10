use axum::{
    extract::{Extension, Path, State},
    Json, Router,
    routing::{get, post, put},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, ColumnTrait};
use chrono::Utc;

use crate::db::Db;
use crate::error::AppError;
use crate::models::{outline, novel};
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/novels/:novel_id/outlines", get(list).post(create))
        .route("/api/outlines/:id", get(get_by_id).put(update))
        .route("/api/outlines/:id/plot-holes", get(get_plot_holes))
}

async fn list(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<outline::Model>>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let outlines = outline::Entity::find()
        .filter(outline::Column::NovelId.eq(novel_id))
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(ApiResponse { data: outlines }.into())
}

async fn create(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
    Json(payload): Json<CreateOutlineRequest>,
) -> Result<Json<ApiResponse<outline::Model>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let now = Utc::now().naive_utc();
    let active_model = outline::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        chapter_id: sea_orm::ActiveValue::Set(payload.chapter_id),
        title: sea_orm::ActiveValue::Set(payload.title),
        map_name: sea_orm::ActiveValue::Set(payload.map_name),
        summary: sea_orm::ActiveValue::Set(payload.summary),
        plot_points: sea_orm::ActiveValue::Set(payload.plot_points),
        turning_point: sea_orm::ActiveValue::Set(payload.turning_point),
        characters_involved: sea_orm::ActiveValue::Set(payload.characters_involved),
        items_involved: sea_orm::ActiveValue::Set(payload.items_involved),
        character_growth: sea_orm::ActiveValue::Set(payload.character_growth),
        status: sea_orm::ActiveValue::Set(0),
        created_at: sea_orm::ActiveValue::Set(now),
        updated_at: sea_orm::ActiveValue::Set(now),
        ..Default::default()
    };

    let model = active_model.insert(&db).await.map_err(AppError::Database)?;
    Ok(ApiResponse { data: model }.into())
}

async fn get_by_id(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<outline::Model>>, AppError> {
    let model = outline::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Outline not found".to_string()))?;

    let _ = novel::Entity::find_by_id(model.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    Ok(ApiResponse { data: model }.into())
}

async fn update(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateOutlineRequest>,
) -> Result<Json<ApiResponse<outline::Model>>, AppError> {
    let existing = outline::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Outline not found".to_string()))?;

    let _ = novel::Entity::find_by_id(existing.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let mut active_model: outline::ActiveModel = existing.into();
    if let Some(title) = payload.title {
        active_model.title = sea_orm::ActiveValue::Set(Some(title));
    }
    if let Some(map_name) = payload.map_name {
        active_model.map_name = sea_orm::ActiveValue::Set(Some(map_name));
    }
    if let Some(summary) = payload.summary {
        active_model.summary = sea_orm::ActiveValue::Set(Some(summary));
    }
    if let Some(plot_points) = payload.plot_points {
        active_model.plot_points = sea_orm::ActiveValue::Set(Some(plot_points));
    }
    if let Some(turning_point) = payload.turning_point {
        active_model.turning_point = sea_orm::ActiveValue::Set(Some(turning_point));
    }
    if let Some(characters_involved) = payload.characters_involved {
        active_model.characters_involved = sea_orm::ActiveValue::Set(Some(characters_involved));
    }
    if let Some(items_involved) = payload.items_involved {
        active_model.items_involved = sea_orm::ActiveValue::Set(Some(items_involved));
    }
    if let Some(character_growth) = payload.character_growth {
        active_model.character_growth = sea_orm::ActiveValue::Set(Some(character_growth));
    }
    if let Some(status) = payload.status {
        active_model.status = sea_orm::ActiveValue::Set(status);
    }
    active_model.updated_at = sea_orm::ActiveValue::Set(Utc::now().naive_utc());

    let model = active_model.update(&db).await.map_err(AppError::Database)?;
    Ok(ApiResponse { data: model }.into())
}

async fn get_plot_holes(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let outline_model = outline::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Outline not found".to_string()))?;

    let _ = novel::Entity::find_by_id(outline_model.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    Ok(ApiResponse { data: serde_json::json!({"plot_holes": []}) }.into())
}

#[derive(serde::Deserialize)]
pub struct CreateOutlineRequest {
    chapter_id: Option<i64>,
    title: Option<String>,
    map_name: Option<String>,
    summary: Option<String>,
    plot_points: Option<serde_json::Value>,
    turning_point: Option<String>,
    characters_involved: Option<serde_json::Value>,
    items_involved: Option<serde_json::Value>,
    character_growth: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct UpdateOutlineRequest {
    title: Option<String>,
    map_name: Option<String>,
    summary: Option<String>,
    plot_points: Option<serde_json::Value>,
    turning_point: Option<String>,
    characters_involved: Option<serde_json::Value>,
    items_involved: Option<serde_json::Value>,
    character_growth: Option<String>,
    status: Option<i8>,
}
