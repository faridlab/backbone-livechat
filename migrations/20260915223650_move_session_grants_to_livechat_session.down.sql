-- Move the role grants of `livechat_session:<action>` back onto `session:<action>`: the exact
-- inverse of the up migration, for the same actions and the wildcard. A role that already holds
-- the old permission keeps that row; a soft-deleted copy gives way to the moved row. Running it
-- again changes nothing. The `livechat_session:*` permission rows stay (the permission seed is
-- never reversed either); only the grants move.

DO $$
BEGIN
    IF to_regclass('public.permissions') IS NULL
       OR to_regclass('public.role_permissions') IS NULL THEN
        RAISE NOTICE 'livechat session grant move back skipped: public.permissions and public.role_permissions do not exist';
        RETURN;
    END IF;

    DROP TABLE IF EXISTS pg_temp.livechat_session_grant_map;
    CREATE TEMP TABLE livechat_session_grant_map ON COMMIT DROP AS
    SELECT new_p.id AS new_id, old_p.id AS old_id
      FROM (VALUES ('read'), ('create'), ('update'), ('delete'), ('restore'), ('purge'), ('*'))
           AS a(action)
      JOIN public.permissions new_p
        ON new_p.name = 'livechat_session:' || a.action AND (new_p.metadata->>'deleted_at') IS NULL
      JOIN LATERAL (
            SELECT p.id FROM public.permissions p
             WHERE p.name = 'session:' || a.action AND (p.metadata->>'deleted_at') IS NULL
             LIMIT 1
      ) old_p ON true;

    DELETE FROM public.role_permissions dead
     USING livechat_session_grant_map m, public.role_permissions moving
     WHERE dead.permission_id = m.old_id
       AND (dead.metadata->>'deleted_at') IS NOT NULL
       AND moving.permission_id = m.new_id
       AND moving.role_id = dead.role_id;

    DELETE FROM public.role_permissions new_rp
     USING livechat_session_grant_map m, public.role_permissions held
     WHERE new_rp.permission_id = m.new_id
       AND held.permission_id = m.old_id
       AND held.role_id = new_rp.role_id;

    UPDATE public.role_permissions rp
       SET permission_id = m.old_id
      FROM livechat_session_grant_map m
     WHERE rp.permission_id = m.new_id;
END $$;
