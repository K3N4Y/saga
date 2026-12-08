UPDATE repositories
SET name = $3
WHERE id = $1 AND owner_id = $2
RETURNING id, name, owner_id, created_at
