DELETE FROM repositories r
USING owners o
WHERE r.owner_id = o.id
  AND o.name = $1
  AND r.name = $2
  AND r.owner_id = $3
