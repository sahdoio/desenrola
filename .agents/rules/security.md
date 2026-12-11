# Security

- **MUST** — Passwords are hashed with argon2id (behind a `PasswordHasher` port) and are never
  stored, returned or logged in plain text. Parameters that carry secrets are never logged.
- **MUST** — Credential failures are uniform: one message and the same timing whether or not the
  email exists (verify against a decoy hash).
- **MUST** — Sessions: a random token in an HttpOnly, SameSite=Lax cookie (Secure under HTTPS); the
  database stores only its SHA-256 digest; a new session id on sign-in and sign-out. The auth spec
  (issue #1) defines the details.
- **MUST** — Write endpoints accept only `application/json` (`http_server::require_json`): the CSRF
  defence for a same-origin API with no CORS. The browser reaches the API only through the Next.js
  `/api/*` proxy.
- **MUST** — Sensitive endpoints (sign-in, sign-up) are rate limited.
- **MUST** — API errors are `application/problem+json` and never expose internals: unexpected errors
  are logged server-side (`Problem::internal`) and answered with a generic 500.
- **MUST** — All SQL uses bind parameters (`$1`, `$2`, …); never build SQL from input. `AssertSqlSafe`
  is only for identifiers the code generated itself (test schemas).
- **MUST** — Authorization is by workspace: every query of financial data filters by the
  workspace of the authenticated person. A test proves another account cannot read or change it.
- **MUST** — Financial writes from the agent are drafts; only an authenticated confirmation with
  the draft id, its version and an idempotency key writes them, in one transaction.
- **MUST** — Authenticated financial pages are never cached in a shared cache (Cloudflare or Next).
- **MUST** — Never hard-code credentials other than the local-container credentials in
  `.env.example`; `.env` is never committed; configuration comes from environment variables read
  only in `main.rs` (and `TEST_DATABASE_URL` in the test support).
