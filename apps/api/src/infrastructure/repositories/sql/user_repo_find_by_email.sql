SELECT id, email, username, password, created_at, updated_at
FROM users
WHERE email = $1
