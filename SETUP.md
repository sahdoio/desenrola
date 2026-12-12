# Development setup

Desenrola runs **hybrid**: the infrastructure (PostgreSQL, Redis) runs in Docker, the apps (Rust
API, Next.js web app) run directly on your machine with hot reload. A `Makefile` drives both.

```
┌──────────── your machine ─────────────┐      ┌────────── Docker (docker-compose.yml) ──────────┐
│ Next.js  :3031  (next dev, HMR)       │      │ desenrola-postgres  host :5434 → 5432           │
│   └─ /api/* ──► Rust API :8092 ───────┼─────►│ desenrola-redis     host :6381 → 6379           │
└───────────────────────────────────────┘      └──────────────────────────────────────────────────┘
```

The ports differ from Fôlego's (5433, 6380, 8090, 3030) so both projects run side by side.

## 1. Install once

| Tool | Version | macOS |
|------|---------|-------|
| Rust | stable (edition 2024) | `brew install rustup && rustup-init` |
| Node.js | 20.9+ | `brew install node` (or nvm / fnm) |
| Docker | Compose v2 | OrbStack or Docker Desktop |
| make | any | ships with Xcode Command Line Tools |
| watchexec | optional | `brew install watchexec` — hot reload of the API |

Everything else (crates, npm packages, wrangler) is installed by the project itself.

## 2. First run

```bash
make go
```

That one command:

1. creates `.env` from `.env.example` (only if missing);
2. starts PostgreSQL and Redis and waits until both are healthy;
3. fetches crates and installs npm packages;
4. applies the migrations;
5. starts the API and the web app.

Open http://localhost:3031 — the home page shows whether the API answers. Ctrl+C stops the apps;
the containers keep running (`make down` stops them).

## 3. Commands

Run `make` to list them all.

| Area | Command | What it does |
|------|---------|--------------|
| Lifecycle | `make go` | Everything, from zero to running |
| | `make go-hard` | Wipes the database and Redis volumes, then `make go` |
| | `make up` / `make down` | Start / stop the containers (data is kept) |
| | `make setup` | Crates + npm packages |
| Run | `make dev` | Migrate, then API + web app together |
| | `make api` / `make web` | Only one of them |
| | `make preview` | Web app built for and run on the Cloudflare Workers runtime |
| Database | `make db-migrate` | Apply pending migrations |
| | `make db-rollback` | Undo the last migration |
| | `make db-status` | List migrations and whether each is applied |
| | `make db-reset` / `make db-fresh` | Undo every migration / undo and apply again |
| | `make db-migration create_users` | New reversible migration pair |
| | `make db-shell` / `make redis-shell` | `psql` / `redis-cli` inside the containers |
| | `make db-test-reset` | Recreate `desenrola_test` (drops schemas left by failed tests) |
| Quality | `make test` | Backend tests (starts the infra first); `make test auth` filters by name |
| | `make lint` | `cargo fmt --check`, clippy, ESLint and the Next.js build (type check) |
| | `make fmt` | `cargo fmt` |

The API binary is also a CLI: `cd backend && cargo run -- --help`.

## 4. Configuration (`.env`)

`.env` is git-ignored; `.env.example` is the template. The Makefile loads `.env` for every target,
so the API, the CLI, the tests and Next.js all see the same values.

| Variable | Default | Used by |
|----------|---------|---------|
| `POSTGRES_USER` / `POSTGRES_PASSWORD` / `POSTGRES_DB` | `desenrola` | containers |
| `POSTGRES_PORT` / `REDIS_PORT` | `5434` / `6381` | host ports |
| `ADDR` | `127.0.0.1:8092` | API listen address |
| `DATABASE_URL` | `postgres://desenrola:desenrola@localhost:5434/desenrola` | API, migrations |
| `REDIS_URL` | `redis://localhost:6381/0` | API rate limits (required by `serve`) |
| `SECURE_COOKIES` | `false` | `true` in production: session cookie gets `Secure` |
| `TRUST_PROXY` | `false` | `true` only behind a proxy that sets `X-Forwarded-For` (rate-limit key) |
| `RUST_LOG` | `info,tower_http=info` | API log filter |
| `TEST_DATABASE_URL` | `…/desenrola_test` | tests |
| `WEB_PORT` | `3031` | web app port |
| `API_URL` | `http://localhost:8092` | Next.js `/api/*` proxy (build time) |

## 5. Migrations

Reversible SQL pairs in `backend/src/shared/infra/postgres/migrations/`, embedded in the binary
with SQLx:

```bash
make db-migration create_users
# → …/migrations/<timestamp>_create_users.up.sql and .down.sql
```

- Every migration has a working down (a test migrates up, down to zero and up again).
- They are applied **explicitly** (`make db-migrate`; `make dev` and `make go` do it for you). The
  API refuses to start while one is pending.
- Never edit a migration that already ran outside your machine; write a new one.

## 6. Tests

`make test` starts the containers and runs `cargo test`. Tests use real PostgreSQL: each test gets
its own throw-away schema inside the `desenrola_test` database (created by `docker/postgres/init`
the first time the volume starts). Running `cargo test` from an IDE works too if it has
`TEST_DATABASE_URL` set.

To try the API by hand, open the `bruno/` folder in [Bruno](https://www.usebruno.com) (*Open
Collection*), pick the **Local** environment and run the requests with `make dev` up. Each request
has tests for its status code; the session cookie is kept between requests. Too many sign-in or
sign-up attempts answer 429: `make redis-shell`, then `FLUSHDB`, resets the counters.

## 7. Web app on Cloudflare Workers

The web app is built with [OpenNext](https://opennext.js.org/cloudflare) for Cloudflare Workers.

- `npm run dev` — the usual Next.js dev server (with Cloudflare bindings through OpenNext).
- `npm run preview` (`make preview`) — build and run on the Workers runtime locally (wrangler).
- `npm run deploy` — build and deploy (needs `wrangler login`; in CI, Workers Builds).

`API_URL` is baked into the build (rewrites), so set it for each environment.

## 8. Troubleshooting

- **Port already in use** (`5434`, `6381`, `8092`, `3031`): change it in `.env`, or find the owner
  with `lsof -nP -iTCP:8092 -sTCP:LISTEN`.
- **`pending migrations`**: run `make db-migrate`.
- **`TEST_DATABASE_URL must be set`**: run the tests through `make test`.
- **`desenrola_test` does not exist**: the init script only runs on a new volume; `make db-test-reset`.
- **Start from scratch**: `make go-hard`.
