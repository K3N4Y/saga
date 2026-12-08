use sqlx::PgPool;
use uuid::Uuid;

use crate::{domain::entities::organization::Organization, error::AppError};

#[derive(Clone)]
pub struct OrganizationRepository {
    pool: PgPool,
}

impl OrganizationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, owner_id: Uuid, name: &str) -> Result<Organization, AppError> {
        let org = sqlx::query_as(include_str!("sql/organization_repo_create.sql"))
            .bind(name)
            .bind(owner_id)
            .fetch_one(&self.pool)
            .await?;

        Ok(org)
    }

    pub async fn delete(&self, name: &str, requester_id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query(include_str!("sql/organization_repo_delete.sql"))
            .bind(name)
            .bind(requester_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn list_by_owner(&self, owner_id: Uuid) -> Result<Vec<Organization>, AppError> {
        let orgs = sqlx::query_as(include_str!("sql/organization_repo_list_by_owner.sql"))
            .bind(owner_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(orgs)
    }
}
