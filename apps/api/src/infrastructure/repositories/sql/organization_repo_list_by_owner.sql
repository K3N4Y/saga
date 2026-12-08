SELECT org.id, o.name, org.owner_id, org.created_at
FROM organizations org
JOIN owners o ON o.id = org.id
WHERE org.owner_id = $1
ORDER BY org.created_at DESC
