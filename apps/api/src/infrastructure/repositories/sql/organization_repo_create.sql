WITH owner AS (
    INSERT INTO owners (name, kind)
    VALUES ($1, 'organization')
    RETURNING id, name
), org AS (
    INSERT INTO organizations (id, owner_id)
    SELECT id, $2 FROM owner
    RETURNING id, owner_id, created_at
)
SELECT org.id, owner.name, org.owner_id, org.created_at
FROM org
JOIN owner ON owner.id = org.id
