//! HTTP client for the football-data.org v4 API.
//!
//! Responsibilities beyond "make a GET":
//! * **Auth** — injects the `X-Auth-Token` header from the environment.
//! * **Rate limiting** — the free tier allows ~10 requests/minute, so we
//!   serialize outbound calls behind a minimum-interval gate.
//! * **Retries** — bounded exponential backoff on HTTP 429 and 5xx, honouring
//!   the `Retry-After` header when present.
//! * **Timeouts** — every request has a hard deadline.
//! * **Caching** — a short-lived in-memory cache collapses duplicate calls,
//!   which is valuable precisely because the rate limit is so tight.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, RETRY_AFTER};
use reqwest::StatusCode;
use tokio::sync::Mutex;
// Use the runtime clock (not std::time::Instant) so time-based behaviour —
// the rate-limit gate and cache TTL — is deterministic under tokio's paused
// virtual time in tests.
use tokio::time::{sleep, Instant};

use crate::error::{AppError, Result};

/// Default upstream base URL. Overridable for tests via the constructor.
pub const DEFAULT_BASE_URL: &str = "https://api.football-data.org/v4";

/// Environment variable holding the API token.
pub const TOKEN_ENV: &str = "FOOTBALL_DATA_API_TOKEN";

/// Tunable behaviour for the client. Sensible defaults match the free tier.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub base_url: String,
    /// Per-request timeout.
    pub request_timeout: Duration,
    /// Minimum spacing between two outbound requests (the rate-limit gate).
    pub min_request_interval: Duration,
    /// Maximum number of retry attempts on 429/5xx.
    pub max_retries: u32,
    /// Base delay for exponential backoff; doubles each attempt up to the cap.
    pub backoff_base: Duration,
    /// Upper bound for any single backoff sleep.
    pub backoff_cap: Duration,
    /// How long a cached response stays fresh.
    pub cache_ttl: Duration,
}

impl Default for ClientConfig {
    fn default() -> Self {
        // ~10 req/min → one request every 6s. We add a margin (6.5s) to stay
        // comfortably under the limit even with clock jitter.
        Self {
            base_url: DEFAULT_BASE_URL.to_string(),
            request_timeout: Duration::from_secs(15),
            min_request_interval: Duration::from_millis(6_500),
            max_retries: 4,
            backoff_base: Duration::from_millis(500),
            backoff_cap: Duration::from_secs(30),
            cache_ttl: Duration::from_secs(60),
        }
    }
}

impl ClientConfig {
    /// Build a config from the environment, falling back to defaults. Reads
    /// `FOOTBALL_DATA_RATE_LIMIT` (requests per minute) if present.
    pub fn from_env() -> Self {
        let mut cfg = ClientConfig::default();
        if let Ok(rpm) = std::env::var("FOOTBALL_DATA_RATE_LIMIT") {
            if let Ok(rpm) = rpm.parse::<u64>() {
                if let Some(per_request) = 60_000u64.checked_div(rpm) {
                    // +50ms margin so we never *exactly* hit the ceiling.
                    cfg.min_request_interval = Duration::from_millis(per_request + 50);
                }
            }
        }
        cfg
    }
}

/// Serializes outbound requests so they are at least `min_interval` apart.
///
/// We hold the lock across the sleep on purpose: that makes the gate strict
/// (only one request proceeds per interval) rather than best-effort.
struct RateLimiter {
    min_interval: Duration,
    last: Mutex<Option<Instant>>,
}

impl RateLimiter {
    fn new(min_interval: Duration) -> Self {
        Self {
            min_interval,
            last: Mutex::new(None),
        }
    }

    async fn acquire(&self) {
        let mut last = self.last.lock().await;
        if let Some(prev) = *last {
            let elapsed = prev.elapsed();
            if elapsed < self.min_interval {
                let wait = self.min_interval - elapsed;
                tracing::debug!(?wait, "rate limiter: pausing before next request");
                sleep(wait).await;
            }
        }
        *last = Some(Instant::now());
    }
}

/// Stores response bodies keyed by their full request path+query for `ttl`.
struct ResponseCache {
    ttl: Duration,
    entries: Mutex<HashMap<String, (Instant, String)>>,
}

