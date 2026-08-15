//! Declarative environment engine stub.

use peritia_core::{Error, Result};

/// Placeholder parse entry — real YAML schema lands in B4.
pub fn parse_stub(_yaml: &str) -> Result<()> {
    Ok(())
}

/// Example of returning a typed config error (used by tests / later YAML work).
pub fn reject_empty(yaml: &str) -> Result<()> {
    if yaml.trim().is_empty() {
        return Err(Error::config("yaml is empty"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use peritia_core::ErrorKind;

    #[test]
    fn parse_stub_ok() {
        assert!(parse_stub("version: \"1\"").is_ok());
    }

    #[test]
    fn reject_empty_yaml() {
        let err = reject_empty("   ").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Config);
    }
}
