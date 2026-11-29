//! `deploy/deploy.sh`, the step the composite action in `deploy/` runs,
//! against a bare repository standing in for a site's `origin`.

// The script is bash and the action runs it on Linux runners. On Windows,
// `bash` on the PATH can be WSL's, which cannot read these paths.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

/// A site's repository with one commit on `main`, its bare `origin`, and a
/// build to deploy.
struct Site {
    tmp: TempDir,
    origin: PathBuf,
    repo: PathBuf,
    build: PathBuf,
}

impl Site {
    fn new() -> Self {
        let tmp = TempDir::new().unwrap();
        let (origin, repo, build) = (
            tmp.path().join("origin.git"),
            tmp.path().join("repo"),
            tmp.path().join("dist"),
        );
        ok(git(tmp.path())
            .args(["init", "--bare", "-b", "main"])
            .arg(&origin));
        ok(git(tmp.path()).arg("clone").arg(&origin).arg(&repo));
        fs::write(repo.join("Cargo.toml"), "source").unwrap();
        ok(git(&repo).args(["add", "Cargo.toml"]));
        ok(git(&repo).args(["commit", "-m", "source"]));
        ok(git(&repo).args(["push", "origin", "main"]));
        fs::create_dir(&build).unwrap();
        fs::write(build.join("index.html"), "page").unwrap();
        Self {
            tmp,
            origin,
            repo,
            build,
        }
    }

    fn deploy(&self, snapshot: &str) -> Output {
        self.deploy_command(snapshot).output().unwrap()
    }

    /// The script, run from the site's checkout as the action runs it.
    fn deploy_command(&self, snapshot: &str) -> Command {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../deploy/deploy.sh");
        let mut command = Command::new("bash");
        isolated(command.arg(script))
            .current_dir(&self.repo)
            .env("PYLE", env!("CARGO_BIN_EXE_pyle"))
            .env("PYLE_BUILD", &self.build)
            .env("PYLE_SNAPSHOT", snapshot)
            .env("PYLE_PREFIX", "/site")
            .env("PYLE_TITLE", "site")
            .env("PYLE_BRANCH", "gh-pages")
            .env("GIT_AUTHOR_NAME", "test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com");
        command
    }

    /// Makes `origin` refuse every push, and returns the file each refusal
    /// adds a line to.
    fn refuse_every_push(&self) -> PathBuf {
        let refusals = self.tmp.path().join("refusals");
        self.hook(&format!(
            "#!/bin/sh\necho refused >> '{}'\nexit 1\n",
            refusals.display()
        ));
        refusals
    }

