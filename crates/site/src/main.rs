//! pyle's own landing page, built only from pyle's components: the first
//! site to use them, and the one the browser tests in crates/pyle-e2e
//! deploy and drive.

use leptos::prelude::*;
use pyle::{
    ButtonLink, Callout, CardFoot, CardGrid, Code, CodeBlock, CodeTabs, Columns, Commit,
    FeatureCard, FeatureLinks, Figure, Footer, FooterLink, Hero, HeroTagline, Icon, Install,
    InstallLine, LandingPage, PYLE, Package, Prefix, Prose, PyleStyles, Receipt, Releases, Roadmap,
    Section, Shows, Snapshot, Step, StepPanel, VersionSwitcher, icons, roadmap,
};

#[cfg(test)]
mod example;
#[cfg(test)]
mod walk;

/// The snapshot this build is, from `SITE_VERSION` at build time.
const SITE_VERSION: &str = env!("SITE_VERSION");

/// The commit this build is made from, which `build.rs` found and checked,
/// or empty outside git.
const SITE_COMMIT: &str = env!("SITE_COMMIT");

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

/// Where the footer's links go, on every build: pyle is in no registry, so
/// a release has no page of its own to link.
const FOOTER_LINKS: &[FooterLink] = &[
    FooterLink {
        label: "GitHub",
        href: REPOSITORY,
        shows: Shows::Always,
    },
    FooterLink {
        label: "README",
        href: "https://github.com/padamson/pyle#readme",
        shows: Shows::Always,
    },
    FooterLink {
        label: "Roadmap",
        href: "#roadmap",
        shows: Shows::Always,
    },
];

/// The roadmap this build is made with, which `build.rs` checked.
const ROADMAP: &str = include_str!("../roadmap.json");

/// The code in `snippets/`, highlighted by `build.rs`: `DEPLOY_SH`, a
/// deploy of one release with the `pyle` binary once it is installed,
/// `DEPLOY_YML`, the inputs of the same deploy as a step of a GitHub
/// workflow, and `VERSIONS_JSON`, the `versions.json` that deploy writes;
/// and the code of each feature card.
mod snippets {
    include!(concat!(env!("OUT_DIR"), "/snippets.rs"));
}

/// This page's own source, which `build.rs` cut from this file: `EXAMPLE`,
/// each component's name and the highlighted code of its element here.
mod shown {
    include!(concat!(env!("OUT_DIR"), "/example.rs"));
}

/// The walk a test takes through this page, which `build.rs` cut from the
/// test: `WALK`, each step's label, picture, and highlighted code, and
/// `LINE`, the line of the test's file the first step is on.
mod walked {
    include!(concat!(env!("OUT_DIR"), "/walk.rs"));
}

/// What each picture of the walk shows, one per step.
const WALK_ALTS: [&str; walked::WALK.len()] = [
    "Main's page: the version bar says it is an unreleased build and links to v0.1.0",
    "The Deploy section on its GitHub Actions tab, the step pinned to a commit",
    "A roadmap item's criteria, each ticked and naming its test",
    "The roadmap in the dark palette",
    "The page of v0.1.0, dark, with no notice in the version bar",
];

/// The cascade layers a site and pyle write their rules in, drawn in the
/// theme's colors.
const CASCADE_SVG: &str = include_str!("../figures/cascade.svg");

/// The address on GitHub of `file`, as it was in the commit this build is
/// made from.
fn source_of(file: &str) -> String {
    let commit = if SITE_COMMIT.is_empty() {
        "main"
    } else {
        SITE_COMMIT
    };
    format!("{REPOSITORY}/blob/{commit}/{file}")
}

