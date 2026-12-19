//! Tests for the roadmap: what it decides, and what its first render
//! holds. Fetching main's roadmap needs a browser.

use leptos::prelude::*;
use leptotes::Dom;
use pyle_core::roadmap::{Criterion, Horizon, Item, Roadmap as Data, Status};
use pyle_core::{Prefix, Snapshot, Version};

use super::{
    LATER, Roadmap, RoadmapBoard, column_heading, column_note, criteria_label, fetches_main,
    issue_href, main_s_roadmap_url, mark, status_shown, test_href,
};
use crate::LandingPage;
use crate::components::roadmap_stories::criterion;
use crate::icons::{BOX, TICK};

const REPO: &str = "https://github.com/padamson/asbuilt";

fn item(id: &str, horizon: Horizon, status: Status, criteria: Vec<Criterion>) -> Item {
    Item {
        id: id.into(),
        title: format!("Title of {id}"),
        blurb: format!("Blurb of {id}."),
        horizon,
        status,
        issue: None,
        acceptance: criteria,
    }
}

/// A roadmap toward 0.4.0: three Now items, one done, one in progress
/// with one of two criteria met, one planned, then one item in Next and
/// one in Later.
fn data() -> Data {
    Data {
        milestone: "0.4.0".into(),
        next_milestone: "0.5.0".into(),
        themes: [("0.4.0".to_string(), "Architecture review".to_string())].into(),
        items: vec![
            item(
                "roadmap-now-done",
                Horizon::Now,
                Status::Done,
                vec![criterion("It works", "tests/a.rs::works", true)],
            ),
            Item {
                issue: Some(12),
                ..item(
                    "roadmap-now-rules",
                    Horizon::Now,
                    Status::InProgress,
                    vec![
                        criterion("Layers are checked", "tests/cli.rs::layers", true),
                        criterion("Cycles are checked", "tests/cli.rs::cycles", false),
                    ],
                )
            },
            item(
                "roadmap-now-plan",
                Horizon::Now,
                Status::Planned,
                vec![criterion("It is planned", "tests/a.rs::planned", false)],
            ),
            item(
                "roadmap-next-b",
                Horizon::Next,
                Status::Planned,
                vec![criterion("Next works", "tests/b.rs::next", false)],
            ),
            item(
                "roadmap-later-c",
                Horizon::Later,
                Status::Planned,
                Vec::new(),
            ),
        ],
    }
}

fn board_of(roadmap: Option<Data>, from_main: bool) -> Dom {
    leptotes::dom(move || {
        view! {
            <RoadmapBoard
                roadmap=Signal::stored(roadmap.clone())
                from_main=from_main
                repository=REPO
            />
        }
    })
}

fn board() -> Dom {
    board_of(Some(data()), false)
}

fn now_item(id: &str) -> Item {
    data().items.into_iter().find(|item| item.id == id).unwrap()
}

// What it decides.

#[test]
fn main_s_roadmap_lives_in_dev_under_the_prefix() {
    assert_eq!(
        main_s_roadmap_url(&Prefix::new("/cqa-grader")),
        "/cqa-grader/dev/roadmap.json"
    );
}

#[test]
fn one_criterion_is_singular() {
    assert_eq!(criteria_label(&now_item("roadmap-now-done")), "1 criterion");
}

#[test]
fn several_criteria_are_plural() {
    let item = Item {
        status: Status::Planned,
        ..now_item("roadmap-now-rules")
    };
    assert_eq!(criteria_label(&item), "2 criteria");
}

#[test]
fn an_item_in_progress_counts_its_met_criteria() {
    assert_eq!(
        criteria_label(&now_item("roadmap-now-rules")),
        "1 of 2 criteria met"
    );
}

#[test]
fn an_item_in_progress_with_one_criterion_counts_it_as_one() {
    let item = Item {
        acceptance: vec![criterion("It works", "tests/a.rs::works", false)],
        ..now_item("roadmap-now-rules")
    };
    assert_eq!(criteria_label(&item), "0 of 1 criterion met");
}

#[test]
fn an_item_with_every_criterion_met_is_marked_with_a_tick() {
    assert_eq!(mark(&now_item("roadmap-now-done")), TICK);
}

#[test]
fn an_item_with_a_criterion_still_open_is_marked_with_a_box() {
    assert_eq!(mark(&now_item("roadmap-now-rules")), BOX);
}

#[test]
fn an_item_with_no_criteria_is_marked_with_a_box() {
    assert_eq!(mark(&now_item("roadmap-later-c")), BOX);
}

