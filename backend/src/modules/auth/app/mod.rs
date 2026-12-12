//! The auth use cases. `Deps` holds every port; the facade fills it with production adapters.

mod current_user;
mod end_session;
mod log_in;
mod register_user;
mod start_session;

use std::sync::Arc;

pub use current_user::CurrentUser;
pub use end_session::EndSession;
pub use log_in::{LogIn, LogInInput};
pub use register_user::{RegisterUser, RegisterUserInput};
pub use start_session::{StartSession, StartedSession};

use crate::modules::auth::domain::ports::{
    PasswordHasher, SessionRepository, TokenGenerator, UserRepository,
};
use crate::shared::domain::clock::Clock;

#[derive(Clone)]
pub struct Deps {
    pub users: Arc<dyn UserRepository>,
    pub sessions: Arc<dyn SessionRepository>,
    pub hasher: Arc<dyn PasswordHasher>,
    pub tokens: Arc<dyn TokenGenerator>,
    pub clock: Arc<dyn Clock>,
}

pub struct UseCases {
    pub register_user: RegisterUser,
    pub log_in: LogIn,
    pub start_session: StartSession,
    pub end_session: EndSession,
    pub current_user: CurrentUser,
}

impl UseCases {
    pub fn new(deps: Deps) -> UseCases {
        UseCases {
            register_user: RegisterUser::new(deps.users.clone(), deps.hasher.clone()),
            log_in: LogIn::new(deps.users.clone(), deps.hasher.clone()),
            start_session: StartSession::new(
                deps.sessions.clone(),
                deps.tokens.clone(),
                deps.clock.clone(),
            ),
            end_session: EndSession::new(deps.sessions.clone(), deps.tokens.clone()),
            current_user: CurrentUser::new(deps.sessions, deps.users, deps.tokens, deps.clock),
        }
    }
}
