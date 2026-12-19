//! pyle's own landing page, built only from pyle's components: the first
//! site to use them, and the one the browser tests in crates/pyle-e2e
//! deploy and drive.

use leptos::prelude::*;
use pyle::{
    ButtonLink, Code, CodeBlock, CodeTabs, Hero, HeroTagline, Icon, LandingPage, Prefix, Prose,
    PyleStyles, Roadmap, Section, Snapshot, VersionSwitcher, icons, roadmap,
};

/// The snapshot this build is, from `SITE_VERSION` at build time.
const SITE_VERSION: &str = env!("SITE_VERSION");

/// Where the site is served: GitHub project Pages for padamson/pyle.
const PREFIX: &str = "/pyle";

/// pyle's repository, which the roadmap links issues and tests into.
const REPOSITORY: &str = "https://github.com/padamson/pyle";

/// The roadmap this build is made with, which `build.rs` checked.
const ROADMAP: &str = include_str!("../roadmap.json");

/// The line a site's `Cargo.toml` takes pyle with.
const INSTALL_TOML: &str = r#"[dependencies]
pyle = { version = "0.1", git = "https://github.com/padamson/pyle", rev = "<sha>" }"#;

/// A deploy of one release with the `pyle` binary, as plain text.
const DEPLOY_SH: &str = "cargo install --git https://github.com/padamson/pyle --rev <sha> --locked pyle-cli\n\
     pyle add dist --as 0.15.0 --site gh --prefix /my-site --title my-site";

/// The code in `snippets/`, highlighted by `build.rs`: `DEPLOY_YML`, the
/// same deploy as a step of a GitHub workflow, and `VERSIONS_JSON`, the
/// `versions.json` that deploy writes.
mod snippets {
    include!(concat!(env!("OUT_DIR"), "/snippets.rs"));
}

#[component]
fn App() -> impl IntoView {
    let current: Snapshot = SITE_VERSION.parse().expect("build.rs checked SITE_VERSION");
    view! {
        <PyleStyles />
        <LandingPage current>
            <VersionSwitcher current prefix=Prefix::new(PREFIX) />
            <Hero title="pyle">
                <HeroTagline slot>
                    "The Leptos components my project landing pages are built from, so a fix lands once for every site."
                </HeroTagline>
                <ButtonLink href="https://github.com/padamson/pyle" filled=true>
                    <Icon path=icons::GITHUB />
                    "Source"
                </ButtonLink>
            </Hero>
            <Section id="install" title="Install" narrow=true>
                <Prose>"pyle is not on crates.io. A site takes it from git, pinned to a commit."</Prose>
                <CodeBlock code=INSTALL_TOML caption="Cargo.toml" />
                <Prose note=true>
                    "The "
                    <a href="https://github.com/padamson/pyle#readme">"README"</a>
                    " says what "
                    <code>"version"</code>
                    " is there for, and how to build a page."
                </Prose>
            </Section>
            <Section id="deploy" title="Deploy" narrow=true>
                <Prose>
                    "Each version of a site is a folder on the branch that serves it. "
                    <code>"pyle add"</code>
                    " copies a build into its folder and writes the "
                    <code>"versions.json"</code>
                    " the version switcher reads. In a GitHub workflow, pyle's action runs it and pushes."
                </Prose>
                <CodeTabs tabs=vec![
                    ("Shell", DEPLOY_SH.into()),
                    ("GitHub Actions", Code::html(snippets::DEPLOY_YML)),
                    ("versions.json", Code::html(snippets::VERSIONS_JSON)),
                ] />
            </Section>
            <Roadmap
                built=roadmap::Roadmap::from_json(ROADMAP).expect("build.rs checked roadmap.json")
                prefix=Prefix::new(PREFIX)
                repository=REPOSITORY
            />
        </LandingPage>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
