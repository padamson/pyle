//! theoria stories for the section. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::gallery_stories::{StorySite, framed};
use super::prose_stories::sample_prose;
use super::{Prose, Section};

/// The sections as `site` shows them: wide, as most are, and narrow, as an
/// install section is, with a note under its paragraph.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Section/Wide", move || {
            framed(
                site.theme,
                view! {
                    <Section id="how-it-works" title="How it works">
                        {sample_prose()}
                        <Prose>
                            "A second paragraph sits the same distance under the first as "
                            "any other part of the section would."
                        </Prose>
                    </Section>
                },
            )
        }),
        Story::new("Section/Narrow", move || {
            framed(
                site.theme,
                view! {
                    <Section id="install" title="Install" narrow=true>
                        {sample_prose()}
                        <Prose note=true>
                            "A note adds a detail to the part above it, such as a feature to "
                            "turn on."
                        </Prose>
                    </Section>
                },
            )
        }),
    ]
}

/// One section with one paragraph, to try a heading and its words.
///
/// - `title`: the section's heading.
/// - `narrow`: a 48rem column in place of 64rem.
/// - `words`: the paragraph under the heading.
///
/// An edit draws the section again.
#[story(
    name = "Section/Playground",
    title = "How it works",
    narrow = false,
    words = "What the section says, in a paragraph or two."
)]
fn playground(title: Signal<String>, narrow: Signal<bool>, words: Signal<String>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        view! {
            <Section id="playground" title=title.get() narrow=narrow.get()>
                <Prose>{move || words.get()}</Prose>
            </Section>
        }
    })
}

/// pyle's own gallery: the sections under the default theme, and the
/// playground.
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
    fn a_title_edited_in_the_playground_is_the_heading_drawn() {
        let dom = drawn_after(playground, "title", |control| {
            let ArgControl::Text(text) = control else {
                panic!("`title` did not get a text box");
            };
            text.set("Install".to_string());
        });
        assert_eq!(dom.find(".pyle-section-title").text(), "Install", "{dom}");
    }

    #[test]
    fn narrow_turned_on_in_the_playground_narrows_the_column() {
        let dom = drawn_after(playground, "narrow", |control| {
            let ArgControl::Bool(narrow) = control else {
                panic!("`narrow` did not get a checkbox");
            };
            narrow.set(true);
        });
        assert_eq!(dom.count(".pyle-section-narrow"), 1, "{dom}");
    }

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
}
