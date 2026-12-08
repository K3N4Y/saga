CREATE TABLE IF NOT EXISTS trees (
    repo_id UUID NOT NULL REFERENCES repositories(id) ON DELETE CASCADE,
    id BYTEA NOT NULL CHECK (length(id) = 32),
    PRIMARY KEY (repo_id, id)
);

CREATE TABLE IF NOT EXISTS tree_entries (
    repo_id UUID NOT NULL,
    tree_id BYTEA NOT NULL,
    name TEXT NOT NULL CHECK (name NOT IN ('', '.', '..') AND strpos(name, '/') = 0),
    subtree BYTEA,
    blob BYTEA CHECK (length(blob) = 32),
    mode file_mode,
    PRIMARY KEY (repo_id, tree_id, name),
    FOREIGN KEY (repo_id, tree_id) REFERENCES trees(repo_id, id) ON DELETE CASCADE,
    FOREIGN KEY (repo_id, subtree) REFERENCES trees(repo_id, id) DEFERRABLE INITIALLY DEFERRED,
    CHECK ((subtree IS NULL) <> (blob IS NULL) AND (blob IS NULL) = (mode IS NULL))
);

CREATE TABLE IF NOT EXISTS derived_roots (
    repo_id UUID NOT NULL,
    changeset_id BYTEA NOT NULL,
    root_tree BYTEA NOT NULL,
    PRIMARY KEY (repo_id, changeset_id),
    FOREIGN KEY (repo_id, changeset_id) REFERENCES changesets(repo_id, id) ON DELETE CASCADE,
    FOREIGN KEY (repo_id, root_tree) REFERENCES trees(repo_id, id) DEFERRABLE INITIALLY DEFERRED
);
