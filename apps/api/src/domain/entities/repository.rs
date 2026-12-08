use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::entities::owner::OwnerKind;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Repository {
    pub id: Uuid,
    pub name: String,
    pub owner_id: Uuid,
    pub owner_name: String,
    pub owner_kind: OwnerKind,
    pub created_at: DateTime<Utc>,
}
