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

    pub async fn delete_repo(&self, id: Uuid, owner_id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(include_str!("sql/repository_repo_delete.sql"))
            .bind(id)
            .bind(owner_id)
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

    pub async fn rename_repo(
        &self,
        id: Uuid,
        owner_id: Uuid,
        name: &str,
    ) -> Result<Option<Repository>, AppError> {
        let repo = sqlx::query_as(include_str!("sql/repository_repo_rename.sql"))
            .bind(id)
            .bind(owner_id)
            .bind(name)
            .fetch_optional(&self.pool)
            .await?;

        Ok(repo)
    }
}
