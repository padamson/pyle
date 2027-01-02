//! What a site's build script says about the build: which snapshot it is,
//! and the commit it is made from.
//!
//! In the `main` of a site's `build.rs`, with `pyle-build` in its
//! `[build-dependencies]`:
//!
//! ```no_run
//! pyle_build::emit();
//! ```
//!
//! and the site's code, which reads both and need not check either:
//!
//! ```ignore
//! let current: Snapshot = env!("SITE_VERSION").parse().expect("build.rs checked it");
//! let commit: Option<Commit> = env!("SITE_COMMIT").parse().ok(); // empty when there is none
//! ```

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use pyle_core::{Commit, ParseError, Snapshot};

const VERSION: &str = "SITE_VERSION";
const COMMIT: &str = "SITE_COMMIT";

/// Passes `SITE_VERSION` and `SITE_COMMIT` on to the site's code, each
/// checked, and has cargo run the build script again when either changes.
///
/// - `SITE_VERSION` is the snapshot: `dev`, or a release such as `0.1.0`.
///   Unset, it is `dev`.
/// - `SITE_COMMIT` is the commit, by its full name. Unset or empty, it is
///   the `HEAD` of the repository the site is committed in, and with none
///   (a copy outside git), the site's code finds it empty.
///
/// Cargo runs a build script that prints any `rerun-if` line, as this one
/// does, only for what those lines name, so a script that reads files of
/// its own prints theirs.
///
/// # Panics
///
/// When either is set to something else, which fails the build rather than
/// the page in a visitor's browser.
pub fn emit() {
    let lines = lines(|name| std::env::var_os(name), Path::new("."));
    for line in lines.unwrap_or_else(|err| panic!("{err}")) {
        println!("{line}");
    }
}

/// A variable set to something it cannot be.
#[derive(Debug, PartialEq, Eq)]
struct Error {
    variable: &'static str,
    cause: ParseError,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.variable, self.cause)
    }
}

/// What the build script prints for the site in `dir`, with `var` looking
/// up an environment variable.
fn lines(var: impl Fn(&str) -> Option<OsString>, dir: &Path) -> Result<Vec<String>, Error> {
    // One that is not UTF-8 is then an error below, not taken for unset.
    let var = |name| var(name).map(|value| value.to_string_lossy().into_owned());
    let error = |variable| move |cause| Error { variable, cause };

    let version: Snapshot = match var(VERSION) {
        Some(version) => version.parse().map_err(error(VERSION))?,
        None => Snapshot::Dev,
    };
    let mut watched = Vec::new();
    let commit = Commit::of_build(var(COMMIT).as_deref(), || {
        watched = head_files(dir);
        head(dir)
    })
    .map_err(error(COMMIT))?;
    // Always set: with no line for it, the compiler would read the build's
    // own environment.
    let commit = commit.map_or(String::new(), |commit| commit.to_string());

    let mut lines = vec![
        format!("cargo:rerun-if-env-changed={VERSION}"),
        format!("cargo:rerun-if-env-changed={COMMIT}"),
        format!("cargo:rustc-env={VERSION}={version}"),
        format!("cargo:rustc-env={COMMIT}={commit}"),
    ];
    lines.extend(
        watched
            .iter()
            .map(|path| format!("cargo:rerun-if-changed={}", path.display())),
    );
    Ok(lines)
}

/// The `HEAD` of the repository around `dir`, if that commit has the crate
/// in `dir`: git finds any repository around it, and one that only holds a
/// copy, or has not committed it yet, says nothing about it.
fn head(dir: &Path) -> Option<String> {
    git(dir, &["cat-file", "-e", "HEAD:./Cargo.toml"])?;
    git(dir, &["rev-parse", "HEAD"])
}

/// What a checkout or a commit changes: `HEAD`, and the branches, which are
/// loose in `refs/heads` (watched whole, since the branch's file may not
/// exist yet), packed in one file by `git gc`, or in a reftable. A
/// worktree's reftable holds its `HEAD`, and the repository's the branches.
/// One that does not exist is left out, since cargo would rerun the script
/// on every build for it.
fn head_files(dir: &Path) -> Vec<PathBuf> {
    let common = git(dir, &["rev-parse", "--git-common-dir"])
        .map(|common| Path::new(&common).join("reftable"));
    ["HEAD", "packed-refs", "refs/heads", "reftable"]
        .iter()
        .filter_map(|name| git(dir, &["rev-parse", "--git-path", name]))
        .map(PathBuf::from)
        .chain(common)
        .map(|path| dir.join(path))
        .filter(|path| path.exists())
        .collect()
}

/// What `git` prints for `args` in `dir`, trimmed, or `None` when it fails.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        // A commit hook, say, can name another repository in these, which git
        // would take over the one around `dir`.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests;
