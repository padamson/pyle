use super::*;

fn test(name: &str, ignored: Option<Ignored>) -> Test {
    Test {
        name: name.into(),
        ignored,
    }
}

fn with_reason() -> Option<Ignored> {
    Some(Ignored::WithReason)
}

// Which tests a file declares.

#[test]
fn a_function_marked_test_is_a_test() {
    assert_eq!(
        tests_in("#[test]\nfn works() {}\n"),
        Ok(vec![test("works", None)])
    );
}

#[test]
fn a_function_marked_with_a_runtime_s_test_is_a_test() {
    assert_eq!(
        tests_in("#[tokio::test]\nasync fn works() {}\n"),
        Ok(vec![test("works", None)])
    );
}

#[test]
fn a_function_with_no_test_attribute_is_not_a_test() {
    assert_eq!(tests_in("#[inline]\nfn helper() {}\n"), Ok(vec![]));
}

#[test]
fn an_attribute_whose_last_name_holds_no_test_is_not_one() {
    assert_eq!(
        tests_in("#[test_utils::fixture]\nfn helper() {}\n"),
        Ok(vec![])
    );
}

#[test]
fn a_test_in_a_nested_module_is_found() {
    let source = "#[cfg(test)]\nmod tests {\n    mod inner {\n        #[test]\n        fn works() {}\n    }\n}\n";
    assert_eq!(tests_in(source), Ok(vec![test("works", None)]));
}

#[test]
fn a_bare_ignore_gives_no_reason() {
    assert_eq!(
        tests_in("#[test]\n#[ignore]\nfn slow() {}\n"),
        Ok(vec![test("slow", Some(Ignored::Bare))])
    );
}

#[test]
fn an_ignore_with_a_reason_has_one() {
    assert_eq!(
        tests_in("#[ignore = \"needs Chromium\"]\n#[test]\nfn slow() {}\n"),
        Ok(vec![test("slow", with_reason())])
    );
}

#[test]
fn a_blank_reason_is_no_reason() {
    assert_eq!(
        tests_in("#[test]\n#[ignore = \"  \"]\nfn slow() {}\n"),
        Ok(vec![test("slow", Some(Ignored::Bare))])
    );
}

#[test]
fn a_function_marked_with_a_browser_test_attribute_is_a_test() {
    assert_eq!(
        tests_in("#[wasm_bindgen_test]\nfn renders() {}\n"),
        Ok(vec![test("renders", None)])
    );
}

#[test]
fn a_function_marked_rstest_or_test_case_is_a_test() {
    for attr in ["#[rstest]", "#[test_case(1)]"] {
        assert_eq!(
            tests_in(&format!("{attr}\nfn cases() {{}}\n")),
            Ok(vec![test("cases", None)]),
            "{attr}"
        );
    }
}

#[test]
fn an_ignore_under_a_cfg_attr_counts_whatever_its_condition() {
    assert_eq!(
        tests_in("#[test]\n#[cfg_attr(not(feature = \"browser\"), ignore)]\nfn slow() {}\n"),
        Ok(vec![test("slow", Some(Ignored::Bare))])
    );
}

#[test]
fn an_ignore_under_a_cfg_attr_can_have_a_reason() {
    assert_eq!(
        tests_in("#[test]\n#[cfg_attr(ci, ignore = \"needs a GPU\")]\nfn slow() {}\n"),
        Ok(vec![test("slow", with_reason())])
    );
}

#[test]
fn a_cfg_attr_with_no_ignore_leaves_a_test_run() {
    assert_eq!(
        tests_in("#[test]\n#[cfg_attr(miri, allow(unused))]\nfn works() {}\n"),
        Ok(vec![test("works", None)])
    );
}

#[test]
fn a_test_attribute_under_a_cfg_attr_makes_a_test() {
    assert_eq!(
        tests_in("#[cfg_attr(not(target_arch = \"wasm32\"), test)]\nfn works() {}\n"),
        Ok(vec![test("works", None)])
    );
}

#[test]
fn a_test_inside_a_macro_call_is_found() {
    let source =
        "proptest::proptest! {\n    #[test]\n    fn works(x in 0..10u8) { assert!(x < 10); }\n}\n";
    assert_eq!(tests_in(source), Ok(vec![test("works", None)]));
}

