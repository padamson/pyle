use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// A build and an empty site, each in its own temporary directory.
struct Deploy {
    build: TempDir,
    site: TempDir,
}

impl Deploy {
    fn new() -> Self {
        let build = TempDir::new().unwrap();
        fs::write(build.path().join("index.html"), "page").unwrap();
        Self {
            build,
            site: TempDir::new().unwrap(),
        }
    }

    fn add(&self, snapshot: &str, prefix: &str) -> Output {
        run(pyle()
            .arg("add")
            .arg(self.build.path())
            .args(["--as", snapshot])
            .args(site_args(self.site.path(), prefix)))
    }

    fn manifest(&self, site: &Path) -> Output {
        run(pyle().arg("manifest").args(site_args(site, "/")))
    }

    fn read(&self, file: &str) -> String {
        let path = self.site.path().join(file);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }
}

fn pyle() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pyle"))
}

fn site_args(site: &Path, prefix: &str) -> [std::ffi::OsString; 6] {
    [
        "--site".into(),
        site.into(),
        "--prefix".into(),
        prefix.into(),
        "--title".into(),
        "site".into(),
    ]
}

fn run(command: &mut Command) -> Output {
    command.output().unwrap()
}

fn report(out: &Output) -> String {
    format!(
        "status {}\nstdout:\n{}\nstderr:\n{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Asserts that the run succeeded, and returns it.
#[track_caller]
fn ok(out: Output) -> Output {
    assert!(out.status.success(), "{}", report(&out));
    out
}

fn is_empty(dir: &Path) -> bool {
    fs::read_dir(dir).unwrap().next().is_none()
}

// Only a build that is not the release tells this from clap's default, the
// bare crate version.
#[test]
fn version_is_the_one_the_build_script_wrote() {
    let out = ok(run(pyle().arg("--version")));

    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        concat!("pyle ", env!("CRATE_VERSION_WITH_BUILD"), "\n")
    );
}

#[test]
fn adding_a_release_deploys_its_build() {
    let deploy = Deploy::new();
    ok(deploy.add("0.15.0", "/cqa-grader"));
    assert_eq!(deploy.read("v0.15.0/index.html"), "page");
}

#[test]
fn adding_a_release_lists_it() {
    let deploy = Deploy::new();
    ok(deploy.add("0.15.0", "/cqa-grader"));
    assert_eq!(
        deploy.read("versions.json"),
        "{\n  \"latest\": \"0.15.0\",\n  \"versions\": [\n    \"0.15.0\"\n  ]\n}\n"
    );
}

#[test]
fn adding_a_release_points_the_root_at_it_under_the_prefix() {
    let deploy = Deploy::new();
    ok(deploy.add("0.15.0", "/cqa-grader"));
    let root = deploy.read("index.html");
    assert_eq!(
        root.matches("url=/cqa-grader/v0.15.0/\"").count(),
        1,
        "{root}"
    );
}

#[test]
fn adding_a_release_reports_where_the_root_now_redirects() {
    let deploy = Deploy::new();
    let out = ok(deploy.add("0.15.0", "/cqa-grader"));
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l == "index.html redirects to /cqa-grader/v0.15.0/"),
        "{}",
        report(&out)
    );
}

/// The first word of each line a run printed.
fn first_words(out: &Output) -> Vec<String> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split(' ').next().map(str::to_string))
        .collect()
}

#[test]
fn adding_a_new_snapshot_says_it_was_copied() {
    let deploy = Deploy::new();
    let out = ok(deploy.add("0.15.0", "/"));
    assert_eq!(first_words(&out)[0], "copied", "{}", report(&out));
}

#[test]
fn adding_a_snapshot_again_says_it_was_replaced() {
    let deploy = Deploy::new();
    ok(deploy.add("0.15.0", "/"));
    let out = ok(deploy.add("0.15.0", "/"));
    assert_eq!(first_words(&out)[0], "replaced", "{}", report(&out));
}

#[test]
fn a_site_with_nothing_deployed_fails_and_writes_no_redirect() {
    let deploy = Deploy::new();
    let out = deploy.manifest(deploy.site.path());
    assert_eq!(out.status.code(), Some(1), "{}", report(&out));
    assert!(is_empty(deploy.site.path()), "{}", report(&out));
}

