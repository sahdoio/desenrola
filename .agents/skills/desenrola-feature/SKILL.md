---
name: desenrola-feature
description: Add or change a backend module or feature in Desenrola following its modular Clean Architecture in Rust (src/modules/<module>/{domain,app,infra}, shared kernel, use cases, repository ports as traits, adapters, module facade). Use when implementing an issue's backend work, creating a module (auth, debts, budget, plans…), adding a use case, entity, repository, migration, endpoint or external adapter, or when unsure where backend code belongs.
---

# Building a backend module or feature in Desenrola

Read first:

- `.agents/rules/architecture.md` (the rules);
- `.agents/architecture/backend.md` (the guide, with code shapes).

Everything you write is in English. User-facing text goes through translation keys in both
catalogs (`pt-BR` and `en`).

## 0. Spec first, and pick the module

- The behaviour must exist as an issue in the GitHub Project (skill `desenrola-spec`):
  `gh issue view <n> -R sahdoio/desenrola`. Work from its acceptance criteria. If it does not
  exist or disagrees with what you need, update the issue first.
- Pick the module, which is a business area: `auth`, `debts`, `budget`, `plans`, `entries`,
  `agent`, `reminders`.
  - Add to an existing module when the feature belongs to its area.
  - Create a new module when it is a new area (`pub mod <m>;` in `src/modules/mod.rs`).
  - Never put business code in `shared/`.

## 1. Domain — `backend/src/modules/<m>/domain/`

- Entities and value types as plain structs (anemic). Pure rules with no I/O are functions here.
  Money is `i64` cents, rates `rust_decimal::Decimal`.
- An error enum (`DebtsError`) whose variants map to keys prefixed by the module
  (`debts.not_found`), plus `Invalid(ValidationError)` and `Unexpected(anyhow::Error)`.
- `ports.rs`: one `#[async_trait]` trait per external need, `Send + Sync`, used as `Arc<dyn …>`.
  - Repositories first (`DebtRepository`), then any other resource (clock, hasher, AI…).
  - Ports speak domain types. "Not found" is `Ok(None)` or a domain error, never a driver error.
- Allowed: `std`, pure crates, `crate::shared::domain`, module domains. Using another module's
  domain is allowed coupling.

## 2. Use cases — `backend/src/modules/<m>/app/`

- One file per use case, verb first (`register_debt.rs` → `RegisterDebt`), one `execute` method.
- Fields are `Arc<dyn Port>`; the constructor takes ports.
- Validate with `validation::Fields`: `fields.add("name", "debts.name_required")`, then
  `fields.into_result().map_err(DebtsError::Invalid)?`.
- `app/mod.rs`: `pub struct Deps { … every port, clock }` and `UseCases::new(deps)`.
- Never use `infra`, `sqlx`, `axum`, `redis`, `rig`, `tracing` or another module's `app`. Never call
  another use case, and never write user-facing text.

## 3. Migration — `backend/src/shared/infra/postgres/migrations/`

```bash
make db-migration create_debts
```

Fill both `.up.sql` and `.down.sql`. All modules share one ordered sequence. Money columns are
`BIGINT` (cents), rates `NUMERIC`. Every financial table carries `workspace_id`. Never edit a
migration that ran outside your machine.

## 4. Adapters — `backend/src/modules/<m>/infra/` (private: `mod infra;`)

- `postgres.rs`: the repositories (`pub struct PgDebts { pool: PgPool }` implementing the port).
  - Bind parameters only (`$1`), `.context("postgres: …")` on errors.
  - Turn constraint violations into domain errors (SQLSTATE `23505` → a `…Taken` variant).
  - Filter by workspace in every query.
- `http.rs`: `pub fn routes(use_cases: Arc<UseCases>) -> Router`.
  - `require_json` on writes (`middleware::from_fn(http_server::require_json)`), rate limiting on
    sensitive routes.
  - Handlers take `RequestLocale` and map errors to `Problem` (`Invalid` → `Problem::validation`,
    `Unexpected` → `Problem::internal`, others → their status and key).
  - Add new keys to **both** `shared/infra/i18n/locales/pt-BR.json` and `en.json`.
- Other resources: `infra/<name>.rs` implementing the domain port.

## 5. Facade — `backend/src/modules/<m>/mod.rs`

- `pub mod app; pub mod domain; mod infra;`
- `pub fn deps(pool: PgPool) -> app::Deps`, `<M>Module { pub use_cases: Arc<UseCases> }`, `new`,
  `from_deps`, and `impl http_server::Module` (`routes`).
- Register it in `main.rs`: `http_server::new(&[&auth, &debts])`.
- If a use case needs another module's port, the facade wires that module's adapter (exposed by
  the other facade). Nothing else builds adapters.

## 6. Tests and checks

- Use cases: `backend/tests/<m>_use_cases.rs`, against `TestDatabase::new().await` through
  `<m>::deps(database.pool.clone())`; end with `database.drop().await`. Swap the clock in `Deps`
  when time matters.
- Handlers: `backend/tests/<m>_http.rs`, `http_server::new(&[&module])` + `oneshot`. Cover every
  status code, both locales where text is returned, and that another workspace cannot read the data.
- Bruno: add a request per endpoint in `bruno/<module>/` (status-code test, `{{baseUrl}}`).
- Calculation engines: unit tests next to the code, reference cases and `proptest` invariants.
- Run `make test` (includes `tests/architecture.rs`) and `make lint`; check the acceptance criteria
  against `make dev`.
- Update the issue if the contract changed, and `.agents/` if a rule changed.

## Smells — stop and fix

- A handler, middleware or CLI command calling a repository or running SQL.
- `app/` or `domain/` using `infra`, `sqlx`, `axum`, `redis`, `rig` or `tracing`.
- A use case holding a concrete adapter instead of `Arc<dyn Port>`.
- A use case calling another use case, in any module.
- One module using another's `app` from a use case, or `pub mod infra`.
- `shared/` using a module; business code in `shared/`.
- Business rules in a handler, in SQL or in the frontend; `f64` for money.
- Portuguese anywhere outside `pt-BR.json`.
