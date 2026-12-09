//! A section of a landing page below the hero: a heading, then what the
//! site puts under it.

use leptos::prelude::*;

use super::classes;

/// The section's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("section.css");

/// A section: one titled part of a landing page, such as Install or How it
/// works. `title` is its heading, and the children (paragraphs of
/// [`crate::Prose`], code, a grid of cards) follow it in a column, in the
/// order given, with the same space between each.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Prose, Section};
///
/// # let _ = || {
/// view! {
///     <Section id="install" title="Install" narrow=true>
///         <Prose>"Add " <code>"pyle"</code> " to your site's dependencies."</Prose>
///     </Section>
/// }
/// # };
/// ```
#[component]
pub fn Section(
    /// The section's id, which a link to it (`#install`) and a site's tests
    /// find it by. Its heading's id is this with `-title` after it, and
    /// names the section for assistive technology.
    #[prop(into)]
    id: String,
    /// The section's heading.
    #[prop(into)]
    title: String,
    /// A column 48rem wide in place of 64rem, for a section that is one
    /// column of text and code.
    #[prop(optional)]
    narrow: bool,
    /// What the section holds, under its heading.
    children: Children,
    /// Classes for the section, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let column = if narrow {
        "pyle-section-inner pyle-section-narrow"
    } else {
        "pyle-section-inner"
    };
    let heading = format!("{id}-title");
    let named_by = heading.clone();
    view! {
        <section id=id class=classes("pyle-section", &class) aria-labelledby=named_by>
            <div class=column>
                <h2 id=heading class="pyle-section-title">{title}</h2>
                {children()}
            </div>
        </section>
    }
}

#[cfg(test)]
#[path = "section.tests.rs"]
mod tests;
