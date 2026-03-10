pub mod test;

use axum::{
    extract::{Path, State},
    Json, Router,
    routing::{get, post, put, delete},
};
use sea_orm::{EntityTrait, ColumnTrait, QueryFilter, ActiveModelTrait};
use serde::Serialize;
use chrono::Utc;
use crate::db::AppState;
use crate::models::user;
use crate::models::ai_config as ai_config_model;
use crate::models::novel as novel_model;
use crate::models::chapter as chapter_model;
use crate::models::character as character_model;
use crate::models::item as item_model;
use crate::models::outline as outline_model;
use crate::models::plot_hole as plot_hole_model;

// Response types
#[derive(Serialize)]
struct AiConfigResponse { data: Vec<ai_config_model::Model> }
#[derive(Serialize)]
struct NovelResponse { data: Vec<novel_model::Model> }
#[derive(Serialize)]
struct ChapterResponse { data: Vec<chapter_model::Model> }
#[derive(Serialize)]
struct CharacterResponse { data: Vec<character_model::Model> }
#[derive(Serialize)]
struct ItemResponse { data: Vec<item_model::Model> }
#[derive(Serialize)]
struct OutlineResponse { data: Vec<outline_model::Model> }
#[derive(Serialize)]
struct PlotHoleResponse { data: Vec<plot_hole_model::Model> }

pub fn routes() -> Router<AppState> {
    Router::new()
        // Auth
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(me))
        // AI Configs
        .route("/api/ai-configs", get(list_ai_configs).post(create_ai_config))
        .route("/api/ai-configs/:id", get(get_ai_config).put(update_ai_config).delete(delete_ai_config))
        // Novels
        .route("/api/novels", get(list_novels).post(create_novel))
        .route("/api/novels/:id", get(get_novel).put(update_novel).delete(delete_novel))
        // Chapters
        .route("/api/novels/:novel_id/chapters", get(list_chapters).post(create_chapter))
        .route("/api/chapters/:id", get(get_chapter).put(update_chapter).delete(delete_chapter))
        // Characters
        .route("/api/novels/:novel_id/characters", get(list_characters).post(create_character))
        .route("/api/characters/:id", get(get_character).put(update_character).delete(delete_character))
        // Items
        .route("/api/novels/:novel_id/items", get(list_items).post(create_item))
        .route("/api/items/:id", get(get_item))
        // Outlines
        .route("/api/novels/:novel_id/outlines", get(list_outlines).post(create_outline))
        .route("/api/outlines/:id", get(get_outline).put(update_outline))
        // Plot Holes
        .route("/api/outlines/:outline_id/plot-holes", get(list_plot_holes).post(create_plot_hole))
        .route("/api/plot-holes/:id", get(get_plot_hole).put(update_plot_hole))
}

