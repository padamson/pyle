use super::*;

fn item(id: &str, horizon: Horizon, status: Status) -> Item {
    Item {
        id: id.into(),
        title: String::new(),
        blurb: String::new(),
        horizon,
        status,
        issue: None,
        acceptance: Vec::new(),
    }
}

fn criterion(test: &str, done: bool) -> Criterion {
    Criterion {
        criterion: format!("{test} passes"),
        test: test.into(),
        done,
    }
}

/// An item with one criterion per tick, each naming a well-formed test.
fn with_criteria(mut item: Item, ticks: &[bool]) -> Item {
    item.acceptance = ticks
        .iter()
        .enumerate()
        .map(|(i, done)| criterion(&format!("tests/a.rs::t{i}"), *done))
        .collect();
    item
}

fn roadmap(items: Vec<Item>) -> Roadmap {
    Roadmap {
        milestone: "0.4.0".into(),
        next_milestone: "0.5.0".into(),
        themes: BTreeMap::new(),
        items,
    }
}

/// A roadmap with nothing wrong: an item in each column, Now's and
/// Next's with criteria.
fn sound() -> Roadmap {
    roadmap(vec![
        with_criteria(
            item("roadmap-now-a", Horizon::Now, Status::InProgress),
            &[true, false],
        ),
        with_criteria(
            item("roadmap-next-b", Horizon::Next, Status::Planned),
            &[false],
        ),
        item("roadmap-later-c", Horizon::Later, Status::Planned),
    ])
}

const SMALL: &str = r#"{
  "milestone": "0.4.0",
  "next_milestone": "0.5.0",
  "items": [
    {
      "id": "roadmap-now-a",
      "title": "A",
      "blurb": "",
      "horizon": "now",
      "status": "in-progress",
      "acceptance": [
        {"criterion": "It works", "test": "tests/a.rs::works", "done": true},
        {"criterion": "It is fast", "test": "tests/a.rs::fast"}
      ]
    }
  ]
}"#;

// Reading.

#[test]
fn a_roadmap_is_read_from_its_json() {
    let read = Roadmap::from_json(SMALL).map(|r| (r.milestone, r.items.len()));
    assert_eq!(read, Ok(("0.4.0".to_string(), 1)));
}

#[test]
fn a_criterion_the_file_marks_done_is_ticked_and_one_it_leaves_out_is_open() {
    let ticks: Vec<bool> = Roadmap::from_json(SMALL).unwrap().items[0]
        .acceptance
        .iter()
        .map(|c| c.done)
        .collect();
    assert_eq!(ticks, [true, false]);
}

#[test]
fn text_that_is_not_json_is_not_a_roadmap() {
    assert!(matches!(
        Roadmap::from_json("{ milestone"),
        Err(NotARoadmap(reason)) if !reason.is_empty()
    ));
}

#[test]
fn json_without_the_milestones_is_not_a_roadmap() {
    assert!(matches!(
        Roadmap::from_json(r#"{"items": []}"#),
        Err(NotARoadmap(reason)) if reason.contains("milestone")
    ));
}

#[test]
fn not_a_roadmap_says_so_and_why() {
    assert_eq!(
        NotARoadmap("expected `,`".into()).to_string(),
        "not a roadmap: expected `,`"
    );
}

#[test]
fn a_roadmap_with_a_key_this_build_does_not_know_still_reads() {
    let newer = r#"{"milestone": "9.0.0", "next_milestone": "9.1.0", "owner": "x",
        "items": [{"id": "roadmap-now-a", "title": "A", "blurb": "", "horizon": "now", "eta": "soon"}]}"#;
    assert_eq!(
        Roadmap::from_json(newer).map(|r| r.milestone),
        Ok("9.0.0".to_string())
    );
}

#[test]
fn an_item_with_a_status_this_build_does_not_know_still_reads() {
    let newer = r#"{"milestone": "9.0.0", "next_milestone": "9.1.0", "items": [
        {"id": "roadmap-now-a", "title": "A", "blurb": "", "horizon": "now", "status": "blocked"}]}"#;
    assert_eq!(
        Roadmap::from_json(newer).map(|r| r.items[0].status),
        Ok(Status::Unknown)
    );
}

#[test]
fn an_item_in_a_column_this_build_does_not_know_is_in_none_it_shows() {
    let newer = r#"{"milestone": "9.0.0", "next_milestone": "9.1.0", "items": [
        {"id": "roadmap-someday-a", "title": "A", "blurb": "", "horizon": "someday"}]}"#;
    let roadmap = Roadmap::from_json(newer).unwrap();
    assert_eq!(
        Horizon::ALL.map(|horizon| roadmap.column(horizon).count()),
        [0, 0, 0]
    );
}

