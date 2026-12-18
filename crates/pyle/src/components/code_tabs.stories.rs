//! theoria stories for the code tabs. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::code_block_stories::{HIGHLIGHTED, LINE_RUST, SAMPLE_TEXT, Snippet, sample_html};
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
            ("main.rs", Code::html(sample_html())),
            ("Cargo.toml", SAMPLE_TEXT.into()),
            ("Shell", "cargo run".into()),
        ] />
    }
}

/// The tabs a site gives, each a label and its code, to try them before
/// they go into a site. They start as two: the first, shown when the page
/// opens, a line of Rust (its keyword and its string in the theme's syntax
/// colors) in `main.rs`, and the second plain text. Each tab's `code`
/// takes its code and the file in `snippets/` that holds it, and an empty
/// file makes it plain text. Add and Remove change how many tabs there
/// are, and a tab added starts as `build.rs` with a line of Rust.
///
/// A site's build highlights its code with `pyle-highlight` and hands each
/// tab the result; the gallery runs that step here, in the browser. Copy
/// gives the tabs in brackets, where a site writes `vec![...]`, and each tab
/// as the site writes it: a tab with a file as the constant its build makes
/// from that file. An edit draws the tabs again, and the tab picked stays
/// shown.
#[story(
    name = "Code tabs/Playground",
    tabs(
        default = vec![
            ("main.rs", Snippet::in_file("main.rs", LINE_RUST)),
            ("Shell", Snippet::text("cargo add project-name")),
        ],
        seed = ("build.rs", Snippet::in_file("build.rs", "fn main() {}")),
        fields = ("label", "code"),
    )
)]
fn playground(tabs: Signal<Vec<(&'static str, Snippet)>>) -> impl IntoView {
    // A memo, so that an edit highlights each tab once, however many
    // times the tabs read them.
    let tabs = Memo::new(move |_| {
        tabs.get()
            .into_iter()
            .map(|(label, snippet)| (label, snippet.to_code()))
            .collect::<Vec<_>>()
    });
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
        let tab = story.controls().arg("tabs").item(0);
        let headings = ["0", "1"].map(|field| tab.field(field).label());
        assert_eq!(headings, [Some("label"), Some("code")]);
    }

    #[test]
    fn a_tab_added_in_the_playground_starts_as_a_line_of_rust_in_build_rs() {
        let story = playground();
        let tabs = story.controls().arg("tabs");
        tabs.add();
        let code = tabs.item(2).field("1");
        assert_eq!(
            (code.field("file").text(), code.field("code").text()),
            ("build.rs".to_string(), "fn main() {}".to_string())
        );
    }

    #[test]
    fn the_playground_s_first_tab_starts_on_a_line_of_rust_highlighted() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            dom.texts("[role=tabpanel] > span"),
            ["let", "\"pyle\""],
            "{dom}"
        );
    }

    // As Rust, `echo` would be no token at all.
    #[test]
    fn code_edited_in_the_playground_s_first_tab_is_highlighted_for_its_file_s_extension() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                let code = c.arg("tabs").item(0).field("1");
                code.field("code").set_text("echo \"hi\"");
                code.field("file").set_text("install.sh");
            })
        });
        assert_eq!(
            dom.texts("[role=tabpanel] > span"),
            ["echo", "\"hi\""],
            "{dom}"
        );
    }

    // The layout around the tabs is theoria's, so the test reads past it.
    #[test]
    fn the_playground_copies_each_tab_as_a_site_writes_it() {
        let story = playground();
        let code = story.controls().arg("tabs").code();
        let copy = code.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(
            copy,
            r#"[ ( "main.rs", Code::html(snippets::MAIN_RS), ), ( "Shell", Code::text("cargo add project-name"), ), ]"#
        );
    }
}
