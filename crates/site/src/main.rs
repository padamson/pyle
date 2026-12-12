//! pyle's own landing page, built only from pyle's components: the first
//! site to use them, and the one the browser tests in crates/pyle-e2e
//! deploy and drive.

use leptos::prelude::*;
use pyle::{
    ButtonLink, Code, CodeBlock, CodeTabs, Hero, Icon, LandingPage, Prefix, Prose, PyleStyles,
    Section, Snapshot, VersionSwitcher, icons,
};

/// The snapshot this build is, from `SITE_VERSION` at build time.
const SITE_VERSION: &str = env!("SITE_VERSION");

/// Where the site is served: GitHub project Pages for padamson/pyle.
const PREFIX: &str = "/pyle";

/// The line a site's `Cargo.toml` takes pyle with.
const INSTALL_TOML: &str = r#"[dependencies]
pyle = { version = "0.1", git = "https://github.com/padamson/pyle", rev = "<sha>" }"#;

/// A deploy of one release with the `pyle` binary, as plain text.
const DEPLOY_SH: &str = "cargo install --git https://github.com/padamson/pyle --rev <sha> --locked pyle-cli\n\
     pyle add dist --as 0.15.0 --site gh --prefix /my-site --title my-site";

/// The same deploy as a step of a GitHub workflow, as highlighted HTML.
/// pyle's site has no highlighter in its build, so the tokens are marked by
/// hand, in the theme's accent.
const DEPLOY_YML: &str = r#"- <span style="color: var(--pyle-accent)">uses</span>: padamson/pyle/deploy@&lt;sha&gt;
  <span style="color: var(--pyle-accent)">with</span>:
    <span style="color: var(--pyle-accent)">build</span>: crates/site/dist
    <span style="color: var(--pyle-accent)">snapshot</span>: 0.15.0"#;

/// The `versions.json` that deploy writes, as highlighted HTML marked by
/// hand: its keys in the accent and its strings in the link color.
const VERSIONS_JSON: &str = r#"{
  <span style="color: var(--pyle-accent)">"latest"</span>: <span style="color: var(--pyle-link)">"0.15.0"</span>,
  <span style="color: var(--pyle-accent)">"versions"</span>: [<span style="color: var(--pyle-link)">"0.15.0"</span>, <span style="color: var(--pyle-link)">"0.14.0"</span>]
}"#;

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
                    ("GitHub Actions", Code::html(DEPLOY_YML)),
                    ("versions.json", Code::html(VERSIONS_JSON)),
                ] />
            </Section>
        </LandingPage>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
