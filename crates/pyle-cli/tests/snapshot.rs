//! `snapshot/snapshot.sh`, the step the composite action in `snapshot/`
//! runs, held to what pyle-core says a version, a folder, and a URL are.

// As in deploy.rs: on Windows, `bash` on the PATH can be WSL's.
#![cfg(unix)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use pyle_core::{Prefix, Snapshot, Version};
use tempfile::TempDir;

/// What the runner tells a workflow about the run it is in.
struct Run<'a> {
    event: &'a str,
    ref_type: &'a str,
    ref_name: &'a str,
    prefix: &'a str,
    /// The action's `branch`, the one deployed as `dev`.
    branch: &'a str,
}

const MAIN: Run = Run {
    event: "push",
    ref_type: "branch",
    ref_name: "main",
    prefix: "",
    branch: "main",
};

const fn tag(ref_name: &str) -> Run<'_> {
    Run {
        ref_type: "tag",
        ref_name,
        ..MAIN
    }
}

/// The script's exit, and the outputs it wrote.
fn script(run: &Run) -> (Output, String) {
    let tmp = TempDir::new().unwrap();
    let outputs = tmp.path().join("outputs");
    fs::write(&outputs, "").unwrap();
    let out = Command::new("bash")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../snapshot/snapshot.sh"))
        .env("GITHUB_EVENT_NAME", run.event)
        .env("GITHUB_REF_TYPE", run.ref_type)
        .env("GITHUB_REF_NAME", run.ref_name)
        .env("GITHUB_REPOSITORY", "owner/site")
        .env("GITHUB_OUTPUT", &outputs)
        .env("PYLE_PREFIX", run.prefix)
        .env("PYLE_BRANCH", run.branch)
        .output()
        .unwrap();
    (out, fs::read_to_string(outputs).unwrap())
}

/// The outputs of a run that succeeds.
#[track_caller]
fn outputs(run: &Run) -> String {
    let (out, outputs) = script(run);
    assert!(out.status.success(), "{out:?}");
    outputs
}

/// The outputs for `snapshot`, as pyle-core names its folder and its URL.
fn expected(snapshot: &Snapshot, prefix: &str, deploy: bool) -> String {
    format!(
        "version={snapshot}\nfolder={}\npublic-url={}\ndeploy={deploy}\n",
        snapshot.dir_name(),
        Prefix::new(prefix).snapshot_url(snapshot),
    )
}

#[test]
fn main_is_deployed_as_dev() {
    assert_eq!(outputs(&MAIN), expected(&Snapshot::Dev, "site", true));
}

#[test]
fn a_release_s_tag_is_deployed_as_its_version() {
    for version in [Version::new(0, 1, 0), Version::new(10, 20, 30)] {
        let name = version.dir_name();
        assert_eq!(
            outputs(&tag(&name)),
            expected(&Snapshot::Release(version), "site", true),
            "{name}"
        );
    }
}

#[test]
fn another_branch_is_built_as_dev_and_not_deployed() {
    let run = Run {
        ref_name: "fix",
        ..MAIN
    };
    assert_eq!(outputs(&run), expected(&Snapshot::Dev, "site", false));
}

#[test]
fn the_branch_deployed_as_dev_is_the_one_the_site_names() {
    for (ref_name, deploy) in [("trunk", true), ("main", false)] {
        let run = Run {
            ref_name,
            branch: "trunk",
            ..MAIN
        };
        assert_eq!(
            outputs(&run),
            expected(&Snapshot::Dev, "site", deploy),
            "{ref_name}"
        );
    }
}

#[test]
fn a_branch_named_as_a_release_is_not_one() {
    let run = Run {
        ref_name: "v0.1.0",
        ..MAIN
    };
    assert_eq!(outputs(&run), expected(&Snapshot::Dev, "site", false));
}

/// `pull_request_target` runs on the base branch's ref, which is `main`.
#[test]
fn a_pull_request_is_never_deployed() {
    for event in ["pull_request", "pull_request_target"] {
        let run = Run { event, ..MAIN };
        assert_eq!(
            outputs(&run),
            expected(&Snapshot::Dev, "site", false),
            "{event}"
        );
    }
}

/// Each is one pyle-core refuses too, so the run stops here rather than in
/// the site's build.
#[test]
fn a_tag_that_is_not_a_release_fails_naming_it() {
    for name in [
        "0.1.0",
        "v0.1",
        "v0.1.0.0",
        "v0.1.0-rc.1",
        "v0.1.0-rc.1.2.3",
        "v01.1.0",
        "v0.1.00",
        "v1.a.0",
        "xv0.1.0",
        "v",
    ] {
        assert_eq!(Version::from_dir_name(name), None, "{name}");
        let (out, outputs) = script(&tag(name));
        assert_eq!((out.status.code(), &*outputs), (Some(1), ""), "{name}");
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(said.contains(&format!("`{name}`")), "{name}: {said}");
    }
}

#[test]
fn the_url_starts_with_the_prefix_as_pyle_reads_it() {
    for prefix in ["/", "docs", "/docs", "/docs/", "//docs//", "/a/b-c_d.e~f"] {
        let run = Run { prefix, ..MAIN };
        assert_eq!(
            outputs(&run),
            expected(&Snapshot::Dev, prefix, true),
            "{prefix}"
        );
    }
}

#[test]
fn a_prefix_pyle_refuses_fails_naming_it() {
    for prefix in ["https://a.dev/", "/a b", "/a//b", "/..", "/a/./b", "/a\nb"] {
        assert!(prefix.parse::<Prefix>().is_err(), "{prefix}");
        let (out, outputs) = script(&Run { prefix, ..MAIN });
        assert_eq!((out.status.code(), &*outputs), (Some(1), ""), "{prefix}");
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(said.contains(prefix.lines().next().unwrap()), "{said}");
    }
}
