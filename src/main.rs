mod auth;
mod config;
mod database;
mod errors;

use std::sync::Arc;
use axum::{routing::post, Router};
use tower_http::cors::CorsLayer;
use tracing_subscriber;

use auth::{
    handler::{login, register},
    repository::UserRepository,
    service::AuthService,
};
use config::Config;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::from_env();
    let pool = database::create_pool(&config.database_url).await;

    let repo = UserRepository::new(pool);
    let service = Arc::new(AuthService::new(repo, config));

    let app = Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .with_state(service)
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}