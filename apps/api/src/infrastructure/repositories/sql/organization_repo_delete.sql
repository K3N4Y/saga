DELETE FROM owners o
USING organizations org
WHERE org.id = o.id
  AND o.name = $1
  AND org.owner_id = $2
