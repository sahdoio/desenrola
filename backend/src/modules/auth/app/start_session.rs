use std::sync::Arc;

use uuid::Uuid;

use crate::modules::auth::domain::ports::{SessionRepository, TokenGenerator};
use crate::modules::auth::domain::{AuthError, NewSession, Session, session_ttl};
use crate::shared::domain::clock::Clock;

/// The token goes to the client once; only its digest is stored.
#[derive(Debug, Clone)]
pub struct StartedSession {
    pub token: String,
    pub session: Session,
}

pub struct StartSession {
    sessions: Arc<dyn SessionRepository>,
    tokens: Arc<dyn TokenGenerator>,
    clock: Arc<dyn Clock>,
}

impl StartSession {
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        tokens: Arc<dyn TokenGenerator>,
        clock: Arc<dyn Clock>,
    ) -> StartSession {
        StartSession {
            sessions,
            tokens,
            clock,
        }
    }

    pub async fn execute(&self, user_id: Uuid) -> Result<StartedSession, AuthError> {
        let token = self.tokens.generate();
        let session = self
            .sessions
            .create(NewSession {
                user_id,
                token_digest: self.tokens.digest(&token),
                expires_at: self.clock.now() + session_ttl(),
            })
            .await?;

        Ok(StartedSession { token, session })
    }
}
