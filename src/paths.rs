//! Where the game's content is: `areas/` and `assets/` next to the exe in a
//! shipped build (`cargo xtask dist`), and the repository's own folders in
//! a dev build run from `target/`. Saves need no equivalent:
//! `bones_kernel::Kernel` resolves its relative saves folder against the
//! exe's directory itself.

use std::path::{Path, PathBuf};

/// The two content folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    pub areas: PathBuf,
    pub assets: PathBuf,
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .expect("running executable has a parent directory")
}

/// This build's content folders.
pub fn content() -> Content {
    resolve(&exe_dir(), Path::new(env!("CARGO_MANIFEST_DIR")))
}

/// A shipped build has `areas/` beside the exe; anything else is the dev
/// tree, whose content lives at the repository root.
fn resolve(exe_dir: &Path, repository: &Path) -> Content {
    let root = if exe_dir.join("areas").is_dir() {
        exe_dir
    } else {
        repository
    };
    Content {
        areas: root.join("areas"),
        assets: root.join("assets"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shipped_build_reads_beside_the_exe_and_a_dev_build_the_repository() {
        let shipped = tempfile_dir("shipped");
        std::fs::create_dir_all(shipped.join("areas")).unwrap();
        let repository = Path::new("/repo");
        assert_eq!(resolve(&shipped, repository).areas, shipped.join("areas"));
        assert_eq!(resolve(&shipped, repository).assets, shipped.join("assets"));
        let dev = tempfile_dir("dev");
        assert_eq!(resolve(&dev, repository).areas, repository.join("areas"));
        let _ = std::fs::remove_dir_all(shipped);
        let _ = std::fs::remove_dir_all(dev);
    }

    fn tempfile_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "artificial-will-paths-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
