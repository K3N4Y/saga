use uuid::Uuid;

use crate::{
    domain::{
        dto::repository::{CreateRepoRequest, RenameRepoRequest},
        entities::repository::Repository,
    },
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
        owner_id: Uuid,
        req: CreateRepoRequest,
    ) -> Result<Repository, AppError> {
        let name = validate_name(&req.name)?;

        self.repo
            .create_repo(
                owner_id,
                CreateRepoRequest {
                    name: name.to_owned(),
                },
            )
            .await
    }

    pub async fn delete(&self, owner_id: Uuid, id: Uuid) -> Result<(), AppError> {
        if self.repo.delete_repo(id, owner_id).await? {
            Ok(())
        } else {
            Err(AppError::NotFound("repository not found".into()))
        }
    }

    pub async fn list(&self, owner_id: Uuid) -> Result<Vec<Repository>, AppError> {
        self.repo.list_by_owner(owner_id).await
    }

    pub async fn rename(
        &self,
        owner_id: Uuid,
        id: Uuid,
        req: RenameRepoRequest,
    ) -> Result<Repository, AppError> {
        let name = validate_name(&req.name)?;

        self.repo
            .rename_repo(id, owner_id, name)
            .await?
            .ok_or_else(|| AppError::NotFound("repository not found".into()))
    }
}

fn validate_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("repository name is required".into()));
    }
    Ok(name)
}
