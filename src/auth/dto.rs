use serde::{Deserialize, Serialize};

// Request register
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

// Request login
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

// Response sukses auth
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    pub data: UserResponse,
    pub token: Option<String>,
}

// Response data user (tanpa password)
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub name: String,
    pub email: String,
}