// Columns and themes.

#[test]
fn a_column_holds_its_own_items_in_roadmap_order() {
    let roadmap = roadmap(vec![
        item("roadmap-now-a", Horizon::Now, Status::Planned),
        item("roadmap-next-b", Horizon::Next, Status::Planned),
        item("roadmap-now-c", Horizon::Now, Status::Planned),
    ]);
    let ids: Vec<&str> = roadmap
        .column(Horizon::Now)
        .map(|item| item.id.as_str())
        .collect();
    assert_eq!(ids, ["roadmap-now-a", "roadmap-now-c"]);
}

fn themed(themes: &[(&str, &str)]) -> Roadmap {
    Roadmap {
        themes: themes
            .iter()
            .map(|(v, t)| (v.to_string(), t.to_string()))
            .collect(),
        ..roadmap(Vec::new())
    }
}

#[test]
fn now_shows_its_milestone_s_theme() {
    assert_eq!(
        themed(&[("0.4.0", "Architecture review")]).theme(Horizon::Now),
        Some("Architecture review")
    );
}

#[test]
fn next_shows_its_milestone_s_theme() {
    assert_eq!(
        themed(&[("0.5.0", "Reach beyond Rust users")]).theme(Horizon::Next),
        Some("Reach beyond Rust users")
    );
}

#[test]
fn a_theme_for_a_release_no_column_is_building_toward_is_not_shown() {
    // The milestones moved on; 0.3.0's theme does not follow them.
    assert_eq!(
        themed(&[("0.3.0", "Drop-in and readable")]).theme(Horizon::Now),
        None
    );
}

#[test]
fn a_blank_theme_is_none() {
    assert_eq!(themed(&[("0.4.0", "  ")]).theme(Horizon::Now), None);
}

#[test]
fn later_has_no_theme() {
    assert_eq!(themed(&[("0.4.0", "x")]).theme(Horizon::Later), None);
}

// Progress.

#[test]
fn the_roadmap_s_progress_counts_done_items_in_now_and_no_other_column() {
    let roadmap = roadmap(vec![
        item("roadmap-now-a", Horizon::Now, Status::Done),
        item("roadmap-now-b", Horizon::Now, Status::InProgress),
        item("roadmap-now-c", Horizon::Now, Status::Planned),
        item("roadmap-next-d", Horizon::Next, Status::Done),
    ]);
    assert_eq!(roadmap.progress(), Progress { done: 1, total: 3 });
}

#[test]
fn an_item_s_progress_counts_its_ticked_criteria() {
    let item = with_criteria(
        item("roadmap-now-a", Horizon::Now, Status::InProgress),
        &[true, false, true],
    );
    assert_eq!(item.progress(), Progress { done: 2, total: 3 });
}

#[test]
fn a_share_is_rounded_down_to_a_whole_percent() {
    assert_eq!(Progress { done: 2, total: 3 }.percent(), 66);
}

#[test]
fn all_done_is_a_hundred_percent() {
    assert_eq!(Progress { done: 4, total: 4 }.percent(), 100);
}

#[test]
fn none_of_none_is_zero_percent() {
    assert_eq!(Progress { done: 0, total: 0 }.percent(), 0);
}

// Test locations.

#[test]
fn a_test_location_is_its_file_and_its_function() {
    assert_eq!(
        criterion("crates/site/src/roadmap.rs::a_name", false).test_location(),
        Some(("crates/site/src/roadmap.rs", "a_name"))
    );
}

#[test]
fn a_test_outside_the_repository_is_not_a_location() {
    for test in [
        "/tmp/x.rs::f",
        "../other/src/lib.rs::f",
        "src/../../x.rs::f",
    ] {
        assert_eq!(criterion(test, false).test_location(), None, "{test}");
    }
}

#[test]
fn a_path_with_a_dot_part_is_not_a_location() {
    for test in ["./tests/a.rs::f", "tests/./a.rs::f"] {
        assert_eq!(criterion(test, false).test_location(), None, "{test}");
    }
}

#[test]
fn a_test_named_by_module_path_is_not_a_location() {
    // `docs::tests::name` names no file to look in.
    assert_eq!(criterion("docs::tests::name", false).test_location(), None);
}

#[test]
fn a_file_with_no_function_is_not_a_location() {
    assert_eq!(criterion("src/docs.rs::", false).test_location(), None);
}

