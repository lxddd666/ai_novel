use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub database: DatabaseConfig,
    pub jwt: JwtConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub name: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct JwtConfig {
    pub secret: String,
    pub expiry_hours: i64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database: DatabaseConfig {
                host: std::env::var("DB_HOST").unwrap_or_else(|_| "localhost".to_string()),
                port: std::env::var("DB_PORT").unwrap_or_else(|_| "3306".to_string()).parse().unwrap(),
                username: std::env::var("DB_USER").unwrap_or_else(|_| "root".to_string()),
                password: std::env::var("DB_PASSWORD").unwrap_or_else(|_| "123456".to_string()),
                name: std::env::var("DB_NAME").unwrap_or_else(|_| "novel_ai".to_string()),
            },
            jwt: JwtConfig {
                secret: std::env::var("JWT_SECRET").unwrap_or_else(|_| "secret-key".to_string()),
                expiry_hours: std::env::var("JWT_EXPIRY").unwrap_or_else(|_| "24".to_string()).parse().unwrap(),
            },
        }
    }
}

pub fn load() -> Config {
    Config::from_env()
}
