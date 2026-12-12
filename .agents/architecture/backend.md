# Backend architecture (`backend/`)

A **modular, pragmatic Clean Architecture** built on ports and adapters:

- the code is split into **modules**, each with its own `domain`, `app` and `infra`;
- business rules are concentrated in **use cases**;
- the domain is **anemic**, except for pure calculation engines;
- dependencies are inverted towards every external resource;
- a **shared kernel** holds what every module uses.

Modules are not strict bounded contexts: some coupling between them is accepted. The rules are in
[rules/architecture.md](../rules/architecture.md); this page explains them.

```
                    ┌──────────────── modules/<m> ─────────────────┐
 HTTP ─► shared/infra/http_server ─► infra/http ─► app (use case)    │
                    │                                  │ ports        │
                    │      infra/postgres, others  ◄───┘ adapters     │
                    │      domain: entities, rules, errors, ports     │
                    └─────────────────────────────────────────────────┘
              shared/domain (validation) · shared/infra (postgres, i18n, http_server)
```

```
backend/
├── Cargo.toml                    # one crate: lib (src/lib.rs) + binary (src/main.rs)
├── src/
│   ├── main.rs                   # Clap CLI: serve | migrate up|down|status|reset|fresh|create
│   ├── lib.rs
│   ├── modules/
│   │   └── auth/                 # sign-up (+ personal workspace), sign-in, sessions (issue #1)
│   │       ├── mod.rs            # facade + composition root: deps, new, from_deps, routes
│   │       ├── domain/           # mod.rs (User, Session, errors), ports.rs (traits)
│   │       ├── app/              # mod.rs (Deps, UseCases), register_user.rs, log_in.rs, …
│   │       └── infra/            # private: postgres.rs, http.rs, password.rs, token.rs
│   └── shared/
│       ├── domain/validation.rs  # Fields / ValidationError
│       └── infra/
│           ├── http_server/      # new(&[&dyn Module]), Problem, RequestLocale, require_json
│           ├── postgres/         # connect, MIGRATOR, migrate/rollback/status, testing::TestDatabase
│           │   └── migrations/   # <version>_<name>.up.sql / .down.sql, all modules
│           └── i18n/             # Locale, translate(); locales/pt-BR.json, en.json
└── tests/                        # architecture.rs, http_server.rs, postgres.rs, <module>_*.rs
```

## `domain` — entities, rules, errors, ports

- **Anemic**: plain structs (`User`, `Session`, `NewUser`). Small pure rules with no I/O live here
  (`normalize_email`, `SESSION_TTL`); orchestration does not.
- **Errors** are enums whose variants map to translation keys, never to text:

  ```rust
  pub enum AuthError {
      EmailTaken,                 // "auth.email_taken"
      InvalidCredentials,         // "auth.invalid_credentials"
      Invalid(ValidationError),   // 422 with per-field keys
      Unexpected(anyhow::Error),  // logged, generic 500
  }
  ```

- **Ports** live in `domain/ports.rs`: the traits the use cases need, `Send + Sync`, used as
  `Arc<dyn Port>`. That covers repositories (`UserRepository`) and every other external resource
  (`PasswordHasher`, `TokenGenerator`, `Clock`, later storage, mail, AI). Ports speak domain types,
  never `sqlx` rows, HTTP types or driver errors.

  ```rust
  #[async_trait::async_trait]
  pub trait UserRepository: Send + Sync {
      async fn find_by_email(&self, email: &str) -> anyhow::Result<Option<User>>;
      async fn insert(&self, user: NewUser) -> Result<User, AuthError>;
  }
  ```

- **Calculation engines** (amortization, strategies, required income) are pure functions over
  domain types: cents in `i64`, rates in `Decimal`, a `CALC_VERSION` constant
  ([docs/calculation-rules.md](../../docs/calculation-rules.md)).

## `app` — use cases

- **One use case per file, one public struct, one public method: `execute`.** Named verb first.

  ```rust
  pub struct RegisterUser {
      users: Arc<dyn UserRepository>,   // ports, not concrete types
      hasher: Arc<dyn PasswordHasher>,
  }

  impl RegisterUser {
      pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> Self { … }

      pub async fn execute(&self, input: RegisterUserInput) -> Result<User, AuthError> { … }
  }
  ```

- `app/mod.rs` holds `Deps` (every port plus the clock) and `UseCases::new(deps)`, which builds all
  the use cases.
- Validation and business rules live here (`validation::Fields`). A use case knows nothing about
  HTTP: no `axum`, no cookies, no status codes, no user-facing text.
- **Only use cases reach persistence**, always through repository ports.
- A use case never calls another use case, in its own module or another one. Handlers orchestrate.

## `infra` — the module's adapters (private to the module)

- **Driven adapters** implement ports:
  - `infra/postgres.rs`: the module's only SQL, with `sqlx::query` / `query_as` and bind
    parameters. Driver failures become domain errors here (SQLSTATE `23505` → `EmailTaken`).
  - `infra/password.rs`, `infra/token.rs`, later `infra/ai.rs` (Rig).
