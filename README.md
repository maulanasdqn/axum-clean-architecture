# axum-clean-architecture

A clean-architecture IAM (Identity and Access Management) service built with
Axum, SeaORM, and PostgreSQL. Implements user authentication, JWT-based
sessions, and role-based access control.

The repository is organized as a Cargo workspace and demonstrates how to
structure an Axum application around the standard clean-architecture layering
(domain, application, infrastructure, presentation) without sacrificing
ergonomics.

## Tech stack

- Rust (edition 2024)
- [Axum](https://docs.rs/axum) 0.8 for HTTP
- [SeaORM](https://www.sea-ql.org/SeaORM) 1.1 for persistence
- PostgreSQL as the database
- [paginator-rs](https://crates.io/crates/paginator-rs) family for pagination
  (core, sea-orm, axum)
- [argon2](https://crates.io/crates/argon2) for password hashing
- [jsonwebtoken](https://crates.io/crates/jsonwebtoken) for access/refresh
  tokens
- [zod-rs](https://crates.io/crates/zod-rs) for request schema declarations
- [tracing](https://crates.io/crates/tracing) +
  [tracing-subscriber](https://crates.io/crates/tracing-subscriber) for logs
- [dotenvy](https://crates.io/crates/dotenvy) for `.env` loading

## Architecture

The IAM crate is organized into four layers, each with a single direction of
dependency (presentation -> application -> domain; infrastructure implements
domain ports and is wired in by presentation).

```
domain          Pure business types and ports (traits). No framework deps.
application     Use cases that orchestrate domain entities through ports.
infrastructure  Adapters: SeaORM repositories, argon2 hasher, JWT service.
presentation    HTTP layer: routes, handlers, DTOs, middleware, AppState.
```

DB models (SeaORM `Model` structs with macros) live in `infrastructure/repository/entities`.
Domain entities (`User`, `Role`, `Permission`) are plain structs with no ORM
or HTTP coupling. Repositories convert between the two at the boundary.

Application state is shared via `axum::Extension` rather than `axum::State`,
which keeps `Router::new()` calls free of state-type generics.

## Project structure

```
.
├── .config/                    Workspace-shared library: env, logger, server, database helpers
├── .migrations/                SeaORM migration binary + lib (sea-orm-migration)
├── apps/
│   ├── gateway/                HTTP entrypoint; constructs AppState and mounts /api/v1
│   ├── iam/                    Clean-arch IAM module
│   │   └── src/
│   │       ├── domain/         Entities, repository traits, error types
│   │       ├── application/    Use cases and ports
│   │       ├── infrastructure/ SeaORM repos, argon2, JWT
│   │       └── presentation/   Routes, handlers, DTOs, middleware, AppState
│   └── bootstrap/              Idempotent seeder for super_admin role and permissions
├── Cargo.toml                  Workspace manifest
└── .env.example                Environment variable template
```

## Prerequisites

- Rust toolchain (stable, 1.85 or newer for edition 2024)
- PostgreSQL 13+ running and reachable
- A database created for the service (e.g. `iam`)

## Quick start

1. Clone and configure environment

   ```bash
   cp .env.example .env
   # edit .env: set DATABASE_URL, JWT_SECRET, optionally ADMIN_EMAIL
   ```

2. Run database migrations

   ```bash
   cargo run -p migrations -- up
   ```

3. Provision the `super_admin` role and standard permissions

   ```bash
   cargo run -p bootstrap
   ```

4. Start the gateway

   ```bash
   cargo run -p gateway
   ```

5. Register a user

   ```bash
   curl -X POST http://localhost:3000/api/v1/iam/auth/register \
        -H 'Content-Type: application/json' \
        -d '{"email":"you@example.com","password":"secret-12+"}'
   ```

6. Elevate the user to admin

   Set `ADMIN_EMAIL=you@example.com` in `.env` and re-run bootstrap:

   ```bash
   cargo run -p bootstrap
   ```

7. Log in to obtain a JWT

   ```bash
   curl -X POST http://localhost:3000/api/v1/iam/auth/login \
        -H 'Content-Type: application/json' \
        -d '{"email":"you@example.com","password":"secret-12+"}'
   ```

## Configuration

All configuration is read from environment variables. `Env::init()` loads
`.env` once at startup via `dotenvy` and stores the parsed config in a
`OnceLock` accessible via `Env::get()`.

| Variable                     | Required | Default | Description                                              |
| ---------------------------- | -------- | ------- | -------------------------------------------------------- |
| `DATABASE_URL`               | Yes      |         | PostgreSQL connection string                             |
| `PORT`                       | No       | 3000    | HTTP port the gateway listens on                         |
| `JWT_SECRET`                 | Yes      |         | HMAC secret used to sign access and refresh tokens       |
| `JWT_ACCESS_EXPIRY_SECONDS`  | No       | 900     | Access token TTL in seconds (default 15 min)             |
| `JWT_REFRESH_EXPIRY_SECONDS` | No       | 604800  | Refresh token TTL in seconds (default 7 days)            |
| `ADMIN_EMAIL`                | No       |         | If set, bootstrap assigns `super_admin` to that user     |

## Database and migrations

Migrations are managed via `sea-orm-migration` and live in `.migrations/`.

- Run all pending migrations: `cargo run -p migrations -- up`
- Revert the last migration:  `cargo run -p migrations -- down`
- Show status:                 `cargo run -p migrations -- status`
- Reset (down all, then up):   `cargo run -p migrations -- fresh`

Migrations included:

| File                                       | Description                          |
| ------------------------------------------ | ------------------------------------ |
| `m20260413_000001_create_users`            | `users` table                        |
| `m20260414_000001_create_roles`            | `roles` table                        |
| `m20260414_000002_create_permissions`      | `permissions` table                  |
| `m20260414_000003_create_user_roles`       | `user_roles` junction (CASCADE FKs)  |
| `m20260414_000004_create_role_permissions` | `role_permissions` junction (CASCADE)|

## Bootstrap

`apps/bootstrap` is an idempotent CLI that provisions the RBAC scaffolding.
Re-running it is safe; existing permissions, roles, and assignments are
detected and skipped.

It performs:

1. Creates the standard permission set if missing:
   `rbac:manage`, `users:read`, `users:write`, `roles:read`, `roles:write`,
   `permissions:read`, `permissions:write`.
2. Creates the `super_admin` role if missing.
3. Attaches every standard permission to `super_admin`.
4. If `ADMIN_EMAIL` is set and that user exists, assigns `super_admin` to
   them. If the user is missing, logs a warning telling you to register
   first and re-run.

The result: any user holding the `super_admin` role is an admin. There is no
hard-coded admin account.

## API endpoints

All routes are mounted under `/api/v1/iam`.

### Auth

| Method | Path             | Auth | Body                       | Response                  |
| ------ | ---------------- | ---- | -------------------------- | ------------------------- |
| POST   | `/auth/register` | none | `{ email, password }`      | `201 { token: { ... } }`  |
| POST   | `/auth/login`    | none | `{ email, password }`      | `200 { token: { ... } }`  |

The `token` object contains `access_token` and `refresh_token`.

### Self

| Method | Path                | Auth   | Description                      |
| ------ | ------------------- | ------ | -------------------------------- |
| GET    | `/me/permissions`   | bearer | Permissions of the current user  |

### Users

All routes require a bearer token. Role assignment requires `rbac:manage`.

| Method | Path                                | Permission   | Description                  |
| ------ | ----------------------------------- | ------------ | ---------------------------- |
| GET    | `/users`                            | bearer       | Paginated user list          |
| POST   | `/users`                            | bearer       | Create a user                |
| GET    | `/users/{id}`                       | bearer       | User detail                  |
| PATCH  | `/users/{id}`                       | bearer       | Update email or password     |
| DELETE | `/users/{id}`                       | bearer       | Delete a user                |
| POST   | `/users/{user_id}/roles/{role_id}`  | rbac:manage  | Assign role to user          |
| DELETE | `/users/{user_id}/roles/{role_id}`  | rbac:manage  | Remove role from user        |

### Roles

All routes require `rbac:manage`.

| Method | Path                                                | Description                  |
| ------ | --------------------------------------------------- | ---------------------------- |
| GET    | `/roles`                                            | Paginated role list          |
| POST   | `/roles`                                            | Create a role                |
| GET    | `/roles/{id}`                                       | Role detail                  |
| PATCH  | `/roles/{id}`                                       | Update name or description   |
| DELETE | `/roles/{id}`                                       | Delete a role                |
| POST   | `/roles/{role_id}/permissions/{permission_id}`      | Attach permission to role    |
| DELETE | `/roles/{role_id}/permissions/{permission_id}`      | Detach permission from role  |

### Permissions

All routes require `rbac:manage`.

| Method | Path                  | Description                       |
| ------ | --------------------- | --------------------------------- |
| GET    | `/permissions`        | Paginated permission list         |
| POST   | `/permissions`        | Create a permission               |
| GET    | `/permissions/{id}`   | Permission detail                 |
| PATCH  | `/permissions/{id}`   | Update name or description        |
| DELETE | `/permissions/{id}`   | Delete a permission               |

## Authentication and authorization

- Passwords are hashed with argon2 (default parameters; salt per-password).
- JWT tokens are HS256 signed. Each token carries `sub` (user UUID), `iat`,
  `exp`, and `typ` (`access` or `refresh`).
- The `require_auth` middleware extracts a `Bearer` token from
  `Authorization`, verifies it, and inserts an `AuthenticatedUser { id }`
  into request extensions.
- The `ensure_permission` helper joins `user_roles -> role_permissions ->
  permissions` to check whether the current actor holds a named permission.
  Routes that need authorization wrap their group with a `from_fn` middleware
  that calls this helper.
- `AppState` is published via `axum::Extension`. Handlers extract it with
  `Extension(state): Extension<AppState>`. Use cases are constructed inside
  each handler with the relevant ports cloned from state.

## Pagination

Paginated endpoints accept the `paginator-rs` query string. Common keys:

- `page` (default 1)
- `per_page` (default 20, clamped to 1..=100)
- `sort_by` and `sort_direction` (`asc` or `desc`)
- `filter` (e.g. `filter=email:contains:gmail`)
- `search` and `search_fields`

Responses include `data` and `meta` (with `total`, `total_pages`, `page`,
`per_page`, `has_next`, `has_prev`). Cursor-based pagination is also
supported via `paginator-rs`.

## Project conventions

- Errors flow up as typed enums. Each layer has its own error type
  (`RepositoryError`, `AuthError`, `TokenError`, `PasswordError`,
  `AppError`). Cross-layer conversion is via `From` impls.
- Use cases are generic over the ports they need (`UseCase<P, T, R>`),
  which keeps them easy to unit-test with fakes.
- Repositories are concrete structs (e.g. `SeaOrmUserRepository`) and stored
  directly in `AppState`. Trait method signatures use
  `impl Future<Output = ...> + Send` to avoid boxing while remaining
  generic.
- DTOs live in `presentation/{module}/dto.rs` and convert to use case
  commands via `From` impls. Domain entities never derive `Serialize` or
  `Deserialize`.
- Routes are nested at the gateway level: `/api -> /v1 -> /iam -> ...`. Each
  layer is its own `Router::new().nest(...)` so adding modules is a one-line
  change.

## Workspace crates

| Crate          | Type    | Purpose                                                     |
| -------------- | ------- | ----------------------------------------------------------- |
| `config`       | lib     | Shared env, logger, server, and database connection helpers |
| `migrations`   | lib+bin | SeaORM migration definitions and runner                     |
| `iam`          | lib     | The IAM module (clean-arch domain through presentation)     |
| `gateway`      | bin     | HTTP entrypoint that wires AppState and mounts the router   |
| `bootstrap`    | bin     | Idempotent RBAC seeder                                      |

## Development commands

```bash
# Build the whole workspace
cargo build

# Run the API
cargo run -p gateway

# Run migrations
cargo run -p migrations -- up
cargo run -p migrations -- down
cargo run -p migrations -- status

# Run the bootstrap seeder
cargo run -p bootstrap

# Format and lint
cargo fmt
cargo clippy --workspace -- -D warnings

# Type-check the workspace
cargo check --workspace
```

## Notes on production readiness

This repository is a learning-oriented reference. Before deploying, consider:

- Replacing the HMAC JWT signing with asymmetric (RS256/ES256) keys and a
  rotation strategy.
- Adding refresh-token rotation, revocation lists, or session storage.
- Adding rate limiting on `/auth/login` and registration.
- Tightening route-level permissions beyond the coarse `rbac:manage` gate.
- Adding integration tests against a real PostgreSQL container.
- Configuring TLS termination upstream of the gateway.
