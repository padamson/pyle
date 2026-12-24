//! A card: one item of a grid, in a box set off from the page.

use leptos::prelude::*;

use super::classes;

/// The card's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("card.css");

/// A card: one item of a [`crate::CardGrid`], such as a rule, in a box on
/// the `surface` set off from the page. A feature goes in a
/// [`crate::FeatureCard`], and a file to download in a [`crate::Receipt`].
/// `title` is its heading, an `<h3>` under a [`crate::Section`]'s `<h2>`,
/// and the children (paragraphs of [`crate::Prose`], links) follow it in a
/// column, in the order given, in smaller text than a section's.
///
/// A [`CardFoot`] among the children is drawn last, at the card's bottom,
/// wherever it is written. The cards in a row are as tall as the tallest,
/// so their feet end on one line however long the words above them are (a
/// foot of more lines starts higher).
///
/// An attribute the component does not take, such as an `id` for a site's
/// tests to find the card by, is spread onto the card with `attr:`.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Card, CardFoot, CardGrid, Prose};
///
/// # let _ = || {
/// view! {
///     <CardGrid>
///         <Card title="Same trace, same grade" attr:id="same-grade">
///             <Prose>"The same pair always gets the same report."</Prose>
///             <CardFoot slot>
///                 <Prose><a href="#example">"See a report"</a></Prose>
///             </CardFoot>
///         </Card>
///     </CardGrid>
/// }
/// # };
/// ```
#[component]
pub fn Card(
    /// The card's heading.
    #[prop(into)]
    title: String,
    /// What the card holds at its bottom, written as `<CardFoot slot>`
    /// among the children.
    #[prop(optional)]
    card_foot: Option<CardFoot>,
    /// What the card holds under its heading.
    children: Children,
    /// Classes for the card, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    card_box(
        "",
        class,
        view! { <h3 class="pyle-card-title">{title}</h3> },
        children(),
        card_foot,
    )
}

/// A card's box, for [`Card`] and the cards built on it: `pyle-card`, then
/// the card's `own` class and the site's `class`, on the box, then
/// `heading`, the `body`, and the foot, if there is one, last.
pub(crate) fn card_box(
    own: &'static str,
    class: String,
    heading: impl IntoView,
    body: impl IntoView,
    foot: Option<CardFoot>,
) -> impl IntoView {
    let foot = foot.map(|foot| view! { <div class="pyle-card-foot">{(foot.children)()}</div> });
    view! {
        <div class=classes(&format!("pyle-card {own}"), &class)>
            {heading}
            {body}
            {foot}
        </div>
    }
}

/// The foot of a [`Card`]: what the card holds at its bottom, such as the
/// code a feature shows or a link. It is a slot, written
/// among the card's children as `<CardFoot slot>`.
#[slot]
pub struct CardFoot {
    /// What the foot holds.
    children: Children,
}

#[cfg(test)]
#[path = "card.tests.rs"]
mod tests;
