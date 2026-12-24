//! A card grid: cards in rows.

use leptos::prelude::*;

use super::classes;

/// The card grid's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("card_grid.css");

/// How many cards a [`CardGrid`] puts in a row once the grid is wide enough
/// for them. A narrower grid has one card in a row. The widths are the
/// grid's, not the window's, so four columns in a narrow
/// [`crate::Section`] are two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Columns {
    /// Two from 40rem wide, for cards that each hold code, as features do.
    #[default]
    Two,
    /// Three from 40rem wide, for cards of a few lines, such as rules.
    Three,
    /// Two from 37rem wide and four from 56rem, for small cards, such as
    /// files to download.
    Four,
}

/// A card grid: [`crate::Card`]s in rows, with the same space between each,
/// as many to a row as `columns` says once the grid is wide enough. The
/// cards in a row are as tall as the tallest, and a card is no wider than
/// its column whatever it holds: a long line of code scrolls inside it.
///
/// In a [`crate::Section`] the grid sits 1.5rem under what is above it,
/// where the section's other parts sit 1rem apart.
///
/// An attribute the component does not take, such as an `id` for a site's
/// tests to find the grid by, is spread onto the grid with `attr:`.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Card, CardGrid, Columns, Prose, Section};
///
/// # let _ = || {
/// view! {
///     <Section id="how-it-works" title="How it works">
///         <CardGrid columns=Columns::Three attr:id="rules">
///             <Card title="Never edit the model">
///                 <Prose>"It is generated. Run the survey and commit the result."</Prose>
///             </Card>
///             <Card title="Curated views in a sibling file">
///                 <Prose>"Hand-written views reference generated ids."</Prose>
///             </Card>
///             <Card title="Externals in the config">
///                 <Prose>"A name that matches no module is an error."</Prose>
///             </Card>
///         </CardGrid>
///     </Section>
/// }
/// # };
/// ```
#[component]
pub fn CardGrid(
    /// How many cards to a row in a wide grid: two unless the site says.
    #[prop(optional)]
    columns: Columns,
    /// The cards.
    children: Children,
    /// Classes for the grid, after pyle's own. They go on the element around
    /// the rows, so they place the grid on the page (a margin, a width) and
    /// do not change its columns or the space between its cards.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    // Two elements, since a container query reads the size of an element
    // around the one it styles.
    view! {
        <div class=classes(columns.class(), &class)>
            <div class="pyle-card-grid-cards">{children()}</div>
        </div>
    }
}

impl Columns {
    /// The grid's own classes for this many columns.
    fn class(self) -> &'static str {
        match self {
            Self::Two => "pyle-card-grid pyle-card-grid-2",
            Self::Three => "pyle-card-grid pyle-card-grid-3",
            Self::Four => "pyle-card-grid pyle-card-grid-4",
        }
    }
}

#[cfg(test)]
#[path = "card_grid.tests.rs"]
mod tests;
