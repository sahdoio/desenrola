use std::sync::Arc;

use crate::modules::auth::domain::AuthError;
use crate::modules::auth::domain::ports::{SessionRepository, TokenGenerator};

/// Ends the session of a token; ending an unknown token is not an error.
pub struct EndSession {
    sessions: Arc<dyn SessionRepository>,
    tokens: Arc<dyn TokenGenerator>,
}

impl EndSession {
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        tokens: Arc<dyn TokenGenerator>,
    ) -> EndSession {
        EndSession { sessions, tokens }
    }

    pub async fn execute(&self, token: &str) -> Result<(), AuthError> {
        self.sessions
            .delete_by_digest(&self.tokens.digest(token))
            .await?;
        Ok(())
    }
}