#[test]
fn adding_dev_before_any_release_points_the_root_at_dev() {
    let deploy = Deploy::new();
    ok(deploy.add("dev", "/"));
    let root = deploy.read("index.html");
    assert_eq!(root.matches("url=/dev/\"").count(), 1, "{root}");
}

#[test]
fn a_v_before_the_version_is_a_usage_error_that_touches_nothing() {
    let deploy = Deploy::new();
    let out = deploy.add("v0.15.0", "/");
    assert_eq!(out.status.code(), Some(2), "{}", report(&out));
    assert!(is_empty(deploy.site.path()), "{}", report(&out));
}

#[test]
fn a_prefix_that_is_a_url_is_a_usage_error_that_touches_nothing() {
    let deploy = Deploy::new();
    let out = deploy.add("dev", "https://padamson.github.io/cqa-grader");
    assert_eq!(out.status.code(), Some(2), "{}", report(&out));
    assert!(is_empty(deploy.site.path()), "{}", report(&out));
}

#[test]
fn a_missing_site_fails_and_names_it() {
    let deploy = Deploy::new();
    let missing = deploy.site.path().join("gh");
    let out = deploy.manifest(&missing);
    assert_eq!(out.status.code(), Some(1), "{}", report(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(&*missing.to_string_lossy()),
        "{}",
        report(&out)
    );
}

#[test]
fn manifest_lists_the_releases_already_in_the_site() {
    let deploy = Deploy::new();
    for dir in ["v0.9.0", "v0.10.0", "dev"] {
        fs::create_dir(deploy.site.path().join(dir)).unwrap();
    }
    ok(deploy.manifest(deploy.site.path()));
    assert_eq!(
        deploy.read("versions.json"),
        "{\n  \"latest\": \"0.10.0\",\n  \"versions\": [\n    \"0.10.0\",\n    \"0.9.0\"\n  ]\n}\n"
    );
}

const SPEC: &str = r##"name = "project-name"
mark = "M3 3h18v18H3z"
mark_size = "1em"
gap = "0.3em"

[[wordmark]]
text = "pyle"
font = "cabin.ttf"
axes = { wght = 700 }
accent = true

[light]
accent = "#c0392b"
text = "#1f2a44"

[dark]
accent = "#f2d16b"
text = "#f3f1e8"
"##;

/// A brand folder holding `brand.toml` and the font its wordmark names.
struct BrandDir(TempDir);

impl BrandDir {
    fn with_spec(spec: &str) -> Self {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("brand.toml"), spec).unwrap();
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fonts/cabin.ttf"),
            dir.path().join("cabin.ttf"),
        )
        .unwrap();
        Self(dir)
    }

    fn brand(&self) -> Output {
        run(pyle().arg("brand").arg(self.0.path().join("brand.toml")))
    }

    /// The files in the folder, sorted.
    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.0.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

#[test]
fn brand_writes_the_mark_the_favicon_and_the_lockups_beside_the_spec() {
    let brand = BrandDir::with_spec(SPEC);
    ok(brand.brand());
    assert_eq!(
        brand.files(),
        [
            "brand.toml",
            "cabin.ttf",
            "favicon.svg",
            "lockup-dark.svg",
            "lockup-light.svg",
            "mark.svg"
        ]
    );
}

#[test]
fn brand_reports_each_file_it_wrote() {
    let brand = BrandDir::with_spec(SPEC);
    let out = ok(brand.brand());
    let expected: Vec<String> = [
        "mark.svg",
        "favicon.svg",
        "lockup-light.svg",
        "lockup-dark.svg",
    ]
    .iter()
    .map(|f| format!("wrote {}", brand.0.path().join(f).display()))
    .collect();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .collect::<Vec<_>>(),
        expected,
        "{}",
        report(&out)
    );
}

fn misspelled() -> BrandDir {
    BrandDir::with_spec(&SPEC.replace("mark =", "marks ="))
}