    fn hook(&self, script: &str) {
        let hook = self.origin.join("hooks/pre-receive");
        fs::write(&hook, script).unwrap();
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The site's checkout as `git` lists it: its local branches, and its
    /// worktrees.
    fn checkout_state(&self) -> String {
        stdout(git(&self.repo).args(["for-each-ref", "--format=%(refname)", "refs/heads"]))
            + &stdout(git(&self.repo).args(["worktree", "list", "--porcelain"]))
    }

    /// Makes the next push to `origin` lose a race: just before it lands,
    /// another deploy pushes `rival.txt` to `gh-pages`, on top of the branch
    /// as it is now, or as a new branch.
    fn lose_the_next_push(&self) {
        let rival = self.tmp.path().join("rival");
        ok(git(self.tmp.path())
            .arg("clone")
            .arg(&self.origin)
            .arg(&rival));
        if self.has_branch() {
            ok(git(&rival).args(["checkout", "gh-pages"]));
        } else {
            ok(git(&rival).args(["checkout", "--orphan", "gh-pages"]));
            ok(git(&rival).args(["rm", "-rqf", "."]));
        }
        fs::write(rival.join("rival.txt"), "rival").unwrap();
        ok(git(&rival).args(["add", "rival.txt"]));
        ok(git(&rival).args(["commit", "-m", "rival"]));
        // receive-pack runs pre-receive before it locks the ref, so the
        // rival's push lands first and the one being received is refused.
        // The hook runs again for the rival's push, and the mark lets it
        // through.
        let mark = self.tmp.path().join("raced");
        self.hook(&format!(
            "#!/bin/sh\n\
             [ -e '{mark}' ] && exit 0\n\
             touch '{mark}'\n\
             unset GIT_DIR GIT_QUARANTINE_PATH GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES\n\
             git -C '{rival}' push -q origin HEAD:refs/heads/gh-pages\n",
            mark = mark.display(),
            rival = rival.display(),
        ));
    }

    /// The file at `path` on `origin`'s `gh-pages`, if there is one.
    fn deployed(&self, path: &str) -> Option<String> {
        let out = git(&self.origin)
            .args(["show", &format!("gh-pages:{path}")])
            .output()
            .unwrap();
        out.status
            .success()
            .then(|| String::from_utf8(out.stdout).unwrap())
    }

    /// Every file on `origin`'s `gh-pages`, in git's tree order.
    fn deployed_files(&self) -> Vec<String> {
        stdout(git(&self.origin).args(["ls-tree", "-r", "--name-only", "gh-pages"]))
            .lines()
            .map(String::from)
            .collect()
    }

    fn deploys(&self) -> usize {
        stdout(git(&self.origin).args(["rev-list", "--count", "gh-pages"]))
            .trim()
            .parse()
            .unwrap()
    }

    fn has_branch(&self) -> bool {
        git(&self.origin)
            .args(["rev-parse", "--verify", "--quiet", "refs/heads/gh-pages"])
            .status()
            .unwrap()
            .success()
    }
}

/// git in `dir`, with an identity and none of the machine's own config (a
/// signing key, a default branch, hooks).
fn git(dir: &Path) -> Command {
    let mut command = Command::new("git");
    isolated(&mut command).current_dir(dir).args([
        "-c",
        "user.name=test",
        "-c",
        "user.email=test@example.com",
    ]);
    command
}

/// Leaves out the `GIT_*` variables of the process running the tests (a
/// pre-commit hook's `GIT_INDEX_FILE` would send these commands to pyle's
/// own index), and `EMAIL`, which git would take for an identity the
/// script did not set.
fn isolated(command: &mut Command) -> &mut Command {
    for (name, _) in std::env::vars_os() {
        let name_str = name.to_string_lossy();
        if name_str.starts_with("GIT_") || name_str == "EMAIL" {
            command.env_remove(name);
        }
    }
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
}

fn report(out: &Output) -> String {
    format!(
        "status {}\nstdout:\n{}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Runs the command, asserts that it succeeded, and returns its output.
#[track_caller]
fn ok(command: &mut Command) -> Output {
    let out = command.output().unwrap();
    assert!(out.status.success(), "{:?}\n{}", command, report(&out));
    out
}

/// Runs the command, asserts that it succeeded, and returns what it
/// printed.
#[track_caller]
fn stdout(command: &mut Command) -> String {
    String::from_utf8(ok(command).stdout).unwrap()
}

#[track_caller]
fn succeeded(out: Output) {
    assert!(out.status.success(), "{}", report(&out));
}

#[test]
fn a_first_deploy_puts_the_build_on_a_new_branch() {
    let site = Site::new();
    succeeded(site.deploy("dev"));
    assert_eq!(site.deployed("dev/index.html").as_deref(), Some("page"));
}

#[test]
fn a_new_branch_holds_the_site_and_nothing_of_the_source() {
    let site = Site::new();
    succeeded(site.deploy("dev"));
    assert_eq!(
        site.deployed_files(),
        [".nojekyll", "dev/index.html", "index.html", "versions.json"]
    );
}

#[test]
fn a_deploy_keeps_the_snapshots_already_on_the_branch() {
    let site = Site::new();
    succeeded(site.deploy("0.1.0"));
    succeeded(site.deploy("dev"));
    assert_eq!(site.deployed("v0.1.0/index.html").as_deref(), Some("page"));
}

#[test]
fn a_deploy_replaces_the_snapshot_on_the_branch() {
    let site = Site::new();
    succeeded(site.deploy("dev"));
    fs::write(site.build.join("index.html"), "page 2").unwrap();
    succeeded(site.deploy("dev"));
    assert_eq!(site.deployed("dev/index.html").as_deref(), Some("page 2"));
}

#[test]
fn deploying_the_same_build_again_adds_no_commit() {
    let site = Site::new();
    succeeded(site.deploy("dev"));
    succeeded(site.deploy("dev"));
    assert_eq!(site.deploys(), 1);
}

#[test]
fn a_snapshot_pyle_refuses_fails_the_deploy_with_pyle_s_status() {
    let site = Site::new();
    let out = site.deploy("v0.1.0");
    assert_eq!(out.status.code(), Some(2), "{}", report(&out));
}

#[test]
fn an_empty_title_pushes_nothing() {
    let site = Site::new();
    let out = site
        .deploy_command("dev")
        .env("PYLE_TITLE", "")
        .output()
        .unwrap();
    assert!(!site.has_branch(), "{}", report(&out));
}

#[test]
fn a_new_branch_starts_with_no_history() {
    let site = Site::new();
    succeeded(site.deploy("dev"));
    assert_eq!(site.deploys(), 1);
}

#[test]
fn a_deploy_leaves_the_checkout_s_branches_and_worktrees_as_they_were() {
    let site = Site::new();
    let before = site.checkout_state();
    succeeded(site.deploy("dev"));
    succeeded(site.deploy("0.1.0"));
    assert_eq!(site.checkout_state(), before);
}

#[test]
fn a_branch_that_refuses_every_push_is_tried_three_times() {
    let site = Site::new();
    let refusals = site.refuse_every_push();
    let out = site.deploy("dev");
    assert_eq!(
        fs::read_to_string(&refusals)
            .unwrap_or_default()
            .lines()
            .count(),
        3,
        "{}",
        report(&out)
    );
}

#[test]
fn a_branch_that_refuses_every_push_fails_the_deploy() {
    let site = Site::new();
    site.refuse_every_push();
    let out = site.deploy("dev");
    assert_eq!(out.status.code(), Some(1), "{}", report(&out));
}

#[test]
fn a_refused_deploy_pushes_nothing() {
    let site = Site::new();
    let out = site.deploy("v0.1.0");
    assert!(!site.has_branch(), "{}", report(&out));
}

#[test]
fn an_origin_that_cannot_be_read_fails_the_deploy_with_git_s_status() {
    let site = Site::new();
    fs::remove_dir_all(&site.origin).unwrap();
    let out = site.deploy("dev");
    assert_eq!(out.status.code(), Some(128), "{}", report(&out));
}

#[test]
fn a_deploy_that_loses_a_race_lands_on_top_of_the_winner() {
    let site = Site::new();
    succeeded(site.deploy("dev"));
    site.lose_the_next_push();
    succeeded(site.deploy("0.1.0"));
    assert_eq!(
        site.deployed_files(),
        [
            ".nojekyll",
            "dev/index.html",
            "index.html",
            "rival.txt",
            "v0.1.0/index.html",
            "versions.json"
        ]
    );
}

#[test]
fn a_first_deploy_that_loses_a_race_lands_on_top_of_the_winner() {
    let site = Site::new();
    site.lose_the_next_push();
    succeeded(site.deploy("dev"));
    assert_eq!(
        site.deployed_files(),
        [
            ".nojekyll",
            "dev/index.html",
            "index.html",
            "rival.txt",
            "versions.json"
        ]
    );
}
