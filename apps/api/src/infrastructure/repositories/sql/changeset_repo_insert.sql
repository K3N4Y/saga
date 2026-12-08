INSERT INTO changesets (repo_id, id, author, message, timestamp)
VALUES ($1, $2, $3, $4, $5)
ON CONFLICT DO NOTHING
