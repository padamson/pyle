//! theoria stories for the code tabs. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::code_block_stories::{HIGHLIGHTED, LINE_HTML, SAMPLE_HTML, SAMPLE_TEXT};
use super::gallery_stories::{StorySite, framed, in_a_column};
use super::{Code, CodeTabs};

/// The code tabs as `site` shows them: three tabs, the first highlighted
/// and the others plain text, and the same tabs in a column too narrow for
/// their row, where the row goes on to a second line. Picking a tab shows
/// its code.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Code tabs/Three tabs", move || {
            framed(site.theme, in_a_column(three_tabs()))
        })
        .with_description(HIGHLIGHTED),
        Story::new("Code tabs/In a column too narrow for the row", move || {
            framed(
                site.theme,
                in_a_column(view! { <div style="max-width: 11rem">{three_tabs()}</div> }),
            )
        })
        .with_description(HIGHLIGHTED),
    ]
}

fn three_tabs() -> impl IntoView {
    view! {
        <CodeTabs tabs=vec![
            ("main.rs", Code::html(SAMPLE_HTML)),
            ("Cargo.toml", SAMPLE_TEXT.into()),
            ("Shell", "cargo run".into()),
        ] />
    }
}

/// The tabs a site gives, each a label and its code, to try them before
/// they go into a site. They start as two: the first, shown when the page
/// opens, is `Html`, a line of Rust as `pyle-highlight` gives it (its
/// keyword and its string in the theme's syntax colors), and the second
/// plain `Text`. Each of a tab's `Text` and `Html` keeps code of its own,
/// so the one not picked to start is empty. Add and Remove change how many
/// tabs there are, and a tab added starts as `build.rs` with a line of
/// `Text`.
///
/// A site's build highlights its code, and hands the tab the result. An
/// edit draws the tabs again, and the tab picked stays shown.
#[story(
    name = "Code tabs/Playground",
    tabs(
        default = vec![
            ("main.rs", Code::html(LINE_HTML)),
            ("Shell", Code::text("cargo add project-name")),
        ],
        seed = ("build.rs", Code::text("fn main() {}")),
        fields = ("label", "code"),
    )
)]
fn playground(tabs: Signal<Vec<(&'static str, Code)>>) -> impl IntoView {
    framed(
        StorySite::default().theme,
        in_a_column(view! { <CodeTabs tabs /> }),
    )
}

/// pyle's own gallery: the code tabs under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use theoria::ArgControl;

    use super::*;

    #[test]
    fn labels_edited_in_the_playground_are_the_tabs_labels_in_order() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("tabs").item(0).field("0").set_text("lib.rs");
                c.arg("tabs").item(1).field("0").set_text("build.rs");
            })
        });
        assert_eq!(dom.texts("[role=tab]"), ["lib.rs", "build.rs"], "{dom}");
    }

    // A tab with no label is a button with no text and no accessible name.
    #[test]
    fn a_tab_added_in_the_playground_is_drawn_after_the_others_as_build_rs() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("tabs").add();
            })
        });
        assert_eq!(
            dom.texts("[role=tab]"),
            ["main.rs", "Shell", "build.rs"],
            "{dom}"
        );
    }

    // A tab is a pair, which the panel would head with its indices alone.
    #[test]
    fn a_tab_s_fields_in_the_playground_are_headed_label_and_code() {
        let story = playground();
        let ArgControl::List(tabs) = story.arg("tabs").expect("an arg `tabs`").control() else {
            panic!("`tabs` did not get a list");
        };
        let ArgControl::Group(tab) = tabs.items()[0].control() else {
            panic!("`tabs[0]` did not get a group of controls");
        };
        let headings = ["0", "1"].map(|field| tab.arg(field).expect("a field").label());
        assert_eq!(headings, [Some("label"), Some("code")]);
    }

    #[test]
    fn a_tab_added_in_the_playground_starts_as_a_line_of_plain_text() {
        let story = playground();
        story.controls().arg("tabs").add();
        let ArgControl::List(tabs) = story.arg("tabs").expect("an arg `tabs`").control() else {
            panic!("`tabs` did not get a list");
        };
        let ArgControl::Group(tab) = tabs.items()[2].control() else {
            panic!("`tabs[2]` did not get a group of controls");
        };
        let ArgControl::Variant(code) = tab.arg("1").expect("a field `1`").control() else {
            panic!("the code of `tabs[2]` did not get a menu of variants");
        };
        let ArgControl::Text(text) = code.arg("0").expect("a field `0`").control() else {
            panic!("the code of `tabs[2]` did not get a text box");
        };
        assert_eq!(
            (code.labels()[code.selected()], text.get_untracked()),
            ("Text", "fn main() {}".to_string())
        );
    }

    #[test]
    fn the_playground_s_first_tab_passes_its_code_through_code_html_to_start() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            dom.texts("[role=tabpanel] > span"),
            ["let", "\"pyle\""],
            "{dom}"
        );
    }

    // The tab is handed the code as typed: the story adds no markup and
    // takes none away.
    #[test]
    fn code_edited_in_the_playground_s_first_tab_is_the_html_its_panel_is_handed() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("tabs")
                    .item(0)
                    .field("1")
                    .select_label("Html")
                    .field("0")
                    .set_text("<b>cargo</b> doc");
            })
        });
        assert_eq!(dom.texts("[role=tabpanel] > b"), ["cargo"], "{dom}");
    }

    #[test]
    fn html_given_as_text_in_the_playground_s_first_tab_is_drawn_markup_and_all() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("tabs")
                    .item(0)
                    .field("1")
                    .select_label("Text")
                    .field("0")
                    .set_text(LINE_HTML);
            })
        });
        assert_eq!(
            dom.find("[role=tabpanel]").text_content(),
            LINE_HTML,
            "{dom}"
        );
    }
}
