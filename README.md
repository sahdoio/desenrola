# Desenrola

Personal finance app in Brazilian Portuguese: record income, expenses, debts and installments
(by form, audio or conversation), compare payoff strategies and follow the plan to the last
installment.

- **Backend**: Rust — Axum, Tokio, SQLx, PostgreSQL, Redis (Rig for AI later), organized as a
  modular monolith with ports and adapters (`backend/src/modules/<module>/{domain,app,infra}`).
- **Frontend**: Next.js (App Router, React, TypeScript) on Cloudflare Workers via OpenNext.
- **Specs**: issues in the [GitHub Project](https://github.com/users/sahdoio/projects/7).

```bash
make go   # infrastructure, dependencies, migrations, API (:8092) and web app (http://localhost:3031)
```

- [SETUP.md](SETUP.md) — development environment and commands.
- [AGENTS.md](AGENTS.md) — rules and architecture (for people and coding agents).
- [docs/calculation-rules.md](docs/calculation-rules.md) — the debt engine's rules.
