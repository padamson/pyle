//! The footer: the last part of a landing page, with its links, what the
//! site says about itself, and the project's license.

use leptos::prelude::*;

use super::landing_page::current_snapshot;
use super::{Prose, Shows, classes};

/// The footer's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("footer.css");

/// A link in a [`Footer`]'s row, such as the project's repository or its
/// reference. A site writes its links as a `const` and says on which
/// builds each one shows, so a link to a crate's page waits for a release:
///
/// ```
/// use pyle::{FooterLink, Shows};
///
/// const LINKS: &[FooterLink] = &[
///     FooterLink {
///         label: "GitHub",
///         href: "https://github.com/padamson/asbuilt",
///         shows: Shows::Always,
///     },
///     FooterLink {
///         label: "crates.io",
///         href: "https://crates.io/crates/asbuilt",
///         shows: Shows::OnRelease,
///     },
/// ];
/// # let _ = LINKS;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(test, feature = "stories"),
    derive(theoria::StoryArg),
    story_arg(seed = FooterLink { label: "", href: "", shows: Shows::Always })
)]
pub struct FooterLink {
    /// The link's words.
    pub label: &'static str,
    /// Where the link goes.
    #[cfg_attr(any(test, feature = "stories"), story_arg(skip))]
    pub href: &'static str,
    /// On which builds the link shows.
    #[cfg_attr(any(test, feature = "stories"), story_arg(skip))]
    pub shows: Shows,
}

/// The footer: the last part of a landing page, and the page's `<footer>`.
/// It holds a row of [`FooterLink`]s, then the children, what the site
/// says about itself (paragraphs of [`crate::Prose`], such as credits or
/// a disclaimer), then a line naming the project's `license`. A part not
/// given is not drawn. On a page shorter than the window, the footer sits
/// at the window's bottom.
///
/// The links drawn are those that show on the build the
/// [`crate::LandingPage`] around the footer is (its `current`), in the
/// order given. A footer outside a page draws only those that show on
/// every build.
///
/// The footer and its parts have ids a site's tests can find them by:
/// `footer`, `footer-links`, and `footer-license`. `id` renames them all.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Footer, FooterLink, LandingPage, Prose, Shows, Snapshot};
///
/// const LINKS: &[FooterLink] = &[FooterLink {
///     label: "GitHub",
///     href: "https://github.com/padamson/asbuilt",
///     shows: Shows::Always,
/// }];
///
/// # let _ = || {
/// view! {
///     <LandingPage current=Snapshot::Dev>
///         <Footer license="MIT or Apache-2.0" links=LINKS>
///             <Prose attr:id="credits">
///                 "Validation, export, and layout are "
///                 <a href="https://likec4.dev">"LikeC4"</a>
///                 "'s."
///             </Prose>
///         </Footer>
///     </LandingPage>
/// }
/// # };
/// ```
#[component]
pub fn Footer(
    /// The project's license, as the end of "Licensed under", with no
    /// period.
    #[prop(into)]
    license: String,
    /// The links, in a row at the top. Each is drawn on the builds its
    /// `shows` names.
    #[prop(optional, into)]
    links: Vec<FooterLink>,
    /// What the site says about itself, between the links and the license.
    #[prop(optional)]
    children: Option<Children>,
    /// The footer's id, and the start of each of its parts' ids.
    #[prop(default = "footer".to_string(), into)]
    id: String,
    /// Classes for the `<footer>`, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let current = current_snapshot();
    let links: Vec<FooterLink> = links
        .into_iter()
        .filter(|link| link.shows.on(current))
        .collect();
    let part = |name: &str| format!("{id}-{name}");
    let links = (!links.is_empty()).then(|| {
        let drawn = links
            .into_iter()
            .map(|link| view! { <a href=link.href>{link.label}</a> })
            .collect_view();
        view! {
            <nav id=part("links") class="pyle-footer-links" aria-label="Footer">
                {drawn}
            </nav>
        }
    });
    view! {
        <footer id=id.clone() class=classes("pyle-footer", &class)>
            <div class="pyle-footer-inner">
                {links}
                {children.map(|children| children())}
                <Prose attr:id=part("license")>{format!("Licensed under {license}.")}</Prose>
            </div>
        </footer>
    }
}

#[cfg(test)]
#[path = "footer.tests.rs"]
mod tests;