#[test]
fn a_test_inside_a_macro_call_keeps_its_ignore() {
    let source = "m! {\n    #[test]\n    #[ignore]\n    fn slow() {}\n    #[test]\n    #[ignore = \"needs a GPU\"]\n    async fn gpu() {}\n}\n";
    assert_eq!(
        tests_in(source),
        Ok(vec![
            test("slow", Some(Ignored::Bare)),
            test("gpu", with_reason())
        ])
    );
}

#[test]
fn a_test_in_a_module_inside_a_macro_call_is_found() {
    let source = "m! {\n    mod inner {\n        #[test]\n        fn works() {}\n    }\n}\n";
    assert_eq!(tests_in(source), Ok(vec![test("works", None)]));
}

#[test]
fn brackets_after_other_punctuation_in_a_macro_call_are_no_attribute() {
    assert_eq!(tests_in("m! { &[test] fn helper() {} }\n"), Ok(vec![]));
}

#[test]
fn a_word_between_a_test_attribute_and_fn_in_a_macro_call_ends_it() {
    assert_eq!(tests_in("m! { #[test] item fn helper() {} }\n"), Ok(vec![]));
}

#[test]
fn a_test_template_in_a_macro_definition_names_no_test() {
    let source =
        "macro_rules! t {\n    ($n:ident) => {\n        #[test]\n        fn $n() {}\n    };\n}\n";
    assert_eq!(tests_in(source), Ok(vec![]));
}

#[test]
fn source_that_is_not_rust_gives_the_parser_s_reason() {
    let reason = tests_in("fn {").unwrap_err();
    assert!(!reason.is_empty(), "{reason:?}");
}

// Whether a workflow runs a lane's ignored tests.

const E2E: &str = "crates/pyle-e2e";

/// Whether `workflow` runs ignored tests in `lane`.
fn runs(workflow: &str, lane: &str) -> bool {
    runs_ignored(&steps(&[workflow.into()]), &plain(Path::new(lane)))
}

#[test]
fn a_command_that_runs_ignored_tests_in_the_lane_runs_it() {
    let workflow = "      - run: cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --run-ignored all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_command_that_names_the_lane_but_runs_no_ignored_tests_does_not() {
    let workflow = "      - run: cargo clippy --manifest-path crates/pyle-e2e/Cargo.toml\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn a_command_that_runs_ignored_tests_elsewhere_does_not() {
    let workflow = "      - run: cargo nextest run --workspace --run-ignored all\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn a_folder_whose_name_starts_with_the_lane_s_is_not_the_lane() {
    let workflow = "      - run: cargo nextest run --manifest-path crates/pyle-e2e-old/Cargo.toml --run-ignored all\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn a_command_split_over_lines_is_read_whole() {
    let workflow = "        run: |\n          cargo nextest run \\\n            --manifest-path crates/pyle-e2e/Cargo.toml \\\n            --run-ignored only\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_comment_runs_nothing() {
    let workflow =
        "      # cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --run-ignored all\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn cargo_test_s_flags_for_ignored_tests_count() {
    for flag in ["--ignored", "--include-ignored"] {
        let workflow = format!(
            "      - run: cargo test --manifest-path crates/pyle-e2e/Cargo.toml -- {flag}\n"
        );
        assert!(runs(&workflow, E2E), "{flag}");
    }
}

#[test]
fn a_flag_and_a_path_written_with_equals_and_quotes_count() {
    let workflow = "      - run: cargo nextest run --manifest-path=\"crates/pyle-e2e/Cargo.toml\" --run-ignored=all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_path_in_single_quotes_counts() {
    let workflow = "      - run: cargo nextest run --manifest-path 'crates/pyle-e2e/Cargo.toml' --run-ignored all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_lane_or_a_path_written_from_dot_is_the_same_folder() {
    let workflow = "      - run: cargo nextest run --manifest-path ./crates/pyle-e2e/Cargo.toml --run-ignored all\n";
    assert!(runs(workflow, "./crates/pyle-e2e"));
}

#[test]
fn a_folder_above_the_one_a_command_runs_is_not_its_lane() {
    assert!(!runs(RUNS_E2E, "crates"));
}

#[test]
fn the_root_is_no_lane() {
    let workflow = "      - run: cargo nextest run --manifest-path Cargo.toml --run-ignored all\n";
    assert!(!runs(workflow, "."));
}

