//! A link drawn as a button, for where a visitor goes next.

use leptos::prelude::*;

use super::classes;

/// The button link's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("button_link.css");

/// A button link: a link drawn as a button, for where a visitor goes next,
/// such as the docs or the source, in a [`crate::Hero`]'s row. It is an
/// `<a>`, so it opens a page and does nothing else.
///
/// A button is outlined: its words in `text`, inside a border of the
/// `accent`, faded, that turns the full `accent` under the pointer. A
/// filled button is the call to action, the one link a visitor should
/// follow first: its words in `on_accent` on the `accent`, which turns
/// `accent_hover` under the pointer. A row holds one filled button at
/// most.
///
/// An icon before the words sits 0.5rem from them. An attribute the
/// component does not take, such as an `id` for a site's tests to find it
/// by, `aria-label`, or `title`, is spread onto the link with `attr:`.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{ButtonLink, Hero, Icon, icons};
///
/// # let _ = || {
/// view! {
///     <Hero title="pyle">
///         <ButtonLink href="https://docs.rs/pyle" attr:id="cta-docs" filled=true>
///             <Icon path=icons::DOCS_RS />
///             "Docs"
///         </ButtonLink>
///         <ButtonLink href="https://github.com/padamson/pyle" attr:title="pyle on GitHub">
///             <Icon path=icons::GITHUB />
///             "Source"
///         </ButtonLink>
///     </Hero>
/// }
/// # };
/// ```
#[component]
pub fn ButtonLink(
    /// Where the button goes.
    #[prop(into)]
    href: String,
    /// The button's words, with an [`crate::Icon`] before them if it has
    /// one.
    children: Children,
    /// The call to action: filled with the accent in place of outlined.
    #[prop(optional)]
    filled: bool,
    /// Classes for the `<a>`, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let own = if filled {
        "pyle-button pyle-button-filled"
    } else {
        "pyle-button"
    };
    view! {
        <a href=href class=classes(own, &class)>
            {children()}
        </a>
    }
}

#[cfg(test)]
#[path = "button_link.tests.rs"]
mod tests;
