WITH target AS (
    SELECT o.id, o.name, o.kind
    FROM owners o
    LEFT JOIN organizations org ON org.id = o.id
    WHERE ($3::text IS NULL AND o.id = $2)
       OR (o.name = $3 AND org.owner_id = $2)
), repo AS (
    INSERT INTO repositories (name, owner_id)
    SELECT $1, id FROM target
    RETURNING id, name, owner_id, created_at
)
SELECT repo.id, repo.name, repo.owner_id, target.name AS owner_name, target.kind AS owner_kind, repo.created_at
FROM repo
JOIN target ON target.id = repo.owner_id