#[test]
fn a_function_name_that_is_not_an_identifier_is_not_a_location() {
    assert_eq!(criterion("src/docs.rs::a b", false).test_location(), None);
}

#[test]
fn a_url_is_not_a_location() {
    assert_eq!(
        criterion("https://example.com/a.rs::f", false).test_location(),
        None
    );
}

#[test]
fn a_windows_path_is_not_a_location() {
    assert_eq!(criterion(r"src\docs.rs::f", false).test_location(), None);
}

#[test]
fn a_path_with_an_empty_part_is_not_a_location() {
    for test in [".rs::f", "src//docs.rs::f", "src/.rs::f"] {
        assert_eq!(criterion(test, false).test_location(), None, "{test}");
    }
}

#[test]
fn a_function_name_starting_with_a_digit_is_not_a_location() {
    assert_eq!(criterion("src/docs.rs::1f", false).test_location(), None);
}

#[test]
fn a_bare_name_is_not_a_location() {
    assert_eq!(criterion("name", false).test_location(), None);
}

// Problems.

#[test]
fn a_sound_roadmap_has_no_problems() {
    assert_eq!(sound().problems(), []);
}

#[test]
fn a_second_item_with_an_id_is_a_problem() {
    let mut roadmap = sound();
    roadmap
        .items
        .push(item("roadmap-later-c", Horizon::Later, Status::Planned));
    assert_eq!(
        roadmap.problems(),
        [Problem::DuplicateId("roadmap-later-c".into())]
    );
}

#[test]
fn an_item_whose_id_names_another_column_is_a_problem() {
    let mut roadmap = sound();
    roadmap.items[2].id = "roadmap-next-c".into();
    assert_eq!(
        roadmap.problems(),
        [Problem::OutsideItsColumn("roadmap-next-c".into())]
    );
}

#[test]
fn an_id_that_only_starts_with_the_column_s_name_is_outside_it() {
    // `roadmap-nowhere` starts with `roadmap-now` but not `roadmap-now-`.
    let mut roadmap = sound();
    roadmap.items[0].id = "roadmap-nowhere".into();
    assert_eq!(
        roadmap.problems(),
        [Problem::OutsideItsColumn("roadmap-nowhere".into())]
    );
}

#[test]
fn an_id_with_more_than_lowercase_letters_digits_and_hyphens_is_a_problem() {
    for id in ["roadmap-now-my item", "roadmap-now-A", "roadmap-now-a_b"] {
        let mut roadmap = sound();
        roadmap.items[0].id = id.into();
        assert_eq!(roadmap.problems(), [Problem::NotASlug(id.into())], "{id}");
    }
}

#[test]
fn an_id_ending_as_an_item_s_criteria_do_is_a_problem() {
    // The item `roadmap-now-a`'s criteria are `roadmap-now-a-criteria`.
    let mut roadmap = sound();
    roadmap.items[0].id = "roadmap-now-a-criteria".into();
    assert_eq!(
        roadmap.problems(),
        [Problem::NotASlug("roadmap-now-a-criteria".into())]
    );
}

#[test]
fn an_item_started_outside_now_is_a_problem() {
    let mut roadmap = sound();
    roadmap.items[1].status = Status::InProgress;
    assert_eq!(
        roadmap.problems(),
        [Problem::StartedOutsideNow("roadmap-next-b".into())]
    );
}

#[test]
fn a_next_item_with_no_criteria_is_a_problem() {
    let mut roadmap = sound();
    roadmap.items[1].acceptance.clear();
    assert_eq!(
        roadmap.problems(),
        [Problem::NoCriteria("roadmap-next-b".into())]
    );
}

#[test]
fn a_now_item_with_no_criteria_is_a_problem() {
    let mut roadmap = sound();
    roadmap.items[0].acceptance.clear();
    assert_eq!(
        roadmap.problems(),
        [Problem::NoCriteria("roadmap-now-a".into())]
    );
}

#[test]
fn a_criterion_naming_no_test_location_is_a_problem() {
    let mut roadmap = sound();
    roadmap.items[1].acceptance[0].test = "docs::tests::name".into();
    assert_eq!(
        roadmap.problems(),
        [Problem::NotATestLocation {
            item: "roadmap-next-b".into(),
            test: "docs::tests::name".into(),
        }]
    );
}

#[test]
fn a_criterion_left_open_on_a_done_item_is_a_problem() {
    let mut roadmap = sound();
    roadmap.items[0].status = Status::Done;
    assert_eq!(
        roadmap.problems(),
        [Problem::OpenOnADoneItem {
            item: "roadmap-now-a".into(),
            criterion: "tests/a.rs::t1 passes".into(),
        }]
    );
}

