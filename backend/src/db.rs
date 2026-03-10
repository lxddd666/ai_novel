use sea_orm::{DatabaseConnection, Database};
use crate::config::DatabaseConfig;
use std::sync::Arc;

pub type Db = DatabaseConnection;

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub config: Arc<crate::config::Config>,
}

pub async fn connect(config: &DatabaseConfig) -> Db {
    let url = format!(
        "mysql://{}:{}@{}:{}/{}",
        config.username, config.password, config.host, config.port, config.name
    );

    sea_orm::Database::connect(&url).await.unwrap()
}
