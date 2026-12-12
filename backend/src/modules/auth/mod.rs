//! Auth module facade and composition root: sign-up (with a personal workspace), sign-in,
//! sessions. `infra` stays private; other modules use `domain`, `app` and this facade.

pub mod app;
pub mod domain;
mod infra;

use std::sync::Arc;

use axum::Router;
use sqlx::PgPool;

use crate::shared::infra::clock::SystemClock;
use crate::shared::infra::http_server::{Module, WebSettings};

pub use infra::http::SESSION_COOKIE;

/// The production adapters behind every port.
pub fn deps(pool: PgPool) -> app::Deps {
    app::Deps {
        users: Arc::new(infra::postgres::PgUsers::new(pool.clone())),
        sessions: Arc::new(infra::postgres::PgSessions::new(pool)),
        hasher: Arc::new(infra::password::Argon2Hasher),
        tokens: Arc::new(infra::token::RandomTokens),
        clock: Arc::new(SystemClock),
    }
}

pub struct AuthModule {
    pub use_cases: Arc<app::UseCases>,
    web: WebSettings,
}

impl AuthModule {
    pub fn new(pool: PgPool, web: WebSettings) -> AuthModule {
        AuthModule::from_deps(deps(pool), web)
    }

    /// Tests swap a port (the clock) in `deps` before building the module.
    pub fn from_deps(deps: app::Deps, web: WebSettings) -> AuthModule {
        AuthModule {
            use_cases: Arc::new(app::UseCases::new(deps)),
            web,
        }
    }
}

impl Module for AuthModule {
    fn routes(&self) -> Router {
        infra::http::routes(self.use_cases.clone(), self.web.clone())
    }
}
