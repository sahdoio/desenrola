# Rule 1 — Language: English in the repository

- **MUST** — Everything written in the repository is in **English**:
  - code identifiers, comments, log messages, error strings;
  - test names and failure messages;
  - commit messages and PR descriptions;
  - SQL and migrations;
  - all Markdown: `AGENTS.md`, `.agents/` rules and architecture docs, skills, `SETUP.md`, `docs/`;
  - configuration and scripts.
- **MUST** — Text an end user reads (API error messages, screens) is never hard-coded in code. It is
  a **translation key** resolved through the translation catalogs, which ship in **Brazilian
  Portuguese (`pt-BR`, the default)** and **English (`en`)**. See [i18n.md](../architecture/i18n.md).
- **MUST** — A new key is added to every catalog in the same change; tests and the type check fail
  when the catalogs drift apart.
- The only Portuguese in the repository lives in the `pt-BR` catalogs:
  `backend/src/shared/infra/i18n/locales/pt-BR.json` and `frontend/dictionaries/pt-BR.json`.
- **The specs are in English too**: GitHub issues (titles, bodies, comments), labels, milestones,
  PRs and the GitHub Project fields. Only the Notion page, the owner's own notes, stays in
  Portuguese.
- Conversations with the user may be in Portuguese. Whatever lands in a repository file follows
  this rule, even when the request was written in Portuguese: translate it, don't copy it.
