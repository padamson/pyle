//! theoria stories for the pill. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::Pill;
use super::gallery_stories::{StorySite, framed, in_a_column};

/// The pill as `site` shows it: beside a card's heading, as a site marks a
/// feature on main's build that is in no release yet.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![Story::new("Pill/Beside a heading", move || {
        framed(
            site.theme,
            in_a_column(view! {
                <h3 style="margin: 0; color: var(--pyle-accent); font-size: 1rem">
                    "Diagrams you can explore " <Pill>"Unreleased"</Pill>
                </h3>
            }),
        )
    })]
}

/// One pill, to try its words.
///
/// - `words`: the pill's words, set in capitals.
///
/// An edit draws the pill again.
#[story(name = "Pill/Playground", words = "Unreleased")]
fn playground(words: Signal<String>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        in_a_column(view! { <Pill>{move || words.get()}</Pill> })
    })
}

/// pyle's own gallery: the pill under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_support::{drawn_after_edits, write};

    #[test]
    fn words_edited_in_the_playground_are_the_pill_s() {
        let dom = drawn_after_edits(playground, |story| write(story, "words", "New"));
        assert_eq!(dom.texts(".pyle-pill"), ["New"], "{dom}");
    }
}
