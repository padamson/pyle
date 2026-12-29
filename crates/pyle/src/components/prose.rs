//! A paragraph of prose, the words a section or a card says.

use leptos::prelude::*;

use super::classes;

/// The prose rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("prose.css");

/// Prose: a paragraph of running text, as opposed to a heading, a list, or
/// a block of code, in the theme's `text_muted`. Its children are text,
/// `<code>`, and `<a>`; pyle sets a code span in a monospace font and the
/// theme's `accent`, and a link in its `link` color, underlined. It fills
/// the column it is in, such as its section's. A note is
/// prose that adds a detail to the part above it, such as the features
/// under an install snippet: smaller, and fainter than prose.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::Prose;
///
/// # let _ = || {
/// view! {
///     <Prose>
///         <code>"pyle add"</code>
///         " copies a build into the site, as the "
///         <a href="https://github.com/padamson/pyle">"README"</a>
///         " says."
///     </Prose>
/// }
/// # };
/// ```
#[component]
pub fn Prose(
    /// The paragraph's words: text, `<code>`, and `<a>`.
    children: Children,
    /// A note, in smaller and fainter text.
    #[prop(optional)]
    note: bool,
    /// Classes for the paragraph, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let own = if note {
        "pyle-prose pyle-prose-note"
    } else {
        "pyle-prose"
    };
    view! { <p class=classes(own, &class)>{children()}</p> }
}

#[cfg(test)]
#[path = "prose.tests.rs"]
mod tests;
