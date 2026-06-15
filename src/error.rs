//! Error types and their mapping onto MCP protocol errors.
//!
//! The whole server funnels failures through [`AppError`]. At the tool boundary
//! we convert it into an `rmcp` [`McpError`] so the calling model receives a
//! clean, categorized error instead of an opaque internal failure.

use rmcp::ErrorData as McpError;

/// Every fallible operation in the server returns this error.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// The `FOOTBALL_DATA_API_TOKEN` environment variable was not set.
    #[error("FOOTBALL_DATA_API_TOKEN is not set; export your football-data.org API token before starting the server")]
    MissingToken,

    /// User-supplied tool input failed validation. Maps to `invalid_params`.
    #[error("invalid input: {0}")]
    Validation(String),

    /// The upstream API answered with a non-success status after retries.
    #[error("football-data.org API error (HTTP {status}): {message}")]
    Api { status: u16, message: String },

    /// We exhausted our retry budget while being rate limited (HTTP 429).
    #[error("rate limited by football-data.org after {attempts} attempt(s); try again shortly")]
    RateLimited { attempts: u32 },

    /// Network/transport-level failure from reqwest (timeout, DNS, TLS, ...).
    #[error("network error talking to football-data.org: {0}")]
    Transport(#[from] reqwest::Error),

    /// The response body could not be parsed into our model types.
    #[error("failed to parse football-data.org response: {0}")]
    Parse(#[from] serde_json::Error),
}

impl AppError {
    /// Convenience constructor for validation failures.
    pub fn validation(msg: impl Into<String>) -> Self {
        AppError::Validation(msg.into())
    }
}

/// Translate an internal error into the MCP error the client will see.
///
/// The mapping is deliberate: anything the caller can fix (bad arguments, a
/// missing resource) becomes `invalid_params`, while genuine server/upstream
/// faults become `internal_error`. This keeps the model from "retrying" things
/// that will never succeed.
impl From<AppError> for McpError {
    fn from(err: AppError) -> Self {
        match err {
            AppError::Validation(msg) => McpError::invalid_params(msg, None),
            AppError::MissingToken => McpError::internal_error(err.to_string(), None),
            AppError::Api { status: 404, .. } => McpError::invalid_params(err.to_string(), None),
            AppError::Api { status, .. } if (400..500).contains(&status) => {
                McpError::invalid_params(err.to_string(), None)
            }
            AppError::Api { .. } => McpError::internal_error(err.to_string(), None),
            AppError::RateLimited { .. } => McpError::internal_error(err.to_string(), None),
            AppError::Transport(_) => McpError::internal_error(err.to_string(), None),
            AppError::Parse(_) => McpError::internal_error(err.to_string(), None),
        }
    }
}

/// Crate-wide result alias.
pub type Result<T> = std::result::Result<T, AppError>;