#[test]
fn a_brand_spec_that_does_not_parse_fails() {
    let out = misspelled().brand();
    assert_eq!(out.status.code(), Some(1), "{}", report(&out));
}

/// A repository with a `roadmap.json` at its root whose one Now item has a
/// met criterion, `tests/a.rs::works`.
struct Repo(TempDir);

impl Repo {
    fn with_tests(source: &str) -> Self {
        let dir = TempDir::new().unwrap();
        let roadmap = r#"{
  "milestone": "0.1.0",
  "next_milestone": "0.2.0",
  "items": [
    {
      "id": "roadmap-now-a",
      "title": "A",
      "blurb": "",
      "horizon": "now",
      "status": "in-progress",
      "acceptance": [
        {"criterion": "It works", "test": "tests/a.rs::works", "done": true}
      ]
    }
  ]
}
"#;
        fs::write(dir.path().join("roadmap.json"), roadmap).unwrap();
        fs::create_dir(dir.path().join("tests")).unwrap();
        fs::write(dir.path().join("tests/a.rs"), source).unwrap();
        Self(dir)
    }

    /// Runs `pyle roadmap check roadmap.json` and `args` in the repository.
    fn check(&self, args: &[&str]) -> Output {
        run(pyle()
            .args(["roadmap", "check", "roadmap.json"])
            .args(args)
            .current_dir(self.0.path()))
    }

    /// Writes `text` as a workflow at `.github/workflows/test.yml`.
    fn with_workflow(self, text: &str) -> Self {
        let dir = self.0.path().join(".github/workflows");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("test.yml"), text).unwrap();
        self
    }
}

#[test]
fn roadmap_check_names_a_met_criterion_whose_test_is_missing() {
    let repo = Repo::with_tests("#[test]\nfn fails() {}\n");
    let out = repo.check(&[]);
    assert_eq!(out.status.code(), Some(1), "{}", report(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("tests/a.rs::works"),
        "{}",
        report(&out)
    );
}

#[test]
fn roadmap_check_passes_a_met_criterion_whose_test_is_there() {
    let repo = Repo::with_tests("#[test]\nfn works() {}\n");
    ok(repo.check(&[]));
}

const IGNORED: &str = "#[test]\n#[ignore]\nfn works() {}\n";

#[test]
fn roadmap_check_from_another_folder_takes_the_root_and_the_lanes_given() {
    let repo = Repo::with_tests(IGNORED).with_workflow(
        "      - run: cargo nextest run --manifest-path tests/Cargo.toml --run-ignored all\n",
    );
    let elsewhere = TempDir::new().unwrap();
    ok(run(pyle()
        .args(["roadmap", "check"])
        .arg(repo.0.path().join("roadmap.json"))
        .arg("--root")
        .arg(repo.0.path())
        .args(["--lane", "tests"])
        .current_dir(elsewhere.path())));
}

#[test]
fn roadmap_check_names_a_lane_no_workflow_runs() {
    let repo = Repo::with_tests(IGNORED).with_workflow("      - run: cargo nextest run\n");
    let out = repo.check(&["--lane", "tests"]);
    assert_eq!(out.status.code(), Some(1), "{}", report(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("lane tests:"),
        "{}",
        report(&out)
    );
}

#[test]
fn roadmap_check_reads_no_skipped_folder() {
    let repo = Repo::with_tests("#[test]\nfn works() {}\n");
    fs::create_dir(repo.0.path().join("vendor")).unwrap();
    fs::write(repo.0.path().join("vendor/lib.rs"), IGNORED).unwrap();
    ok(repo.check(&["--skip", "vendor"]));
}

#[test]
fn pyle_s_own_roadmap_passes_its_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    ok(run(pyle()
        .args(["roadmap", "check", "crates/site/roadmap.json"])
        .args(["--lane", "crates/pyle-e2e"])
        .current_dir(root)));
}

#[test]
fn a_brand_spec_that_does_not_parse_writes_nothing() {
    let brand = misspelled();
    let out = brand.brand();
    assert_eq!(
        brand.files(),
        ["brand.toml", "cabin.ttf"],
        "{}",
        report(&out)
    );
}
