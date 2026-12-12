//! theoria stories for the code block. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Choice, Story, story};

use super::gallery_stories::{StorySite, framed, in_a_column};
use super::{Code, CodeBlock};

/// Where a story's highlighted code comes from, for the description of
/// each story that shows some.
pub(crate) const HIGHLIGHTED_BY_HAND: &str = "pyle highlights nothing. A site's build \
     highlights its code and hands the HTML over through `Code::html`, and pyle draws \
     it as given. The highlighted code here was marked by hand, in the theme's colors; \
     a highlighter's tokens carry the colors of its own theme.";

/// A dependency line as plain text.
pub(crate) const SAMPLE_TEXT: &str = "[dependencies]\nproject-name = \"0.1\"";

/// The same lines as highlighted HTML, marked by hand in the theme's colors
/// so that they read on whichever `code` color the story has.
pub(crate) const SAMPLE_HTML: &str = "[<span style=\"color: var(--pyle-accent)\">dependencies</span>]\n\
     project-name = <span style=\"color: var(--pyle-link)\">\"0.1\"</span> \
     <span style=\"color: var(--pyle-text-muted)\"># from crates.io</span>";

/// The code block as `site` shows it: plain text, and highlighted HTML
/// under a caption.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Code block/Plain text", move || {
            framed(
                site.theme,
                in_a_column(view! { <CodeBlock code=SAMPLE_TEXT /> }),
            )
        }),
        Story::new("Code block/Highlighted, with a caption", move || {
            framed(
                site.theme,
                in_a_column(
                    view! { <CodeBlock code=Code::html(SAMPLE_HTML) caption="Cargo.toml" /> },
                ),
            )
        })
        .with_description(HIGHLIGHTED_BY_HAND),
    ]
}

/// One of the two ways a site hands over its code: through [`Code::text`]
/// (or a string), which is plain text, or through [`Code::html`].
pub(crate) type PassedAs = fn(String) -> Code;

/// The menu of the two ways, through `Code::html` first, each labelled
/// with the function a site calls, which a struct arg's Copy text names.
pub(crate) fn ways_to_pass() -> Choice<PassedAs> {
    Choice::coded([
        ("Code::html", Code::html as PassedAs),
        ("Code::text", Code::text as PassedAs),
    ])
}

/// One block, to try a caption and a line of code before they go into a
/// site.
///
/// - `caption`: the label above the box. Empty, the block has none.
/// - `code`: the code the site hands the block. It starts as highlighted
///   HTML, marked by hand: its string is in the theme's link color.
/// - `passed_as`: how the site hands it over. Through `Code::html`, the
///   block builds the markup, and the string takes its color. Through
///   `Code::text` (or as a string), the block draws plain text as written,
///   markup and all, which is what a site gets if it forgets `Code::html`.
///
/// pyle highlights nothing: a site's build does, and hands the block the
/// result. An edit draws the block again.
#[story(
    name = "Code block/Playground",
    caption = "Cargo.toml",
    code = r#"project-name = <span style="color: var(--pyle-link)">"0.1"</span>"#,
    passed_as = ways_to_pass()
)]
fn playground(
    caption: Signal<String>,
    code: Signal<String>,
    passed_as: Signal<Choice<PassedAs>>,
) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        let code = (passed_as.get().value())(code.get());
        in_a_column(view! { <CodeBlock code caption=caption.get() /> })
    })
}

/// pyle's own gallery: the code block under the default theme, and the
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

    /// Sets the text box of `story`'s arg `arg` to `value`.
    fn write(story: &Story, arg: &str, value: &str) {
        let ArgControl::Text(text) = control_of(story, arg) else {
            panic!("`{arg}` did not get a text box");
        };
        text.set(value.to_string());
    }

    /// Picks the option at `index` in the menu of `story`'s arg `passed_as`.
    fn pass_as(story: &Story, index: usize) {
        let ArgControl::Choice(menu) = control_of(story, "passed_as") else {
            panic!("`passed_as` did not get a menu");
        };
        menu.select(index);
    }

    // A tab's Copy text in the code tabs' playground names its `passed_as`
    // this way, where a plain menu would print a function's address.
    #[test]
    fn each_way_to_pass_prints_as_the_function_a_site_calls() {
        let printed =
            [ways_to_pass(), ways_to_pass().selected("Code::text")].map(|way| format!("{way:?}"));
        assert_eq!(printed, ["Code::html", "Code::text"]);
    }

    #[test]
    fn a_caption_edited_in_the_playground_is_the_one_drawn() {
        let dom = drawn_after_edits(playground, |story| write(story, "caption", "main.rs"));
        assert_eq!(dom.texts(".pyle-code-caption"), ["main.rs"], "{dom}");
    }

    #[test]
    fn the_playground_passes_its_code_through_code_html_to_start() {
        let dom = drawn_after_edits(playground, |_| {});
        assert_eq!(dom.texts("pre.pyle-code > span"), ["\"0.1\""], "{dom}");
    }

    // The block is handed the code as typed: the story adds no markup and
    // takes none away.
    #[test]
    fn code_edited_in_the_playground_is_the_html_the_block_is_handed() {
        let dom = drawn_after_edits(playground, |story| write(story, "code", "<b>cargo</b> doc"));
        assert_eq!(dom.texts("pre.pyle-code > b"), ["cargo"], "{dom}");
    }

    // What a site gets when it forgets `Code::html`.
    #[test]
    fn code_passed_as_a_string_in_the_playground_is_drawn_markup_and_all() {
        let dom = drawn_after_edits(playground, |story| pass_as(story, 1));
        assert_eq!(
            dom.find("pre.pyle-code").text_content(),
            r#"project-name = <span style="color: var(--pyle-link)">"0.1"</span>"#,
            "{dom}"
        );
    }
}
