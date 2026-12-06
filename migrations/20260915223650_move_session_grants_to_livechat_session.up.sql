-- Move the role grants of the old livechat permission names `session:<action>` onto
-- `livechat_session:<action>`.
--
-- Why: the identity module owns `session:*` for sign-in sessions. While livechat spelled its
-- conversation permissions the same way, a grant given for chat (a store staff role reading
-- conversations) also read, and with the identity module's guarded routes could write, the
-- sign-in sessions of every user. From this migration on, `session:*` names identity sessions
-- only, and every grant that existed under it moves to the chat namespace: an operator who means
-- to administer sign-in sessions grants `session:*` again, deliberately.
--
-- What moves: public.role_permissions rows (live or soft-deleted) whose permission is a live
-- `session:<action>` for an action livechat declares (read, create, update, delete, restore,
-- purge) or the wildcard `session:*`. The identity-only verbs (`session:revoke`,
-- `session:expire`) never meant chat and stay. A role that already holds the new permission
-- keeps that row and loses the old one; a soft-deleted copy of the new grant gives way to the
-- moved row, so a live grant is never lost. Running it again changes nothing.
--
-- Skipped, with a notice, when the identity module's tables do not exist.

DO $$
BEGIN
    IF to_regclass('public.permissions') IS NULL
       OR to_regclass('public.role_permissions') IS NULL THEN
        RAISE NOTICE 'livechat session grant move skipped: public.permissions and public.role_permissions do not exist';
        RETURN;
    END IF;

    DROP TABLE IF EXISTS pg_temp.livechat_session_grant_map;
    CREATE TEMP TABLE livechat_session_grant_map ON COMMIT DROP AS
    SELECT old_p.id AS old_id, new_p.id AS new_id
      FROM (VALUES ('read'), ('create'), ('update'), ('delete'), ('restore'), ('purge'), ('*'))
           AS a(action)
      JOIN public.permissions old_p
        ON old_p.name = 'session:' || a.action AND (old_p.metadata->>'deleted_at') IS NULL
      JOIN LATERAL (
            SELECT p.id FROM public.permissions p
             WHERE p.name = 'livechat_session:' || a.action AND (p.metadata->>'deleted_at') IS NULL
             LIMIT 1
      ) new_p ON true;

    -- The wildcard has no seeded target; create it only when a grant of `session:*` needs one.
    IF EXISTS (
        SELECT 1 FROM public.permissions p
          JOIN public.role_permissions rp ON rp.permission_id = p.id
         WHERE p.name = 'session:*' AND (p.metadata->>'deleted_at') IS NULL
    ) AND NOT EXISTS (
        SELECT 1 FROM public.permissions p
         WHERE p.name = 'livechat_session:*' AND (p.metadata->>'deleted_at') IS NULL
    ) THEN
        INSERT INTO public.permissions (name, resource, action, description)
        VALUES ('livechat_session:*', 'livechat_session', '*', 'Every livechat session action');
        INSERT INTO livechat_session_grant_map (old_id, new_id)
        SELECT o.id, n.id
          FROM public.permissions o, public.permissions n
         WHERE o.name = 'session:*' AND (o.metadata->>'deleted_at') IS NULL
           AND n.name = 'livechat_session:*' AND (n.metadata->>'deleted_at') IS NULL;
    END IF;

    -- A soft-deleted copy of the new grant would block the move on the (role_id, permission_id)
    -- unique index; it grants nothing, so it gives way when a row is about to move onto it.
    DELETE FROM public.role_permissions dead
     USING livechat_session_grant_map m, public.role_permissions moving
     WHERE dead.permission_id = m.new_id
       AND (dead.metadata->>'deleted_at') IS NOT NULL
       AND moving.permission_id = m.old_id
       AND moving.role_id = dead.role_id;

    -- The old grant of a role that already holds the new one live is redundant.
    DELETE FROM public.role_permissions old_rp
     USING livechat_session_grant_map m, public.role_permissions held
     WHERE old_rp.permission_id = m.old_id
       AND held.permission_id = m.new_id
       AND held.role_id = old_rp.role_id;

    UPDATE public.role_permissions rp
       SET permission_id = m.new_id
      FROM livechat_session_grant_map m
     WHERE rp.permission_id = m.old_id;
END $$;
