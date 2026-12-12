use std::sync::Arc;

use crate::modules::auth::domain::ports::{SessionRepository, TokenGenerator, UserRepository};
use crate::modules::auth::domain::{AuthError, User};
use crate::shared::domain::clock::Clock;

/// The person behind a session token, if the session exists and has not expired.
pub struct CurrentUser {
    sessions: Arc<dyn SessionRepository>,
    users: Arc<dyn UserRepository>,
    tokens: Arc<dyn TokenGenerator>,
    clock: Arc<dyn Clock>,
}

impl CurrentUser {
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        users: Arc<dyn UserRepository>,
        tokens: Arc<dyn TokenGenerator>,
        clock: Arc<dyn Clock>,
    ) -> CurrentUser {
        CurrentUser {
            sessions,
            users,
            tokens,
            clock,
        }
    }

    pub async fn execute(&self, token: &str) -> Result<User, AuthError> {
        let session = self
            .sessions
            .find_by_digest(&self.tokens.digest(token))
            .await?
            .filter(|session| session.expires_at > self.clock.now())
            .ok_or(AuthError::Unauthenticated)?;

        self.users
            .find(session.user_id)
            .await?
            .ok_or(AuthError::Unauthenticated)
    }
}