#[test]
fn a_done_item_with_every_criterion_ticked_is_sound() {
    let mut roadmap = sound();
    roadmap.items[0].status = Status::Done;
    roadmap.items[0].acceptance[1].done = true;
    assert_eq!(roadmap.problems(), []);
}

#[test]
fn problems_come_in_roadmap_order() {
    let mut roadmap = sound();
    roadmap.items[0].acceptance.clear();
    roadmap.items[1].status = Status::Done;
    assert_eq!(
        roadmap.problems(),
        [
            Problem::NoCriteria("roadmap-now-a".into()),
            Problem::StartedOutsideNow("roadmap-next-b".into()),
            Problem::OpenOnADoneItem {
                item: "roadmap-next-b".into(),
                criterion: "tests/a.rs::t0 passes".into(),
            },
        ]
    );
}

// Checking a site's file.

#[test]
fn a_file_as_the_types_write_it_has_no_problems() {
    assert_eq!(check(SMALL), Ok(Vec::new()));
}

#[test]
fn a_misspelled_key_is_not_as_written() {
    let misspelt = SMALL.replace("\"blurb\"", "\"blrub\": \"\", \"blurb\"");
    assert_eq!(check(&misspelt), Ok(vec![Problem::NotAsWritten]));
}

#[test]
fn a_criterion_written_out_as_not_done_is_not_as_written() {
    let written = SMALL.replace(
        "\"tests/a.rs::fast\"",
        "\"tests/a.rs::fast\", \"done\": false",
    );
    assert_eq!(check(&written), Ok(vec![Problem::NotAsWritten]));
}

#[test]
fn a_planned_status_written_out_is_not_as_written() {
    let written = SMALL.replace("in-progress", "planned");
    assert_eq!(check(&written), Ok(vec![Problem::NotAsWritten]));
}

#[test]
fn a_file_s_other_problems_follow_its_not_being_as_written() {
    let written = SMALL
        .replace("\"blurb\"", "\"blrub\": \"\", \"blurb\"")
        .replace("roadmap-now-a", "roadmap-next-a");
    assert_eq!(
        check(&written),
        Ok(vec![
            Problem::NotAsWritten,
            Problem::OutsideItsColumn("roadmap-next-a".into())
        ])
    );
}

#[test]
fn checking_text_that_is_not_a_roadmap_is_an_error() {
    assert!(matches!(check("[]"), Err(NotARoadmap(_))));
}

// Saying what is wrong.

#[test]
fn a_problem_with_an_item_names_the_item() {
    for problem in [
        Problem::DuplicateId("roadmap-now-a".into()),
        Problem::OutsideItsColumn("roadmap-now-a".into()),
        Problem::NotASlug("roadmap-now-a".into()),
        Problem::StartedOutsideNow("roadmap-now-a".into()),
        Problem::NoCriteria("roadmap-now-a".into()),
    ] {
        let said = problem.to_string();
        assert!(said.starts_with("roadmap-now-a: "), "{problem:?}: {said}");
    }
}

#[test]
fn a_test_that_is_no_location_is_named_with_its_item() {
    let said = Problem::NotATestLocation {
        item: "roadmap-now-a".into(),
        test: "tests::works".into(),
    }
    .to_string();
    assert!(said.starts_with("roadmap-now-a: tests::works "), "{said}");
}

#[test]
fn a_criterion_left_open_is_named_with_its_item() {
    let said = Problem::OpenOnADoneItem {
        item: "roadmap-now-a".into(),
        criterion: "It works".into(),
    }
    .to_string();
    assert!(
        said.starts_with("roadmap-now-a: ") && said.contains("\"It works\""),
        "{said}"
    );
}

#[test]
fn reading_a_file_gives_the_roadmap_with_its_problems() {
    let misspelt = SMALL.replace("\"blurb\"", "\"blrub\": \"\", \"blurb\"");
    let read = read(&misspelt).map(|(r, problems)| (r.milestone, problems));
    assert!(
        matches!(&read, Ok((milestone, problems)) if milestone == "0.4.0" && problems[..] == [Problem::NotAsWritten]),
        "{read:?}"
    );
}

#[test]
fn an_item_outside_its_column_is_told_each_column_s_prefix() {
    let said = Problem::OutsideItsColumn("roadmap-now-x".into()).to_string();
    for prefix in ["roadmap-now-", "roadmap-next-", "roadmap-later-"] {
        assert!(said.contains(prefix), "{prefix}: {said}");
    }
}
