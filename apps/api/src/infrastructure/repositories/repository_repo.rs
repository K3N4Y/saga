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

    pub async fn delete_repo() -> Repository {
        todo!()
    }

    pub async fn list_repo() -> Vec<Repository> {
        todo!()
    }
}
