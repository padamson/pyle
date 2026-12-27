//! The opening section of a landing page: the project's brand and name,
//! what it does, its badges, and where to go next.

use leptos::prelude::*;

use super::landing_page::current_snapshot;
use super::{Lockup, Prose, classes};
use crate::{Brand, Snapshot};

/// The hero's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
/// The tagline and the note are prose as well, so their rules name the
/// column too, to outrank `.pyle-prose` wherever the two sit in the
/// stylesheet.
pub(crate) const CSS: &str = include_str!("hero.css");

/// A badge: a small image that states one fact about the project, such as
/// its version on crates.io or whether its CI passes, drawn by a service
/// such as shields.io. A [`Hero`] draws its badges in a row under its
/// words.
///
/// A site writes its badges as a `const` and says on which builds each one
/// shows, so main's build can say the crate is unreleased where a release
/// shows its version:
///
/// ```
/// use pyle::{Badge, Shows};
///
/// const BADGES: &[Badge] = &[
///     Badge {
///         src: "https://img.shields.io/badge/crates.io-unreleased-inactive",
///         alt: "crates.io: unreleased",
///         href: None,
///         shows: Shows::OnDev,
///     },
///     Badge {
///         src: "https://img.shields.io/crates/v/asbuilt.svg",
///         alt: "crates.io",
///         href: Some("https://crates.io/crates/asbuilt"),
///         shows: Shows::OnRelease,
///     },
/// ];
/// # let _ = BADGES;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(test, feature = "stories"),
    derive(theoria::StoryArg),
    story_arg(seed = Badge { src: "", alt: "", href: None, shows: Shows::Always })
)]
pub struct Badge {
    /// The image's address.
    pub src: &'static str,
    /// What the image says, for a reader who cannot see it.
    pub alt: &'static str,
    /// Where the badge goes, such as the crate's page. `None` draws the
    /// image alone.
    #[cfg_attr(any(test, feature = "stories"), story_arg(skip))]
    pub href: Option<&'static str>,
    /// On which builds the badge shows.
    #[cfg_attr(any(test, feature = "stories"), story_arg(skip))]
    pub shows: Shows,
}

/// On which builds of a site a [`Badge`] or a [`crate::FooterLink`] shows:
/// every build, main's (`dev`), or a release. The build is the
/// [`crate::LandingPage`]'s `current`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows {
    /// On every build, and outside a page, where no build is known.
    Always,
    /// On main's build only.
    OnDev,
    /// On a release only.
    OnRelease,
}

impl Shows {
    /// Whether what shows here is drawn on `current`, the page's build, or
    /// `None` outside a page.
    pub(super) fn on(self, current: Option<Snapshot>) -> bool {
        matches!(
            (self, current),
            (Shows::Always, _)
                | (Shows::OnDev, Some(Snapshot::Dev))
                | (Shows::OnRelease, Some(Snapshot::Release(_)))
        )
    }
}

