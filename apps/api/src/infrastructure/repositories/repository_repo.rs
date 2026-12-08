use sqlx::PgPool;
use uuid::Uuid;

use crate::{domain::entities::repository::Repository, error::AppError};

#[derive(Clone)]
pub struct RepositoryRepository {
    pool: PgPool,
}

impl RepositoryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_repo(
        &self,
        requester_id: Uuid,
        organization: Option<&str>,
        name: &str,
    ) -> Result<Option<Repository>, AppError> {
        let repo = sqlx::query_as(include_str!("sql/repository_repo_create.sql"))
            .bind(name)
            .bind(requester_id)
            .bind(organization)
            .fetch_optional(&self.pool)
            .await?;

        Ok(repo)
    }

    pub async fn delete_repo(
        &self,
        owner: &str,
        name: &str,
        requester_id: Uuid,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(include_str!("sql/repository_repo_delete.sql"))
            .bind(owner)
            .bind(name)
            .bind(requester_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn list_visible(&self, user_id: Uuid) -> Result<Vec<Repository>, AppError> {
        let repos = sqlx::query_as(include_str!("sql/repository_repo_list_visible.sql"))
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(repos)
    }
}
