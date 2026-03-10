use axum::{
    extract::State,
    routing::get,
    Router,
};
use crate::db::AppState;

async fn test_handler(State(_state): State<AppState>) -> String {
    "test".to_string()
}

pub fn test_routes() -> Router<AppState> {
    Router::new()
        .route("/test", get(test_handler))
}
