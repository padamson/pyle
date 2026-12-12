//! theoria stories for prose. Compiled only under the `stories` feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::Prose;
use super::gallery_stories::{StorySite, framed};

/// A paragraph with a code span and a link in it, the parts prose styles.
pub(crate) fn sample_prose() -> impl IntoView {
    view! {
        <Prose>
            <code>"pyle add"</code>
            " copies a build into the site, one folder per version, and "
            <code>"pyle manifest"</code>
            " lists them. The "
            <a href="#readme">"README"</a>
            " has the workflow a site runs it from."
        </Prose>
    }
}

/// Prose as `site` shows it: a paragraph, and a note under one.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Prose/Paragraph", move || {
            framed(site.theme, sample_prose())
        }),
        Story::new("Prose/Note", move || {
            framed(
                site.theme,
                view! {
                    {sample_prose()}
                    <Prose note=true>
                        "A note adds a detail to the part above it, such as the "
                        <code>"stories"</code>
                        " feature, which a site turns on for its gallery."
                    </Prose>
                },
            )
        }),
    ]
}

/// One paragraph, to try its words and the note's look.
///
/// - `words`: the paragraph's text.
/// - `note`: the paragraph set as a note.
///
/// An edit draws the paragraph again.
#[story(
    name = "Prose/Playground",
    words = "What the section says, in a paragraph or two.",
    note = false
)]
fn playground(words: Signal<String>, note: Signal<bool>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        view! { <Prose note=note.get()>{move || words.get()}</Prose> }
    })
}

/// pyle's own gallery: prose under the default theme, and the playground.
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
    fn words_edited_in_the_playground_are_the_paragraph_drawn() {
        let dom = drawn_after(playground, "words", |control| {
            let ArgControl::Text(text) = control else {
                panic!("`words` did not get a text box");
            };
            text.set("Add it to your site.".to_string());
        });
        assert_eq!(dom.texts(".pyle-prose"), ["Add it to your site."], "{dom}");
    }

    #[test]
    fn note_turned_on_in_the_playground_makes_the_paragraph_a_note() {
        let dom = drawn_after(playground, "note", |control| {
            let ArgControl::Bool(note) = control else {
                panic!("`note` did not get a checkbox");
            };
            note.set(true);
        });
        assert_eq!(dom.count(".pyle-prose-note"), 1, "{dom}");
    }
}
