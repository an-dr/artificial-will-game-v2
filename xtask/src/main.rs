//! Repository build orchestration, written as a normal Rust binary instead
//! of a shell script (AGENTS.md: no custom build scripts in this repo) --
//! run via `cargo xtask <command>` (aliased in `.cargo/config.toml`).
//!
//! `dist`: builds the game in release mode, then assembles a self-contained
//! `dist/` -- the executable with the `areas/` and `assets/` folders beside
//! it, which the game reads at run time, ready to copy anywhere and run.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The content folders the game reads beside its executable.
const CONTENT: [&str; 2] = ["areas", "assets"];

fn main() {
    let command = std::env::args().nth(1);
    let result = match command.as_deref() {
        Some("dist") | None => dist(),
        Some(other) => Err(format!("unknown xtask command: {other}")),
    };
    if let Err(err) = result {
        eprintln!("fatal: {err}");
        std::process::exit(1);
    }
}

fn repo_root() -> PathBuf {
    // xtask's own manifest dir is always `<repo_root>/xtask`.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has a parent directory")
        .to_path_buf()
}

fn run_in(dir: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    println!("==> {program} {} (in {})", args.join(" "), dir.display());
    let status = Command::new(program)
        .args(args)
        .current_dir(dir)
        .status()
        .map_err(|err| format!("failed to run {program}: {err}"))?;
    if !status.success() {
        return Err(format!("{program} {} failed", args.join(" ")));
    }
    Ok(())
}

/// Copies the folder `from` to `to`, recursively.
fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|err| format!("creating {}: {err}", to.display()))?;
    let entries =
        std::fs::read_dir(from).map_err(|err| format!("reading {}: {err}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("reading {}: {err}", from.display()))?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_tree(&source, &target)?;
        } else {
            std::fs::copy(&source, &target)
                .map_err(|err| format!("copying {}: {err}", source.display()))?;
        }
    }
    Ok(())
}

fn dist() -> Result<(), String> {
    let root = repo_root();
    run_in(&root, "cargo", &["build", "--release"])?;

    let dist_dir = root.join("dist");
    let _ = std::fs::remove_dir_all(&dist_dir);
    std::fs::create_dir_all(&dist_dir)
        .map_err(|err| format!("creating {}: {err}", dist_dir.display()))?;

    let exe_name = if cfg!(windows) {
        "artificial-will.exe"
    } else {
        "artificial-will"
    };
    let exe_src = root.join("target/release").join(exe_name);
    let exe_dst = dist_dir.join(exe_name);
    std::fs::copy(&exe_src, &exe_dst).map_err(|err| {
        format!(
            "copying {} to {}: {err}",
            exe_src.display(),
            exe_dst.display()
        )
    })?;
    for folder in CONTENT {
        copy_tree(&root.join(folder), &dist_dir.join(folder))?;
    }

    println!();
    println!("Distribution ready: {}", exe_dst.display());
    Ok(())
}

#[cfg(test)]
mod tests;
