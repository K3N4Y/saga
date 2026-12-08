SELECT r.id, r.name, r.owner_id, o.name AS owner_name, o.kind AS owner_kind, r.created_at
FROM repositories r
JOIN owners o ON o.id = r.owner_id
LEFT JOIN organizations org ON org.id = r.owner_id
WHERE r.owner_id = $1
   OR org.owner_id = $1
ORDER BY r.created_at DESC