impl ResponseCache {
    fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entries: Mutex::new(HashMap::new()),
        }
    }

    async fn get(&self, key: &str) -> Option<String> {
        let mut entries = self.entries.lock().await;
        if let Some((stored_at, body)) = entries.get(key) {
            if stored_at.elapsed() < self.ttl {
                return Some(body.clone());
            }
            // Stale: evict so the map does not grow without bound.
            entries.remove(key);
        }
        None
    }

    async fn put(&self, key: String, body: String) {
        let mut entries = self.entries.lock().await;
        entries.insert(key, (Instant::now(), body));
    }
}

/// The shareable football-data.org client.
#[derive(Clone)]
pub struct FootballClient {
    http: reqwest::Client,
    config: ClientConfig,
    limiter: Arc<RateLimiter>,
    cache: Arc<ResponseCache>,
}

impl FootballClient {
    /// Construct a client, reading the token from the environment. Fails fast
    /// with [`AppError::MissingToken`] if the token is absent.
    pub fn from_env(config: ClientConfig) -> Result<Self> {
        let token = std::env::var(TOKEN_ENV).map_err(|_| AppError::MissingToken)?;
        if token.trim().is_empty() {
            return Err(AppError::MissingToken);
        }
        Self::with_token(&token, config)
    }

    /// Construct a client with an explicit token (used by tests).
    pub fn with_token(token: &str, config: ClientConfig) -> Result<Self> {
        let mut headers = HeaderMap::new();
        let mut auth = HeaderValue::from_str(token.trim())
            .map_err(|_| AppError::validation("API token contains invalid header characters"))?;
        // Never let the secret leak into debug logs of the header map.
        auth.set_sensitive(true);
        headers.insert("X-Auth-Token", auth);

        let http = reqwest::Client::builder()
            .timeout(config.request_timeout)
            .default_headers(headers)
            .user_agent(concat!("worldcup-mcp/", env!("CARGO_PKG_VERSION")))
            .build()?;

        Ok(Self {
            limiter: Arc::new(RateLimiter::new(config.min_request_interval)),
            cache: Arc::new(ResponseCache::new(config.cache_ttl)),
            http,
            config,
        })
    }

    /// GET a path (relative to the base URL) with optional query parameters,
    /// returning the raw JSON body. Applies caching, rate limiting and retries.
    pub async fn get(&self, path: &str, query: &[(&str, String)]) -> Result<String> {
        let cache_key = build_cache_key(path, query);

        if let Some(body) = self.cache.get(&cache_key).await {
            tracing::debug!(path, "cache hit");
            return Ok(body);
        }

        let url = format!("{}{}", self.config.base_url, path);
        let mut attempt: u32 = 0;

        loop {
            // Gate every *network* attempt through the rate limiter.
            self.limiter.acquire().await;
            tracing::debug!(path, attempt, "requesting football-data.org");

            let resp = self.http.get(&url).query(query).send().await;

            match resp {
                Ok(resp) => {
                    let status = resp.status();

                    if status.is_success() {
                        let body = resp.text().await?;
                        self.cache.put(cache_key, body.clone()).await;
                        return Ok(body);
                    }

                    if should_retry(status) && attempt < self.config.max_retries {
                        let wait = self.retry_delay(resp.headers(), status, attempt);
                        attempt += 1;
                        tracing::warn!(%status, attempt, ?wait, "retrying after retryable status");
                        sleep(wait).await;
                        continue;
                    }

                    // Out of retries (or a non-retryable 4xx): surface the error.
                    if status == StatusCode::TOO_MANY_REQUESTS {
                        return Err(AppError::RateLimited {
                            attempts: attempt + 1,
                        });
                    }
                    let message = extract_api_message(resp).await;
                    return Err(AppError::Api {
                        status: status.as_u16(),
                        message,
                    });
                }
                Err(err) => {
                    // Transport errors (timeouts, resets) are retryable too.
                    if (err.is_timeout() || err.is_connect()) && attempt < self.config.max_retries {
                        let wait =
                            backoff(self.config.backoff_base, self.config.backoff_cap, attempt);
                        attempt += 1;
                        tracing::warn!(error = %err, attempt, ?wait, "retrying after transport error");
                        sleep(wait).await;
                        continue;
                    }
                    return Err(AppError::Transport(err));
                }
            }
        }
    }