/// The hero: the opening section of a landing page, and the page's
/// `<header>`. Its parts, each under the one before and all centered,
/// are the site's [`Brand`] as a [`Lockup`], the `title` (the page's
/// heading), a [`HeroTagline`] that says what the project does, a
/// [`HeroNote`] under it, a row of [`Badge`]s, and the children, where to
/// go next: [`crate::ButtonLink`]s, or plain links, which are underlined in
/// the `accent`. Each part but the title is optional, and one not given is
/// not drawn.
///
/// The badges drawn are those that show on the build the
/// [`crate::LandingPage`] around the hero is (its `current`), in the order
/// given. A hero outside a page draws only those that show on every build.
///
/// The hero and its parts have ids a site's tests can find them by:
/// `hero`, then `hero-brand`, `hero-title`, `hero-tagline`, `hero-note`,
/// and `hero-badges`. `id` renames them all: `id="top"` gives `top`,
/// `top-brand`, and so on.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Badge, Brand, ButtonLink, Glyph, Hero, HeroNote, HeroTagline, LandingPage, Shows, Snapshot};
///
/// # const BRAND: Brand = Brand {
/// #     name: "asbuilt", mark: Glyph::Path("M3 3h18v18H3z"), small_mark: None, mark_size: "1.25em",
/// #     class: "", wordmark: &[], gap: "0.3em",
/// # };
/// const BADGES: &[Badge] = &[Badge {
///     src: "https://github.com/padamson/asbuilt/actions/workflows/test.yml/badge.svg",
///     alt: "CI",
///     href: Some("https://github.com/padamson/asbuilt"),
///     shows: Shows::Always,
/// }];
///
/// # let _ = || {
/// view! {
///     <LandingPage current=Snapshot::Dev>
///         <Hero title="Architecture models that cannot drift" brand=BRAND badges=BADGES>
///             <HeroTagline slot>
///                 "asbuilt surveys a Rust code base into a "
///                 <a href="https://likec4.dev">"LikeC4"</a>
///                 " model."
///             </HeroTagline>
///             <HeroNote slot>"Nothing in the model is hand-written."</HeroNote>
///             <ButtonLink href="architecture/" filled=true>"See its architecture"</ButtonLink>
///         </Hero>
///     </LandingPage>
/// }
/// # };
/// ```
#[component]
pub fn Hero(
    /// The page's heading. Under a `brand`, which names the project, it
    /// says what the project does in a few words; with none, it is usually
    /// the project's name.
    #[prop(into)]
    title: String,
    /// The site's brand, drawn as its [`Lockup`] above the title: a
    /// [`Brand`], or an `Option` of one.
    #[prop(optional, into)]
    brand: MaybeProp<Brand>,
    /// What the project does, under the title, written as
    /// `<HeroTagline slot>` among the children.
    #[prop(optional)]
    hero_tagline: Option<HeroTagline>,
    /// A detail under the tagline, smaller and fainter, written as
    /// `<HeroNote slot>` among the children.
    #[prop(optional)]
    hero_note: Option<HeroNote>,
    /// The badges, in a row under the words. Each is drawn on the builds
    /// its `shows` names.
    #[prop(optional, into)]
    badges: Vec<Badge>,
    /// Where to go next: links or buttons, in a row at the bottom.
    #[prop(optional)]
    children: Option<Children>,
    /// The hero's id, and the start of each of its parts' ids.
    #[prop(default = "hero".to_string(), into)]
    id: String,
    /// Classes for the `<header>`, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let current = current_snapshot();
    let badges: Vec<Badge> = badges
        .into_iter()
        .filter(|badge| badge.shows.on(current))
        .collect();
    let part = |name: &str| format!("{id}-{name}");
    let brand = brand.get().map(|brand| {
        view! { <Lockup brand class="pyle-hero-brand" attr:id=part("brand") /> }
    });
    let tagline = hero_tagline.map(|tagline| {
        view! {
            <Prose class="pyle-hero-tagline" attr:id=part("tagline")>
                {(tagline.children)()}
            </Prose>
        }
    });
    let note = hero_note.map(|note| {
        view! {
            <Prose note=true class="pyle-hero-note" attr:id=part("note")>
                {(note.children)()}
            </Prose>
        }
    });
    let badges = (!badges.is_empty()).then(|| {
        let drawn = badges.into_iter().map(badge).collect_view();
        view! { <div id=part("badges") class="pyle-hero-badges">{drawn}</div> }
    });
    let actions =
        children.map(|children| view! { <div class="pyle-hero-actions">{children()}</div> });
    view! {
        <header id=id.clone() class=classes("pyle-hero", &class)>
            <div class="pyle-hero-inner">
                {brand}
                <h1 id=part("title") class="pyle-hero-title">{title}</h1>
                {tagline}
                {note}
                {badges}
                {actions}
            </div>
        </header>
    }
}

/// `badge`'s image, inside its link when it has one.
fn badge(badge: Badge) -> impl IntoView {
    let image = view! { <img src=badge.src alt=badge.alt /> };
    match badge.href {
        Some(href) => view! { <a href=href>{image}</a> }.into_any(),
        None => image.into_any(),
    }
}

/// A [`Hero`]'s tagline: what the project does, in a sentence or two under
/// the title. It is a slot, written among the hero's children as
/// `<HeroTagline slot>`, and holds prose: text, `<code>`, and links, drawn
/// as [`crate::Prose`] draws them.
#[slot]
pub struct HeroTagline {
    /// The tagline's words.
    children: Children,
}

/// A [`Hero`]'s note: a detail under the tagline, set smaller and fainter,
/// such as a rule the project keeps or that it is unofficial. It is a slot,
/// written among the hero's children as `<HeroNote slot>`, and holds prose
/// as the tagline does.
#[slot]
pub struct HeroNote {
    /// The note's words.
    children: Children,
}

#[cfg(test)]
#[path = "hero.tests.rs"]
mod tests;
