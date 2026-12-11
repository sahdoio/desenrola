# Architecture

The backend is a **modular, pragmatic Clean Architecture**: ports and adapters, organized in
**modules**. Each module has its own `domain`, `app` and `infra`. Modules are not strict DDD bounded
contexts, and some coupling between them is accepted. The full guide is
[architecture/backend.md](../architecture/backend.md).

```
backend/src/
├── main.rs                    the only place that reads env vars and builds modules (Clap CLI)
├── modules/<module>/          a business area: auth, later debts, budget, plans, entries, agent
│   ├── mod.rs                 facade + composition root: wires adapters → ports → use cases
│   ├── domain/                entities, pure rules, errors, ports (traits)
│   ├── app/                   use cases
│   └── infra/                 adapters: postgres (repositories), http (handlers), others
└── shared/                    shared kernel, used by every module
    ├── domain/                cross-module domain pieces (validation)
    └── infra/                 http_server, postgres (pool, migrations, testing), i18n
```

## Layers inside a module

- **MUST** — Dependencies point inwards: `infra` → `app` → `domain`.
  - `domain` uses only `std`, small pure crates (`serde`, `rust_decimal`, `async-trait`),
    `crate::shared::domain` and module domains.
  - `app` uses only what `domain` may use plus module domains (its own or others'). It never uses
    `infra`, a framework or driver crate (`axum`, `sqlx`, `redis`, `rig`, `tower`, `tracing`), or
    another module's use cases.
  - `infra` may use its own module, `crate::shared` and other modules' `domain`.
- **MUST** — Write cross-layer and cross-module paths as `crate::modules::<m>::<layer>::…` (not
  `super::super::…`), so `tests/architecture.rs` can check them.
- **MUST** — Business rules live in **use cases** (`modules/<m>/app`):
  - one action per file, one public struct per use case, one public method, `execute`;
  - named verb first: `RegisterUser`, `LogIn`, `ComparePayoffStrategies`.
  - A use case never calls another use case. Orchestration belongs to the handler; logic shared
    between use cases moves into the domain.
- **MUST** — **Only use cases reach persistence**, and only through **repository ports** declared in
  `modules/<m>/domain/ports.rs` and implemented in `modules/<m>/infra/postgres.rs`. Handlers,
  middlewares and CLI commands never touch a repository or SQL.
- **MUST** — Every other external resource is also a port in the domain with an adapter in infra:
  hashing, tokens, clocks when time matters, storage, mail, queues, AI providers (Rig).
- **SHOULD** — Keep the domain **anemic but real**:
  - entities and value types are plain structs;
  - small pure rules with no I/O live there, for example `normalize_email`;
  - so do errors that map to translation keys.
- **MUST** — Financial calculations (amortization, strategies, required income) are **pure domain
  functions** with no I/O, following [docs/calculation-rules.md](../../docs/calculation-rules.md);
  each saved result records its `calc_version`.

## Modules

- **MUST** — A module exposes itself through its **facade** (`modules/<m>/mod.rs`), which is also
  its composition root:
  - `deps(pool)` returns the production adapters as `app::Deps`;
  - `new(pool)` / `from_deps(deps)` build the module;
  - it exposes `use_cases` and implements `http_server::Module` (`routes()`).
  - `main.rs` builds modules through their facades and passes them to `http_server::new`. Nothing
    else builds adapters for use cases.
- **MUST** — `infra` is a **private** submodule of the facade (`mod infra;`), so the compiler stops
  any other module from reaching another module's adapters. `domain` and `app` are `pub`.
- **MAY** — Modules can be coupled where it pays off:
  - a use case may depend on **another module's domain**, its entities and ports;
  - the facade then wires in the other module's adapter;
  - a handler may call another module's use cases through that module's facade.
- **MUST NOT** — Reach into another module's `app` from your use cases or domain.
- **MUST** — `shared/` never uses a module. Put something in `shared/` only when two or more
  modules need it, or when it is cross-cutting HTTP or database plumbing.
- Migrations are one ordered, reversible sequence in `shared/infra/postgres/migrations/`. Name
  them after their module's tables (`<version>_create_users.up.sql` / `.down.sql`). Translation
  keys live in the shared catalogs, prefixed by module (`auth.*`, `debts.*`).

`backend/tests/architecture.rs` enforces the import rules; `make test` fails on a violation.

## Where things go

| Need | Place |
|------|-------|
| Entity, value type, domain error, pure rule | `modules/<m>/domain/` |
| Port (repository or other external resource) | `modules/<m>/domain/ports.rs` |
| Use case | `modules/<m>/app/<verb_noun>.rs` |
| `Deps` and `UseCases` of a module | `modules/<m>/app/mod.rs` |
| SQL / repository adapter | `modules/<m>/infra/postgres.rs` |
| HTTP handlers and routes of a module | `modules/<m>/infra/http.rs` |
| Other adapter of one module (hashing, tokens) | `modules/<m>/infra/<name>.rs` |
| Wiring adapters into use cases | `modules/<m>/mod.rs` (facade) |
| Failure shared by every module (validation) | `shared/domain/validation.rs` |
| Router, middlewares, problem+json, locale | `shared/infra/http_server/` |
| Pool, migrations, test schemas | `shared/infra/postgres/` |
| Translation catalogs | `shared/infra/i18n/locales/` |
| CLI commands (serve, migrate, seed) | `main.rs` |
