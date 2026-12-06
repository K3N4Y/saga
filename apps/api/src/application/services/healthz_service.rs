use crate::{error::AppError, infrastructure::repositories::healthz_repo::HealthzRepository};

#[derive(Clone)]
pub struct HealthzService {
    repo: HealthzRepository,
}

impl HealthzService {
    pub fn new(repo: HealthzRepository) -> Self {
        Self { repo }
    }

    pub async fn database_health(self) -> Result<(), AppError> {
        self.repo.database_health().await?;

        Ok(())
    }
}
