# Workflow

## Spec first — the GitHub Project

- **MUST** — Every behaviour change starts from an **issue in the GitHub Project**
  [Desenrola](https://github.com/users/sahdoio/projects/7) (`sahdoio/desenrola`). The issue is the
  spec: objective, priority (P0–P3), phase, dependencies (`blocked by`), acceptance criteria and
  what is out of scope. Read it before coding: `gh issue view <n> -R sahdoio/desenrola`.
- **MUST** — Code follows the spec, never the other way round. If the implementation needs a
  different behaviour, update the issue first (skill `desenrola-spec`), then the code.
- **MUST** — A spec that is not in the Project yet is created there, not in the repository. The
  repository holds no `specs/` folder.
- **SHOULD** — Branch per issue (`feat/1-auth`), and reference it in the PR (`Closes #1`) so the
  Project moves the card.
- **SHOULD** — Record product and architecture decisions on the Notion page (Side Projects →
  Desenrola) with their date; the repository's `.agents/` docs describe the current state.

## Dependencies

- **MUST** — Prefer the stack already chosen (Axum, Tokio, SQLx, Tower, Serde, Clap, Tracing; Rig for
  AI; Next.js native features on the frontend). A new crate or npm package needs a written
  justification in the issue or PR: what the current stack does not cover and why that library is
  the most mature option.

## Endpoints

- **MUST** — Every new or changed endpoint has an HTTP test (`tests/` of the backend) covering its
  status codes, and the issue's acceptance criteria name the contract (path, body, statuses).
- **MUST** — The `bruno/` collection has a request for every endpoint (one folder per module), with
  a test on its status code; add or update it in the same change as the endpoint.

## Commits

- **MUST** — Commit only when the user asks; never push unless asked.
- **SHOULD** — Conventional Commits in English (`feat(auth): add session rotation`).
- **MUST** — Commits are authored by the repository owner only: no `Co-Authored-By` trailer or any
  other AI attribution (Claude, Codex, …) in commit messages or PR descriptions.

## Definition of done

1. `make test` and `make lint` pass (CI runs the same).
2. The issue's acceptance criteria were checked against `make dev`.
3. The issue, `.agents/` docs and `SETUP.md` reflect the change.
