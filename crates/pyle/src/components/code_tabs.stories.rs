//! theoria stories for the code tabs. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Choice, Story, StoryArg, story};

use super::code_block_stories::{HIGHLIGHTED_BY_HAND, PassedAs, SAMPLE_HTML, ways_to_pass};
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
        .with_description(HIGHLIGHTED_BY_HAND),
        Story::new("Code tabs/In a column too narrow for the row", move || {
            framed(
                site.theme,
                in_a_column(view! { <div style="max-width: 11rem">{three_tabs()}</div> }),
            )
        })
        .with_description(HIGHLIGHTED_BY_HAND),
    ]
}

fn three_tabs() -> impl IntoView {
    view! {
        <CodeTabs tabs=vec![
            ("Cargo.toml", Code::html(SAMPLE_HTML)),
            (
                "main.rs",
                "fn main() {\n    println!(\"{}\", project_name::greeting());\n}".into(),
            ),
            ("Shell", "cargo run".into()),
        ] />
    }
}

/// One tab, as a site writes it in `tabs`. A tab added in the playground
/// starts as a line of plain text.
#[derive(Clone, Debug, StoryArg)]
#[story_arg(seed = plain("main.rs", "fn main() {}"))]
struct Tab {
    /// The tab's label, in its button and its `data-lang`.
    label: &'static str,
    /// The code the site hands the tab.
    code: String,
    /// How the site hands it over: through `Code::html`, the tab builds
    /// the markup; through `Code::text` (or as a string), it draws plain
    /// text as written.
    passed_as: Choice<PassedAs>,
}

/// A tab of plain text, passed through `Code::text`.
fn plain(label: &'static str, code: &str) -> Tab {
    Tab {
        label,
        code: code.into(),
        passed_as: ways_to_pass().selected("Code::text"),
    }
}

/// The tabs a site gives, to try their labels and code before they go
/// into a site. They start as two: the first, shown when the page opens,
/// holds highlighted HTML, marked by hand (its string is in the theme's
/// link color), and the second plain text, passed through `Code::text`. Add and
/// Remove change how many there are.
///
/// pyle highlights nothing: a site's build does, and hands the tab the
/// result. An edit draws the tabs again.
#[story(
    name = "Code tabs/Playground",
    tabs = vec![
        Tab {
            label: "Cargo.toml",
            code: r#"project-name = <span style="color: var(--pyle-link)">"0.1"</span>"#.into(),
            passed_as: ways_to_pass(),
        },
        plain("Shell", "cargo add project-name"),
    ]
)]
fn playground(tabs: Signal<Vec<Tab>>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        let tabs = tabs
            .get()
            .into_iter()
            .map(|tab| (tab.label, (tab.passed_as.value())(tab.code)))
            .collect::<Vec<_>>();
        in_a_column(view! { <CodeTabs tabs /> })
    })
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
    use crate::components::test_support::{control_of, drawn_after_edits};

    /// The playground's list of tabs.
    fn tabs(story: &Story) -> theoria::ListControl {
        let ArgControl::List(list) = control_of(story, "tabs") else {
            panic!("`tabs` did not get a list");
        };
        list
    }

    /// The control of the field `name` of the playground's tab at `index`.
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

    /// Sets the text box of the field `name` of the playground's tab at
    /// `index`.
    fn write(story: &Story, index: usize, name: &str, value: &str) {
        let ArgControl::Text(text) = field(story, index, name) else {
            panic!("`{name}` in `tabs[{index}]` did not get a text box");
        };
        text.set(value.to_string());
    }

    #[test]
    fn labels_edited_in_the_playground_are_the_tabs_labels_in_order() {
        let dom = drawn_after_edits(playground, |story| {
            write(story, 0, "label", "main.rs");
            write(story, 1, "label", "build.rs");
        });
        assert_eq!(dom.texts("[role=tab]"), ["main.rs", "build.rs"], "{dom}");
    }

    #[test]
    fn a_tab_added_in_the_playground_is_drawn_after_the_others() {
        let dom = drawn_after_edits(playground, |story| tabs(story).add());
        assert_eq!(
            dom.texts("[role=tab]"),
            ["Cargo.toml", "Shell", "main.rs"],
            "{dom}"
        );
    }

    #[test]
    fn a_tab_added_in_the_playground_starts_as_plain_text() {
        let story = playground();
        tabs(&story).add();
        let ArgControl::Choice(menu) = field(&story, 2, "passed_as") else {
            panic!("`passed_as` in `tabs[2]` did not get a menu");
        };
        assert_eq!(menu.labels()[menu.selected()], "Code::text");
    }

    #[test]
    fn the_playground_s_first_tab_passes_its_code_through_code_html_to_start() {
        let dom = drawn_after_edits(playground, |_| {});
        assert_eq!(dom.texts("[role=tabpanel] > span"), ["\"0.1\""], "{dom}");
    }

    // The tab is handed the code as typed: the story adds no markup and
    // takes none away.
    #[test]
    fn code_edited_in_the_playground_s_first_tab_is_the_html_its_panel_is_handed() {
        let dom = drawn_after_edits(playground, |story| {
            write(story, 0, "code", "<b>cargo</b> doc");
        });
        assert_eq!(dom.texts("[role=tabpanel] > b"), ["cargo"], "{dom}");
    }

    #[test]
    fn code_passed_as_a_string_in_the_playground_s_first_tab_is_drawn_markup_and_all() {
        let dom = drawn_after_edits(playground, |story| {
            let ArgControl::Choice(menu) = field(story, 0, "passed_as") else {
                panic!("`passed_as` in `tabs[0]` did not get a menu");
            };
            menu.select(1);
        });
        assert_eq!(
            dom.find("[role=tabpanel]").text_content(),
            r#"project-name = <span style="color: var(--pyle-link)">"0.1"</span>"#,
            "{dom}"
        );
    }
}
