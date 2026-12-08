use uuid::Uuid;

use crate::{
    domain::{dto::organization::CreateOrgRequest, entities::organization::Organization},
    error::AppError,
    infrastructure::repositories::organization_repo::OrganizationRepository,
};

#[derive(Clone)]
pub struct OrganizationService {
    repo: OrganizationRepository,
}

impl OrganizationService {
    pub fn new(repo: OrganizationRepository) -> Self {
        Self { repo }
    }

    pub async fn create(
        &self,
        owner_id: Uuid,
        req: CreateOrgRequest,
    ) -> Result<Organization, AppError> {
        let name = req.name.trim();
        if name.is_empty() {
            return Err(AppError::Validation("organization name is required".into()));
        }

        self.repo.create(owner_id, name).await
    }

    pub async fn delete(&self, requester_id: Uuid, name: &str) -> Result<(), AppError> {
        if self.repo.delete(name, requester_id).await? {
            Ok(())
        } else {
            Err(AppError::NotFound("organization not found".into()))
        }
    }

    pub async fn list(&self, owner_id: Uuid) -> Result<Vec<Organization>, AppError> {
        self.repo.list_by_owner(owner_id).await
    }
}
