INSERT INTO repositories (name, visibility, owner_id)
VALUES ($1, $2, $3)
RETURNING id, name, visibility, owner_id, created_at
