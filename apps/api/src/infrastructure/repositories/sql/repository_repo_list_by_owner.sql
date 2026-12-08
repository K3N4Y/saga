SELECT id, name, visibility, owner_id, created_at
FROM repositories
WHERE owner_id = $1
ORDER BY created_at DESC
