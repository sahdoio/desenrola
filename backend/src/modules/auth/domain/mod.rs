//! People, their personal workspace and sessions.

pub mod ports;

use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::shared::domain::validation::ValidationError;

pub const NAME_MAX: usize = 120;
pub const PASSWORD_MIN: usize = 8;
pub const PASSWORD_MAX: usize = 128;

pub fn session_ttl() -> Duration {
    Duration::days(30)
}

/// A person with an account. `workspace_id` is their personal workspace, created at sign-up;
/// every financial record of other modules belongs to a workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub workspace_id: Uuid,
    pub created_at: DateTime<Utc>,
}

/// What sign-in checks a password against.
#[derive(Debug, Clone)]
pub struct Credentials {
    pub user: User,
    pub password_hash: String,
}

#[derive(Debug, Clone)]
pub struct NewUser {
    pub name: String,
    pub email: String,
    pub password_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewSession {
    pub user_id: Uuid,
    pub token_digest: Vec<u8>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("invalid input: {0}")]
    Invalid(ValidationError),
    #[error("email already registered")]
    EmailTaken,
    #[error("invalid credentials")]
    InvalidCredentials,
    #[error("no valid session")]
    Unauthenticated,
    #[error(transparent)]
    Unexpected(#[from] anyhow::Error),
}

impl AuthError {
    pub fn key(&self) -> &'static str {
        match self {
            AuthError::Invalid(_) => "validation.failed",
            AuthError::EmailTaken => "auth.email_taken",
            AuthError::InvalidCredentials => "auth.invalid_credentials",
            AuthError::Unauthenticated => "auth.unauthenticated",
            AuthError::Unexpected(_) => "http.internal_error",
        }
    }
}

pub fn normalize_email(raw: &str) -> String {
    raw.trim().to_lowercase()
}

/// A pragmatic check: one `@`, a local part, a dotted domain, no spaces, at most 254 chars.
pub fn is_valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };

    email.len() <= 254
        && !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_emails() {
        assert_eq!(normalize_email("  Ana@Email.COM "), "ana@email.com");
    }

    #[test]
    fn validates_emails() {
        for valid in ["ana@email.com", "a.b+c@sub.domain.com.br"] {
            assert!(is_valid_email(valid), "{valid}");
        }
        for invalid in [
            "",
            "ana",
            "ana@",
            "@email.com",
            "ana@email",
            "a na@email.com",
            "a@b@c.com",
            "ana@.com",
        ] {
            assert!(!is_valid_email(invalid), "{invalid}");
        }
    }
}
