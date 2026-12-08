SELECT u.id, u.email, o.name AS username, u.password, u.created_at, u.updated_at
FROM users u
JOIN owners o ON o.id = u.id
WHERE u.email = $1
