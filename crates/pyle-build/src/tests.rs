use std::fs;
use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;

use super::*;

const SHA: &str = "39daf445b0f5c2e1a7d3c9b8e6f4a2d1c0b9e8f7";

/// A folder outside any repository, with a site's crate in `crates/site`.
struct Site {
    tmp: TempDir,
    /// The checkout the site is in, from `tmp`.
    checkout: &'static str,
}

impl Site {
    fn outside_git() -> Self {
        let site = Self {
            tmp: TempDir::new().unwrap(),
            checkout: ".",
        };
        fs::create_dir_all(site.dir()).unwrap();
        fs::write(site.dir().join("Cargo.toml"), "[package]").unwrap();
        site
    }

    /// In a repository whose one commit does not have the site.
    fn untracked() -> Self {
        let site = Self::outside_git();
        site.git(&["init", "--quiet"]);
        site.git(&["commit", "--quiet", "--allow-empty", "-m", "first"]);
        site
    }

    /// In a repository that has committed it.
    fn committed() -> Self {
        let site = Self::untracked();
        site.git(&["add", "crates/site/Cargo.toml"]);
        site.git(&["commit", "--quiet", "-m", "site"]);
        site
    }

    fn dir(&self) -> PathBuf {
        self.tmp.path().join(self.checkout).join("crates/site")
    }

    fn in_worktree(self, checkout: &'static str) -> Self {
        Self { checkout, ..self }
    }

    /// What git prints in the repository, with none of the machine's own
    /// config, nor the repository a commit hook names.
    #[track_caller]
    fn git(&self, args: &[&str]) -> String {
        let mut command = Command::new("git");
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("GIT_") {
                command.env_remove(name);
            }
        }
        let out = command
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(args)
            .current_dir(self.tmp.path())
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// The lines for this site with `set` in the environment.
    fn lines(&self, set: &[(&str, &str)]) -> Result<Vec<String>, Error> {
        lines(
            |name| {
                let (_, value) = set.iter().find(|(key, _)| *key == name)?;
                Some(OsString::from(value))
            },
            &self.dir(),
        )
    }

    /// What the site's code finds `variable` set to.
    fn passed_on(&self, variable: &str, set: &[(&str, &str)]) -> Option<String> {
        let start = format!("cargo:rustc-env={variable}=");
        self.lines(set)
            .unwrap()
            .iter()
            .find_map(|line| line.strip_prefix(&start).map(String::from))
    }

    /// The files and folders in `.git` that cargo watches.
    fn watched(&self, set: &[(&str, &str)]) -> Vec<String> {
        let git = self.tmp.path().join(".git").canonicalize().unwrap();
        self.lines(set)
            .unwrap()
            .iter()
            .filter_map(|line| line.strip_prefix("cargo:rerun-if-changed="))
            .map(|path| {
                let path = Path::new(path).canonicalize().expect(path);
                let path = path.strip_prefix(&git).unwrap().to_str().unwrap();
                path.replace('\\', "/")
            })
            .collect()
    }
}

#[test]
fn a_build_with_no_version_is_dev() {
    let site = Site::outside_git();
    assert_eq!(site.passed_on("SITE_VERSION", &[]).as_deref(), Some("dev"));
}

#[test]
fn a_release_s_version_is_passed_on() {
    let site = Site::outside_git();
    let version = site.passed_on("SITE_VERSION", &[("SITE_VERSION", "0.10.0")]);
    assert_eq!(version.as_deref(), Some("0.10.0"));
}

#[test]
fn a_version_that_is_not_a_snapshot_is_an_error() {
    assert_eq!(
        Site::outside_git().lines(&[("SITE_VERSION", "v0.1.0")]),
        Err(Error {
            variable: "SITE_VERSION",
            cause: ParseError::NotASnapshot("v0.1.0".to_string()),
        })
    );
}

/// An empty one is a workflow's mistake (a step output misspelled), which
/// would otherwise deploy a release's page as `dev`'s.
#[test]
fn an_empty_version_is_an_error() {
    assert_eq!(
        Site::outside_git().lines(&[("SITE_VERSION", "")]),
        Err(Error {
            variable: "SITE_VERSION",
            cause: ParseError::NotASnapshot(String::new()),
        })
    );
}

#[test]
fn a_commit_that_is_set_is_passed_on_over_head() {
    let site = Site::committed();
    let commit = site.passed_on("SITE_COMMIT", &[("SITE_COMMIT", SHA)]);
    assert_eq!(commit.as_deref(), Some(SHA));
}

#[test]
fn a_commit_that_is_not_a_full_name_is_an_error() {
    assert_eq!(
        Site::outside_git().lines(&[("SITE_COMMIT", "39daf44")]),
        Err(Error {
            variable: "SITE_COMMIT",
            cause: ParseError::NotACommit("39daf44".to_string()),
        })
    );
}

