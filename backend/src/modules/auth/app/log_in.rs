use std::sync::Arc;

use crate::modules::auth::domain::ports::{PasswordHasher, UserRepository};
use crate::modules::auth::domain::{AuthError, User, normalize_email};
use crate::shared::domain::validation::Fields;

#[derive(Debug, Clone, Default)]
pub struct LogInInput {
    pub email: String,
    pub password: String,
}

/// Checks credentials. An unknown email and a wrong password fail the same way, in the same
/// time.
pub struct LogIn {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
}

impl LogIn {
    pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> LogIn {
        LogIn { users, hasher }
    }

    pub async fn execute(&self, input: LogInInput) -> Result<User, AuthError> {
        let email = normalize_email(&input.email);

        let mut fields = Fields::default();
        if email.is_empty() {
            fields.add("email", "auth.email_required");
        }
        if input.password.is_empty() {
            fields.add("password", "auth.password_required");
        }
        fields.into_result().map_err(AuthError::Invalid)?;

        let Some(credentials) = self.users.find_credentials(&email).await? else {
            self.hasher.verify_against_decoy(&input.password).await;
            return Err(AuthError::InvalidCredentials);
        };

        if self
            .hasher
            .verify(&input.password, &credentials.password_hash)
            .await?
        {
            Ok(credentials.user)
        } else {
            Err(AuthError::InvalidCredentials)
        }
    }
}