#[test]
fn a_flag_in_a_trailing_comment_runs_nothing() {
    let workflow = "      - run: cargo clippy --manifest-path crates/pyle-e2e/Cargo.toml # was: --run-ignored all\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn a_hash_inside_quotes_is_no_comment() {
    let workflow = "      - run: cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml -E \"a #x\" --run-ignored all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_comment_after_a_quoted_word_is_cut() {
    let workflow = "      - run: cargo clippy --manifest-path \"crates/pyle-e2e/Cargo.toml\" # --run-ignored all\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn a_hash_inside_a_word_is_no_comment() {
    let workflow = "      - run: echo a#b && cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --run-ignored all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_working_directory_after_a_step_is_not_its() {
    let workflow = "jobs:\n  a:\n    steps:\n      - run: cargo nextest run --run-ignored all\n  b:\n    defaults:\n      run:\n        working-directory: crates/pyle-e2e\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn running_ignored_tests_by_default_runs_none() {
    for flag in ["--run-ignored default", "--run-ignored=default"] {
        let workflow = format!(
            "      - run: cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml {flag}\n"
        );
        assert!(!runs(&workflow, E2E), "{flag}");
    }
}

#[test]
fn a_step_s_working_directory_is_its_command_s_folder() {
    let workflow = "      - name: Browser tests\n        working-directory: crates/pyle-e2e\n        run: cargo nextest run --run-ignored all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_working_directory_after_the_run_line_is_still_the_step_s() {
    let workflow = "      - run: cargo nextest run --run-ignored all\n        working-directory: crates/pyle-e2e\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_cd_on_its_own_line_is_the_next_command_s_folder() {
    let workflow = "      - run: |\n          cd crates/pyle-e2e\n          cargo nextest run --run-ignored all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn shell_punctuation_is_no_part_of_a_folder() {
    let workflow = "      - run: cd crates/pyle-e2e; cargo nextest run --run-ignored all\n";
    assert!(runs(workflow, E2E));
}

#[test]
fn a_folder_named_in_another_step_is_not_this_step_s() {
    let workflow = "      - run: cd crates/pyle-e2e && cargo build\n      - run: cargo nextest run --run-ignored all\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn a_step_s_name_runs_nothing() {
    let workflow = "      - name: cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --run-ignored all\n        run: cargo nextest run\n";
    assert!(!runs(workflow, E2E));
}

#[test]
fn the_lane_given_with_a_trailing_slash_is_the_same_lane() {
    let workflow = "      - run: cd crates/pyle-e2e && cargo nextest run --run-ignored all\n";
    assert!(runs(workflow, "crates/pyle-e2e/"));
}

// What is wrong.

const RUNS_E2E: &str =
    "      - run: cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --run-ignored all\n";

/// A roadmap's text, as a site writes it, whose one Now item has one
/// criterion naming `test`, met or not.
fn roadmap_json(test: &str, done: bool) -> String {
    let done = if done { r#", "done": true"# } else { "" };
    format!(
        r#"{{"milestone": "0.1.0", "next_milestone": "0.2.0", "items": [{{
            "id": "roadmap-now-a", "title": "A", "blurb": "", "horizon": "now",
            "status": "in-progress",
            "acceptance": [{{"criterion": "It works", "test": "{test}"{done}}}]
        }}]}}"#
    )
}

fn roadmap_naming(test: &str, done: bool) -> Roadmap {
    Roadmap::from_json(&roadmap_json(test, done)).unwrap()
}

fn tree(files: &[(&str, Vec<Test>)]) -> BTreeMap<PathBuf, Parsed> {
    files
        .iter()
        .map(|(path, tests)| (PathBuf::from(path), Ok(tests.clone())))
        .collect()
}

fn lanes(paths: &[&str]) -> Vec<PathBuf> {
    paths.iter().map(PathBuf::from).collect()
}

fn criterion(test: &str, why: Why) -> Problem {
    Problem::Criterion {
        item: "roadmap-now-a".into(),
        test: test.into(),
        why,
    }
}

fn missing(test: &str) -> Problem {
    criterion(test, Why::Missing)
}

fn not_run(test: &str) -> Problem {
    criterion(test, Why::NotRun)
}

/// [`problems`] with no shape problems, no workflows, and no lanes.
fn problems_in(roadmap: &Roadmap, files: &BTreeMap<PathBuf, Parsed>) -> Vec<Problem> {
    problems(roadmap, vec![], files, &[], &[])
}

