DELETE FROM repositories r
USING users u
WHERE r.owner_id = u.id
  AND u.username = $1
  AND r.name = $2
  AND r.owner_id = $3
