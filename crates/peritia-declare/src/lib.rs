//! Declarative `.peritia.yaml` engine — M1 / B4: minimal parse.
//!
//! Required: `version` (string).  
//! One extra key for now: `project` (string). More fields land in later milestones.

use peritia_core::{Error, Result};
use serde::Deserialize;

/// Parsed subset of `.peritia.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Manifest {
    /// Schema / format version (required).
    pub version: String,
    /// Optional project name (the “one key” beyond version for B4).
    #[serde(default)]
    pub project: Option<String>,
}

impl Manifest {
    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn project(&self) -> Option<&str> {
        self.project.as_deref()
    }
}

/// Parse YAML text into a [`Manifest`].
pub fn parse(yaml: &str) -> Result<Manifest> {
    let trimmed = yaml.trim();
    if trimmed.is_empty() {
        return Err(Error::config("yaml is empty"));
    }

    let value: serde_yaml::Value = serde_yaml::from_str(trimmed)
        .map_err(|e| Error::config(format!("invalid yaml: {e}")))?;

    if !value.is_mapping() {
        return Err(Error::config("root of .peritia.yaml must be a mapping"));
    }

    let manifest: Manifest = serde_yaml::from_value(value)
        .map_err(|e| Error::config(format!("invalid manifest: {e}")))?;

    if manifest.version.trim().is_empty() {
        return Err(Error::config("version must be a non-empty string"));
    }

    if let Some(name) = &manifest.project {
        if name.trim().is_empty() {
            return Err(Error::config("project must be a non-empty string when set"));
        }
    }

    Ok(manifest)
}

/// Load and parse a `.peritia.yaml` file from disk.
pub fn parse_file(path: impl AsRef<std::path::Path>) -> Result<Manifest> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .map_err(|e| Error::io(format!("read {}: {e}", path.display())))?;
    parse(&text)
}

/// Kept for early callers; prefer [`parse`].
pub fn parse_stub(yaml: &str) -> Result<()> {
    parse(yaml).map(|_| ())
}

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
    fn parse_version_and_project() {
        let m = parse(
            r#"
version: "1.0"
project: demo-app
"#,
        )
        .unwrap();
        assert_eq!(m.version(), "1.0");
        assert_eq!(m.project(), Some("demo-app"));
    }

    #[test]
    fn parse_version_only() {
        let m = parse("version: \"1.0\"\n").unwrap();
        assert_eq!(m.version(), "1.0");
        assert!(m.project().is_none());
    }

    #[test]
    fn reject_empty_yaml() {
        let err = parse("   ").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Config);
    }

    #[test]
    fn reject_missing_version() {
        let err = parse("project: only\n").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Config);
        assert!(err.message().contains("version") || err.message().contains("invalid"));
    }

    #[test]
    fn reject_empty_version_string() {
        let err = parse("version: \"\"\n").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Config);
    }

    #[test]
    fn reject_empty_project_string() {
        let err = parse("version: \"1\"\nproject: \"\"\n").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Config);
    }

    #[test]
    fn reject_non_mapping_root() {
        let err = parse("- just\n- a\n- list\n").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Config);
    }

    #[test]
    fn reject_garbage_yaml() {
        let err = parse("version: [unterminated").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Config);
    }

    #[test]
    fn parse_file_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "peritia-declare-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(".peritia.yaml");
        std::fs::write(&path, "version: \"1.0\"\nproject: from-file\n").unwrap();
        let m = parse_file(&path).unwrap();
        assert_eq!(m.project(), Some("from-file"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_stub_ok() {
        assert!(parse_stub("version: \"1\"").is_ok());
    }
}