#[test]
fn a_met_criterion_whose_test_is_there_is_no_problem() {
    let found = problems_in(
        &roadmap_naming("tests/a.rs::works", true),
        &tree(&[("tests/a.rs", vec![test("works", None)])]),
    );
    assert_eq!(found, []);
}

#[test]
fn a_met_criterion_whose_function_is_not_in_its_file_is_missing() {
    let found = problems_in(
        &roadmap_naming("tests/a.rs::works", true),
        &tree(&[("tests/a.rs", vec![test("fails", None)])]),
    );
    assert_eq!(found, [missing("tests/a.rs::works")]);
}

#[test]
fn a_met_criterion_whose_file_is_not_in_the_tree_is_missing() {
    let found = problems_in(
        &roadmap_naming("tests/b.rs::works", true),
        &tree(&[("tests/a.rs", vec![test("works", None)])]),
    );
    assert_eq!(found, [missing("tests/b.rs::works")]);
}

#[test]
fn an_open_criterion_s_test_need_not_be_there_yet() {
    let found = problems_in(&roadmap_naming("tests/a.rs::works", false), &tree(&[]));
    assert_eq!(found, []);
}

#[test]
fn a_met_criterion_whose_file_does_not_parse_says_so() {
    let mut files = tree(&[]);
    files.insert("tests/a.rs".into(), Err("expected identifier".into()));
    let found = problems_in(&roadmap_naming("tests/a.rs::works", true), &files);
    assert_eq!(
        found,
        [criterion(
            "tests/a.rs::works",
            Why::NotParsed("expected identifier".into())
        )]
    );
}

#[test]
fn a_file_that_does_not_parse_and_no_criterion_names_is_no_problem() {
    let mut files = tree(&[]);
    files.insert(
        "tests/ui/broken.rs".into(),
        Err("expected identifier".into()),
    );
    let found = problems_in(&roadmap_naming("tests/a.rs::works", false), &files);
    assert_eq!(found, []);
}

#[test]
fn a_met_criterion_whose_name_is_also_an_ignored_test_is_not_run() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", true),
        vec![],
        &tree(&[(
            "tests/a.rs",
            vec![test("works", None), test("works", with_reason())],
        )]),
        &[],
        &[],
    );
    assert_eq!(found, [not_run("tests/a.rs::works")]);
}

#[test]
fn a_met_criterion_whose_test_is_ignored_in_no_lane_is_not_run() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", true),
        vec![],
        &tree(&[("tests/a.rs", vec![test("works", with_reason())])]),
        &[],
        &[],
    );
    assert_eq!(found, [not_run("tests/a.rs::works")]);
}

#[test]
fn a_met_criterion_whose_test_is_ignored_in_a_lane_is_no_problem() {
    let found = problems(
        &roadmap_naming("crates/pyle-e2e/tests/site.rs::works", true),
        vec![],
        &tree(&[(
            "crates/pyle-e2e/tests/site.rs",
            vec![test("works", with_reason())],
        )]),
        &[RUNS_E2E.into()],
        &lanes(&[E2E]),
    );
    assert_eq!(found, []);
}

#[test]
fn a_lane_no_workflow_runs_excuses_none_of_its_ignored_tests() {
    let found = problems(
        &roadmap_naming("crates/pyle-e2e/tests/site.rs::works", true),
        vec![],
        &tree(&[(
            "crates/pyle-e2e/tests/site.rs",
            vec![test("works", Some(Ignored::Bare))],
        )]),
        &[],
        &lanes(&[E2E]),
    );
    assert_eq!(
        found,
        [
            not_run("crates/pyle-e2e/tests/site.rs::works"),
            Problem::LaneNotRun(PathBuf::from(E2E)),
            Problem::IgnoredWithoutReason {
                file: "crates/pyle-e2e/tests/site.rs".into(),
                test: "works".into()
            },
        ]
    );
}

#[test]
fn a_lane_no_workflow_runs_is_a_problem() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", false),
        vec![],
        &tree(&[]),
        &["      - run: cargo nextest run --workspace\n".into()],
        &lanes(&[E2E]),
    );
    assert_eq!(found, [Problem::LaneNotRun(PathBuf::from(E2E))]);
}

