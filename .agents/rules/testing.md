# Testing

- **MUST** — Every use case has tests against real PostgreSQL, wired with the real adapters through
  the module facade:

  ```rust
  let database = TestDatabase::new().await;          // own migrated schema in desenrola_test
  let auth = AuthModule::from_deps(auth::deps(database.pool.clone()));
  // … auth.use_cases.register_user.execute(input).await …
  database.drop().await;
  ```

  Swap a port (the clock) in `Deps` before `from_deps` when time matters. Run them with
  `make test`, which starts the infrastructure and loads `TEST_DATABASE_URL`.
- **SHOULD** — Use-case and handler tests live in `backend/tests/<module>_*.rs` (integration tests),
  so they use only the public API: the facade, `app` and `domain`.
- **MUST** — Pure domain code (calculation engines) has unit tests next to it (`#[cfg(test)]`),
  reference cases checked against a spreadsheet, and property tests (`proptest`) for the
  invariants in [docs/calculation-rules.md](../../docs/calculation-rules.md).
- **MUST** — Every migration's down works: `tests/postgres.rs` migrates up, down to zero and up again.
- **MUST** — `tests/architecture.rs` stays green: it fails when a path breaks the module and layer
  rules of [architecture.md](architecture.md).
- **MUST** — Every endpoint has an HTTP test over `http_server::new(&[&module])` with
  `tower::ServiceExt::oneshot`, covering its status codes (see `tests/http_server.rs`).
- **SHOULD** — Test behaviour through the public API (`execute`, the HTTP route), not internals.
- **SHOULD** — Test both locales where a response carries translated text.
- **MUST** — `make lint` passes: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`,
  `npm run lint` and `npm run build` (type check). Dictionaries are typed, so a missing key fails
  the build.
- Test names and failure messages are in English.
