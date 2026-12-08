use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::{dto::repository::CreateRepoRequest, entities::repository::Repository},
    error::AppError,
};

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
        owner_id: Uuid,
        req: CreateRepoRequest,
    ) -> Result<Repository, AppError> {
        let repo = sqlx::query_as(include_str!("sql/repository_repo_create.sql"))
            .bind(req.name)
            .bind(owner_id)
            .fetch_one(&self.pool)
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

    pub async fn list_by_owner(&self, owner_id: Uuid) -> Result<Vec<Repository>, AppError> {
        let repos = sqlx::query_as(include_str!("sql/repository_repo_list_by_owner.sql"))
            .bind(owner_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(repos)
    }
}
