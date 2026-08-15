//! Package manager — M1 / B3: install one tangible file into a fixture rootfs.
//!
//! No network, no SAT solver yet. Host-only fixture trees.

use std::fs;
use std::path::Path;

use peritia_core::{Error, Result, RootfsPath, VERSION as CORE_VERSION};

pub fn engine_banner() -> String {
    format!("peritia-pkg 0.1.0 (core {CORE_VERSION})")
}

pub fn ping() -> Result<&'static str> {
    Ok("peritia-pkg ready")
}

/// Minimal package description for fixture installs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageSpec {
    pub name: String,
    pub version: String,
    /// Path inside the rootfs (e.g. `usr/bin/hello`).
    pub target_rel: String,
    /// File body to write.
    pub contents: String,
}

impl PackageSpec {
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        target_rel: impl Into<String>,
        contents: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            target_rel: target_rel.into(),
            contents: contents.into(),
        }
    }
}

/// Record of what landed in the rootfs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRecord {
    pub name: String,
    pub version: String,
    pub installed_path: std::path::PathBuf,
}

/// Install one package by writing its file under `rootfs`.
///
/// Creates parent directories as needed. Idempotent for identical contents;
/// refuses to overwrite a different existing file (safety for M1).
pub fn install_into(rootfs: &RootfsPath, pkg: &PackageSpec) -> Result<InstallRecord> {
    if pkg.name.trim().is_empty() {
        return Err(Error::package("package name is empty"));
    }
    if pkg.target_rel.trim().is_empty() {
        return Err(Error::package(format!(
            "package `{}` has empty target path",
            pkg.name
        )));
    }

    let dest = rootfs.join_inside(&pkg.target_rel);
    ensure_parent(&dest)?;

    if dest.exists() {
        let existing = fs::read_to_string(&dest).map_err(|e| {
            Error::io(format!("read existing {}: {e}", dest.display()))
        })?;
        if existing != pkg.contents {
            return Err(Error::package(format!(
                "refusing to overwrite {} (content differs)",
                dest.display()
            )));
        }
    } else {
        fs::write(&dest, &pkg.contents)
            .map_err(|e| Error::io(format!("write {}: {e}", dest.display())))?;
    }

    // Lightweight receipt so later milestones have somewhere to look.
    let receipt_dir = rootfs.join_inside("var/peritia/packages");
    fs::create_dir_all(&receipt_dir).map_err(|e| {
        Error::io(format!("create {}: {e}", receipt_dir.display()))
    })?;
    let receipt = receipt_dir.join(format!("{}-{}.pkg", pkg.name, pkg.version));
    let body = format!(
        "name={}\nversion={}\npath={}\n",
        pkg.name,
        pkg.version,
        pkg.target_rel
    );
    fs::write(&receipt, body)
        .map_err(|e| Error::io(format!("write receipt {}: {e}", receipt.display())))?;

    Ok(InstallRecord {
        name: pkg.name.clone(),
        version: pkg.version.clone(),
        installed_path: dest,
    })
}

fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| Error::io(format!("create {}: {e}", parent.display())))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use peritia_core::ErrorKind;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_fixture() -> RootfsPath {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("peritia-pkg-fixture-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        RootfsPath::new(&dir).unwrap()
    }

    #[test]
    fn banner_mentions_core() {
        assert!(engine_banner().contains("core"));
    }

    #[test]
    fn ping_ok() {
        assert_eq!(ping().unwrap(), "peritia-pkg ready");
    }

    #[test]
    fn install_writes_file_into_fixture_rootfs() {
        let root = unique_fixture();
        let pkg = PackageSpec::new("hello", "0.1.0", "usr/bin/hello", "#!/bin/sh\necho hi\n");

        let record = install_into(&root, &pkg).unwrap();
        assert!(record.installed_path.exists());
        assert_eq!(
            fs::read_to_string(&record.installed_path).unwrap(),
            pkg.contents
        );

        let receipt = root.join_inside("var/peritia/packages/hello-0.1.0.pkg");
        assert!(receipt.exists());
        let receipt_body = fs::read_to_string(receipt).unwrap();
        assert!(receipt_body.contains("name=hello"));
        assert!(receipt_body.contains("path=usr/bin/hello"));

        // cleanup
        let _ = fs::remove_dir_all(root.as_path());
    }

    #[test]
    fn install_is_idempotent_for_same_contents() {
        let root = unique_fixture();
        let pkg = PackageSpec::new("hello", "0.1.0", "usr/bin/hello", "same\n");
        install_into(&root, &pkg).unwrap();
        install_into(&root, &pkg).unwrap();
        let _ = fs::remove_dir_all(root.as_path());
    }

    #[test]
    fn install_refuses_content_clash() {
        let root = unique_fixture();
        let first = PackageSpec::new("hello", "0.1.0", "usr/bin/hello", "v1\n");
        let second = PackageSpec::new("hello", "0.1.0", "usr/bin/hello", "v2\n");
        install_into(&root, &first).unwrap();
        let err = install_into(&root, &second).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Package);
        let _ = fs::remove_dir_all(root.as_path());
    }

    #[test]
    fn install_rejects_empty_name() {
        let root = unique_fixture();
        let pkg = PackageSpec::new("", "0.1.0", "usr/bin/x", "x");
        let err = install_into(&root, &pkg).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Package);
        let _ = fs::remove_dir_all(root.as_path());
    }
}
