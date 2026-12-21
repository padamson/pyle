//! pyle's own landing page, built only from pyle's components: the first
//! site to use them, and the one the browser tests in crates/pyle-e2e
//! deploy and drive.

use leptos::prelude::*;
use pyle::{
    ButtonLink, Code, CodeTabs, Commit, Hero, HeroTagline, Icon, Install, InstallLine, LandingPage,
    Package, Prefix, Prose, PyleStyles, Releases, Roadmap, Section, Snapshot, VersionSwitcher,
    icons, roadmap,
};

/// The snapshot this build is, from `SITE_VERSION` at build time.
const SITE_VERSION: &str = env!("SITE_VERSION");

/// The commit this build is made from, which `build.rs` found and checked.
const SITE_COMMIT: Option<&str> = option_env!("SITE_COMMIT");

/// What pyle ships: the library a site depends on, the CLI that deploys
/// it, and the Action that runs the CLI in a workflow.
const LIBRARY: Package = Package::Library {
    name: "pyle",
    releases: Releases::GitTags,
    version: env!("CARGO_PKG_VERSION"),
};
const CLI: Package = Package::Tool {
    name: "pyle-cli",
    releases: Releases::GitTags,
    binstall: false,
};
const ACTION: Package = Package::Action { path: "deploy" };

/// Where the site is served: GitHub project Pages for padamson/pyle.
const PREFIX: &str = "/pyle";

/// pyle's repository, which a site installs pyle from and the roadmap links
/// issues and tests into.
const REPOSITORY: &str = "https://github.com/padamson/pyle";

/// The roadmap this build is made with, which `build.rs` checked.
const ROADMAP: &str = include_str!("../roadmap.json");

/// The code in `snippets/`, highlighted by `build.rs`: `DEPLOY_SH`, a
/// deploy of one release with the `pyle` binary once it is installed,
/// `DEPLOY_YML`, the inputs of the same deploy as a step of a GitHub
/// workflow, and `VERSIONS_JSON`, the `versions.json` that deploy writes.
mod snippets {
    include!(concat!(env!("OUT_DIR"), "/snippets.rs"));
}

#[component]
fn App() -> impl IntoView {
    let current: Snapshot = SITE_VERSION.parse().expect("build.rs checked SITE_VERSION");
    let commit: Option<Commit> =
        SITE_COMMIT.map(|commit| commit.parse().expect("build.rs checked SITE_COMMIT"));
    let deploy = vec![
        (
            CLI.label(),
            InstallLine::new(REPOSITORY, CLI)
                .at(commit.clone())
                .then(Code::html(snippets::DEPLOY_SH))
                .into(),
        ),
        (
            ACTION.label(),
            InstallLine::new(REPOSITORY, ACTION)
                .at(commit.clone())
                .then(Code::html(snippets::DEPLOY_YML))
                .into(),
        ),
        ("versions.json", Code::html(snippets::VERSIONS_JSON)),
    ];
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
                <Prose>"pyle is not on crates.io. A site takes it from git."</Prose>
                <Install repository=REPOSITORY packages=vec![LIBRARY] commit />
                <Prose note=true>
                    "The "
                    <a href="https://github.com/padamson/pyle#readme">"README"</a>
                    " says how to pin a commit, and how to build a page."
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
                <CodeTabs tabs=deploy />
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
