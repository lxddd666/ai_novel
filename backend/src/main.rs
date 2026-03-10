use std::sync::Arc;
use axum::{Router, Extension};
use tower_http::cors::CorsLayer;
use tracing_subscriber;
use novel_ai_backend::config::{Config, load};
use novel_ai_backend::db::{connect, AppState};
use novel_ai_backend::handlers;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = load();
    let database = connect(&config.database).await;
    let state = AppState {
        db: database,
        config: Arc::new(config.clone()),
    };

    // Add JWT config as extension for auth middleware
    let jwt_config = Arc::new(config.jwt.clone());

    // Default user_id for development (user with ID 1)
    let default_user_id: i64 = 1;

    let app = Router::new()
        .merge(handlers::routes())
        .layer(Extension(jwt_config))
        .layer(Extension(default_user_id))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
