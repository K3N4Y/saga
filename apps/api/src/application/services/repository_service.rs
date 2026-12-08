use uuid::Uuid;

use crate::{
    domain::{dto::repository::CreateRepoRequest, entities::repository::Repository},
    error::AppError,
    infrastructure::repositories::repository_repo::RepositoryRepository,
};

#[derive(Clone)]
pub struct RepositoryService {
    repo: RepositoryRepository,
}

impl RepositoryService {
    pub fn new(repo: RepositoryRepository) -> Self {
        Self { repo }
    }

    pub async fn create(
        &self,
        requester_id: Uuid,
        req: CreateRepoRequest,
    ) -> Result<Repository, AppError> {
        let name = req.name.trim();
        if name.is_empty() {
            return Err(AppError::Validation("repository name is required".into()));
        }

        let organization = req.organization.as_deref().map(str::trim);
        if organization.is_some_and(str::is_empty) {
            return Err(AppError::Validation("organization name is required".into()));
        }

        self.repo
            .create_repo(requester_id, organization, name)
            .await?
            .ok_or_else(|| AppError::NotFound("organization not found".into()))
    }

    pub async fn delete(
        &self,
        requester_id: Uuid,
        owner: &str,
        name: &str,
    ) -> Result<(), AppError> {
        if self.repo.delete_repo(owner, name, requester_id).await? {
            Ok(())
        } else {
            Err(AppError::NotFound("repository not found".into()))
        }
    }

    pub async fn list(&self, user_id: Uuid) -> Result<Vec<Repository>, AppError> {
        self.repo.list_visible(user_id).await
    }
}
