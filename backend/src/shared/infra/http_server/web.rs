use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::http::{HeaderMap, StatusCode};

use super::Problem;
use crate::shared::infra::i18n::Locale;
use crate::shared::infra::rate_limit::{MemoryRateLimiter, RateLimiter};

/// What the HTTP adapters of every module share: the rate limiter and the deployment flags
/// read from the environment in `main.rs`.
#[derive(Clone)]
pub struct WebSettings {
    pub limiter: Arc<dyn RateLimiter>,
    /// Adds `Secure` to cookies; on whenever the site is served over HTTPS.
    pub secure_cookies: bool,
    /// Trusts the first `X-Forwarded-For` hop; only behind a proxy that sets it.
    pub trust_proxy: bool,
}

impl WebSettings {
    /// In-memory limiter, plain-HTTP cookies: for tests.
    pub fn local() -> WebSettings {
        WebSettings {
            limiter: Arc::new(MemoryRateLimiter::default()),
            secure_cookies: false,
            trust_proxy: false,
        }
    }

    /// The client's address, used to key rate limits. `peer` is the TCP peer, when the server
    /// was started with connect info.
    pub fn client(&self, headers: &HeaderMap, peer: Option<SocketAddr>) -> String {
        if self.trust_proxy
            && let Some(forwarded) = headers
                .get("x-forwarded-for")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.split(',').next())
        {
            return forwarded.trim().to_owned();
        }

        peer.map(|address| address.ip().to_string())
            .unwrap_or_else(|| "unknown".to_owned())
    }

    /// Counts a hit and answers 429 once `key` goes over `limit` per `window`.
    pub async fn throttle(
        &self,
        key: &str,
        limit: u32,
        window: Duration,
        locale: Locale,
    ) -> Result<(), Problem> {
        if self.limiter.allow(key, limit, window).await {
            Ok(())
        } else {
            Err(Problem::new(
                StatusCode::TOO_MANY_REQUESTS,
                "http.too_many_requests",
                locale,
            ))
        }
    }
}
