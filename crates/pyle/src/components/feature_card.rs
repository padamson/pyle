//! A feature card: one feature of a project, in a card, marked when it is
//! in no release yet.

use leptos::prelude::*;

use super::card::card_box;
use super::landing_page::current_snapshot;
use super::{CardFoot, Pill, Shows};
use crate::Snapshot;

/// The feature card's rules, which [`crate::stylesheet`] puts in `@layer
/// pyle`.
pub(crate) const CSS: &str = include_str!("feature_card.css");

/// Whether a feature card is drawn on `current`, the page's build, or
/// `None` for a card outside a page: a feature in no release yet is left
/// off a release's page, and every other is drawn.
fn drawn(unreleased: bool, current: Option<Snapshot>) -> bool {
    !(unreleased && Shows::OnRelease.on(current))
}

/// A feature card: one feature of a project, in a [`crate::Card`]'s box
/// with a larger title. The children say what the feature does (paragraphs
/// of [`crate::Prose`]), a [`FeatureLinks`] row under them sends the
/// reader somewhere deeper, and a [`CardFoot`] holds the feature's code,
/// drawn last at the card's bottom, so the code of a row of cards ends on
/// one line.
///
/// A feature that is on main's build and in no release yet is marked
/// `unreleased`: an "Unreleased" [`Pill`] sits beside its title (not in
/// the heading, which names the feature alone), and a release's page (the
/// [`crate::LandingPage`] around the card says which build it is) leaves
/// the card out, so a release shows only what it ships. Main's page and a
/// card outside a page draw it. When the feature ships, drop `unreleased`
/// and the card shows on every build. The pill carries
/// `data-unreleased-badge`, for a site's tests to count. A section whose
/// features are all unreleased is left empty on a release, so a site
/// leaves that section off a release's page itself.
///
/// An attribute the component does not take, such as the `feature-*` id a
/// site's tests find the card by, is spread onto the card with `attr:`.
///
/// A site's features section is a [`crate::Section`] around a
/// [`crate::CardGrid`] of feature cards in two columns:
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{CardFoot, CardGrid, CodeBlock, Columns, FeatureCard, FeatureLinks, Prose, Section};
///
/// # let _ = || {
/// view! {
///     <Section id="features" title="What you get">
///         <CardGrid columns=Columns::Two>
///             <FeatureCard title="Serve your app from the test" attr:id="feature-serve">
///                 <Prose>"An axum router answers the browser, with no socket."</Prose>
///                 <FeatureLinks slot>
///                     <a href="#serve-walkthrough">"Step through it"</a>
///                 </FeatureLinks>
///                 <CardFoot slot>
///                     <CodeBlock code="context.route_service(app).await?;" />
///                 </CardFoot>
///             </FeatureCard>
///             <FeatureCard title="WebAuthn passkeys" unreleased=true attr:id="feature-passkeys">
///                 <Prose>"A virtual authenticator signs in without a key."</Prose>
///             </FeatureCard>
///         </CardGrid>
///     </Section>
/// }
/// # };
/// ```
#[component]
pub fn FeatureCard(
    /// The feature's name, the card's heading.
    #[prop(into)]
    title: String,
    /// Whether the feature is on main's build and in no release yet.
    #[prop(optional)]
    unreleased: bool,
    /// Links under the words, written as `<FeatureLinks slot>` among the
    /// children.
    #[prop(optional)]
    feature_links: Option<FeatureLinks>,
    /// The feature's code, at the card's bottom, written as `<CardFoot
    /// slot>` among the children.
    #[prop(optional)]
    card_foot: Option<CardFoot>,
    /// What the card says about the feature.
    children: Children,
    /// Classes for the card, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    if !drawn(unreleased, current_snapshot()) {
        return None;
    }
    let pill =
        unreleased.then(|| view! { <Pill attr:data-unreleased-badge="">"Unreleased"</Pill> });
    let links = feature_links.map(|links| {
        view! { <p class="pyle-feature-card-links">{(links.children)()}</p> }
    });
    Some(card_box(
        "pyle-feature-card",
        class,
        view! {
            <div class="pyle-feature-card-head">
                <h3 class="pyle-card-title">{title}</h3>
                {pill}
            </div>
        },
        view! { {children()} {links} },
        card_foot,
    ))
}

/// The links of a [`FeatureCard`], in a row under its words: where to read
/// more, such as a walkthrough on the page or the reference. It is a slot,
/// written among the card's children as `<FeatureLinks slot>`, and holds
/// `<a>` elements.
#[slot]
pub struct FeatureLinks {
    /// The links.
    children: Children,
}

#[cfg(test)]
#[path = "feature_card.tests.rs"]
mod tests;
