CREATE TABLE IF NOT EXISTS refs (
    repo_id UUID NOT NULL REFERENCES repositories(id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (name <> ''),
    changeset_id BYTEA,
    PRIMARY KEY (repo_id, name),
    FOREIGN KEY (repo_id, changeset_id) REFERENCES changesets(repo_id, id)
);

INSERT INTO refs (repo_id, name)
SELECT id, 'main' FROM repositories
ON CONFLICT DO NOTHING;