// Auth handlers
async fn register(State(state): State<AppState>, Json(payload): Json<RegisterRequest>) -> Json<AuthResponse> {
    let db = &state.db;
    let password_hash = bcrypt::hash(&payload.password, 10).unwrap_or_default();
    let active_model = user::ActiveModel {
        username: sea_orm::ActiveValue::Set(payload.username),
        email: sea_orm::ActiveValue::Set(payload.email),
        password_hash: sea_orm::ActiveValue::Set(password_hash),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let _user = active_model.insert(db).await.unwrap();
    Json(AuthResponse { token: "dev-token-12345".to_string(), user: UserInfo { id: 1, username: "test".to_string(), email: "test@test.com".to_string() } })
}

#[derive(serde::Serialize)]
struct UserInfo {
    id: i64,
    username: String,
    email: String,
}

#[derive(serde::Serialize)]
struct AuthResponse {
    token: String,
    user: UserInfo,
}

async fn login(State(state): State<AppState>, Json(_payload): Json<LoginRequest>) -> Json<AuthResponse> {
    Json(AuthResponse { token: "dev-token-12345".to_string(), user: UserInfo { id: 1, username: "test".to_string(), email: "test@test.com".to_string() } })
}

async fn me(State(state): State<AppState>) -> Json<UserInfo> {
    Json(UserInfo { id: 1, username: "test".to_string(), email: "test@test.com".to_string() })
}

#[derive(serde::Deserialize)]
struct RegisterRequest { username: String, email: String, password: String }

#[derive(serde::Deserialize)]
struct LoginRequest { username: String, password: String }

// AI Config handlers
async fn list_ai_configs(State(state): State<AppState>) -> Json<AiConfigResponse> {
    let db = &state.db;
    let configs = ai_config_model::Entity::find()
        .filter(ai_config_model::Column::UserId.eq(1i64))
        .all(db)
        .await
        .unwrap_or_default();
    Json(AiConfigResponse { data: configs })
}

#[derive(serde::Deserialize)]
struct CreateAiConfigRequest { name: String, provider: String, api_key: String, base_url: Option<String>, is_enabled: Option<bool> }

async fn create_ai_config(State(state): State<AppState>, Json(payload): Json<CreateAiConfigRequest>) -> Json<ai_config_model::Model> {
    let db = &state.db;
    let active_model = ai_config_model::ActiveModel {
        user_id: sea_orm::ActiveValue::Set(1i64),
        name: sea_orm::ActiveValue::Set(payload.name),
        provider: sea_orm::ActiveValue::Set(payload.provider),
        api_key: sea_orm::ActiveValue::Set(payload.api_key),
        base_url: sea_orm::ActiveValue::Set(payload.base_url.unwrap_or_default()),
        is_enabled: sea_orm::ActiveValue::Set(payload.is_enabled.unwrap_or(false)),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let model = active_model.insert(db).await.unwrap();
    Json(model)
}

async fn get_ai_config(State(state): State<AppState>, Path(id): Path<i64>) -> Json<ai_config_model::Model> {
    let db = &state.db;
    let config = ai_config_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap();
    Json(config)
}

#[derive(serde::Deserialize)]
struct UpdateAiConfigRequest { name: Option<String>, provider: Option<String>, api_key: Option<String>, base_url: Option<String>, is_enabled: Option<bool> }

async fn update_ai_config(State(state): State<AppState>, Path(id): Path<i64>, Json(payload): Json<UpdateAiConfigRequest>) -> Json<ai_config_model::Model> {
    let db = &state.db;
    let mut config: ai_config_model::ActiveModel = ai_config_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    if let Some(name) = payload.name { config.name = sea_orm::ActiveValue::Set(name); }
    if let Some(provider) = payload.provider { config.provider = sea_orm::ActiveValue::Set(provider); }
    if let Some(api_key) = payload.api_key { config.api_key = sea_orm::ActiveValue::Set(api_key); }
    if let Some(base_url) = payload.base_url { config.base_url = sea_orm::ActiveValue::Set(base_url); }
    if let Some(is_enabled) = payload.is_enabled { config.is_enabled = sea_orm::ActiveValue::Set(is_enabled); }
    let model = config.update(db).await.unwrap();
    Json(model)
}

async fn delete_ai_config(State(state): State<AppState>, Path(id): Path<i64>) -> Json<String> {
    let db = &state.db;
    let config: ai_config_model::ActiveModel = ai_config_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    config.delete(db).await.unwrap();
    Json(String::from("deleted"))
}

// Novel handlers
async fn list_novels(State(state): State<AppState>) -> Json<NovelResponse> {
    let db = &state.db;
    let novels = novel_model::Entity::find()
        .filter(novel_model::Column::UserId.eq(1i64))
        .all(db)
        .await
        .unwrap_or_default();
    Json(NovelResponse { data: novels })
}

#[derive(serde::Deserialize)]
struct CreateNovelRequest { title: String, description: Option<String> }

async fn create_novel(State(state): State<AppState>, Json(payload): Json<CreateNovelRequest>) -> Json<novel_model::Model> {
    let db = &state.db;
    let active_model = novel_model::ActiveModel {
        user_id: sea_orm::ActiveValue::Set(1i64),
        title: sea_orm::ActiveValue::Set(payload.title),
        description: sea_orm::ActiveValue::Set(payload.description),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let model = active_model.insert(db).await.unwrap();
    Json(model)
}

async fn get_novel(State(state): State<AppState>, Path(id): Path<i64>) -> Json<novel_model::Model> {
    let db = &state.db;
    let novel = novel_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap();
    Json(novel)
}

#[derive(serde::Deserialize)]
struct UpdateNovelRequest { title: Option<String>, description: Option<String> }

async fn update_novel(State(state): State<AppState>, Path(id): Path<i64>, Json(payload): Json<UpdateNovelRequest>) -> Json<novel_model::Model> {
    let db = &state.db;
    let mut novel: novel_model::ActiveModel = novel_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    if let Some(title) = payload.title { novel.title = sea_orm::ActiveValue::Set(title); }
    if let Some(description) = payload.description { novel.description = sea_orm::ActiveValue::Set(Some(description)); }
    let model = novel.update(db).await.unwrap();
    Json(model)
}

async fn delete_novel(State(state): State<AppState>, Path(id): Path<i64>) -> Json<String> {
    let db = &state.db;
    let novel: novel_model::ActiveModel = novel_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    novel.delete(db).await.unwrap();
    Json(String::from("deleted"))
}

// Chapter handlers
async fn list_chapters(State(state): State<AppState>, Path(novel_id): Path<i64>) -> Json<ChapterResponse> {
    let db = &state.db;
    let chapters = chapter_model::Entity::find()
        .filter(chapter_model::Column::NovelId.eq(novel_id))
        .all(db)
        .await
        .unwrap_or_default();
    Json(ChapterResponse { data: chapters })
}

#[derive(serde::Deserialize)]
struct CreateChapterRequest { chapter_number: i32, title: String, content: Option<String> }

async fn create_chapter(State(state): State<AppState>, Path(novel_id): Path<i64>, Json(payload): Json<CreateChapterRequest>) -> Json<chapter_model::Model> {
    let db = &state.db;
    let active_model = chapter_model::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        chapter_number: sea_orm::ActiveValue::Set(payload.chapter_number),
        title: sea_orm::ActiveValue::Set(payload.title),
        content: sea_orm::ActiveValue::Set(payload.content),
        status: sea_orm::ActiveValue::Set(0),
        word_count: sea_orm::ActiveValue::Set(0),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let model = active_model.insert(db).await.unwrap();
    Json(model)
}

async fn get_chapter(State(state): State<AppState>, Path(id): Path<i64>) -> Json<chapter_model::Model> {
    let db = &state.db;
    let chapter = chapter_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap();
    Json(chapter)
}

#[derive(serde::Deserialize)]
struct UpdateChapterRequest { title: Option<String>, content: Option<String>, status: Option<i32> }

async fn update_chapter(State(state): State<AppState>, Path(id): Path<i64>, Json(payload): Json<UpdateChapterRequest>) -> Json<chapter_model::Model> {
    let db = &state.db;
    let mut chapter: chapter_model::ActiveModel = chapter_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    if let Some(title) = payload.title { chapter.title = sea_orm::ActiveValue::Set(title); }
    if let Some(content) = payload.content { chapter.content = sea_orm::ActiveValue::Set(Some(content)); }
    if let Some(status) = payload.status { chapter.status = sea_orm::ActiveValue::Set(status as i8); }
    let model = chapter.update(db).await.unwrap();
    Json(model)
}

async fn delete_chapter(State(state): State<AppState>, Path(id): Path<i64>) -> Json<String> {
    let db = &state.db;
    let chapter: chapter_model::ActiveModel = chapter_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    chapter.delete(db).await.unwrap();
    Json(String::from("deleted"))
}

// Character handlers
async fn list_characters(State(state): State<AppState>, Path(novel_id): Path<i64>) -> Json<CharacterResponse> {
    let db = &state.db;
    let characters = character_model::Entity::find()
        .filter(character_model::Column::NovelId.eq(novel_id))
        .all(db)
        .await
        .unwrap_or_default();
    Json(CharacterResponse { data: characters })
}

#[derive(serde::Deserialize)]
struct CreateCharacterRequest { name: String, personality: Option<String>, background: Option<String>, relation_to_main: Option<String> }

async fn create_character(State(state): State<AppState>, Path(novel_id): Path<i64>, Json(payload): Json<CreateCharacterRequest>) -> Json<character_model::Model> {
    let db = &state.db;
    let active_model = character_model::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        name: sea_orm::ActiveValue::Set(payload.name),
        personality: sea_orm::ActiveValue::Set(payload.personality),
        background: sea_orm::ActiveValue::Set(payload.background),
        relation_to_main: sea_orm::ActiveValue::Set(payload.relation_to_main),
        is_dead: sea_orm::ActiveValue::Set(false),
        has_future_plot: sea_orm::ActiveValue::Set(false),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let model = active_model.insert(db).await.unwrap();
    Json(model)
}

async fn get_character(State(state): State<AppState>, Path(id): Path<i64>) -> Json<character_model::Model> {
    let db = &state.db;
    let character = character_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap();
    Json(character)
}

#[derive(serde::Deserialize)]
struct UpdateCharacterRequest { name: Option<String>, personality: Option<String>, background: Option<String>, current_location: Option<String>, is_dead: Option<bool>, has_future_plot: Option<bool> }

async fn update_character(State(state): State<AppState>, Path(id): Path<i64>, Json(payload): Json<UpdateCharacterRequest>) -> Json<character_model::Model> {
    let db = &state.db;
    let mut character: character_model::ActiveModel = character_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    if let Some(name) = payload.name { character.name = sea_orm::ActiveValue::Set(name); }
    if let Some(personality) = payload.personality { character.personality = sea_orm::ActiveValue::Set(Some(personality)); }
    if let Some(background) = payload.background { character.background = sea_orm::ActiveValue::Set(Some(background)); }
    if let Some(current_location) = payload.current_location { character.current_location = sea_orm::ActiveValue::Set(Some(current_location)); }
    if let Some(is_dead) = payload.is_dead { character.is_dead = sea_orm::ActiveValue::Set(is_dead); }
    if let Some(has_future_plot) = payload.has_future_plot { character.has_future_plot = sea_orm::ActiveValue::Set(has_future_plot); }
    let model = character.update(db).await.unwrap();
    Json(model)
}

async fn delete_character(State(state): State<AppState>, Path(id): Path<i64>) -> Json<String> {
    let db = &state.db;
    let character: character_model::ActiveModel = character_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    character.delete(db).await.unwrap();
    Json(String::from("deleted"))
}

// Item handlers
async fn list_items(State(state): State<AppState>, Path(novel_id): Path<i64>) -> Json<ItemResponse> {
    let db = &state.db;
    let items = item_model::Entity::find()
        .filter(item_model::Column::NovelId.eq(novel_id))
        .all(db)
        .await
        .unwrap_or_default();
    Json(ItemResponse { data: items })
}

#[derive(serde::Deserialize)]
struct CreateItemRequest { name: String, description: Option<String>, category: Option<String>, function_desc: Option<String> }

async fn create_item(State(state): State<AppState>, Path(novel_id): Path<i64>, Json(payload): Json<CreateItemRequest>) -> Json<item_model::Model> {
    let db = &state.db;
    let active_model = item_model::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        name: sea_orm::ActiveValue::Set(payload.name),
        description: sea_orm::ActiveValue::Set(payload.description),
        category: sea_orm::ActiveValue::Set(payload.category),
        function_desc: sea_orm::ActiveValue::Set(payload.function_desc),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let model = active_model.insert(db).await.unwrap();
    Json(model)
}

async fn get_item(State(state): State<AppState>, Path(id): Path<i64>) -> Json<item_model::Model> {
    let db = &state.db;
    let item = item_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap();
    Json(item)
}

// Outline handlers
async fn list_outlines(State(state): State<AppState>, Path(novel_id): Path<i64>) -> Json<OutlineResponse> {
    let db = &state.db;
    let outlines = outline_model::Entity::find()
        .filter(outline_model::Column::NovelId.eq(novel_id))
        .all(db)
        .await
        .unwrap_or_default();
    Json(OutlineResponse { data: outlines })
}

#[derive(serde::Deserialize)]
struct CreateOutlineRequest { title: Option<String>, map_name: Option<String>, summary: Option<String> }

async fn create_outline(State(state): State<AppState>, Path(novel_id): Path<i64>, Json(payload): Json<CreateOutlineRequest>) -> Json<outline_model::Model> {
    let db = &state.db;
    let active_model = outline_model::ActiveModel {
        novel_id: sea_orm::ActiveValue::Set(novel_id),
        title: sea_orm::ActiveValue::Set(payload.title),
        map_name: sea_orm::ActiveValue::Set(payload.map_name),
        summary: sea_orm::ActiveValue::Set(payload.summary),
        status: sea_orm::ActiveValue::Set(0),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let model = active_model.insert(db).await.unwrap();
    Json(model)
}

async fn get_outline(State(state): State<AppState>, Path(id): Path<i64>) -> Json<outline_model::Model> {
    let db = &state.db;
    let outline = outline_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap();
    Json(outline)
}

#[derive(serde::Deserialize)]
struct UpdateOutlineRequest { title: Option<String>, map_name: Option<String>, summary: Option<String>, status: Option<i32> }

async fn update_outline(State(state): State<AppState>, Path(id): Path<i64>, Json(payload): Json<UpdateOutlineRequest>) -> Json<outline_model::Model> {
    let db = &state.db;
    let mut outline: outline_model::ActiveModel = outline_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    if let Some(title) = payload.title { outline.title = sea_orm::ActiveValue::Set(Some(title)); }
    if let Some(map_name) = payload.map_name { outline.map_name = sea_orm::ActiveValue::Set(Some(map_name)); }
    if let Some(summary) = payload.summary { outline.summary = sea_orm::ActiveValue::Set(Some(summary)); }
    if let Some(status) = payload.status { outline.status = sea_orm::ActiveValue::Set(status as i8); }
    let model = outline.update(db).await.unwrap();
    Json(model)
}

// Plot Hole handlers
async fn list_plot_holes(State(state): State<AppState>, Path(outline_id): Path<i64>) -> Json<PlotHoleResponse> {
    let db = &state.db;
    let plot_holes = plot_hole_model::Entity::find()
        .filter(plot_hole_model::Column::OutlineId.eq(outline_id))
        .all(db)
        .await
        .unwrap_or_default();
    Json(PlotHoleResponse { data: plot_holes })
}

#[derive(serde::Deserialize)]
struct CreatePlotHoleRequest { title: String, description: Option<String> }

async fn create_plot_hole(State(state): State<AppState>, Path(outline_id): Path<i64>, Json(payload): Json<CreatePlotHoleRequest>) -> Json<plot_hole_model::Model> {
    let db = &state.db;
    let active_model = plot_hole_model::ActiveModel {
        outline_id: sea_orm::ActiveValue::Set(outline_id),
        title: sea_orm::ActiveValue::Set(payload.title),
        description: sea_orm::ActiveValue::Set(payload.description),
        status: sea_orm::ActiveValue::Set(0),
        created_at: sea_orm::ActiveValue::Set(Utc::now().naive_utc()),
        ..Default::default()
    };
    let model = active_model.insert(db).await.unwrap();
    Json(model)
}

async fn get_plot_hole(State(state): State<AppState>, Path(id): Path<i64>) -> Json<plot_hole_model::Model> {
    let db = &state.db;
    let plot_hole = plot_hole_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap();
    Json(plot_hole)
}

#[derive(serde::Deserialize)]
struct UpdatePlotHoleRequest { status: Option<i32> }

async fn update_plot_hole(State(state): State<AppState>, Path(id): Path<i64>, Json(payload): Json<UpdatePlotHoleRequest>) -> Json<plot_hole_model::Model> {
    let db = &state.db;
    let mut plot_hole: plot_hole_model::ActiveModel = plot_hole_model::Entity::find_by_id(id).one(db).await.unwrap().unwrap().into();
    if let Some(status) = payload.status { plot_hole.status = sea_orm::ActiveValue::Set(status as i8); }
    if payload.status == Some(1) {
        plot_hole.filled_at = sea_orm::ActiveValue::Set(Some(Utc::now().naive_utc()));
    }
    let model = plot_hole.update(db).await.unwrap();
    Json(model)
}
