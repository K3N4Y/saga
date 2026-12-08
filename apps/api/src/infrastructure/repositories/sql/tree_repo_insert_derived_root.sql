INSERT INTO derived_roots (repo_id, changeset_id, root_tree)
VALUES ($1, $2, $3)
ON CONFLICT DO NOTHING
