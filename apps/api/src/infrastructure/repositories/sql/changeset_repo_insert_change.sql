INSERT INTO changeset_changes (repo_id, changeset_id, position, path, op, blob, mode)
VALUES ($1, $2, $3, $4, $5::change_op, $6, $7)
