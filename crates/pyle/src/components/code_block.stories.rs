//! theoria stories for the code block. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::gallery_stories::{StorySite, framed, in_a_column};
use super::{Code, CodeBlock};

/// Where a story's highlighted code comes from, for the description of
/// each story that shows some.
pub(crate) const HIGHLIGHTED: &str = "A site's build highlights its code with \
     `pyle-highlight` and hands the HTML over through `Code::html`, and each token \
     takes its color from the theme's `syntax`. The gallery runs that same step here, \
     in the browser; a site's page never does.";

/// A dependency line as plain text.
pub(crate) const SAMPLE_TEXT: &str = "[dependencies]\nproject-name = \"0.1\"";

/// A few lines of Rust with a token of every kind in them. The browser test
/// in `crates/pyle-e2e/tests/gallery.rs` holds a copy.
const SAMPLE_RUST: &str = "// The page, mounted on the body.\nstruct Page;\n\n\
     fn main() {\n    let title = \"pyle\";\n    \
     leptos::mount::mount_to_body(move || title.len() + 1);\n}";

/// A line of Rust, as the playgrounds start.
const LINE_RUST: &str = "let name = \"pyle\";";

/// [`SAMPLE_RUST`] as a site's build would hand it over.
pub(crate) fn sample_html() -> String {
    pyle_highlight::highlight(SAMPLE_RUST, "rs")
}

/// [`LINE_RUST`] as a site's build would hand it over.
pub(crate) fn line_html() -> String {
    pyle_highlight::highlight(LINE_RUST, "rs")
}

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
                    view! { <CodeBlock code=Code::html(sample_html()) caption="src/main.rs" /> },
                ),
            )
        })
        .with_description(HIGHLIGHTED),
    ]
}

/// One block, to try a caption and some code before they go into a site.
///
/// - `caption`: the label above the box. Empty, the block has none.
/// - `code`: the code the site hands the block. It starts as `Html`, a
///   line of Rust as `pyle-highlight` gives it: the block builds the
///   markup, and its keyword and its string are in the theme's syntax
///   colors. Pick `Text` and the code stays, drawn as written: the markup
///   shows as characters, which is what a site gets if it forgets
///   `Code::html`.
///
/// A site's build highlights its code, and hands the block the result; the
/// gallery runs that step here, in the browser. An edit draws the block
/// again.
#[story(
    name = "Code block/Playground",
    caption = "src/main.rs",
    code = Code::html(line_html())
)]
fn playground(caption: Signal<String>, code: Signal<Code>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        in_a_column(view! { <CodeBlock code=code.get() caption=caption.get() /> })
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
    use super::*;

    // A box of one line drops the newlines pasted into it, and code nearly
    // always has several.
    #[test]
    fn the_playground_s_code_is_a_box_of_several_lines_in_either_variant() {
        let story = playground();
        let code = story.controls().arg("code");
        let several_lines = ["Text", "Html"].map(|variant| {
            code.select_label(variant);
            (variant, code.field("0").rows().is_some())
        });
        assert_eq!(several_lines, [("Text", true), ("Html", true)]);
    }

    #[test]
    fn a_caption_edited_in_the_playground_is_the_one_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("caption").set_text("main.rs");
            })
        });
        assert_eq!(dom.texts(".pyle-code-caption"), ["main.rs"], "{dom}");
    }

    // The theme playground draws it, to show every one of `syntax`'s colors.
    #[test]
    fn the_sample_holds_a_token_of_every_kind() {
        let html = sample_html();
        let missing: Vec<pyle_highlight::Token> = pyle_highlight::Token::ALL
            .into_iter()
            .filter(|token| !html.contains(&format!("class=\"{}\"", token.class())))
            .collect();
        assert_eq!(missing, []);
    }

    #[test]
    fn the_playground_passes_its_code_through_code_html_to_start() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            dom.texts("pre.pyle-code > span"),
            ["let", "\"pyle\""],
            "{dom}"
        );
    }

    // The block is handed the code as typed: the story adds no markup and
    // takes none away.
    #[test]
    fn code_edited_in_the_playground_is_the_html_the_block_is_handed() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("code")
                    .select_label("Html")
                    .field("0")
                    .set_text("<b>cargo</b> doc");
            })
        });
        assert_eq!(dom.texts("pre.pyle-code > b"), ["cargo"], "{dom}");
    }

    // What a site gets when it forgets `Code::html`.
    #[test]
    fn picking_text_in_the_playground_draws_the_html_it_held_markup_and_all() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("code").select_label("Text");
            })
        });
        assert_eq!(
            dom.find("pre.pyle-code").text_content(),
            line_html(),
            "{dom}"
        );
    }
}
