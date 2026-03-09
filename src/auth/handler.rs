use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use std::sync::Arc;

use crate::errors::AppError;
use super::dto::{LoginRequest, RegisterRequest};
use super::service::AuthService;

pub type AuthState = Arc<AuthService>;

pub async fn register(
    State(service): State<AuthState>,
    Json(body): Json<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    let result = service.register(body).await?;
    Ok((StatusCode::CREATED, Json(result)))
}

pub async fn login(
    State(service): State<AuthState>,
    Json(body): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let result = service.login(body).await?;
    Ok((StatusCode::OK, Json(result)))
}