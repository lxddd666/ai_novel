use axum::{
    extract::{Extension, Path, State},
    Json, Router,
    routing::{get, post, put},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, ColumnTrait};
use chrono::Utc;
use serde_json::json;

use crate::db::Db;
use crate::error::AppError;
use crate::models::{item, novel};
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/novels/:novel_id/items", get(list).post(create))
        .route("/api/items/:id", get(get_by_id))
        .route("/api/items/:id/timeline", get(get_timeline))
}

async fn list(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<item::Model>>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let items = item::Entity::find()
        .filter(item::Column::NovelId.eq(novel_id))
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: items }))
}

async fn create(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
    Json(payload): Json<CreateItemRequest>,
) -> Result<Json<ApiResponse<item::Model>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let now = Utc::now().naive_utc();
    let active_model = item::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        name: sea_orm::ActiveValue::Set(payload.name),
        description: sea_orm::ActiveValue::Set(payload.description),
        image_url: sea_orm::ActiveValue::Set(payload.image_url),
        category: sea_orm::ActiveValue::Set(payload.category),
        function_desc: sea_orm::ActiveValue::Set(payload.function_desc),
        current_holder: sea_orm::ActiveValue::Set(payload.current_holder),
        current_location: sea_orm::ActiveValue::Set(payload.current_location),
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
) -> Result<Json<ApiResponse<item::Model>>, AppError> {
    let model = item::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Item not found".to_string()))?;

    let _ = novel::Entity::find_by_id(model.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    Ok(Json(ApiResponse { data: model }))
}

async fn get_timeline(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let item_model = item::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Item not found".to_string()))?;

    let _ = novel::Entity::find_by_id(item_model.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    Ok(Json(ApiResponse { data: json!({"timeline": [], "item_id": id}) }))
}

#[derive(serde::Deserialize)]
pub struct CreateItemRequest {
    name: String,
    description: Option<String>,
    image_url: Option<String>,
    category: Option<String>,
    function_desc: Option<String>,
    current_holder: Option<i64>,
    current_location: Option<String>,
}
