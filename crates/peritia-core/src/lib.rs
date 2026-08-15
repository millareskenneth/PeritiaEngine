//! Shared types for PeritiaOS backend engines.
//!
//! M1 / B1: errors, `Result` alias, and rootfs path helpers used by
//! `peritia-pkg` and `peritia-declare` on the host (fixture trees, no image required).

#![forbid(unsafe_code)]

mod paths;

pub use paths::{
    DEFAULT_FIXTURE_ROOT_REL, DEFAULT_M1_IMAGE_REL, default_fixture_root, default_m1_image_path,
};

use std::fmt;
use std::path::{Path, PathBuf};

/// Crate version baked for smoke/health checks.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Convenience alias for engine fallible work.
pub type Result<T> = std::result::Result<T, Error>;

/// Structured error for engines (not a grab-bag string forever).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    message: String,
}

/// Coarse error categories so callers can branch without parsing text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// Path / filesystem problems.
    Io,
    /// Bad or incomplete config (e.g. YAML).
    Config,
    /// Package install / resolve problems.
    Package,
    /// Catch-all for early milestones.
    Other,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn io(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Io, message)
    }

    pub fn config(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Config, message)
    }

    pub fn package(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Package, message)
    }

    pub fn other(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Other, message)
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self.kind {
            ErrorKind::Io => "io",
            ErrorKind::Config => "config",
            ErrorKind::Package => "package",
            ErrorKind::Other => "error",
        };
        write!(f, "{label}: {}", self.message)
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::io(value.to_string())
    }
}

/// Absolute path treated as a rootfs root (host fixture or real chroot).
///
/// Does not require the path to exist yet — existence checks belong to callers
/// that create or install into the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootfsPath {
    path: PathBuf,
}

impl RootfsPath {
    /// Build from any path; rejects empty input. Relative paths are resolved
    /// against the process current directory.
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let raw = path.as_ref();
        if raw.as_os_str().is_empty() {
            return Err(Error::io("rootfs path is empty"));
        }

        let absolute = if raw.is_absolute() {
            raw.to_path_buf()
        } else {
            std::env::current_dir()?.join(raw)
        };

        Ok(Self {
            path: normalize_path(&absolute),
        })
    }

    pub fn as_path(&self) -> &Path {
        &self.path
    }

    pub fn into_path_buf(self) -> PathBuf {
        self.path
    }

    /// Join a path *inside* the rootfs. Absolute `relative` segments are treated
    /// as rooted at this rootfs (leading `/` stripped), so installs cannot escape.
    pub fn join_inside(&self, relative: impl AsRef<Path>) -> PathBuf {
        let rel = relative.as_ref();
        let stripped = rel.strip_prefix("/").unwrap_or(rel);
        normalize_path(&self.path.join(stripped))
    }
}

impl AsRef<Path> for RootfsPath {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl fmt::Display for RootfsPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.path.display())
    }
}

/// Collapse `.` and `..` without touching the filesystem (lexical only).
fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display_includes_kind() {
        let err = Error::config("missing version field");
        assert_eq!(err.kind(), ErrorKind::Config);
        assert_eq!(err.to_string(), "config: missing version field");
    }

    #[test]
    fn error_from_io() {
        let err = Error::from(std::io::Error::other("disk full"));
        assert_eq!(err.kind(), ErrorKind::Io);
        assert!(err.message().contains("disk full"));
    }

    #[test]
    fn rootfs_rejects_empty() {
        let err = RootfsPath::new("").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Io);
    }

    #[test]
    fn rootfs_absolute_passthrough() {
        let root = RootfsPath::new("/tmp/peritia-fixture").unwrap();
        assert_eq!(root.as_path(), Path::new("/tmp/peritia-fixture"));
    }

    #[test]
    fn join_inside_strips_leading_slash() {
        let root = RootfsPath::new("/tmp/peritia-fixture").unwrap();
        assert_eq!(
            root.join_inside("/usr/bin/hello"),
            PathBuf::from("/tmp/peritia-fixture/usr/bin/hello")
        );
        assert_eq!(
            root.join_inside("etc/hostname"),
            PathBuf::from("/tmp/peritia-fixture/etc/hostname")
        );
    }

    #[test]
    fn join_inside_normalizes_dotdot_within_tree() {
        let root = RootfsPath::new("/tmp/peritia-fixture").unwrap();
        // Lexical normalize: stays under the joined path components we push.
        let joined = root.join_inside("usr/bin/../lib/pkg");
        assert_eq!(joined, PathBuf::from("/tmp/peritia-fixture/usr/lib/pkg"));
    }

    #[test]
    fn version_is_nonempty() {
        assert!(!VERSION.is_empty());
    }
}
