//! Business modules. Each one lives in `modules/<module>/` with `domain`, `app` and `infra`,
//! and exposes itself through its facade (`modules/<module>/mod.rs`).
//! See `.agents/rules/architecture.md`.

pub mod auth;