    /// Decide how long to wait before the next retry. Prefers the server's
    /// `Retry-After` hint; otherwise falls back to exponential backoff.
    fn retry_delay(&self, headers: &HeaderMap, status: StatusCode, attempt: u32) -> Duration {
        if status == StatusCode::TOO_MANY_REQUESTS {
            if let Some(secs) = parse_retry_after(headers) {
                return secs
                    .min(self.config.backoff_cap)
                    .max(Duration::from_millis(500));
            }
        }
        backoff(self.config.backoff_base, self.config.backoff_cap, attempt)
    }
}

/// Whether a status code warrants a retry.
fn should_retry(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

/// Exponential backoff: `base * 2^attempt`, capped.
fn backoff(base: Duration, cap: Duration, attempt: u32) -> Duration {
    let factor = 1u64 << attempt.min(16); // avoid overflow on absurd attempt counts
    base.saturating_mul(factor as u32).min(cap)
}

/// Parse a `Retry-After` header expressed in seconds.
fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    headers
        .get(RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
}

/// Build a stable cache key from path + sorted query parameters.
fn build_cache_key(path: &str, query: &[(&str, String)]) -> String {
    let mut pairs: Vec<String> = query.iter().map(|(k, v)| format!("{k}={v}")).collect();
    pairs.sort();
    format!("{path}?{}", pairs.join("&"))
}

/// Pull a human-readable message out of an error response body, if any.
async fn extract_api_message(resp: reqwest::Response) -> String {
    let fallback = "no error message provided".to_string();
    match resp.text().await {
        Ok(text) if text.is_empty() => fallback,
        Ok(text) => serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| {
                v.get("message")
                    .and_then(|m| m.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or(text),
        Err(_) => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_doubles_and_caps() {
        let base = Duration::from_millis(500);
        let cap = Duration::from_secs(30);
        assert_eq!(backoff(base, cap, 0), Duration::from_millis(500));
        assert_eq!(backoff(base, cap, 1), Duration::from_secs(1));
        assert_eq!(backoff(base, cap, 2), Duration::from_secs(2));
        assert_eq!(backoff(base, cap, 3), Duration::from_secs(4));
        // Large attempt counts are clamped to the cap, never overflow.
        assert_eq!(backoff(base, cap, 50), cap);
    }

    #[test]
    fn should_retry_classifies_status() {
        assert!(should_retry(StatusCode::TOO_MANY_REQUESTS));
        assert!(should_retry(StatusCode::INTERNAL_SERVER_ERROR));
        assert!(should_retry(StatusCode::BAD_GATEWAY));
        assert!(!should_retry(StatusCode::NOT_FOUND));
        assert!(!should_retry(StatusCode::BAD_REQUEST));
        assert!(!should_retry(StatusCode::OK));
    }

    #[test]
    fn cache_key_is_order_independent() {
        let a = build_cache_key(
            "/competitions/WC/matches",
            &[("season", "2022".into()), ("stage", "FINAL".into())],
        );
        let b = build_cache_key(
            "/competitions/WC/matches",
            &[("stage", "FINAL".into()), ("season", "2022".into())],
        );
        assert_eq!(a, b);
    }

    #[test]
    fn retry_after_parses_seconds() {
        let mut headers = HeaderMap::new();
        headers.insert(RETRY_AFTER, HeaderValue::from_static("12"));
        assert_eq!(parse_retry_after(&headers), Some(Duration::from_secs(12)));

        let empty = HeaderMap::new();
        assert_eq!(parse_retry_after(&empty), None);
    }

    #[tokio::test(start_paused = true)]
    async fn cache_returns_fresh_then_expires() {
        let cache = ResponseCache::new(Duration::from_secs(60));
        cache.put("k".to_string(), "v".to_string()).await;
        assert_eq!(cache.get("k").await.as_deref(), Some("v"));

        // Advance virtual time past the TTL; the entry must be gone.
        tokio::time::advance(Duration::from_secs(61)).await;
        assert_eq!(cache.get("k").await, None);
    }

    #[test]
    fn client_builds_with_a_token() {
        // A well-formed token yields a usable client; the secret never needs
        // to appear anywhere but the (sensitive-flagged) auth header.
        let client = FootballClient::with_token("test-token", ClientConfig::default());
        assert!(client.is_ok());
    }
}
