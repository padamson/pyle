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
/// tabs there are, and a tab added starts with no label and a line of
/// `Text`.
///
/// A site's build highlights its code, and hands the tab the result. An
/// edit draws the tabs again, and the tab picked stays shown.
#[story(
    name = "Code tabs/Playground",
    tabs = vec![
        ("main.rs", Code::html(LINE_HTML)),
        ("Shell", Code::text("cargo add project-name")),
    ]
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
    use theoria::{ArgControl, Story};

    use super::*;
    use crate::components::test_support::{control_of, drawn_after_edits, type_into, write_code};

    /// The playground's list of tabs.
    fn tabs(story: &Story) -> theoria::ListControl {
        let ArgControl::List(list) = control_of(story, "tabs") else {
            panic!("`tabs` did not get a list");
        };
        list
    }

    /// The control of the tab at `index` in the playground: its label
    /// (`"0"`) or its code (`"1"`).
    fn field(story: &Story, index: usize, name: &str) -> ArgControl {
        let items = tabs(story).items();
        let ArgControl::Group(fields) = items[index].control() else {
            panic!("`tabs[{index}]` did not get a group of controls");
        };
        fields
            .arg(name)
            .unwrap_or_else(|| panic!("no field `{name}` in `tabs[{index}]`"))
            .control()
    }

    #[test]
    fn labels_edited_in_the_playground_are_the_tabs_labels_in_order() {
        let dom = drawn_after_edits(playground, |story| {
            type_into(field(story, 0, "0"), "lib.rs");
            type_into(field(story, 1, "0"), "build.rs");
        });
        assert_eq!(dom.texts("[role=tab]"), ["lib.rs", "build.rs"], "{dom}");
    }

    #[test]
    fn a_tab_added_in_the_playground_is_drawn_after_the_others() {
        let dom = drawn_after_edits(playground, |story| {
            tabs(story).add();
            type_into(field(story, 2, "0"), "build.rs");
        });
        assert_eq!(
            dom.texts("[role=tab]"),
            ["main.rs", "Shell", "build.rs"],
            "{dom}"
        );
    }

    #[test]
    fn a_tab_added_in_the_playground_starts_as_a_line_of_plain_text() {
        let story = playground();
        tabs(&story).add();
        let ArgControl::Variant(code) = field(&story, 2, "1") else {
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
        let dom = drawn_after_edits(playground, |_| {});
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
        let dom = drawn_after_edits(playground, |story| {
            write_code(field(story, 0, "1"), "Html", "<b>cargo</b> doc");
        });
        assert_eq!(dom.texts("[role=tabpanel] > b"), ["cargo"], "{dom}");
    }

    #[test]
    fn html_given_as_text_in_the_playground_s_first_tab_is_drawn_markup_and_all() {
        let dom = drawn_after_edits(playground, |story| {
            write_code(field(story, 0, "1"), "Text", LINE_HTML);
        });
        assert_eq!(
            dom.find("[role=tabpanel]").text_content(),
            LINE_HTML,
            "{dom}"
        );
    }
}