#[test]
fn a_lane_written_from_dot_holds_the_tests_under_it() {
    let found = problems(
        &roadmap_naming("crates/pyle-e2e/tests/site.rs::works", true),
        vec![],
        &tree(&[(
            "crates/pyle-e2e/tests/site.rs",
            vec![test("works", Some(Ignored::Bare))],
        )]),
        &[RUNS_E2E.into()],
        &lanes(&["./crates/pyle-e2e"]),
    );
    assert_eq!(found, []);
}

#[test]
fn a_lane_any_one_workflow_runs_is_no_problem() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", false),
        vec![],
        &tree(&[]),
        &[
            "      - run: cargo nextest run --workspace\n".into(),
            RUNS_E2E.into(),
        ],
        &lanes(&[E2E]),
    );
    assert_eq!(found, []);
}

#[test]
fn a_test_ignored_in_no_lane_without_a_reason_is_a_problem() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", false),
        vec![],
        &tree(&[("tests/b.rs", vec![test("slow", Some(Ignored::Bare))])]),
        &[],
        &[],
    );
    assert_eq!(
        found,
        [Problem::IgnoredWithoutReason {
            file: "tests/b.rs".into(),
            test: "slow".into()
        }]
    );
}

#[test]
fn a_test_ignored_in_no_lane_with_a_reason_is_no_problem() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", false),
        vec![],
        &tree(&[("tests/b.rs", vec![test("slow", with_reason())])]),
        &[],
        &[],
    );
    assert_eq!(found, []);
}

#[test]
fn a_test_ignored_in_a_lane_needs_no_reason() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", false),
        vec![],
        &tree(&[(
            "crates/pyle-e2e/tests/site.rs",
            vec![test("slow", Some(Ignored::Bare))],
        )]),
        &[RUNS_E2E.into()],
        &lanes(&[E2E]),
    );
    assert_eq!(found, []);
}

#[test]
fn problems_come_shape_then_criteria_then_lanes_then_ignored_tests() {
    let found = problems(
        &roadmap_naming("tests/a.rs::works", true),
        vec![roadmap::Problem::NotAsWritten],
        &tree(&[("tests/b.rs", vec![test("slow", Some(Ignored::Bare))])]),
        &[],
        &lanes(&[E2E]),
    );
    assert_eq!(
        found,
        [
            Problem::Shape(roadmap::Problem::NotAsWritten),
            missing("tests/a.rs::works"),
            Problem::LaneNotRun(PathBuf::from(E2E)),
            Problem::IgnoredWithoutReason {
                file: "tests/b.rs".into(),
                test: "slow".into()
            },
        ]
    );
}

#[test]
fn a_criterion_naming_no_test_location_is_left_to_the_shape_check() {
    let found = problems_in(&roadmap_naming("tests::works", true), &tree(&[]));
    assert_eq!(found, []);
}

// Reading the repository.

/// A repository with a roadmap at its root whose met criterion names
/// `tests/a.rs::works`, and that test.
fn repo() -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().unwrap();
    write(
        dir.path(),
        "roadmap.json",
        &roadmap_json("tests/a.rs::works", true),
    );
    write(dir.path(), "tests/a.rs", "#[test]\nfn works() {}\n");
    dir
}

fn write(root: &Path, path: &str, text: &str) {
    crate::tests::touch(&root.join(path), text);
}

fn check_repo(root: &Path, lanes: &[&str]) -> Result<Vec<Problem>, Error> {
    check(&root.join("roadmap.json"), root, &self::lanes(lanes), &[])
}

const BARE: &str = "#[test]\n#[ignore]\nfn slow() {}\n";

#[test]
fn a_test_in_the_tree_is_read_by_its_path_from_the_root() {
    let root = repo();
    write(root.path(), "crates/b/tests/b.rs", BARE);
    let found = check_repo(root.path(), &[]).unwrap();
    assert_eq!(
        found,
        [Problem::IgnoredWithoutReason {
            file: "crates/b/tests/b.rs".into(),
            test: "slow".into()
        }]
    );
}

#[test]
fn build_output_and_hidden_folders_are_not_read() {
    let root = repo();
    write(root.path(), "Cargo.toml", "");
    write(root.path(), "target/debug/build/out.rs", BARE);
    write(root.path(), "crates/b/Cargo.toml", "");
    write(root.path(), "crates/b/target/out.rs", BARE);
    write(root.path(), ".agents/skill.rs", BARE);
    assert_eq!(check_repo(root.path(), &[]).unwrap(), []);
}

