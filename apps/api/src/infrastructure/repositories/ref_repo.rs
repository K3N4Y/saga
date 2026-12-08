use sqlx::PgPool;
use uuid::Uuid;

use crate::{domain::entities::changeset::Hash, error::AppError};

#[derive(Clone)]
pub struct RefRepository {
    pool: PgPool,
}

impl RefRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn compare_and_swap(
        &self,
        repo_id: Uuid,
        name: &str,
        expected: Option<Hash>,
        new: Hash,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(include_str!("sql/ref_repo_compare_and_swap.sql"))
            .bind(repo_id)
            .bind(name)
            .bind(new.as_slice())
            .bind(expected.as_ref().map(|h| h.as_slice()))
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
