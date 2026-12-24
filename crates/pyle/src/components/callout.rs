//! A callout: a section in a tinted box, and the receipts it can hold.

use leptos::prelude::*;

use super::{Card, CardFoot, classes};

/// The callout's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("callout.css");

/// What a link to the file at `href` says: "Download" and the file's
/// extension, or only "Download" when its name has none. The end of a
/// version (`trace-v0.1.0-rc1`) is not one.
fn download_label(href: &str) -> String {
    let path = href.split(['?', '#']).next().unwrap_or_default();
    let file = path.rsplit('/').next().unwrap_or_default();
    match file.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() && is_extension(extension) => {
            format!("Download .{extension}")
        }
        _ => "Download".to_string(),
    }
}

/// Whether `end`, what follows a file name's last dot, names a kind of
/// file: letters and digits, with a letter among them.
fn is_extension(end: &str) -> bool {
    end.chars().all(|c| c.is_ascii_alphanumeric())
        && end.contains(|c: char| c.is_ascii_alphabetic())
}

/// A callout: a section of a landing page set off from the others, in a
/// box with a border and a tint of the accent, for the one claim a page
/// wants noticed, such as that the project tests its own page. `title` is
/// its heading, and the children follow it in the box, centered: a
/// paragraph or two of [`crate::Prose`], then the evidence.
///
/// The evidence is often a [`crate::CardGrid`] of [`Receipt`]s. The words
/// inside the cards are not centered, and neither is code.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Callout, CardGrid, Columns, Prose, Receipt};
///
/// # let _ = || {
/// view! {
///     <Callout id="tested" title="Tested by the binding it advertises">
///         <Prose>"playwright-rs drives this page in CI. Every run leaves these receipts:"</Prose>
///         <CardGrid columns=Columns::Three>
///             <Receipt title="Trace" href="receipts/trace.zip">
///                 <Prose>
///                     "Every step of the run. Open it in "
///                     <a href="https://trace.playwright.dev">"trace.playwright.dev"</a> "."
///                 </Prose>
///             </Receipt>
///             <Receipt title="Network HAR" href="receipts/run.har">
///                 <Prose>"Every request the run made."</Prose>
///             </Receipt>
///             <Receipt title="Accessibility tree" href="receipts/aria-snapshot.txt">
///                 <Prose>"The page's structure, as the test asserts it."</Prose>
///             </Receipt>
///         </CardGrid>
///     </Callout>
/// }
/// # };
/// ```
#[component]
pub fn Callout(
    /// The callout's id, which a link to it (`#tested`) and a site's tests
    /// find it by. Its heading's id is this with `-title` after it, and
    /// names the callout for assistive technology.
    #[prop(into)]
    id: String,
    /// The callout's heading.
    #[prop(into)]
    title: String,
    /// What the callout holds, under its heading.
    children: Children,
    /// Classes for the section around the box, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let heading = format!("{id}-title");
    let named_by = heading.clone();
    view! {
        <section id=id class=classes("pyle-section", &class) aria-labelledby=named_by>
            <div class="pyle-section-inner">
                <div class="pyle-callout-box">
                    <h2 id=heading class="pyle-section-title">{title}</h2>
                    {children()}
                </div>
            </div>
        </section>
    }
}

/// A receipt: a file a run of the project's tests left behind, such as a
/// trace or a screenshot, in a [`crate::Card`] with a link to download it.
/// The children say what the file is. The link is the card's foot, so the
/// links of a row of receipts sit on one line, and it says which kind of
/// file it saves, from the end of `href` ("Download .zip").
///
/// The site's build puts the files where `href` points, and pyle does not
/// check that they are there. An `href` with no leading slash
/// (`receipts/trace.zip`) is read against the page's own folder, so each
/// deployed version links the receipts deployed with it. A browser saves a
/// file from the page's own site, and opens one from another site where it
/// can show it.
///
/// An attribute the component does not take, such as an `id`, is spread
/// onto the card with `attr:`. [`Callout`] shows receipts in use.
#[component]
pub fn Receipt(
    /// What the file is, the card's heading.
    #[prop(into)]
    title: String,
    /// Where the file is.
    #[prop(into)]
    href: String,
    /// What the card says about the file.
    children: Children,
    /// Classes for the card, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let label = download_label(&href);
    view! {
        <Card title class>
            {children()}
            <CardFoot slot>
                <a href=href download="" class="pyle-receipt-link">
                    {label}
                </a>
            </CardFoot>
        </Card>
    }
}

#[cfg(test)]
#[path = "callout.tests.rs"]
mod tests;
