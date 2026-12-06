//! The conversation routes require `livechat_session:<action>`, never the identity module's
//! `session:<action>`: a grant meant for chat must not reach sign-in sessions, and a grant of
//! sign-in sessions must not open chat conversations.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::{Extension, Router};
use backbone_auth::middleware::AuthContext;
use backbone_core::permission::Gate;
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;

use crate::application::service::SessionService;
use crate::infrastructure::persistence::SessionRepository;
use crate::presentation::http::session_handler::{create_session_read_routes, session_permissions};

const GATES: [Gate; 6] = [
    Gate::Read,
    Gate::Create,
    Gate::Update,
    Gate::Delete,
    Gate::Restore,
    Gate::Purge,
];

#[test]
fn every_generic_gate_names_the_livechat_session_namespace() {
    let permissions = session_permissions();
    for gate in GATES {
        let permission = permissions.permission(gate);
        assert!(
            permission.starts_with("livechat_session:"),
            "{gate:?} requires {permission}"
        );
    }
}

/// The session read routes over a pool that never connects: a request the guard admits fails on
/// the database, so only the guard answers 401 or 403.
fn read_routes() -> Router {
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy("postgres://nobody@127.0.0.1:1/unreachable")
        .expect("a lazy pool parses its URL");
    let service = Arc::new(SessionService::with_repository(Arc::new(
        SessionRepository::new(pool),
    )));
    create_session_read_routes(service)
}

async fn list_as(permissions: &[&str]) -> StatusCode {
    let mut caller = AuthContext::new(uuid::Uuid::new_v4().to_string());
    caller.permissions = permissions.iter().map(|p| (*p).to_string()).collect();
    read_routes()
        .layer(Extension(caller))
        .oneshot(
            Request::builder()
                .uri("/sessions")
                .body(Body::empty())
                .expect("a well-formed request"),
        )
        .await
        .expect("the router answers")
        .status()
}

#[tokio::test]
async fn an_identity_session_grant_does_not_open_conversations() {
    assert_eq!(list_as(&["session:read"]).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn the_livechat_session_grant_opens_conversations() {
    let status = list_as(&["livechat_session:read"]).await;
    assert!(
        status != StatusCode::UNAUTHORIZED && status != StatusCode::FORBIDDEN,
        "the guard admits livechat_session:read, answered {status}"
    );
}
