use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::entities::{owner::OwnerKind, repository::Repository};

#[derive(Deserialize)]
pub struct CreateRepoRequest {
    pub name: String,
    pub organization: Option<String>,
}

#[derive(Serialize)]
pub struct RepositoryResponse {
    pub id: Uuid,
    pub name: String,
    pub owner_id: Uuid,
    pub owner: String,
    pub owner_kind: OwnerKind,
    pub created_at: DateTime<Utc>,
}

impl From<Repository> for RepositoryResponse {
    fn from(repo: Repository) -> Self {
        Self {
            id: repo.id,
            name: repo.name,
            owner_id: repo.owner_id,
            owner: repo.owner_name,
            owner_kind: repo.owner_kind,
            created_at: repo.created_at,
        }
    }
}
