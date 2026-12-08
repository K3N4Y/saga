UPDATE refs
SET changeset_id = $3
WHERE repo_id = $1 AND name = $2 AND changeset_id IS NOT DISTINCT FROM $4
