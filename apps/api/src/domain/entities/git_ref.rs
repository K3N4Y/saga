use uuid::Uuid;

use crate::domain::entities::changeset::Hash;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Ref {
    pub repo_id: Uuid,
    pub name: String,
    pub changeset_id: Option<Hash>,
}
