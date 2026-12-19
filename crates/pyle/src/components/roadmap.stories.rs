//! theoria stories for the roadmap. Compiled only under the `stories`
//! feature.
//!
//! `Roadmap` has no story of its own. It is the board with main's
//! `roadmap.json` fetched on a release build, and a gallery serves none,
//! so its stories would be the board's again. The browser tests drive it
//! on pyle's deployed site.

use leptos::prelude::*;
use pyle_core::roadmap::{Criterion, Horizon, Item, Roadmap as Data, Status};
use theoria::{Story, story};

use super::RoadmapBoard;
use super::gallery_stories::{StorySite, framed};

/// The repository the sample's links point into.
const REPOSITORY: &str = "https://github.com/padamson/pyle";

/// A criterion in its words, with its test, met or not.
pub(crate) fn criterion(criterion: &str, test: &str, done: bool) -> Criterion {
    Criterion {
        criterion: criterion.into(),
        test: test.into(),
        done,
    }
}

/// A sample roadmap toward 0.4.0: in Now, one item done, one in progress
/// with two of its three criteria met, and one planned; two items in Next;
/// two in Later.
pub(crate) fn sample() -> Data {
    let item = |id: &str, title: &str, blurb: &str, horizon, status, acceptance| Item {
        id: id.into(),
        title: title.into(),
        blurb: blurb.into(),
        horizon,
        status,
        issue: None,
        acceptance,
    };
    Data {
        milestone: "0.4.0".into(),
        next_milestone: "0.5.0".into(),
        themes: [
            ("0.4.0".to_string(), "Checks you can run in CI".to_string()),
            ("0.5.0".to_string(), "Reach beyond Rust".to_string()),
        ]
        .into(),
        items: vec![
            item(
                "roadmap-now-json",
                "JSON output",
                "Every command can print what it found as JSON.",
                Horizon::Now,
                Status::Done,
                vec![
                    criterion(
                        "The check prints its findings as JSON",
                        "tests/cli.rs::check_prints_json",
                        true,
                    ),
                    criterion(
                        "The JSON has a schema",
                        "src/report.rs::the_report_matches_its_schema",
                        true,
                    ),
                ],
            ),
            Item {
                issue: Some(42),
                ..item(
                    "roadmap-now-rules",
                    "Rules",
                    "Rules a project is checked against, written in its config.",
                    Horizon::Now,
                    Status::InProgress,
                    vec![
                        criterion(
                            "A layer may not reach above itself",
                            "tests/rules.rs::a_layer_may_not_reach_up",
                            true,
                        ),
                        criterion(
                            "A rule names the line that breaks it",
                            "tests/rules.rs::a_rule_names_its_line",
                            true,
                        ),
                        criterion(
                            "A cycle between modules is reported",
                            "tests/rules.rs::a_cycle_is_reported",
                            false,
                        ),
                    ],
                )
            },
            item(
                "roadmap-now-watch",
                "Watch mode",
                "Run the check again when a file changes.",
                Horizon::Now,
                Status::Planned,
                vec![criterion(
                    "A saved file runs the check again",
                    "tests/watch.rs::a_save_runs_the_check",
                    false,
                )],
            ),
            item(
                "roadmap-next-python",
                "Python projects",
                "Read a Python package as well as a crate.",
                Horizon::Next,
                Status::Planned,
                vec![criterion(
                    "A package's imports are its edges",
                    "tests/python.rs::imports_are_edges",
                    false,
                )],
            ),
            item(
                "roadmap-next-editor",
                "Editor hints",
                "Show a broken rule where the line is.",
                Horizon::Next,
                Status::Planned,
                vec![criterion(
                    "A broken rule is a diagnostic",
                    "tests/lsp.rs::a_broken_rule_is_a_diagnostic",
                    false,
                )],
            ),
            item(
                "roadmap-later-history",
                "History",
                "How a project's shape changed, release by release.",
                Horizon::Later,
                Status::Planned,
                Vec::new(),
            ),
            item(
                "roadmap-later-teams",
                "Owners",
                "Say who owns each part, and check a change against it.",
                Horizon::Later,
                Status::Planned,
                Vec::new(),
            ),
        ],
    }
}

/// The sample, as a build of the site draws it.
pub(crate) fn sample_board(from_main: bool) -> impl IntoView {
    view! {
        <RoadmapBoard
            roadmap=Signal::stored(Some(sample()))
            from_main
            repository=REPOSITORY
        />
    }
}

/// Where the sample came from, for the stories that show it.
const SAMPLE: &str = "The roadmap is a sample written for the gallery. Each criteria \
                      button opens its criteria; its links go to pyle's repository.";

/// The roadmap as `site` shows it: on main's build, which shows its own,
/// and on a release, which shows main's and says so.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Roadmap/On main", move || {
            framed(site.theme, sample_board(false))
        })
        .with_description(SAMPLE),
        Story::new("Roadmap/On a release, showing main's", move || {
            framed(site.theme, sample_board(true))
        })
        .with_description(SAMPLE),
    ]
}

/// The sample roadmap, to try the board's own settings.
///
/// - `title`: the section's heading.
/// - `from_main`: whether the board says it is showing main's roadmap, as
///   a release build does.
///
/// The roadmap itself stays the sample: its items are pyle-core types,
/// which have no controls. An edit draws the board again.
#[story(name = "Roadmap/Playground", title = "Roadmap", from_main = true)]
fn playground(title: Signal<String>, from_main: Signal<bool>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        view! {
            <RoadmapBoard
                roadmap=Signal::stored(Some(sample()))
                from_main
                repository=REPOSITORY
                title=title.get()
            />
        }
    })
}

/// pyle's own gallery: the roadmap under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_has_no_problems() {
        assert_eq!(sample().problems(), []);
    }

    #[test]
    fn a_title_edited_in_the_playground_heads_the_roadmap() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("title").set_text("Plans");
            })
        });
        assert_eq!(dom.texts("#roadmap-title"), ["Plans"], "{dom}");
    }

    #[test]
    fn turning_from_main_off_in_the_playground_drops_the_words_saying_so() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("from_main").set_bool(false);
            })
        });
        assert_eq!(dom.count("#roadmap-current"), 0, "{dom}");
    }

    #[test]
    fn the_playground_starts_saying_it_shows_main_s() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(dom.count("#roadmap-current"), 1, "{dom}");
    }
}
