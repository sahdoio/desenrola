use std::sync::Arc;

use crate::modules::auth::domain::ports::{PasswordHasher, UserRepository};
use crate::modules::auth::domain::{
    AuthError, NAME_MAX, NewUser, PASSWORD_MAX, PASSWORD_MIN, User, is_valid_email, normalize_email,
};
use crate::shared::domain::validation::Fields;

#[derive(Debug, Clone, Default)]
pub struct RegisterUserInput {
    pub name: String,
    pub email: String,
    pub password: String,
    pub password_confirmation: String,
}

/// Creates an account with its personal workspace.
pub struct RegisterUser {
    users: Arc<dyn UserRepository>,
    hasher: Arc<dyn PasswordHasher>,
}

impl RegisterUser {
    pub fn new(users: Arc<dyn UserRepository>, hasher: Arc<dyn PasswordHasher>) -> RegisterUser {
        RegisterUser { users, hasher }
    }

    pub async fn execute(&self, input: RegisterUserInput) -> Result<User, AuthError> {
        let name = input.name.trim().to_owned();
        let email = normalize_email(&input.email);
        let password_length = input.password.chars().count();

        let mut fields = Fields::default();
        if name.is_empty() {
            fields.add("name", "auth.name_required");
        } else if name.chars().count() > NAME_MAX {
            fields.add("name", "auth.name_too_long");
        }
        if email.is_empty() {
            fields.add("email", "auth.email_required");
        } else if !is_valid_email(&email) {
            fields.add("email", "auth.email_invalid");
        }
        if input.password.is_empty() {
            fields.add("password", "auth.password_required");
        } else if password_length < PASSWORD_MIN {
            fields.add("password", "auth.password_too_short");
        } else if password_length > PASSWORD_MAX {
            fields.add("password", "auth.password_too_long");
        }
        if input.password != input.password_confirmation {
            fields.add(
                "password_confirmation",
                "auth.password_confirmation_mismatch",
            );
        }
        fields.into_result().map_err(AuthError::Invalid)?;

        let password_hash = self.hasher.hash(&input.password).await?;
        let user = NewUser {
            name: name.clone(),
            email,
            password_hash,
        };

        self.users.create_with_workspace(user, &name).await
    }
}
