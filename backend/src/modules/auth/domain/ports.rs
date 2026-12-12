use async_trait::async_trait;
use uuid::Uuid;

use super::{AuthError, Credentials, NewSession, NewUser, Session, User};

#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Creates the user, a personal workspace named `workspace_name` and the owner membership,
    /// all or nothing. A taken email is `AuthError::EmailTaken`.
    async fn create_with_workspace(
        &self,
        user: NewUser,
        workspace_name: &str,
    ) -> Result<User, AuthError>;

    async fn find_credentials(&self, email: &str) -> anyhow::Result<Option<Credentials>>;

    async fn find(&self, id: Uuid) -> anyhow::Result<Option<User>>;
}

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn create(&self, session: NewSession) -> anyhow::Result<Session>;

    async fn find_by_digest(&self, token_digest: &[u8]) -> anyhow::Result<Option<Session>>;

    async fn delete_by_digest(&self, token_digest: &[u8]) -> anyhow::Result<()>;
}

#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: &str) -> anyhow::Result<String>;

    async fn verify(&self, password: &str, password_hash: &str) -> anyhow::Result<bool>;

    /// Spends the same time as a real verification, so an unknown email is not faster.
    async fn verify_against_decoy(&self, password: &str);
}

pub trait TokenGenerator: Send + Sync {
    /// A new random, URL-safe session token.
    fn generate(&self) -> String;

    /// What the database stores instead of the token.
    fn digest(&self, token: &str) -> Vec<u8>;
}