#[test]
fn a_build_with_no_commit_is_made_from_head() {
    let site = Site::committed();
    let head = site.git(&["rev-parse", "HEAD"]);
    assert_eq!(site.passed_on("SITE_COMMIT", &[]), Some(head));
}

#[test]
fn an_empty_commit_is_as_good_as_unset() {
    let site = Site::committed();
    let head = site.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        site.passed_on("SITE_COMMIT", &[("SITE_COMMIT", "")]),
        Some(head)
    );
}

/// Passed on as empty, not left out: the compiler would then read the
/// build's own environment, where it can be set and empty.
#[test]
fn a_site_outside_git_has_an_empty_commit() {
    let commit = Site::outside_git().passed_on("SITE_COMMIT", &[("SITE_COMMIT", "")]);
    assert_eq!(commit.as_deref(), Some(""));
}

/// A copy of the site's source unpacked inside some other repository, whose
/// `HEAD` says nothing about it.
#[test]
fn a_site_its_repository_does_not_track_has_an_empty_commit() {
    let commit = Site::untracked().passed_on("SITE_COMMIT", &[]);
    assert_eq!(commit.as_deref(), Some(""));
}

/// `HEAD` is then the commit before the site's first.
#[test]
fn a_site_staged_and_not_committed_has_an_empty_commit() {
    let site = Site::untracked();
    site.git(&["add", "crates/site/Cargo.toml"]);
    let commit = site.passed_on("SITE_COMMIT", &[]);
    assert_eq!(commit.as_deref(), Some(""));
}

/// A commit hook runs with some of these set, and git takes what they name
/// over the repository around the site. Runs the test above it names again,
/// in a process with each one set.
#[test]
fn a_repository_named_in_the_environment_is_not_taken_for_the_site_s() {
    let other = Site::untracked();
    for (variable, path) in [
        ("GIT_DIR", ".git"),
        ("GIT_WORK_TREE", "."),
        ("GIT_COMMON_DIR", ".git"),
        ("GIT_OBJECT_DIRECTORY", ".git/objects"),
    ] {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::a_build_with_no_commit_is_made_from_head"])
            .env(variable, other.tmp.path().join(path))
            .output()
            .unwrap();
        let report = String::from_utf8_lossy(&out.stdout);
        assert!(report.contains("1 passed"), "{variable}: {report}");
    }
}

#[test]
fn a_change_to_either_variable_reruns_the_script() {
    let lines = Site::outside_git().lines(&[]).unwrap();
    let watched: Vec<_> = lines
        .iter()
        .filter_map(|line| line.strip_prefix("cargo:rerun-if-env-changed="))
        .collect();
    assert_eq!(watched, ["SITE_VERSION", "SITE_COMMIT"]);
}

#[test]
fn a_checkout_or_a_commit_reruns_the_script() {
    assert_eq!(Site::committed().watched(&[]), ["HEAD", "refs/heads"]);
}

/// `git gc` packs the branches, and a commit may then move only this file.
#[test]
fn packed_branches_are_watched_too() {
    let site = Site::committed();
    site.git(&["pack-refs", "--all"]);
    assert_eq!(site.watched(&[]), ["HEAD", "packed-refs", "refs/heads"]);
}

/// The other way git stores branches, one folder for them and `HEAD`.
#[test]
fn a_reftable_s_folder_is_watched() {
    let site = Site::outside_git();
    site.git(&["init", "--quiet", "--ref-format=reftable"]);
    let watched = site.watched(&[]);
    assert!(watched.contains(&"reftable".to_string()), "{watched:?}");
}

/// `HEAD` is the worktree's own, and the branches are the repository's.
#[test]
fn a_worktree_watches_its_head_and_the_repository_s_branches() {
    for (format, expected) in [
        ("files", ["refs/heads", "worktrees/linked/HEAD"]),
        ("reftable", ["reftable", "worktrees/linked/reftable"]),
    ] {
        let site = Site::outside_git();
        site.git(&["init", "--quiet", &format!("--ref-format={format}")]);
        site.git(&["add", "crates/site/Cargo.toml"]);
        site.git(&["commit", "--quiet", "-m", "site"]);
        site.git(&["worktree", "add", "--quiet", "linked"]);
        let watched = site.in_worktree("linked").watched(&[]);
        for path in expected {
            assert!(watched.contains(&path.to_string()), "{path}: {watched:?}");
        }
    }
}

#[test]
fn a_build_told_its_commit_does_not_watch_for_another() {
    let site = Site::committed();
    assert_eq!(site.watched(&[("SITE_COMMIT", SHA)]), [""; 0]);
}

/// So that the site's first commit gives it one.
#[test]
fn a_site_not_committed_yet_watches_for_the_commit() {
    assert_eq!(Site::untracked().watched(&[]), ["HEAD", "refs/heads"]);
}

#[test]
fn an_error_names_the_variable_and_its_value() {
    let err = Site::outside_git()
        .lines(&[("SITE_VERSION", "v0.1.0")])
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("SITE_VERSION: `v0.1.0`"), "{err}");
}
