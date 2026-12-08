WITH owner AS (
    INSERT INTO owners (name, kind)
    VALUES ($2, 'user')
    RETURNING id, name
)
INSERT INTO users (id, email, password)
SELECT id, $1, $3 FROM owner
RETURNING id, email, (SELECT name FROM owner) AS username, password, created_at, updated_at
