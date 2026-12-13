//! A pill: a word or two in a small rounded label.

use leptos::prelude::*;

use super::classes;

/// The pill's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("pill.css");

/// A pill: a word or two in a small label with round ends, set in capitals
/// in the `accent`, on the accent faded, inside a border of it, such as
/// "Unreleased" beside a feature that is on main's build and in no release
/// yet. It sits in the line of text around it.
///
/// Its ends are round under any `radius` the [`crate::Theme`] gives above
/// zero, and square under a radius of zero.
///
/// An attribute the component does not take, such as a data attribute for
/// a site's tests to find the pill by, is spread onto the pill with `attr:`.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::Pill;
///
/// # let _ = || {
/// view! {
///     <h3>"Diagrams you can explore " <Pill attr:data-unreleased-badge="">"Unreleased"</Pill></h3>
/// }
/// # };
/// ```
#[component]
pub fn Pill(
    /// The pill's words.
    children: Children,
    /// Classes for the pill, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    view! { <span class=classes("pyle-pill", &class)>{children()}</span> }
}

#[cfg(test)]
#[path = "pill.tests.rs"]
mod tests;
