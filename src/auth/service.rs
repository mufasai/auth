use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use chrono::Utc;

use crate::config::Config;
use crate::errors::AppError;
use super::dto::{LoginRequest, RegisterRequest, AuthResponse, UserResponse};
use super::repository::UserRepository;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,   
    pub email: String,
    pub exp: usize,    
}

pub struct AuthService {
    pub repo: UserRepository,
    pub config: Config,
}

impl AuthService {
    pub fn new(repo: UserRepository, config: Config) -> Self {
        Self { repo, config }
    }

    pub async fn register(&self, req: RegisterRequest) -> Result<AuthResponse, AppError> {
        // Cek email sudah ada
        let existing = self.repo.find_by_email(&req.email).await?;
        if existing.is_some() {
            return Err(AppError::Conflict("Email already registered".to_string()));
        }

        // Hash password
        let hashed = hash(&req.password, DEFAULT_COST)
            .map_err(|_| AppError::InternalServerError)?;

        // Simpan ke database
        let user = self.repo.create(&req.name, &req.email, &hashed).await?;

        // Generate token
        let token = self.generate_token(user.id.to_string(), user.email.clone())?;

        Ok(AuthResponse {
            success: true,
            message: "Register successful".to_string(),
            data: UserResponse {                    
                name: user.name,
                email: user.email,
            },
            token: Some(token),
        })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse, AppError> {
        // Cek email ada
        let user = self.repo.find_by_email(&req.email).await?
            .ok_or(AppError::Unauthorized)?;

        // Verifikasi password
        let valid = verify(&req.password, &user.password)
            .map_err(|_| AppError::InternalServerError)?;

        if !valid {
            return Err(AppError::Unauthorized);
        }

        // Generate token
        let token = self.generate_token(user.id.to_string(), user.email.clone())?;

        Ok(AuthResponse {
            success: true,
            message: "Login successful".to_string(),
            data: UserResponse {                    
                name: user.name,
                email: user.email,
            },
            token: Some(token),
        })
    }

    fn generate_token(&self, user_id: String, email: String) -> Result<String, AppError> {
        let expiration = Utc::now()
            .checked_add_signed(chrono::Duration::seconds(self.config.jwt_expiration))
            .ok_or(AppError::InternalServerError)?
            .timestamp() as usize;

        let claims = Claims {
            sub: user_id,
            email,
            exp: expiration,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.config.jwt_secret.as_bytes()),
        )
        .map_err(|_| AppError::InternalServerError)
    }
}