#[test]
fn now_is_headed_with_its_milestone() {
    assert_eq!(column_heading(&data(), Horizon::Now), "Now · 0.4.0");
}

#[test]
fn next_is_headed_with_its_milestone() {
    assert_eq!(column_heading(&data(), Horizon::Next), "Next · 0.5.0");
}

#[test]
fn later_is_headed_with_its_name_alone() {
    assert_eq!(column_heading(&data(), Horizon::Later), "Later");
}

#[test]
fn now_s_note_is_its_milestone_s_theme() {
    assert_eq!(
        column_note(&data(), Horizon::Now),
        Some("Architecture review")
    );
}

#[test]
fn later_s_note_says_nothing_there_is_planned() {
    assert_eq!(column_note(&data(), Horizon::Later), Some(LATER));
}

#[test]
fn a_milestone_with_no_theme_has_no_note() {
    assert_eq!(column_note(&data(), Horizon::Next), None);
}

#[test]
fn a_now_item_shows_its_status() {
    assert_eq!(
        status_shown(&now_item("roadmap-now-rules")),
        Some(Status::InProgress)
    );
}

#[test]
fn an_item_in_another_column_shows_no_status() {
    assert_eq!(status_shown(&now_item("roadmap-next-b")), None);
}

#[test]
fn a_status_this_build_does_not_know_is_not_shown() {
    let item = Item {
        status: Status::Unknown,
        ..now_item("roadmap-now-rules")
    };
    assert_eq!(status_shown(&item), None);
}

#[test]
fn a_test_is_linked_to_its_file_on_main() {
    assert_eq!(
        test_href(REPO, &criterion("", "tests/cli.rs::layers", true)),
        Some(format!("{REPO}/blob/main/tests/cli.rs"))
    );
}

#[test]
fn a_test_with_no_location_is_not_linked() {
    // Main's file reaches an older snapshot unchecked, so a bad path is
    // shown, not linked to nowhere.
    assert_eq!(
        test_href(REPO, &criterion("", "docs::tests::x", true)),
        None
    );
}

#[test]
fn a_repository_given_with_a_trailing_slash_links_the_same() {
    assert_eq!(
        issue_href(&format!("{REPO}/"), 12),
        format!("{REPO}/issues/12")
    );
}

#[test]
fn a_release_build_fetches_main_s_roadmap() {
    assert!(fetches_main(Some(Snapshot::Release(Version::new(0, 4, 0)))));
}

#[test]
fn main_s_own_build_does_not_fetch_it() {
    assert!(!fetches_main(Some(Snapshot::Dev)));
}

#[test]
fn a_roadmap_outside_a_page_does_not_fetch() {
    assert!(!fetches_main(None));
}

// The board's first render.

