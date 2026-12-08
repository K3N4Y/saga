use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::entities::changeset::{Changeset, Op},
    error::AppError,
};

#[derive(Clone)]
pub struct ChangesetRepository {
    pool: PgPool,
}

impl ChangesetRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn insert(&self, repo_id: Uuid, changeset: &Changeset) -> Result<(), AppError> {
        let id = changeset.id.as_slice();
        let body = &changeset.body;
        let mut tx = self.pool.begin().await?;

        let inserted = sqlx::query(include_str!("sql/changeset_repo_insert.sql"))
            .bind(repo_id)
            .bind(id)
            .bind(&body.author)
            .bind(&body.message)
            .bind(body.timestamp)
            .execute(&mut *tx)
            .await?;

        if inserted.rows_affected() == 0 {
            return Ok(());
        }

        for (position, parent) in body.parents.iter().enumerate() {
            sqlx::query(include_str!("sql/changeset_repo_insert_parent.sql"))
                .bind(repo_id)
                .bind(id)
                .bind(position as i16)
                .bind(parent.as_slice())
                .execute(&mut *tx)
                .await?;
        }

        for (position, change) in body.changes.iter().enumerate() {
            let (op, blob, mode) = match &change.op {
                Op::Add { blob, mode } => ("add", Some(blob.as_slice()), Some(*mode)),
                Op::Modify { blob, mode } => ("modify", Some(blob.as_slice()), Some(*mode)),
                Op::Delete => ("delete", None, None),
            };
            sqlx::query(include_str!("sql/changeset_repo_insert_change.sql"))
                .bind(repo_id)
                .bind(id)
                .bind(position as i32)
                .bind(&change.path)
                .bind(op)
                .bind(blob)
                .bind(mode)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::changeset::{Change, ChangesetBody, Mode};

    fn changeset(id: u8, parents: Vec<[u8; 32]>, changes: Vec<Change>) -> Changeset {
        Changeset {
            id: [id; 32],
            body: ChangesetBody {
                parents,
                author: "a".into(),
                message: "m".into(),
                timestamp: 0,
                changes,
            },
        }
    }

    #[sqlx::test]
    async fn insert_round_trip(pool: PgPool) {
        let repo_id: Uuid = sqlx::query_scalar(
            "WITH u AS (INSERT INTO users (email, username, password) VALUES ('a', 'a', 'x') RETURNING id)
             INSERT INTO repositories (name, visibility, owner_id) SELECT 'r', 'private', id FROM u RETURNING id",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        let repo = ChangesetRepository::new(pool.clone());

        let add = Change { path: "a".into(), op: Op::Add { blob: [9; 32], mode: Mode::Regular } };
        let del = Change { path: "a".into(), op: Op::Delete };
        let root = changeset(1, vec![], vec![add]);
        let child = changeset(2, vec![root.id], vec![del.clone()]);

        repo.insert(repo_id, &root).await.unwrap();
        repo.insert(repo_id, &child).await.unwrap();
        repo.insert(repo_id, &child).await.unwrap();

        let orphan = changeset(3, vec![[7; 32]], vec![]);
        assert!(repo.insert(repo_id, &orphan).await.is_err());

        let dup_path = changeset(4, vec![], vec![del.clone(), del]);
        assert!(repo.insert(repo_id, &dup_path).await.is_err());

        let counts: (i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM changesets), (SELECT count(*) FROM changeset_parents), (SELECT count(*) FROM changeset_changes)",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(counts, (2, 1, 2));

        let delete_with_blob = sqlx::query(
            "INSERT INTO changeset_changes VALUES ($1, $2, 1, 'b', 'delete', $2, NULL)",
        )
        .bind(repo_id)
        .bind(root.id.as_slice())
        .execute(&pool)
        .await;
        assert!(delete_with_blob.is_err());
    }
}
