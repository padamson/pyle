//! A figure: a drawing or an image in a box, over a caption.

use leptos::prelude::*;

use super::classes;

/// The figure's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("figure.css");

/// A figure: a drawing or an image in a box on the theme's `surface`, with
/// its caption under it. The caption is a sentence or two on what the
/// figure shows, and names it for assistive technology.
///
/// The children are what the box holds. An `<img>` or an `<svg>`, straight
/// inside the box or in one element there (a link, say), is centered, and
/// one wider than the box is drawn smaller to fit. An SVG needs a `viewBox`
/// for that, and one with no `width` fills the box. An `<img>` keeps its
/// own colors. An SVG inlined in the page can read the theme's variables
/// (`fill="var(--pyle-text)"`), and so turns dark with the page. One kept in
/// a file is inlined through an element's `inner_html`.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::Figure;
///
/// # const PROGRAMS_SVG: &str = "";
/// # let _ = || {
/// view! {
///     <Figure caption="asbuilt's three crates, and what each one runs.">
///         <img src="views/context.svg" alt="The command line calls the core, which reads Rust." />
///     </Figure>
///     <Figure caption="The programs the command line runs.">
///         <div inner_html=PROGRAMS_SVG></div>
///     </Figure>
/// }
/// # };
/// ```
#[component]
pub fn Figure(
    /// What the figure shows, under the box.
    #[prop(into)]
    caption: String,
    /// The drawing or the image.
    children: Children,
    /// Classes for the figure, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    view! {
        <figure class=classes("pyle-figure", &class)>
            <div class="pyle-figure-box">{children()}</div>
            <figcaption class="pyle-figure-caption">{caption}</figcaption>
        </figure>
    }
}

#[cfg(test)]
#[path = "figure.tests.rs"]
mod tests;
