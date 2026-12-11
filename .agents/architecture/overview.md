# Architecture overview

```
browser ──► Next.js (frontend/, :3031; Cloudflare Workers in production)
               └──/api/* rewrite──► Rust API (backend/, :8092; VPS in production) ──► PostgreSQL
                                                                     └──────────► Redis
```

- The browser only talks to the web app's origin. `next.config.ts` rewrites `/api/*` to `API_URL`,
  so the session cookie is first-party and the API needs no CORS.
- The API is a REST JSON service (Axum); errors are `application/problem+json` with a stable
  `code` and a translated `detail`. SSE will stream agent output.
- The API is a modular monolith with a pragmatic Clean Architecture (ports and adapters):
  - each module in `src/modules/<m>/` has a `domain` (entities, ports), an `app` (use cases) and
    an `infra` (adapters);
  - a shared kernel lives in `src/shared/`;
  - dependencies point inwards;
  - see [backend.md](backend.md) and [rules/architecture.md](../rules/architecture.md).
- One binary, several commands (Clap): `serve`, `migrate`; later a `worker` for durable jobs
  (PostgreSQL-backed, with an outbox) shares the same crate.
- Both apps are translated into `pt-BR` (default) and `en` ([i18n.md](i18n.md)).
- PostgreSQL is the source of truth (later with pgvector for documents). Redis holds only
  short-lived state (rate limits, conversation state); losing it never loses financial data.
- AI (Rig) sits behind ports in `infra`; the agent proposes drafts, use cases confirm and write.
- Development is hybrid: PostgreSQL and Redis run in Docker Compose; the API and the web app run on
  the host with hot reload ([SETUP.md](../../SETUP.md)).
- Production (to validate): API, worker, PostgreSQL and Redis on one VPS with Docker Compose and
  Caddy; the web app on Cloudflare Workers via OpenNext (`npm run deploy`). Frontend and backend
  have independent pipelines.