#[test]
fn the_board_is_a_section_titled_roadmap() {
    let dom = board();
    assert_eq!(
        (
            dom.count(":scope > section#roadmap"),
            dom.texts("#roadmap-title")
        ),
        (1, vec!["Roadmap".to_string()]),
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_board() {
    let dom = leptotes::dom(|| {
        view! { <RoadmapBoard roadmap=Signal::stored(Some(data())) repository=REPO class="mt-8" /> }
    });
    assert_eq!(
        dom.find("section").attr("class"),
        Some("pyle-section mt-8"),
        "{dom}"
    );
}

#[test]
fn the_columns_are_now_next_and_later_with_their_headings() {
    let dom = board();
    assert_eq!(
        (
            dom.attrs(".pyle-roadmap-column", "id"),
            dom.texts(".pyle-roadmap-column > h3")
        ),
        (
            vec![
                Some("roadmap-now"),
                Some("roadmap-next"),
                Some("roadmap-later")
            ],
            vec![
                "Now · 0.4.0".to_string(),
                "Next · 0.5.0".to_string(),
                "Later".to_string()
            ]
        ),
        "{dom}"
    );
}

#[test]
fn each_column_holds_its_items_by_their_ids() {
    let dom = board();
    let ids: Vec<Vec<&str>> = ["#roadmap-now", "#roadmap-next", "#roadmap-later"]
        .map(|column| {
            dom.find(column)
                .find_all("li.pyle-roadmap-item")
                .into_iter()
                .filter_map(|item| item.attr("id"))
                .collect()
        })
        .into();
    assert_eq!(
        ids,
        [
            vec!["roadmap-now-done", "roadmap-now-rules", "roadmap-now-plan"],
            vec!["roadmap-next-b"],
            vec!["roadmap-later-c"]
        ],
        "{dom}"
    );
}

#[test]
fn each_item_shows_its_title_and_blurb() {
    let dom = board();
    let next = dom.find("#roadmap-next-b");
    assert_eq!(
        (next.texts("h4"), next.texts(".pyle-roadmap-blurb")),
        (
            vec!["Title of roadmap-next-b".to_string()],
            vec!["Blurb of roadmap-next-b.".to_string()]
        ),
        "{dom}"
    );
}

#[test]
fn the_columns_notes_are_now_s_theme_and_later_s_words() {
    let dom = board();
    assert_eq!(
        dom.texts("[data-roadmap-theme]"),
        ["Architecture review", LATER],
        "{dom}"
    );
}

#[test]
fn now_counts_its_done_items_in_a_progress_bar() {
    let dom = board();
    let bar = dom.find("#roadmap-now #roadmap-progress");
    assert_eq!(
        (
            bar.attr("role"),
            bar.attr("aria-label"),
            bar.attr("aria-valuenow"),
            bar.attr("aria-valuemax"),
            dom.texts(".pyle-roadmap-count")
        ),
        (
            Some("progressbar"),
            Some("0.4.0 progress"),
            Some("1"),
            Some("3"),
            vec!["1 of 3 done".to_string()]
        ),
        "{dom}"
    );
}

#[test]
fn an_empty_now_has_no_progress_bar() {
    let mut empty = data();
    empty.items.retain(|item| item.horizon != Horizon::Now);
    let dom = board_of(Some(empty), false);
    assert_eq!(dom.count(".pyle-roadmap-progress"), 0, "{dom}");
}

#[test]
fn the_progress_bar_is_filled_to_the_done_share() {
    let dom = board();
    assert_eq!(
        dom.find(".pyle-roadmap-meter-fill").style("width"),
        Some("33%"),
        "{dom}"
    );
}

#[test]
fn only_now_has_a_progress_bar() {
    assert_eq!(board().count("[role=progressbar]"), 1);
}

#[test]
fn each_now_item_shows_its_status_in_its_tone() {
    let dom = board();
    assert_eq!(
        (
            dom.attrs("[data-status]", "data-status"),
            dom.attrs("[data-status]", "class")
        ),
        (
            vec![Some("Done"), Some("In progress"), Some("Planned")],
            vec![
                Some("pyle-roadmap-status pyle-roadmap-done"),
                Some("pyle-roadmap-status pyle-roadmap-in-progress"),
                Some("pyle-roadmap-status pyle-roadmap-planned")
            ]
        ),
        "{dom}"
    );
}

#[test]
fn an_item_s_issue_is_linked_after_its_blurb() {
    let dom = board();
    assert_eq!(
        (
            dom.attrs(".pyle-roadmap-blurb a", "href"),
            dom.texts(".pyle-roadmap-blurb a")
        ),
        (
            vec![Some("https://github.com/padamson/asbuilt/issues/12")],
            vec!["#12".to_string()]
        ),
        "{dom}"
    );
}

#[test]
fn the_intro_names_now_s_milestone_then_next_s() {
    let dom = board();
    let intro = dom.find(".pyle-roadmap-intro").text();
    assert!(
        matches!(
            (intro.find("0.4.0"), intro.find("0.5.0")),
            (Some(now), Some(next)) if now < next
        ),
        "{dom}"
    );
}

#[test]
fn the_intro_links_the_changelog_on_main() {
    let dom = board();
    assert_eq!(
        dom.attrs(".pyle-roadmap-intro a", "href"),
        [Some(
            "https://github.com/padamson/asbuilt/blob/main/CHANGELOG.md"
        )],
        "{dom}"
    );
}

#[test]
fn a_roadmap_from_main_says_so_first() {
    let dom = board_of(Some(data()), true);
    assert_eq!(
        dom.find(".pyle-roadmap-intro")
            .find(":scope > :first-child")
            .attr("id"),
        Some("roadmap-current"),
        "{dom}"
    );
}

#[test]
fn a_build_s_own_roadmap_says_nothing_of_main() {
    assert_eq!(board().count("#roadmap-current"), 0);
}

#[test]
fn before_the_roadmap_is_read_the_board_is_its_heading_alone() {
    let dom = board_of(None, false);
    assert_eq!(
        (
            dom.count("#roadmap-title"),
            dom.count(".pyle-roadmap-intro, .pyle-roadmap-column")
        ),
        (1, 0),
        "{dom}"
    );
}

// The criteria.

#[test]
fn an_item_s_criteria_button_targets_its_popover() {
    let dom = board();
    let button = dom.find("#roadmap-now-rules [data-criteria-button]");
    let popover = dom.find("#roadmap-now-rules [popover]");
    assert_eq!(
        (
            button.attr("popovertarget"),
            popover.attr("id"),
            popover.attr("popover"),
            popover.attr("role")
        ),
        (
            Some("roadmap-now-rules-criteria"),
            Some("roadmap-now-rules-criteria"),
            Some("auto"),
            Some("dialog")
        ),
        "{dom}"
    );
}

#[test]
fn the_criteria_button_says_how_many_are_met_for_which_item() {
    let dom = board();
    let button = dom.find("#roadmap-now-rules [data-criteria-button]");
    assert_eq!(
        (button.text(), button.attr("aria-label")),
        (
            "1 of 2 criteria met".to_string(),
            Some("1 of 2 criteria met for Title of roadmap-now-rules")
        ),
        "{dom}"
    );
}

#[test]
fn the_popover_lists_each_criterion_marked_met_or_not() {
    let dom = board();
    let rules = dom.find("#roadmap-now-rules");
    assert_eq!(
        (
            rules.texts("[data-criterion] p"),
            rules.attrs("[data-criterion] svg", "aria-label")
        ),
        (
            vec![
                "Layers are checked".to_string(),
                "Cycles are checked".to_string()
            ],
            vec![Some("Met"), Some("Not met yet")]
        ),
        "{dom}"
    );
}

#[test]
fn a_met_criterion_links_to_its_test_and_an_open_one_names_none() {
    let dom = board();
    let rules = dom.find("#roadmap-now-rules");
    assert_eq!(
        (
            rules.attrs("[data-criterion] code a", "href"),
            rules.texts("[data-criterion] code")
        ),
        (
            vec![Some(
                "https://github.com/padamson/asbuilt/blob/main/tests/cli.rs"
            )],
            vec!["tests/cli.rs::layers".to_string()]
        ),
        "{dom}"
    );
}

#[test]
fn a_met_criterion_whose_test_has_no_location_names_it_unlinked() {
    let mut roadmap = data();
    roadmap.items[0].acceptance[0].test = "docs::tests::works".into();
    let dom = board_of(Some(roadmap), false);
    let done = dom.find("#roadmap-now-done");
    assert_eq!(
        (
            done.count("[data-criterion] code a"),
            done.texts("[data-criterion] code")
        ),
        (0, vec!["docs::tests::works".to_string()]),
        "{dom}"
    );
}

#[test]
fn the_popover_closes_from_a_named_button() {
    let dom = board();
    let close = dom.find("#roadmap-now-rules [popovertargetaction=hide]");
    assert_eq!(
        (close.attr("popovertarget"), close.attr("aria-label")),
        (Some("roadmap-now-rules-criteria"), Some("Close criteria")),
        "{dom}"
    );
}

#[test]
fn an_item_with_no_criteria_has_no_button() {
    assert_eq!(
        board()
            .find("#roadmap-later-c")
            .count("[data-criteria-button]"),
        0
    );
}

#[test]
fn every_class_the_board_carries_has_a_rule_in_the_stylesheet() {
    let dom = board_of(Some(data()), true);
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}

// The roadmap a site mounts.

/// The roadmap as a site mounts it, in a page of build `current`, or
/// outside any page. Built inside the page, which is where it reads the
/// build from.
fn mounted(current: Option<Snapshot>) -> Dom {
    let roadmap =
        || view! { <Roadmap built=data() prefix=Prefix::new("/asbuilt") repository=REPO /> };
    leptotes::dom(move || match current {
        Some(current) => view! { <LandingPage current>{roadmap()}</LandingPage> }.into_any(),
        None => roadmap().into_any(),
    })
}

#[test]
fn main_s_build_shows_its_own_roadmap_at_once() {
    let dom = mounted(Some(Snapshot::Dev));
    assert_eq!(dom.count(".pyle-roadmap-column"), 3, "{dom}");
}

#[test]
fn main_s_build_does_not_say_its_roadmap_is_main_s() {
    let dom = mounted(Some(Snapshot::Dev));
    assert_eq!(dom.count("#roadmap-current"), 0, "{dom}");
}

#[test]
fn a_release_build_waits_for_main_s_roadmap() {
    let dom = mounted(Some(Snapshot::Release(Version::new(0, 3, 0))));
    assert_eq!(dom.count(".pyle-roadmap-column"), 0, "{dom}");
}

#[test]
fn a_roadmap_outside_a_page_shows_its_own_at_once() {
    assert_eq!(mounted(None).count(".pyle-roadmap-column"), 3);
}
