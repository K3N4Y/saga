use sqlx::PgPool;

use crate::error::AppError;

#[derive(Clone)]
pub struct HealthzRepository {
    pool: PgPool,
}

impl HealthzRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn database_health(&self) -> Result<(), AppError> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }
}
