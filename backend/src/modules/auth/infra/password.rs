use std::sync::LazyLock;

use anyhow::anyhow;
use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher as _, PasswordVerifier as _};
use async_trait::async_trait;

use crate::modules::auth::domain::ports::PasswordHasher;

/// argon2id with the crate's default parameters, off the async runtime (it is CPU-bound).
pub struct Argon2Hasher;

static DECOY: LazyLock<String> =
    LazyLock::new(|| hash_blocking("decoy password for unknown emails").expect("decoy hash"));

fn hash_blocking(password: &str) -> anyhow::Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| anyhow!("argon2: hash: {error}"))
}

fn verify_blocking(password: &str, password_hash: &str) -> anyhow::Result<bool> {
    let parsed =
        PasswordHash::new(password_hash).map_err(|error| anyhow!("argon2: parse hash: {error}"))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

#[async_trait]
impl PasswordHasher for Argon2Hasher {
    async fn hash(&self, password: &str) -> anyhow::Result<String> {
        let password = password.to_owned();
        tokio::task::spawn_blocking(move || hash_blocking(&password)).await?
    }

    async fn verify(&self, password: &str, password_hash: &str) -> anyhow::Result<bool> {
        let (password, password_hash) = (password.to_owned(), password_hash.to_owned());
        tokio::task::spawn_blocking(move || verify_blocking(&password, &password_hash)).await?
    }

    async fn verify_against_decoy(&self, password: &str) {
        let password = password.to_owned();
        let _ = tokio::task::spawn_blocking(move || verify_blocking(&password, &DECOY)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hashes_with_argon2id_and_verifies() {
        let hash = Argon2Hasher.hash("secret123").await.unwrap();

        assert!(hash.starts_with("$argon2id$"));
        assert!(Argon2Hasher.verify("secret123", &hash).await.unwrap());
        assert!(!Argon2Hasher.verify("wrong", &hash).await.unwrap());
    }
}
