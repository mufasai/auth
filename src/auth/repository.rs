use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::AppError;
use super::models::User;

pub struct UserRepository {
    pub pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as!(
            User,
            "SELECT * FROM users WHERE email = $1",
            email
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn create(&self, name: &str, email: &str, hashed_password: &str) -> Result<User, AppError> {
        let user = sqlx::query_as!(
            User,
            "INSERT INTO users (id, name, email, password, created_at, updated_at)
             VALUES (uuid_generate_v4(), $1, $2, $3, NOW(), NOW())
             RETURNING *",
            name,
            email,
            hashed_password
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(user)
    }
}