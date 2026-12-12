# Desenrola — agent guide

Personal finance app in Brazilian Portuguese: the person records income, expenses, debts and
installments (by form, audio or conversation with an agent), compares payoff strategies and
follows a plan to the last installment. Interest, installments and projections are computed in
the backend with explicit, versioned, tested rules; the agent explains and proposes, never
calculates or writes on its own.

Monorepo: **backend in Rust** (Axum, Tokio, SQLx, PostgreSQL, Redis; Rig for AI later) and
**frontend in Next.js** (App Router, React, TypeScript), deployed to Cloudflare Workers through
OpenNext. Specs live in the **GitHub Project** ([Desenrola](https://github.com/users/sahdoio/projects/7)),
one issue per feature; the product page is in Notion (Side Projects → Desenrola).

## Layout

| Path | What lives there |
|------|------------------|
| `backend/` | REST API and CLI — see [architecture/backend.md](.agents/architecture/backend.md) |
| `frontend/` | Web app — see [architecture/frontend.md](.agents/architecture/frontend.md) |
| `Makefile`, `docker-compose.yml`, `.env.example` | Dev commands and local infrastructure — see [SETUP.md](SETUP.md) |
| `bruno/` | [Bruno](https://www.usebruno.com) collection with every API endpoint, for manual testing |
| `docs/` | Human guides and domain references ([calculation-rules.md](docs/calculation-rules.md)) |
| `.agents/rules/` | Rules every change follows |
| `.agents/architecture/` | How each app is structured and why |
| `.agents/skills/` | Project skills (linked from `.claude/skills/`) |
| `.github/workflows/` | CI: backend (fmt, clippy, tests on PostgreSQL) and frontend (lint, build) |

## Running

Hybrid setup: PostgreSQL and Redis in Docker, the API and the web app on the host with hot
reload. Requirements: Rust (stable), Node.js 20.9+ and Docker. The full guide is [SETUP.md](SETUP.md).

```bash
make                # list every target
make go             # .env, postgres + redis, deps, migrations, API + web
make dev            # API (:8092) + web app (http://localhost:3031)
make test           # backend tests (starts the infrastructure)
make lint           # cargo fmt --check + clippy, frontend lint + build
make preview        # web app on the Cloudflare Workers runtime (wrangler)
make db-migration create_users   # new reversible migration; then make db-migrate / db-rollback / db-status
```

Configuration lives in `.env` (from `.env.example`), loaded by every make target. The API refuses
to start with pending migrations and never migrates by itself.

## Non-negotiables at a glance

- **English in the repository**: code, comments, tests, docs, agent docs, skills, commits.
  The specs (GitHub issues and Project) are in English as well. Portuguese only in the `pt-BR`
  translation catalogs and on the Notion page ([language.md](.agents/rules/language.md)).
- **Backend: modular, pragmatic Clean Architecture** (ports and adapters).
  - Code lives in `src/modules/<module>/{domain,app,infra}` plus a shared kernel in `src/shared/`.
  - Inside a module, dependencies point inwards: `domain` ← `app` ← `infra`.
  - Business rules live in **use cases**: one struct with one `execute` per file, in `app/`.
  - The domain is anemic, except for pure calculation engines (amortization), which are pure
    functions with reference tests.
  - Only use cases reach persistence, and only through **repository ports** (traits) declared in
    the domain and implemented in `infra`. Every other external resource (hashing, clock, AI)
    is inverted the same way.
  - Modules are not strict bounded contexts: a use case may use another module's domain, never
    its use cases or adapters.
  - Details in [architecture.md](.agents/rules/architecture.md).
- **Money is integer cents (`i64`)**, rates are decimals; never floats for money.
- **Spec first** (an issue in the GitHub Project) and **tests on real PostgreSQL**.

Skills:

- `desenrola-feature` walks through adding a backend module or feature across the layers.
- `desenrola-spec` reads, writes and updates the feature specs (issues) in the GitHub Project.

## Rules (read all of them before changing anything)

@.agents/rules/language.md
@.agents/rules/architecture.md
@.agents/rules/workflow.md
@.agents/rules/security.md
@.agents/rules/testing.md

## Architecture

@.agents/architecture/overview.md
@.agents/architecture/backend.md
@.agents/architecture/frontend.md
@.agents/architecture/i18n.md
