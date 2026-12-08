ALTER TABLE changeset_parents
    ALTER CONSTRAINT changeset_parents_repo_id_parent_id_fkey DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE refs
    ALTER CONSTRAINT refs_repo_id_changeset_id_fkey DEFERRABLE INITIALLY DEFERRED;
