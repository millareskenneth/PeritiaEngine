//! Shared types for PeritiaOS backend engines.

#![forbid(unsafe_code)]

/// Crate version baked for smoke/health checks.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorMessage(pub String);

impl std::fmt::Display for ErrorMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for ErrorMessage {}
