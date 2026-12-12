//! theoria stories for the button link. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::gallery_stories::{StorySite, framed};
use super::{ButtonLink, Icon, icons};

/// A row of buttons as a hero holds them: the call to action, filled, then
/// two outlined, the first with an icon and the second with only words.
/// Each goes to a place on the story's own page, so a click stays in the
/// gallery.
pub(crate) fn sample_buttons() -> impl IntoView {
    view! {
        <ButtonLink href="#docs" filled=true>
            <Icon path=icons::DOCS_RS />
            "Docs"
        </ButtonLink>
        <ButtonLink href="#source">
            <Icon path=icons::GITHUB />
            "Source"
        </ButtonLink>
        <ButtonLink href="#changelog">"Changelog"</ButtonLink>
    }
}

/// The button link as `site` shows it: a row of the call to action and two
/// outlined buttons.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![Story::new("Button link/A row of buttons", move || {
        framed(
            site.theme,
            view! {
                <div style="display: flex; flex-wrap: wrap; gap: 1rem; padding: 1.5rem">
                    {sample_buttons()}
                </div>
            },
        )
    })]
}

/// One button, to try its words and whether it is filled.
///
/// - `words`: the button's words.
/// - `filled`: the call to action, filled with the accent.
///
/// An edit draws the button again.
#[story(name = "Button link/Playground", words = "Get started", filled = true)]
fn playground(words: Signal<String>, filled: Signal<bool>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        view! {
            <div style="padding: 1.5rem">
                <ButtonLink href="#start" filled=filled.get()>
                    {move || words.get()}
                </ButtonLink>
            </div>
        }
    })
}

/// pyle's own gallery: the row under the default theme, and the playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use theoria::ArgControl;

    use super::*;
    use crate::components::test_support::drawn_after;

    #[test]
    fn the_row_leads_with_the_one_filled_button() {
        let dom = leptotes::dom(sample_buttons);
        assert_eq!(
            dom.attrs(".pyle-button", "class"),
            [
                Some("pyle-button pyle-button-filled"),
                Some("pyle-button"),
                Some("pyle-button")
            ],
            "{dom}"
        );
    }

    #[test]
    fn words_edited_in_the_playground_are_the_button_s() {
        let dom = drawn_after(playground, "words", |control| {
            let ArgControl::Text(text) = control else {
                panic!("`words` did not get a text box");
            };
            text.set("Read the docs".to_string());
        });
        assert_eq!(dom.texts(".pyle-button"), ["Read the docs"], "{dom}");
    }

    #[test]
    fn filled_turned_off_in_the_playground_outlines_the_button() {
        let dom = drawn_after(playground, "filled", |control| {
            let ArgControl::Bool(filled) = control else {
                panic!("`filled` did not get a checkbox");
            };
            filled.set(false);
        });
        assert_eq!(
            dom.attrs(".pyle-button", "class"),
            [Some("pyle-button")],
            "{dom}"
        );
    }
}
