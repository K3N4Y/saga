CREATE TYPE change_op AS ENUM ('add', 'modify', 'delete');
CREATE TYPE file_mode AS ENUM ('regular', 'executable', 'symlink');

CREATE TABLE IF NOT EXISTS changesets (
    repo_id UUID NOT NULL REFERENCES repositories(id) ON DELETE CASCADE,
    id BYTEA NOT NULL CHECK (length(id) = 32),
    author TEXT NOT NULL,
    message TEXT NOT NULL,
    timestamp BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (repo_id, id)
);

CREATE TABLE IF NOT EXISTS changeset_parents (
    repo_id UUID NOT NULL,
    changeset_id BYTEA NOT NULL,
    position SMALLINT NOT NULL,
    parent_id BYTEA NOT NULL,
    PRIMARY KEY (repo_id, changeset_id, position),
    UNIQUE (repo_id, changeset_id, parent_id),
    FOREIGN KEY (repo_id, changeset_id) REFERENCES changesets(repo_id, id) ON DELETE CASCADE,
    FOREIGN KEY (repo_id, parent_id) REFERENCES changesets(repo_id, id)
);

CREATE TABLE IF NOT EXISTS changeset_changes (
    repo_id UUID NOT NULL,
    changeset_id BYTEA NOT NULL,
    position INT NOT NULL,
    path TEXT NOT NULL,
    op change_op NOT NULL,
    blob BYTEA CHECK (length(blob) = 32),
    mode file_mode,
    PRIMARY KEY (repo_id, changeset_id, path),
    UNIQUE (repo_id, changeset_id, position),
    FOREIGN KEY (repo_id, changeset_id) REFERENCES changesets(repo_id, id) ON DELETE CASCADE,
    CHECK ((op = 'delete') = (blob IS NULL) AND (blob IS NULL) = (mode IS NULL))
);
