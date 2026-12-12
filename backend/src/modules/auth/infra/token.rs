use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use crate::modules::auth::domain::ports::TokenGenerator;

/// 32 random bytes (thread-local CSPRNG) as hex; the database keeps their SHA-256.
pub struct RandomTokens;

impl TokenGenerator for RandomTokens {
    fn generate(&self) -> String {
        let mut bytes = [0u8; 32];
        rand::fill(&mut bytes);
        bytes
            .iter()
            .fold(String::with_capacity(64), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            })
    }

    fn digest(&self, token: &str) -> Vec<u8> {
        Sha256::digest(token.as_bytes()).to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_random_and_digests_stable() {
        let (a, b) = (RandomTokens.generate(), RandomTokens.generate());

        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
        assert_eq!(RandomTokens.digest(&a), RandomTokens.digest(&a));
        assert_eq!(RandomTokens.digest(&a).len(), 32);
    }
}
