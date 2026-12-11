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

/// One tab, as a site writes it in `tabs`.
#[derive(Clone, Debug, StoryArg)]
struct Tab {
    /// The tab's label, in its button and its `data-lang`.
    label: &'static str,
    /// The code the site hands the tab.
    code: String,
    /// How the site hands it over: through `Code::html`, the tab builds
    /// the markup; as a string, it draws plain text as written.
    passed_as: Choice<PassedAs>,
}

/// Two tabs, to try their labels and code before they go into a site.
///
/// - `first`: the tab shown when the page opens. Its code starts as
///   highlighted HTML, marked by hand: its string is in the theme's link
///   color.
/// - `second`: a tab of plain text, passed as a string.
///
/// A site gives `tabs` as a list, which theoria has no control for, so the
/// playground holds two. pyle highlights nothing: a site's build does, and
/// hands the tab the result. An edit draws the tabs again, on the first
/// tab.
#[story(
    name = "Code tabs/Playground",
    first = Tab {
        label: "Cargo.toml",
        code: r#"project-name = <span style="color: var(--pyle-link)">"0.1"</span>"#.into(),
        passed_as: ways_to_pass(),
    },
    second = Tab {
        label: "Shell",
        code: "cargo add project-name".into(),
        passed_as: ways_to_pass().selected("a string"),
    }
)]
fn playground(first: Signal<Tab>, second: Signal<Tab>) -> impl IntoView {
    let as_given = |tab: Tab| (tab.label, (tab.passed_as.value())(tab.code));
    framed(StorySite::default().theme, move || {
        let tabs = vec![as_given(first.get()), as_given(second.get())];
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

    /// The control of the field `name` of `story`'s tab `tab`.
    fn field(story: &Story, tab: &str, name: &str) -> ArgControl {
        let ArgControl::Group(fields) = control_of(story, tab) else {
            panic!("`{tab}` did not get a group of controls");
        };
        fields
            .arg(name)
            .unwrap_or_else(|| panic!("no field `{name}` in `{tab}`"))
            .control()
    }

    /// Sets the text box of the field `name` of `story`'s tab `tab`.
    fn write(story: &Story, tab: &str, name: &str, value: &str) {
        let ArgControl::Text(text) = field(story, tab, name) else {
            panic!("`{name}` in `{tab}` did not get a text box");
        };
        text.set(value.to_string());
    }

    #[test]
    fn labels_edited_in_the_playground_are_the_tabs_labels_in_order() {
        let dom = drawn_after_edits(playground, |story| {
            write(story, "first", "label", "main.rs");
            write(story, "second", "label", "build.rs");
        });
        assert_eq!(dom.texts("[role=tab]"), ["main.rs", "build.rs"], "{dom}");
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
            write(story, "first", "code", "<b>cargo</b> doc");
        });
        assert_eq!(dom.texts("[role=tabpanel] > b"), ["cargo"], "{dom}");
    }

    #[test]
    fn code_passed_as_a_string_in_the_playground_s_first_tab_is_drawn_markup_and_all() {
        let dom = drawn_after_edits(playground, |story| {
            let ArgControl::Choice(menu) = field(story, "first", "passed_as") else {
                panic!("`passed_as` in `first` did not get a menu");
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
