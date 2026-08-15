//! Package manager stub — M1+ implementation lives here.

use peritia_core::{Result, VERSION as CORE_VERSION};

pub fn engine_banner() -> String {
    format!("peritia-pkg 0.1.0 (core {CORE_VERSION})")
}

/// Placeholder so callers start on `Result` from day one.
pub fn ping() -> Result<&'static str> {
    Ok("peritia-pkg ready")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_mentions_core() {
        assert!(engine_banner().contains("core"));
    }

    #[test]
    fn ping_ok() {
        assert_eq!(ping().unwrap(), "peritia-pkg ready");
    }
}
