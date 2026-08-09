//! Package manager stub — M1+ implementation lives here.

use peritia_core::VERSION as CORE_VERSION;

pub fn engine_banner() -> String {
    format!("peritia-pkg 0.1.0 (core {CORE_VERSION})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_mentions_core() {
        assert!(engine_banner().contains("core"));
    }
}
