//! The Leptos components my project landing pages are built from, so a fix
//! lands once for every site.
//!
//! A site mounts [`PyleStyles`] once with its [`Theme`], then builds its
//! page from pyle's sections inside a [`LandingPage`], in the order it
//! wants them:
//!
//! ```
//! use leptos::prelude::*;
//! use pyle::{
//!     ButtonLink, Hero, HeroTagline, Install, LandingPage, Package, Prefix, Prose, PyleStyles,
//!     Releases, Section, Snapshot, Theme, VersionSwitcher,
//! };
//!
//! #[component]
//! fn App() -> impl IntoView {
//!     let current: Snapshot = "0.15.0".parse().expect("the build's SITE_VERSION");
//!     view! {
//!         <PyleStyles theme=Theme::default() />
//!         <LandingPage current>
//!             <VersionSwitcher current prefix=Prefix::new("/cqa-grader") />
//!             <Hero title="cqa-grader">
//!                 <HeroTagline slot>"What it does, in a line."</HeroTagline>
//!                 <ButtonLink href="https://github.com/padamson/cqa-grader" filled=true>
//!                     "Source"
//!                 </ButtonLink>
//!             </Hero>
//!             <Section id="install" title="Install" narrow=true>
//!                 <Prose>"One binary, with nothing else to install."</Prose>
//!                 <Install
//!                     repository="https://github.com/padamson/cqa-grader"
//!                     packages=vec![Package::Tool {
//!                         name: "cqa-grader",
//!                         releases: Releases::CratesIo,
//!                         binstall: false,
//!                     }]
//!                 />
//!             </Section>
//!         </LandingPage>
//!     }
//! }
//! ```
//!
//! pyle turns on no Leptos runtime. The site picks `csr`, `ssr`, or
//! `hydrate` through the feature of the same name.
//!
//! Styling is pyle's own CSS, in `@layer pyle`, with every class named
//! `pyle-*` and every value a `--pyle-*` variable the [`Theme`] sets. A
//! site's stylesheet ranks the layer below its utilities, so a class passed
//! to a component's `class` wins.

mod components;
mod theme;
mod versions;

pub use components::{
    Badge, Brand, ButtonLink, Callout, Card, CardFoot, CardGrid, Code, CodeBlock, CodeTabs,
    Columns, DEFAULT_DEV_NOTICE, FeatureCard, FeatureLinks, Figure, Footer, FooterLink, Hero,
    HeroNote, HeroTagline, Icon, Install, InstallLine, LandingPage, Lockup, Mark, PYLE, Package,
    Pill, Prose, Receipt, Releases, Roadmap, RoadmapBoard, Section, Shows, Step, StepPanel,
    VersionBar, VersionSwitcher, Wordmark, WordmarkPart, icons,
};
pub use pyle_core::{Commit, Manifest, Prefix, Snapshot, Version, roadmap};
pub use theme::{Palette, PyleStyles, Syntax, Theme, stylesheet};
pub use versions::{Notice, VersionOption, notice, version_options};

/// Every component's stories, for pyle's own theoria gallery
/// (`theoria.toml`).
#[cfg(any(test, feature = "stories"))]
pub use components::stories as all_stories;
#[cfg(any(test, feature = "stories"))]
pub use components::{StorySite, in_each_palette, playgrounds, stories_for};

/// How pyle's own mark is designed, which only its gallery and the script
/// that draws its files use (requires the `stories` feature).
#[cfg(any(test, feature = "stories"))]
pub mod design {
    pub use crate::components::gate::{Gate, MARK, small};
}
