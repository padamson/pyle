//! Passes `SITE_VERSION` (the snapshot this build is: `dev`, or a release
//! version with no `v`) to the page, `dev` when unset, so a plain build
//! and `trunk serve` need no setup. A value that is not a snapshot fails
//! the build here, where the page would only panic in the browser.
//!
//! Passes `SITE_COMMIT`, the commit the build is made from, which main's
//! install lines pin: as set (empty is unset), or else `git rev-parse
//! HEAD`. A value that is not a commit fails the build; with neither (a
//! copy of the tree outside git), the page installs from main as it stands.
//!
//! Cuts the walkthrough's steps from the test that takes the walk
//! (`src/walk.rs`) into `OUT_DIR/walk.rs`, their code highlighted.
//!
//! Cuts the source of four of the page's elements from `src/main.rs`
//! (`src/example.rs`) into `OUT_DIR/example.rs`, highlighted, for the page
//! to show how it is built.
//!
//! Also highlights the code in `snippets/` with `pyle-highlight`, as a
//! site does, into `OUT_DIR/snippets.rs`, and checks `roadmap.json`, so a
//! roadmap with a problem fails the build rather than reaching a visitor.

use std::{env, fs, path::Path, process::Command};

use pyle_core::{Commit, Snapshot};

#[path = "src/example.rs"]
mod example;
#[path = "src/walk.rs"]
mod walk;

/// The test that takes the walk.
const WALK: &str = "../pyle-e2e/tests/site.rs";

/// The page's own source.
const PAGE: &str = "src/main.rs";

/// The elements of the page shown as its example: the component each one
/// shows, and what its first line starts with.
const EXAMPLE: [(&str, &str); 4] = [
    ("VersionSwitcher", "<VersionSwitcher "),
    ("Hero", "<Hero "),
    ("StepPanel", "<Section id=\"walkthrough\""),
    ("Roadmap", "<Roadmap"),
];

fn main() {
    println!("cargo:rerun-if-changed=snippets");
    let module = pyle_highlight::snippets("snippets").expect("read the snippets folder");
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("snippets.rs");
    fs::write(out, module).expect("write snippets.rs");

    println!("cargo:rerun-if-changed={WALK}");
    let source = fs::read_to_string(WALK).expect("read the walk's source");
    let steps = walk::cut(&source).unwrap_or_else(|err| panic!("{WALK}: {err:?}"));
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("walk.rs");
    let line = 1 + source
        .lines()
        .position(|line| line.trim_start().starts_with(walk::STEP))
        .expect("walk::cut found a step");
    fs::write(out, walk_module(&steps, line)).expect("write walk.rs");

    println!("cargo:rerun-if-changed={PAGE}");
    let source = fs::read_to_string(PAGE).expect("read the page's source");
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("example.rs");
    fs::write(out, example_module(&source)).expect("write example.rs");

    println!("cargo:rerun-if-changed=roadmap.json");
    let roadmap = fs::read_to_string("roadmap.json").expect("read roadmap.json");
    match pyle_core::roadmap::check(&roadmap) {
        Ok(problems) if problems.is_empty() => {}
        Ok(problems) => panic!("roadmap.json has problems: {problems:#?}"),
        Err(err) => panic!("roadmap.json: {err}"),
    }

    println!("cargo:rerun-if-env-changed=SITE_VERSION");
    let version = env::var("SITE_VERSION").unwrap_or_else(|_| "dev".to_string());
    if let Err(err) = version.parse::<Snapshot>() {
        panic!(
            "SITE_VERSION={version:?} is not a snapshot (dev, or a version such as 0.1.0): {err}"
        );
    }
    println!("cargo:rustc-env=SITE_VERSION={version}");

    if let Some(commit) = commit() {
        println!("cargo:rustc-env=SITE_COMMIT={commit}");
    }
}

/// A constant of each step's label, its picture's address on the page, and
/// its code as highlighted HTML, and one of the test's `line` the first step
/// is on.
fn walk_module(steps: &[walk::Cut], line: usize) -> String {
    let rows: String = steps
        .iter()
        .map(|step| {
            let picture = format!("receipts/steps/{}", step.picture);
            let html = pyle_highlight::highlight(&step.code, "rs");
            format!("({:?}, {picture:?}, {html:?}),\n", step.label)
        })
        .collect();
    format!(
        "pub const LINE: usize = {line};\npub const WALK: [(&str, &str, &str); {}] = [\n{rows}];\n",
        steps.len()
    )
}

/// A constant of each component in [`EXAMPLE`] and its element's code as
/// highlighted HTML.
fn example_module(source: &str) -> String {
    let rows: String = EXAMPLE
        .iter()
        .map(|(component, open)| {
            let code = example::element(source, open)
                .unwrap_or_else(|| panic!("{PAGE} has no whole element that starts {open:?}"));
            let html = pyle_highlight::highlight(&code, "rs");
            format!("({component:?}, {html:?}),\n")
        })
        .collect();
    format!(
        "pub const EXAMPLE: [(&str, &str); {}] = [\n{rows}];\n",
        EXAMPLE.len()
    )
}

/// The commit the build is made from: `SITE_COMMIT`, or else this
/// checkout's `HEAD`, which a checkout or a commit then rebuilds the page
/// for.
fn commit() -> Option<Commit> {
    println!("cargo:rerun-if-env-changed=SITE_COMMIT");
    let set = env::var("SITE_COMMIT").ok();
    Commit::of_build(set.as_deref(), head).unwrap_or_else(|err| {
        panic!("SITE_COMMIT={set:?} is not a commit (git rev-parse HEAD): {err}")
    })
}

/// This checkout's `HEAD`, as pyle-cli's `build.rs` reads it. Only pyle's
/// own checkout (`.git` is a file in a worktree): git would otherwise walk
/// up to any repository around the crate and report that one's `HEAD`.
fn head() -> Option<String> {
    if !Path::new("../../.git").exists() {
        return None;
    }
    // Rerun on a checkout (HEAD) and a commit: a loose branch ref, in a
    // folder watched whole since the file may not exist yet, or
    // packed-refs once gc has packed it. A path that does not exist is
    // left out, since cargo reruns on every build for one.
    let paths = git(&[
        "rev-parse",
        "--git-path",
        "HEAD",
        "--git-path",
        "packed-refs",
        "--git-path",
        "refs/heads",
    ])
    .unwrap_or_default();
    for path in paths.lines().filter(|path| Path::new(path).exists()) {
        println!("cargo:rerun-if-changed={path}");
    }
    git(&["rev-parse", "HEAD"])
}

/// What `git` prints for `args`, trimmed, or `None` when it fails.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}