- **Driving adapter**: `infra/http.rs`.
  - `routes(use_cases: Arc<UseCases>) -> Router` builds the module's routes with its state
    applied; writes get `middleware::from_fn(http_server::require_json)`.
  - Handlers extract the request (`Json<T>`, `RequestLocale`), call one or more use cases, and map
    domain errors to `Problem` (validation → 422, conflict → 409, …).

## The facade — `modules/<m>/mod.rs`

The module's public face and composition root:

```rust
pub mod app;
pub mod domain;
mod infra;                                     // nobody else reaches the adapters

pub fn deps(pool: PgPool) -> app::Deps { … }   // production adapters

pub struct AuthModule { pub use_cases: Arc<app::UseCases>, web: WebSettings }

impl AuthModule {
    pub fn new(pool: PgPool, web: WebSettings) -> Self { Self::from_deps(deps(pool), web) }
    pub fn from_deps(deps: app::Deps, web: WebSettings) -> Self { … }   // tests swap the clock
}

impl http_server::Module for AuthModule {
    fn routes(&self) -> Router { infra::http::routes(self.use_cases.clone()) }
}
```

`main.rs` builds each module and hands it to `http_server::new(&[&auth, &debts])`.

## Coupling between modules

Allowed, on purpose, where it pays off:

- A use case may depend on another module's **domain**: its entities and ports. The facade wires
  in the other module's adapter (exposed by that facade). Example: plans need a `DebtRepository`.
- A handler may call another module's use cases through that module's facade (`module.use_cases`).
- Not allowed: using another module's `app` from a use case or domain; `infra` is private anyway.

## `shared` — the shared kernel

- `shared::domain::validation`: `Fields` and `ValidationError`, the failure every module returns.
- `shared::infra::http_server`:
  - `new(&[&dyn Module])` mounts health and every module's routes under `/api`, the 404 fallback,
    and the global middlewares;
  - `Problem` (problem+json), `RequestLocale` (extractor), `require_json` (per route),
    `JsonBody<T>` (JSON body whose parse failure is a translated 400);
  - `WebSettings`: the rate limiter, `secure_cookies` and `trust_proxy`, built in `main.rs`
    (`WebSettings::local()` in tests) and handed to modules that need them; `client()` keys rate
    limits by client address, `throttle()` answers 429 `http.too_many_requests`.
- `shared::domain::clock::Clock` (port) and `shared::infra::clock::SystemClock`.
- `shared::infra::rate_limit`: `RateLimiter` with `RedisRateLimiter` (production, fails open)
  and `MemoryRateLimiter` (tests).
- `shared::infra::postgres`: `connect`, `MIGRATOR`, `migrate`, `rollback`, `reset`, `status`,
  `require_migrated`, `create_migration`, and `testing::TestDatabase`.
- `shared::infra::i18n`: `Locale` (negotiation) and `translate(locale, key)`.
- `shared` never uses a module. Add to it only what two or more modules need, or cross-cutting
  plumbing.

## Adding a module (for example, debts)

1. `modules/debts/domain/`: entity structs, `DebtsError` with `debts.*` keys, and `ports.rs` with
   a `DebtRepository` trait.
2. `modules/debts/app/`: one file per use case (`register_debt.rs`), plus `mod.rs` with `Deps` and
   `UseCases`.
3. Migration: `make db-migration create_debts`, filling `.up.sql` and `.down.sql`.
4. `modules/debts/infra/postgres.rs`: the repository implementing the port.
5. `modules/debts/infra/http.rs`: handlers and `routes`; keys in both shared catalogs.
6. `modules/debts/mod.rs`: the facade; add `pub mod debts;` to `modules/mod.rs` and the module to
   `http_server::new` in `main.rs`.
7. Tests: use cases and handlers in `tests/debts_*.rs` against `TestDatabase`.

## Database

- SQLx with runtime-checked queries (`sqlx::query`), so the build never needs a live database.
- Migrations: reversible SQL pairs in `shared/infra/postgres/migrations/`, embedded with
  `sqlx::migrate!` and recorded in `_sqlx_migrations`.
  - Create one with `make db-migration create_users`; apply with `make db-migrate`.
  - The API refuses to start while a migration is pending.
- Every migration has a working down. Never edit a migration that has run outside your machine.
- Money columns are `BIGINT` cents; rates are `NUMERIC`.

## Middlewares (`shared/infra/http_server`)

Tower layers, outermost first:

1. `SetRequestId` + `PropagateRequestId`: `x-request-id`, generated when absent and echoed;
2. `TraceLayer`: a span with method, path and request id — never query strings, headers or bodies;
3. `CatchPanic`: logs and answers a generic 500 problem.

Per route, chosen by each module: `require_json` on writes; rate limiting on sensitive routes.

## Conventions

- `cargo fmt`, `cargo clippy --all-targets -D warnings` clean. Errors carry context:
  `.context("postgres: find user")`.
- Library code does not read environment variables; only `main.rs` does (via Clap `env`).
- Logging with `tracing`; never log secrets, tokens, passwords or document contents.
