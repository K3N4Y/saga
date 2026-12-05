use sqlx::PgPool;

use crate::{
    domain::{dto::user::CreateUser, entities::user::User},
    error::AppError,
};

#[derive(Clone)]
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, new_user: CreateUser) -> Result<User, AppError> {
        let user = sqlx::query_as(include_str!("sql/user_repo_create.sql"))
            .bind(new_user.email)
            .bind(new_user.username)
            .bind(new_user.password)
            .fetch_one(&self.pool)
            .await?;
        Ok(user)
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as(include_str!("sql/user_repo_find_by_email.sql"))
            .bind(email)
            .fetch_optional(&self.pool)
            .await?;
        Ok(user)
    }
}
