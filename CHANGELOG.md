# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Releases before 0.11.0 are described in their release commits.

## [0.13.0] - 2026-12-10

### Changed

- Regenerated with metaphor-schema 0.45.1. The generated public API changed, hence the minor
  release:
  - `Entity::new` takes the current time, and builders build with `build_at(now)`.
  - The row mapping and the enums' Postgres types moved out of `domain` into
    `infrastructure::persistence::entity_io`.
  - Generated handlers answer 503 `unavailable` when the database is unreachable, instead of 500.
  - A model's write guard refuses a row it cannot serialise with `row_unreadable`.
- Requires backbone-core and backbone-orm 3.21 (the first release with
  `RepositoryError::Unavailable`) and backbone-auditlog 0.9.

## [0.12.0] - 2026-12-09

### Changed

- Best-effort side effects that used to fail silently are now logged: a failed rating prompt, cancel
  notice, audit row, chatbot reaction, step preview, operator name read or website-binding lookup.
  The action each rides on still succeeds; an unknown host stays a debug-level 404.
- Requires backbone-auditlog 0.8.
- The crate forbids unsafe code.

## [0.11.0] - 2026-12-06

### Security

- The conversation (Session) routes now require `livechat_session:<action>` (`read`, `create`,
  `update`, `delete`, `restore`, `purge`) instead of `session:<action>`. The identity module owns
  `session:*` for sign-in sessions, so a grant meant for chat could also reach every user's
  sign-in sessions. The module-wide `livechat:<action>` spelling no longer opens these routes
  either: a renamed permission accepts only its own name.

### Added

- Migration `20260915223649_seed_livechat_permissions_5601ab7a`: seeds the six
  `livechat_session:*` permissions (the old `session:read` row is left in place; it is the
  identity module's name too).
- Migration `20260915223650_move_session_grants_to_livechat_session`: moves every
  `public.role_permissions` row of `session:read|create|update|delete|restore|purge` and
  `session:*` onto the matching `livechat_session:*` permission. Idempotent; a role that already
  holds the new grant keeps one row; the identity-only `session:revoke` and `session:expire` stay.
  The down migration moves them back. Skipped with a notice when the identity tables are absent.

### Upgrading

- Run the migrations. Grants written by the host under the old names after this release (seed
  files, onboarding code) must use `livechat_session:<action>`.
- A role that should also administer the identity module's sign-in sessions is granted
  `session:<action>` again, deliberately: the move takes every existing `session:*` grant to chat.
