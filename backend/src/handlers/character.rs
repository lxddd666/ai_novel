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
use crate::models::{character, novel};
use crate::response::ApiResponse;

pub fn routes() -> Router<Db> {
    Router::new()
        .route("/api/novels/:novel_id/characters", get(list).post(create))
        .route("/api/characters/:id", get(get_by_id).put(update).delete(delete_handler))
        .route("/api/characters/:id/items", get(get_items))
}

async fn list(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
) -> Result<Json<ApiResponse<Vec<character::Model>>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let characters = character::Entity::find()
        .filter(character::Column::NovelId.eq(novel_id))
        .all(&db)
        .await
        .map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: characters }))
}

async fn create(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(novel_id): Path<i64>,
    Json(payload): Json<CreateCharacterRequest>,
) -> Result<Json<ApiResponse<character::Model>>, AppError> {
    let _ = novel::Entity::find_by_id(novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let now = Utc::now().naive_utc();
    let active_model = character::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        name: sea_orm::ActiveValue::Set(payload.name),
        avatar_url: sea_orm::ActiveValue::Set(payload.avatar_url),
        personality: sea_orm::ActiveValue::Set(payload.personality),
        background: sea_orm::ActiveValue::Set(payload.background),
        relation_to_main: sea_orm::ActiveValue::Set(payload.relation_to_main),
        current_location: sea_orm::ActiveValue::Set(payload.current_location),
        is_dead: sea_orm::ActiveValue::Set(payload.is_dead.unwrap_or(false)),
        has_future_plot: sea_orm::ActiveValue::Set(payload.has_future_plot.unwrap_or(false)),
        character_arc: sea_orm::ActiveValue::Set(None),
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
) -> Result<Json<ApiResponse<character::Model>>, AppError> {
    let model = character::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Character not found".to_string()))?;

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
    Json(payload): Json<UpdateCharacterRequest>,
) -> Result<Json<ApiResponse<character::Model>>, AppError> {
    let existing = character::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Character not found".to_string()))?;

    let _ = novel::Entity::find_by_id(existing.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let mut active_model: character::ActiveModel = existing.into();
    if let Some(name) = payload.name {
        active_model.name = sea_orm::ActiveValue::Set(name);
    }
    if let Some(avatar_url) = payload.avatar_url {
        active_model.avatar_url = sea_orm::ActiveValue::Set(Some(avatar_url));
    }
    if let Some(personality) = payload.personality {
        active_model.personality = sea_orm::ActiveValue::Set(Some(personality));
    }
    if let Some(background) = payload.background {
        active_model.background = sea_orm::ActiveValue::Set(Some(background));
    }
    if let Some(relation_to_main) = payload.relation_to_main {
        active_model.relation_to_main = sea_orm::ActiveValue::Set(Some(relation_to_main));
    }
    if let Some(current_location) = payload.current_location {
        active_model.current_location = sea_orm::ActiveValue::Set(Some(current_location));
    }
    if let Some(is_dead) = payload.is_dead {
        active_model.is_dead = sea_orm::ActiveValue::Set(is_dead);
    }
    if let Some(has_future_plot) = payload.has_future_plot {
        active_model.has_future_plot = sea_orm::ActiveValue::Set(has_future_plot);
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
    let existing = character::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Character not found".to_string()))?;

    let _ = novel::Entity::find_by_id(existing.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    let active_model: character::ActiveModel = existing.into();
    active_model.delete(&db).await.map_err(AppError::Database)?;

    Ok(Json(ApiResponse { data: () }))
}

async fn get_items(
    State(db): State<Db>,
    Extension(user_id): Extension<i64>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<serde_json::Value>>, AppError> {
    let character_model = character::Entity::find_by_id(id)
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Character not found".to_string()))?;

    let _ = novel::Entity::find_by_id(character_model.novel_id)
        .filter(novel::Column::UserId.eq(user_id))
        .one(&db)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::NotFound("Novel not found".to_string()))?;

    Ok(Json(ApiResponse { data: json!({"items": [], "character_id": id}) }))
}

#[derive(serde::Deserialize)]
pub struct CreateCharacterRequest {
    name: String,
    avatar_url: Option<String>,
    personality: Option<String>,
    background: Option<String>,
    relation_to_main: Option<String>,
    current_location: Option<String>,
    is_dead: Option<bool>,
    has_future_plot: Option<bool>,
}

#[derive(serde::Deserialize)]
pub struct UpdateCharacterRequest {
    name: Option<String>,
    avatar_url: Option<String>,
    personality: Option<String>,
    background: Option<String>,
    relation_to_main: Option<String>,
    current_location: Option<String>,
    is_dead: Option<bool>,
    has_future_plot: Option<bool>,
}
