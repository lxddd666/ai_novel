use axum::{
    extract::{Extension, Path, State},
    Json, Router,
    routing::{get, post, put},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, ColumnTrait};
use chrono::Utc;

use crate::db::Db;
use crate::error::AppError;
use crate::models::{plot_hole, outline};
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/novels/:novel_id/plot-holes", get(list))
        .route("/api/outlines/:outline_id/plot-holes", get(list_by_outline).post(create))
        .route("/api/plot-holes/:id", get(get_by_id).put(update))
}

async fn list(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(_novel_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<plot_hole::Model>>>, AppError> {
    let plot_holes = plot_hole::Entity::find()
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(ApiResponse { data: plot_holes }.into())
}

async fn list_by_outline(
    State(db): State<Db>,
    Extension(_user_id): Extension<i64>,
    Path(outline_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<plot_hole::Model>>>, AppError> {
    let _ = outline::Entity::find_by_id(outline_id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Outline not found".to_string()))?;

    let plot_holes = plot_hole::Entity::find()
        .filter(plot_hole::Column::OutlineId.eq(outline_id))
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(ApiResponse { data: plot_holes }.into())
}

async fn create(
    State(db): State<Db>,
    Extension(_user_id): Extension<i64>,
    Path(outline_id): Path<i64>,
    Json(payload): Json<CreatePlotHoleRequest>,
) -> Result<Json<ApiResponse<plot_hole::Model>>, AppError> {
    let _ = outline::Entity::find_by_id(outline_id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Outline not found".to_string()))?;

    let active_model = plot_hole::ActiveModel {
        outline_id: sea_orm::ActiveValue::Set(outline_id),
        title: sea_orm::ActiveValue::Set(payload.title),
        description: sea_orm::ActiveValue::Set(payload.description),
        status: sea_orm::ActiveValue::Set(0),
        filled_at: sea_orm::ActiveValue::Set(None),
        related_outline_id: sea_orm::ActiveValue::Set(None),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };

    let model = active_model.insert(&db).await.map_err(AppError::Database)?;
    Ok(ApiResponse { data: model }.into())
}

async fn get_by_id(
    State(db): State<Db>,
    Extension(_user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<plot_hole::Model>>, AppError> {
    let model = plot_hole::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Plot hole not found".to_string()))?;

    Ok(ApiResponse { data: model }.into())
}

async fn update(
    State(db): State<Db>,
    Extension(_user_id): Extension<i64>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdatePlotHoleRequest>,
) -> Result<Json<ApiResponse<plot_hole::Model>>, AppError> {
    let existing = plot_hole::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Plot hole not found".to_string()))?;

    let mut active_model: plot_hole::ActiveModel = existing.into();
    if let Some(title) = payload.title {
        active_model.title = sea_orm::ActiveValue::Set(title);
    }
    if let Some(description) = payload.description {
        active_model.description = sea_orm::ActiveValue::Set(Some(description));
    }
    if let Some(status) = payload.status {
        active_model.status = sea_orm::ActiveValue::Set(status);
        if status == 1 {
            active_model.filled_at = sea_orm::ActiveValue::Set(Some(Utc::now().naive_utc()));
        }
    }
    if let Some(related_outline_id) = payload.related_outline_id {
        active_model.related_outline_id = sea_orm::ActiveValue::Set(Some(related_outline_id));
    }

    let model = active_model.update(&db).await.map_err(AppError::Database)?;
    Ok(ApiResponse { data: model }.into())
}

#[derive(serde::Deserialize)]
pub struct CreatePlotHoleRequest {
    title: String,
    description: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct UpdatePlotHoleRequest {
    title: Option<String>,
    description: Option<String>,
    status: Option<i8>,
    related_outline_id: Option<i64>,
}
