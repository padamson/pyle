//! pyle's own landing page, built only from pyle's components: the first
//! site to use them, and the one the browser tests in crates/pyle-e2e
//! deploy and drive.

use leptos::prelude::*;
use pyle::{
    Hero, Icon, LandingPage, Prefix, Prose, PyleStyles, Section, Snapshot, VersionSwitcher, icons,
};

/// The snapshot this build is, from `SITE_VERSION` at build time.
const SITE_VERSION: &str = env!("SITE_VERSION");

/// Where the site is served: GitHub project Pages for padamson/pyle.
const PREFIX: &str = "/pyle";

#[component]
fn App() -> impl IntoView {
    let current: Snapshot = SITE_VERSION.parse().expect("build.rs checked SITE_VERSION");
    view! {
        <PyleStyles />
        <LandingPage>
            <VersionSwitcher current prefix=Prefix::new(PREFIX) />
            <Hero
                title="pyle"
                tagline="The Leptos components my project landing pages are built from, so a fix lands once for every site."
            >
                <a href="https://github.com/padamson/pyle">
                    <Icon path=icons::GITHUB />
                    "Source"
                </a>
            </Hero>
            <Section id="install" title="Install" narrow=true>
                <Prose>
                    "pyle is not on crates.io. A site takes it from git, pinned to a commit; the "
                    <a href="https://github.com/padamson/pyle#readme">"README"</a>
                    " has the line for its "
                    <code>"Cargo.toml"</code>
                    "."
                </Prose>
            </Section>
        </LandingPage>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
