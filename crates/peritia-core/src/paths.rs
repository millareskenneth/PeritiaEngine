//! Agreed path contracts for M1 (B2).

use std::path::{Path, PathBuf};

/// Default relative path for the M1 disk image artifact (site smoke / builders).
pub const DEFAULT_M1_IMAGE_REL: &str = "dist/os/peritia-m1.img";

/// Default relative path for the host fixture rootfs used in engine tests.
pub const DEFAULT_FIXTURE_ROOT_REL: &str = "tmp/fixture-root";

/// Resolve `PERITIA_IMAGE_PATH` or fall back to `DEFAULT_M1_IMAGE_REL` under `base`.
pub fn default_m1_image_path(base: impl AsRef<Path>) -> PathBuf {
    if let Ok(override_path) = std::env::var("PERITIA_IMAGE_PATH") {
        if !override_path.is_empty() {
            return PathBuf::from(override_path);
        }
    }
    base.as_ref().join(DEFAULT_M1_IMAGE_REL)
}

/// Fixture rootfs directory under a checkout (`base` / `tmp/fixture-root`).
pub fn default_fixture_root(base: impl AsRef<Path>) -> PathBuf {
    base.as_ref().join(DEFAULT_FIXTURE_ROOT_REL)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_rel_constant() {
        assert_eq!(DEFAULT_M1_IMAGE_REL, "dist/os/peritia-m1.img");
    }

    #[test]
    fn fixture_under_base() {
        assert_eq!(
            default_fixture_root("/work/PeritiaEngine"),
            PathBuf::from("/work/PeritiaEngine/tmp/fixture-root")
        );
    }

    #[test]
    fn image_override_from_env() {
        std::env::set_var("PERITIA_IMAGE_PATH", "/tmp/custom.img");
        let path = default_m1_image_path("/work");
        std::env::remove_var("PERITIA_IMAGE_PATH");
        assert_eq!(path, PathBuf::from("/tmp/custom.img"));
    }
}
