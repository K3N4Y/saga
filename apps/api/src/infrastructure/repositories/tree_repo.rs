use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::entities::tree::{DerivedRoot, Tree, TreeEntry},
    error::AppError,
};

#[derive(Clone)]
pub struct TreeRepository {
    pool: PgPool,
}

impl TreeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, repo_id: Uuid, tree: &Tree) -> Result<(), AppError> {
        let id = tree.id.as_slice();
        let mut tx = self.pool.begin().await?;

        let inserted = sqlx::query(include_str!("sql/tree_repo_insert.sql"))
            .bind(repo_id)
            .bind(id)
            .execute(&mut *tx)
            .await?;

        if inserted.rows_affected() == 0 {
            return Ok(());
        }

        for (name, entry) in &tree.entries {
            let (subtree, blob, mode) = match entry {
                TreeEntry::Dir { tree } => (Some(tree.as_slice()), None, None),
                TreeEntry::File { blob, mode } => (None, Some(blob.as_slice()), Some(*mode)),
            };
            sqlx::query(include_str!("sql/tree_repo_insert_entry.sql"))
                .bind(repo_id)
                .bind(id)
                .bind(name)
                .bind(subtree)
                .bind(blob)
                .bind(mode)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn insert_derived_root(
        &self,
        repo_id: Uuid,
        root: &DerivedRoot,
    ) -> Result<(), AppError> {
        sqlx::query(include_str!("sql/tree_repo_insert_derived_root.sql"))
            .bind(repo_id)
            .bind(root.changeset_id.as_slice())
            .bind(root.root_tree.as_slice())
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}
