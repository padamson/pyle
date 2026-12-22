//! theoria stories for the card. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::code_block_stories::{HIGHLIGHTED, Snippet};
use super::gallery_stories::{StorySite, framed, in_a_column};
use super::{Card, CardFoot, CodeBlock, Prose};

/// `children` as wide as one card of a two-column grid in a wide section:
/// the room a story gives a card on its own.
pub(crate) fn as_wide_as_a_card(children: impl IntoView) -> impl IntoView {
    in_a_column(view! { <div style="max-width: 32rem">{children}</div> })
}

/// The card as `site` shows it: one with code in its foot, and a rule, a
/// title and a paragraph.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Card/With a foot", move || {
            framed(
                site.theme,
                as_wide_as_a_card(view! {
                    <Card title="Re-exports resolved">
                        <Prose>
                            "A pub use chain lands on the module that defines the item, so the \
                             edge points where the code lives."
                        </Prose>
                        <CardFoot slot>
                            <CodeBlock code=Snippet::in_file("lib.rs", "pub use crate::model::Model;").to_code() />
                        </CardFoot>
                    </Card>
                }),
            )
        })
        .with_description(HIGHLIGHTED),
        Story::new("Card/Title and words", move || {
            framed(
                site.theme,
                as_wide_as_a_card(view! {
                    <Card title="Never edit the model">
                        <Prose>
                            "It is generated. Run the survey and commit the result; that is the "
                            "whole fix for a red check."
                        </Prose>
                    </Card>
                }),
            )
        }),
    ]
}

/// One card, to try its heading, its words, and the code in its foot.
///
/// - `title`: the card's heading.
/// - `words`: the paragraph under the heading.
/// - `foot`: the code in the card's foot, in a code block, and the file
///   in `snippets/` that holds it. It starts as TOML in `asbuilt.toml`,
///   highlighted. Empty the file, and the foot draws the same code as
///   written.
///
/// A site's build highlights a foot's code with `pyle-highlight` and hands
/// the block the result; the gallery runs that step here, in the browser.
/// Copy gives what the site writes for the foot's code. An edit draws the
/// card again.
#[story(
    name = "Card/Playground",
    title = "Externals from config",
    words = "Processes, browsers, and services the code talks to are declared once.",
    foot = Snippet::in_file("asbuilt.toml", "[externals]\nchromium = \"playwright-rs\"")
)]
fn playground(
    title: Signal<String>,
    words: Signal<String>,
    foot: Signal<Snippet>,
) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        as_wide_as_a_card(view! {
            <Card title=title.get()>
                <Prose>{move || words.get()}</Prose>
                <CardFoot slot>
                    {move || view! { <CodeBlock code=foot.get().to_code() /> }}
                </CardFoot>
            </Card>
        })
    })
}

/// pyle's own gallery: the cards under the default theme, and the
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
    fn a_card_with_a_foot_shows_its_code_highlighted() {
        let story = for_site(StorySite::default()).remove(0);
        let dom = leptotes::dom(move || story.view());
        assert_eq!(
            dom.texts(".pyle-card-foot pre.pyle-code > span"),
            ["pub", "use", "crate"],
            "{dom}"
        );
    }

    #[test]
    fn the_playground_starts_on_toml_highlighted() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            dom.texts(".pyle-card-foot pre.pyle-code > span"),
            ["externals", "chromium", "\"playwright-rs\""],
            "{dom}"
        );
    }

    #[test]
    fn a_title_edited_in_the_playground_is_the_heading_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("title").set_text("Trace");
            })
        });
        assert_eq!(dom.texts(".pyle-card-title"), ["Trace"], "{dom}");
    }

    #[test]
    fn words_edited_in_the_playground_are_the_paragraph_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("words").set_text("Every request the run made.");
            })
        });
        assert_eq!(
            dom.texts(".pyle-card > .pyle-prose"),
            ["Every request the run made."],
            "{dom}"
        );
    }

    #[test]
    fn a_file_named_in_the_playground_highlights_the_code_in_the_foot_for_its_extension() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                let foot = c.arg("foot");
                foot.field("code").set_text("echo \"hi\"");
                foot.field("file").set_text("install.sh");
            })
        });
        assert_eq!(
            dom.texts(".pyle-card-foot pre.pyle-code > span"),
            ["echo", "\"hi\""],
            "{dom}"
        );
    }
}
