DELETE FROM repositories r
USING owners o
LEFT JOIN organizations org ON org.id = o.id
WHERE r.owner_id = o.id
  AND o.name = $1
  AND r.name = $2
  AND (o.id = $3 OR org.owner_id = $3)
