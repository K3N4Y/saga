WITH repo AS (
    INSERT INTO repositories (name, visibility, owner_id)
    VALUES ($1, $2, $3)
    RETURNING id, name, visibility, owner_id, created_at
), main AS (
    INSERT INTO refs (repo_id, name)
    SELECT id, 'main' FROM repo
)
SELECT id, name, visibility, owner_id, created_at FROM repo