#[component]
fn App() -> impl IntoView {
    let current: Snapshot = SITE_VERSION.parse().expect("build.rs checked SITE_VERSION");
    let commit: Option<Commit> = SITE_COMMIT.parse().ok();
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
    let example: Vec<(&'static str, Code)> = shown::EXAMPLE
        .into_iter()
        .map(|(component, code)| (component, Code::html(code)))
        .collect();
    let source = source_of("crates/site/src/main.rs");
    let test = format!(
        "{}#L{}",
        source_of("crates/pyle-e2e/tests/site.rs"),
        walked::LINE
    );
    // The walkthrough and the callout under it each link to the test.
    let receipts_test = test.clone();
    let steps: Vec<Step> = walked::WALK
        .into_iter()
        .zip(WALK_ALTS)
        .map(|((label, image, code), alt)| Step {
            label,
            code: Code::html(code),
            image,
            alt,
        })
        .collect();
    view! {
        <PyleStyles />
        <LandingPage current>
            <VersionSwitcher current prefix=Prefix::new(PREFIX) />
            <Hero title="Landing pages from Leptos components" brand=PYLE>
                <HeroTagline slot>
                    "pyle holds the components my project landing pages are built from, "
                    "so a fix lands once for every site. This page is built from them too."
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
                    " says how to pin a commit, and its guide, "
                    <a href="https://github.com/padamson/pyle#starting-a-site">"Starting a site"</a>
                    ", goes from an empty folder to a page with its own look."
                </Prose>
            </Section>
            <Section id="example" title="This page is the example" narrow=true>
                <Prose>
                    "The bar above and every section here is a pyle component. The words, the "
                    "drawing, and the order are this page's own. Here is the code that draws four "
                    "of them, cut from " <a href=source>"this page's source"</a>
                    " when it was built."
                </Prose>
                <CodeTabs tabs=example />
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
            <Section id="features" title="What you get">
                <CardGrid>
                    <FeatureCard title="A switcher for every version" attr:id="feature-switcher">
                        <Prose>
                            "Each release is a folder of its own, and the bar at the top of this "
                            "page lists every one, newest first, with main's build marked as "
                            "unreleased."
                        </Prose>
                        <FeatureLinks slot>
                            <a href="#deploy">"Deploy a version"</a>
                        </FeatureLinks>
                        <CardFoot slot>
                            <CodeBlock code=Code::html(snippets::SWITCHER_RS) />
                        </CardFoot>
                    </FeatureCard>
                    <FeatureCard title="One theme, every section" attr:id="feature-theme">
                        <Prose>
                            "A theme is the site's palettes, a corner radius, and a font. pyle's "
                            "rules sit in the cascade layer " <code>"pyle"</code>
                            ", so a site's own stylesheet wins."
                        </Prose>
                        <FeatureLinks slot>
                            <a href="#styles">"See which rule wins"</a>
                        </FeatureLinks>
                        <CardFoot slot>
                            <CodeBlock code=Code::html(snippets::THEME_RS) />
                        </CardFoot>
                    </FeatureCard>
                    <FeatureCard title="Code highlighted in the build" attr:id="feature-highlight">
                        <Prose>
                            <code>"pyle-highlight"</code>
                            " colors a site's snippets in its " <code>"build.rs"</code>
                            ", so the page ships no highlighter, and the theme colors the tokens. "
                            "This page's own snippets are colored that way."
                        </Prose>
                        <CardFoot slot>
                            <CodeBlock code=Code::html(snippets::HIGHLIGHT_RS) caption="build.rs" />
                        </CardFoot>
                    </FeatureCard>
                    <FeatureCard title="A roadmap that names its tests" attr:id="feature-roadmap">
                        <Prose>
                            "Each ticked criterion names the test that proves it, and the check "
                            "fails when that test is missing or never runs in CI."
                        </Prose>
                        <FeatureLinks slot>
                            <a href="#roadmap">"pyle's roadmap"</a>
                        </FeatureLinks>
                        <CardFoot slot>
                            <CodeBlock code=Code::html(snippets::ROADMAP_CHECK_SH) />
                        </CardFoot>
                    </FeatureCard>
                    <FeatureCard title="Your theme in a gallery" attr:id="feature-gallery">
                        <Prose>
                            "A site's theoria gallery shows every component of pyle under the "
                            "site's own theme and brand. A new site adds pyle's playgrounds to it, "
                            "to design them in."
                        </Prose>
                        <CardFoot slot>
                            <CodeBlock code=Code::html(snippets::GALLERY_RS) />
                        </CardFoot>
                    </FeatureCard>
                    <FeatureCard title="A brand shaped by hand" attr:id="feature-brand">
                        <Prose>
                            "Put a mark's settings on sliders in a theoria gallery, keep the ones you "
                            "like, and a script draws the favicon and the lockups as SVG. The design "
                            "stays in your repo, and the page ships only the result."
                        </Prose>
                        <CardFoot slot>
                            <CodeBlock code=Code::html(snippets::BRAND_RS) />
                        </CardFoot>
                    </FeatureCard>
                </CardGrid>
            </Section>
            <Section id="styles" title="Your styles win" narrow=true>
                <Prose>
                    "pyle's rules sit in one cascade layer. A site's stylesheet names the order "
                    "of the layers in one line, with " <code>"pyle"</code> " above its reset and "
                    "below its utilities."
                </Prose>
                <Figure caption="Where two rules set the same property, the one in the higher row wins.">
                    <div inner_html=CASCADE_SVG></div>
                </Figure>
            </Section>
            <Section id="walkthrough" title="Watch a test use this page">
                <Prose>
                    <a href=test>"One of this page's tests"</a>
                    ", written in Rust with "
                    <a href="https://playwright-rust.dev">"playwright-rs"</a>
                    ", opens it in Chromium and walks through it as a visitor would. "
                    "Each step shows the test's own code, with what it does and what it checks, "
                    "beside what the browser showed."
                </Prose>
                <StepPanel steps />
            </Section>
            <Callout id="receipts" title="The receipts of that walk">
                <Prose>
                    "The "
                    <a href="https://playwright-rust.dev">"playwright-rs"</a>
                    " "
                    <a href=receipts_test>"test"</a>
                    " that took the walkthrough pictures also left these files."
                </Prose>
                <CardGrid columns=Columns::Three>
                    <Receipt title="Trace" href="receipts/trace.zip">
                        <Prose>
                            "Every step, with the page as it was. Open it at "
                            <a href="https://trace.playwright.dev">"trace.playwright.dev"</a>
                            ", or with " <code>"npx playwright@latest show-trace"</code> "."
                        </Prose>
                    </Receipt>
                    <Receipt title="Network HAR" href="receipts/run.har">
                        <Prose>
                            "Every request the walk made, for a browser's network panel."
                        </Prose>
                    </Receipt>
                    <Receipt title="Accessibility tree" href="receipts/aria-snapshot.txt">
                        <Prose>"The page as a screen reader sees it."</Prose>
                    </Receipt>
                </CardGrid>
            </Callout>
            <Roadmap
                built=roadmap::Roadmap::from_json(ROADMAP).expect("build.rs checked roadmap.json")
                prefix=Prefix::new(PREFIX)
                repository=REPOSITORY
            />
            <Footer license="MIT or Apache-2.0" links=FOOTER_LINKS>
                <Prose attr:id="credits">
                    "Built with pyle, Leptos, and Trunk. The components are tested with "
                    <a href="https://github.com/padamson/leptotes">"leptotes"</a>
                    " and "
                    <a href="https://playwright-rust.dev">"playwright-rs"</a>
                    ", and shown in a "
                    <a href="https://github.com/padamson/theoria">"theoria"</a>
                    " gallery."
                </Prose>
            </Footer>
        </LandingPage>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
