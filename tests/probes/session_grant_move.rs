//! The session grant move: role grants of the old conversation permission names
//! `session:<action>` move onto `livechat_session:<action>`, idempotently, and the down migration
//! moves them back exactly.
//!
//! The identity tables come from a stub that mirrors the identity module's DDL for
//! `permissions`, `roles` and `role_permissions` (the probe database applies only this module's
//! migrations); the permission seeds and the move then run against it.

use sqlx::PgPool;
use uuid::Uuid;

use super::common::TestDb;

/// The identity module's three tables, as its migrations create them.
const IDENTITY_STUB: &str = r#"
CREATE TABLE public.permissions (
    id UUID NOT NULL DEFAULT gen_random_uuid() PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    resource TEXT NOT NULL,
    action TEXT NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{"created_at":null,"updated_at":null,"deleted_at":null}'::jsonb
);
CREATE UNIQUE INDEX ON public.permissions (name);
CREATE UNIQUE INDEX ON public.permissions (resource, action, ((metadata->>'deleted_at')));
CREATE TABLE public.roles (
    id UUID NOT NULL DEFAULT gen_random_uuid() PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    metadata JSONB NOT NULL DEFAULT '{"deleted_at":null}'::jsonb
);
CREATE TABLE public.role_permissions (
    id UUID NOT NULL DEFAULT gen_random_uuid() PRIMARY KEY,
    role_id UUID NOT NULL,
    permission_id UUID NOT NULL,
    granted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    metadata JSONB NOT NULL DEFAULT '{"deleted_at":null}'::jsonb
);
CREATE UNIQUE INDEX ON public.role_permissions (role_id, permission_id);
"#;

/// The identity module's own `session:*` vocabulary, which shares the old spelling.
const IDENTITY_SESSION_PERMISSIONS: &str = r"
INSERT INTO public.permissions (name, resource, action) VALUES
    ('session:read', 'session', 'read'), ('session:create', 'session', 'create'),
    ('session:update', 'session', 'update'), ('session:delete', 'session', 'delete'),
    ('session:restore', 'session', 'restore'), ('session:purge', 'session', 'purge'),
    ('session:revoke', 'session', 'revoke'), ('session:expire', 'session', 'expire'),
    ('session:*', 'session', '*')
ON CONFLICT DO NOTHING;
";

fn migration(name: &str) -> String {
    let path = format!("{}/migrations/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"))
}

const UP: &str = "20260915223650_move_session_grants_to_livechat_session.up.sql";
const DOWN: &str = "20260915223650_move_session_grants_to_livechat_session.down.sql";

async fn run(pool: &PgPool, sql: &str) {
    sqlx::raw_sql(sql)
        .execute(pool)
        .await
        .unwrap_or_else(|e| panic!("sql failed: {e}"));
}

async fn role(pool: &PgPool, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO public.roles (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|e| panic!("role {name}: {e}"))
}

async fn grant(pool: &PgPool, role: Uuid, permission: &str, deleted: bool) {
    let metadata = if deleted {
        r#"{"deleted_at":"2026-12-01T00:00:00Z"}"#
    } else {
        r#"{"deleted_at":null}"#
    };
    sqlx::query(
        "INSERT INTO public.role_permissions (role_id, permission_id, metadata) \
         SELECT $1, p.id, $3::jsonb FROM public.permissions p WHERE p.name = $2",
    )
    .bind(role)
    .bind(permission)
    .bind(metadata)
    .execute(pool)
    .await
    .unwrap_or_else(|e| panic!("grant {permission}: {e}"));
}

/// A role's grants as `name` (live) or `name (deleted)`, sorted.
async fn grants(pool: &PgPool, role: Uuid) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT p.name || CASE WHEN (rp.metadata->>'deleted_at') IS NULL THEN '' ELSE ' (deleted)' END \
           FROM public.role_permissions rp JOIN public.permissions p ON p.id = rp.permission_id \
          WHERE rp.role_id = $1 ORDER BY 1",
    )
    .bind(role)
    .fetch_all(pool)
    .await
    .unwrap_or_else(|e| panic!("grants: {e}"))
}

