use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::entities::repository::{Repository, Visibility};

#[derive(Deserialize)]
pub struct CreateRepoRequest {
    pub name: String,
    pub visibility: Visibility,
}

#[derive(Serialize)]
pub struct RepositoryResponse {
    pub id: Uuid,
    pub name: String,
    pub visibility: Visibility,
    pub owner_id: Uuid,
    pub created_at: DateTime<Utc>,
}

impl From<Repository> for RepositoryResponse {
    fn from(repo: Repository) -> Self {
        Self {
            id: repo.id,
            name: repo.name,
            visibility: repo.visibility,
            owner_id: repo.owner_id,
            created_at: repo.created_at,
        }
    }
}
