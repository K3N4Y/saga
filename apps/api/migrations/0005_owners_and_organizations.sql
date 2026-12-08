CREATE TYPE owner_kind AS ENUM ('user', 'organization');

CREATE TABLE owners (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    kind owner_kind NOT NULL,
    UNIQUE (id, kind)
);

INSERT INTO owners (id, name, kind)
SELECT id, username, 'user' FROM users;

ALTER TABLE users
    ALTER COLUMN id DROP DEFAULT,
    ADD COLUMN kind owner_kind NOT NULL DEFAULT 'user' CHECK (kind = 'user'),
    ADD FOREIGN KEY (id, kind) REFERENCES owners (id, kind) ON DELETE CASCADE,
    DROP COLUMN username;

CREATE TABLE organizations (
    id UUID PRIMARY KEY,
    kind owner_kind NOT NULL DEFAULT 'organization' CHECK (kind = 'organization'),
    owner_id UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (id, kind) REFERENCES owners (id, kind) ON DELETE CASCADE
);

CREATE INDEX organizations_owner_id_idx ON organizations (owner_id);

ALTER TABLE repositories
    DROP CONSTRAINT repositories_owner_id_fkey,
    ADD FOREIGN KEY (owner_id) REFERENCES owners (id) ON DELETE CASCADE;

CREATE FUNCTION delete_owner() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM owners WHERE id = OLD.id;
    RETURN NULL;
END;
$$;

CREATE TRIGGER users_delete_owner
AFTER DELETE ON users
FOR EACH ROW EXECUTE FUNCTION delete_owner();

CREATE TRIGGER organizations_delete_owner
AFTER DELETE ON organizations
FOR EACH ROW EXECUTE FUNCTION delete_owner();