fn names(list: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = list.iter().map(|s| (*s).to_string()).collect();
    v.sort();
    v
}

#[tokio::test]
async fn session_grants_move_to_the_livechat_namespace_and_back() {
    let db = TestDb::new("grantmove").await;
    let pool = &db.pool;
    run(pool, IDENTITY_STUB).await;
    run(pool, IDENTITY_SESSION_PERMISSIONS).await;
    run(
        pool,
        &migration("20260915223648_seed_livechat_permissions_2ff5254e.up.sql"),
    )
    .await;
    run(
        pool,
        &migration("20260915223649_seed_livechat_permissions_5601ab7a.up.sql"),
    )
    .await;

    // A store staff role granted chat reads and writes under the old spelling, plus the
    // identity-only revoke verb, a soft-deleted grant and the wildcard.
    let staff = role(pool, "STORE_STAFF").await;
    for p in [
        "session:read",
        "session:create",
        "session:update",
        "session:revoke",
    ] {
        grant(pool, staff, p, false).await;
    }
    grant(pool, staff, "session:delete", true).await;
    let wildcard = role(pool, "CHAT_LEAD").await;
    grant(pool, wildcard, "session:*", false).await;
    // A role that already holds the new read keeps one live grant; a soft-deleted copy of the
    // new update gives way to the moved live one.
    let both = role(pool, "BOTH").await;
    grant(pool, both, "session:read", false).await;
    grant(pool, both, "livechat_session:read", false).await;
    grant(pool, both, "session:update", false).await;
    grant(pool, both, "livechat_session:update", true).await;

    let before = (
        grants(pool, staff).await,
        grants(pool, wildcard).await,
        grants(pool, both).await,
    );

    run(pool, &migration(UP)).await;
    let moved_staff = names(&[
        "livechat_session:read",
        "livechat_session:create",
        "livechat_session:update",
        "livechat_session:delete (deleted)",
        "session:revoke",
    ]);
    let moved_wildcard = names(&["livechat_session:*"]);
    let moved_both = names(&["livechat_session:read", "livechat_session:update"]);
    assert_eq!(grants(pool, staff).await, moved_staff, "up: staff");
    assert_eq!(grants(pool, wildcard).await, moved_wildcard, "up: wildcard");
    assert_eq!(
        grants(pool, both).await,
        moved_both,
        "up: a role holding both"
    );

    run(pool, &migration(UP)).await;
    assert_eq!(
        grants(pool, staff).await,
        moved_staff,
        "up again changes nothing"
    );
    assert_eq!(
        grants(pool, wildcard).await,
        moved_wildcard,
        "up again: wildcard"
    );
    assert_eq!(grants(pool, both).await, moved_both, "up again: both");

    run(pool, &migration(DOWN)).await;
    assert_eq!(grants(pool, staff).await, before.0, "down restores staff");
    assert_eq!(
        grants(pool, wildcard).await,
        before.1,
        "down restores the wildcard"
    );
    // The role that held both ends with the old spelling only, one live grant per action.
    assert_eq!(
        grants(pool, both).await,
        names(&["session:read", "session:update"]),
        "down: a role holding both"
    );

    run(pool, &migration(DOWN)).await;
    assert_eq!(
        grants(pool, staff).await,
        before.0,
        "down again changes nothing"
    );

    run(pool, &migration(UP)).await;
    assert_eq!(grants(pool, staff).await, moved_staff, "up after down");

    db.dispose().await;
}

#[tokio::test]
async fn the_move_is_a_no_op_without_the_identity_tables() {
    let db = TestDb::new("grantmovenoid").await;
    run(&db.pool, &migration(UP)).await;
    run(&db.pool, &migration(DOWN)).await;
    db.dispose().await;
}