#[test]
fn a_source_folder_named_target_is_read() {
    let root = repo();
    write(root.path(), "src/target/mod.rs", BARE);
    assert_eq!(
        check_repo(root.path(), &[]).unwrap(),
        [Problem::IgnoredWithoutReason {
            file: "src/target/mod.rs".into(),
            test: "slow".into()
        }]
    );
}

#[test]
fn a_file_not_ending_in_rs_is_not_read() {
    let root = repo();
    write(root.path(), "tests/notes.txt", BARE);
    assert_eq!(check_repo(root.path(), &[]).unwrap(), []);
}

#[test]
fn a_skipped_folder_is_not_read() {
    let root = repo();
    write(root.path(), "vendor/dep/src/lib.rs", BARE);
    let found = check(
        &root.path().join("roadmap.json"),
        root.path(),
        &[],
        &lanes(&["vendor"]),
    );
    assert_eq!(found.unwrap(), []);
}

#[test]
fn a_file_that_is_not_utf8_holds_no_test() {
    let root = repo();
    fs::write(root.path().join("tests/a.rs"), [0x66, 0x6e, 0xff]).unwrap();
    let found = check_repo(root.path(), &[]).unwrap();
    assert!(
        matches!(
            &found[..],
            [Problem::Criterion {
                why: Why::NotParsed(_),
                ..
            }]
        ),
        "{found:?}"
    );
}

#[test]
fn a_lane_is_read_from_a_workflow_in_either_extension() {
    for name in ["test.yml", "test.yaml"] {
        let root = repo();
        write(
            root.path(),
            &format!(".github/workflows/{name}"),
            "      - run: cargo nextest run --manifest-path e2e/Cargo.toml --run-ignored all\n",
        );
        assert_eq!(check_repo(root.path(), &["e2e"]).unwrap(), [], "{name}");
    }
}

#[test]
fn a_repository_with_no_workflows_runs_no_lane() {
    let root = repo();
    assert_eq!(
        check_repo(root.path(), &["e2e"]).unwrap(),
        [Problem::LaneNotRun("e2e".into())]
    );
}

#[test]
fn a_file_that_is_not_a_roadmap_is_an_error_naming_it() {
    let root = repo();
    write(root.path(), "roadmap.json", "{}");
    let checked = check_repo(root.path(), &[]);
    assert!(
        matches!(&checked, Err(Error::Roadmap { path, .. }) if *path == root.path().join("roadmap.json")),
        "{checked:?}"
    );
}

#[test]
fn a_met_criterion_s_file_that_does_not_parse_is_read_as_such() {
    let root = repo();
    write(root.path(), "tests/a.rs", "fn {");
    let found = check_repo(root.path(), &[]).unwrap();
    assert!(
        matches!(&found[..], [Problem::Criterion { test, why: Why::NotParsed(_), .. }] if test == "tests/a.rs::works"),
        "{found:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_symlinked_folder_is_not_followed() {
    let root = repo();
    write(root.path(), "elsewhere/b.rs", BARE);
    std::os::unix::fs::symlink(
        root.path().join("elsewhere"),
        root.path().join("tests/link"),
    )
    .unwrap();
    std::os::unix::fs::symlink(root.path(), root.path().join("tests/loop")).unwrap();
    let found = check_repo(root.path(), &[]).unwrap();
    assert_eq!(
        found,
        [Problem::IgnoredWithoutReason {
            file: "elsewhere/b.rs".into(),
            test: "slow".into()
        }]
    );
}

#[test]
fn a_file_s_shape_problems_come_through() {
    let root = repo();
    let json = roadmap_json("tests/a.rs::works", true).replace("roadmap-now-a", "a");
    write(root.path(), "roadmap.json", &json);
    assert_eq!(
        check_repo(root.path(), &[]).unwrap(),
        [Problem::Shape(roadmap::Problem::OutsideItsColumn(
            "a".into()
        ))]
    );
}

#[test]
fn a_workflows_folder_that_cannot_be_read_is_an_error_naming_it() {
    let root = repo();
    write(root.path(), ".github/workflows", "not a folder");
    let checked = check_repo(root.path(), &[]);
    assert!(
        matches!(&checked, Err(Error::Io { path, .. }) if *path == root.path().join(".github/workflows")),
        "{checked:?}"
    );
}
