//! The cascade between a site's stylesheet and pyle's, in Chromium, on
//! static pages: the site's stylesheet, then pyle's (which arrives after
//! the site's, as `PyleStyles` does), then the version bar with a utility
//! class from the site on it, a hero with two links (one holding an icon)
//! and two button links, a wide section of two paragraphs of prose, a
//! narrow section, a section of code (a block and tabs, then a block and
//! tabs in a grid narrower than their longest line), a section of card
//! grids, a section of figures, a section of a step panel, a callout with a receipt, an icon, a button
//! link, and a pill in lines of text, a lockup in a line of another color, a roadmap, and a footer.
//!
//! The Tailwind cases read stylesheets built by Tailwind 4.3.5, the release
//! the sites use, and committed beside this file
//! (`./scripts/tailwind-fixtures.sh` rebuilds them). Each opens with
//! `@layer properties;`, as a site's does once it uses a utility such as a
//! shadow, so Tailwind's lowest layer is named before the site's line.
//! Needs Chromium; run:
//!   cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --config-file .config/nextest.toml --run-ignored all

mod common;

use std::fs;

use anyhow::{Context, Result, ensure};
use leptos::prelude::*;
use playwright_rs::expect;
use playwright_rs::protocol::{AriaRole, GetByRoleOptions, Page, Viewport};
use pyle::{
    Brand, ButtonLink, Callout, Card, CardFoot, CardGrid, CodeBlock, CodeTabs, Columns,
    FeatureCard, FeatureLinks, Figure, Footer, FooterLink, Hero, HeroNote, HeroTagline, Icon,
    LandingPage, Lockup, Pill, Prefix, Prose, Receipt, RoadmapBoard, Section, Shows, Snapshot,
    Step, StepPanel, Theme, Version, VersionBar, WordmarkPart, icons, roadmap,
};

/// The site's utility on the bar, in Tailwind's arbitrary-value form so
/// that its computed color is plain.
const UTILITY_CLASS: &str = "bg-[rgb(255,0,255)]";

/// The utility's color, as a computed style.
const UTILITY: &str = "rgb(255, 0, 255)";

/// The default theme's surface, as a computed style: what the bar has
/// behind it when no rule of the site's reaches it.
const PYLE_SURFACE: &str = "rgb(246, 247, 248)";

/// A site that writes its own `base` and `utilities` layers, as asbuilt
/// does, with the line naming pyle's place: a reset that zeroes every
/// element's border, and the same utility.
const OWN_LAYERS: &str = r"@layer base, pyle, utilities;
@layer base {
  *, ::after, ::before { box-sizing: border-box; border: 0 solid; margin: 0; padding: 0; }
}
@layer utilities {
  .bg-\[rgb\(255\,0\,255\)\] { background-color: rgb(255 0 255); }
}
";

/// A site setting one of pyle's variables outside any layer, which
/// outranks every layer.
const OWN_SURFACE: &str = ":root { --pyle-surface: rgb(0 128 128); }";

/// The surface that site sets, as a computed style.
const SITE_SURFACE: &str = "rgb(0, 128, 128)";

/// The stylesheet Tailwind built from `<name>.input.css`.
fn tailwind(name: &str) -> Result<String> {
    let path = format!("{}/tests/fixtures/{name}.css", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path)
        .with_context(|| format!("read {path}; run ./scripts/tailwind-fixtures.sh"))
}

/// The hero's link with an icon in it, and the one without.
const ICON_LINK: &str = ".pyle-hero-actions a[href='#source']";
const PLAIN_LINK: &str = ".pyle-hero-actions a[href='#docs']";

/// The hero's filled button, its outlined one with an icon in it, and a
/// button in a line of text, outside any row.
const FILLED_BUTTON: &str = ".pyle-hero-actions #start";
const OUTLINED_BUTTON: &str = ".pyle-hero-actions #more";
const INLINE_BUTTON: &str = "#button-line .pyle-button";

/// The icon in a line of text, outside any row.
const INLINE_ICON: &str = "#line .pyle-icon";

/// The wide section's title, its first paragraph and that paragraph's code
/// span, link, and code span inside a link, the narrow section's column,
/// and the note in it.
const SECTION_TITLE: &str = "#wide .pyle-section-title";
const PROSE: &str = "#wide .pyle-prose >> nth=0";
const PROSE_CODE: &str = "#wide .pyle-prose > code";
const PROSE_LINK: &str = "#wide .pyle-prose a[href='#readme']";
const LINKED_CODE: &str = "#wide .pyle-prose a code";
const NARROW_COLUMN: &str = "#narrow .pyle-section-inner";
const NOTE: &str = "#narrow .pyle-prose-note";

/// The code section's block, its caption and its box, the tabs' row, the
/// tab shown and the one that is not, and the tabs' panel.
const CODE_BLOCK: &str = "#code .pyle-section-inner > .pyle-code-block";
const CAPTION: &str = "#code .pyle-section-inner > .pyle-code-block > .pyle-code-caption";
const CODE_BOX: &str = "#code .pyle-section-inner > .pyle-code-block > .pyle-code";
const TAB_ROW: &str = "#code .pyle-section-inner > .pyle-code-tabs > .pyle-code-tablist";
const TAB_SHOWN: &str = "#code .pyle-section-inner > .pyle-code-tabs [data-lang='first']";
const TAB_NOT_SHOWN: &str = "#code .pyle-section-inner > .pyle-code-tabs [data-lang='second']";
const PANEL: &str = "#code .pyle-section-inner > .pyle-code-tabs > .pyle-code-panel";

/// A line of code longer than any column on the page.
const LONG_LINE: &str = "pyle = { version = \"0.1\", git = \"https://github.com/padamson/pyle\", \
     rev = \"0123456789abcdef0123456789abcdef01234567\", features = [\"stories\"] }";

/// A grid of one `1fr` column, 20rem wide.
const ONE_TRACK: &str = "display: grid; grid-template-columns: 1fr; width: 20rem";

/// The font stack pyle sets code in, as a computed style.
const PYLE_MONOSPACE: &str = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";

/// The cards section's paragraph, its grid of two, that grid's card of a
/// short paragraph over [`LONG_LINE`] and that card's foot, its card of a
/// long paragraph over two short lines, and that card's title, paragraph,
/// and foot; then its grids of three and of four. Each grid holds one card
/// more than its columns, so a grid with too many columns shows it. Last,
/// the grid first in the features section, straight under its title.
const CARDS_PROSE: &str = "#cards .pyle-section-inner > .pyle-prose";
const TWO_GRID: &str = "#cards #two";
const SHORT_CARD: &str = "#cards #short-card";
const SHORT_CARD_FOOT: &str = "#cards #short-card .pyle-card-foot";
const LONG_CARD: &str = "#cards #long-card";
const LONG_CARD_TITLE: &str = "#cards #long-card .pyle-card-title";
const LONG_CARD_WORDS: &str = "#cards #long-card .pyle-prose";
const LONG_CARD_FOOT: &str = "#cards #long-card .pyle-card-foot";
const THREE_GRID: &str = "#cards #three";
const FOUR_GRID: &str = "#cards #four";
const FEATURES_TITLE: &str = "#features .pyle-section-title";
const FIRST_GRID: &str = "#features .pyle-card-grid";

/// The unreleased feature card first in the features section's grid: its
/// title and the pill beside it, then its words, and the two links under
/// them.
const FEATURE_TITLE: &str = "#feature-card .pyle-card-title";
const FEATURE_PILL: &str = "#feature-card .pyle-pill";
const FEATURE_WORDS: &str = "#feature-card > .pyle-prose";
const FEATURE_LINK: &str = "#feature-card .pyle-feature-card-links a:first-child";
const FEATURE_SECOND_LINK: &str = "#feature-card .pyle-feature-card-links a:nth-child(2)";

/// The unreleased feature card third in that grid, of [`LONG_TITLE`], with
/// four links too long for one row of it.
const LONG_FEATURE_TITLE: &str = "#long-feature .pyle-card-title";
const LONG_FEATURE_PILL: &str = "#long-feature .pyle-pill";
const LONG_FEATURE_LINKS: &str = "#long-feature .pyle-feature-card-links";

/// A feature's name longer than one line of its card.
const LONG_TITLE: &str = "A feature whose name runs on for longer than one line of the card \
     that holds it has room for";

/// The pill in a line of text.
const PILL: &str = "#pill-line .pyle-pill";

/// A paragraph long enough to run to several lines in a card.
const LONG_WORDS: &str = "Processes, browsers, and services the code talks to are declared \
     once, and a name that matches no module fails the survey, so a card holding these words \
     is taller than one holding a line.";

/// The bar's menu, and the arrow drawn over its right end.
const MENU: &str = "#version-select";
const MENU_ARROW: &str = ".pyle-version-menu > .pyle-icon";

/// A brand of two parts, the first in the accent.
const BRAND: Brand = Brand {
    name: "Project name",
    mark: icons::BOX,
    small_mark: None,
    mark_size: "1.25em",
    class: "",
    wordmark: &[
        WordmarkPart {
            text: "Project",
            class: "",
            axes: &[],
            accent: true,
        },
        WordmarkPart {
            text: "name",
            class: "",
            axes: &[],
            accent: false,
        },
    ],
    gap: "0.3em",
};

/// A roadmap with one Now item of each status, the one in progress with
/// one criterion met and one open, and an item in Next and in Later.
const ROADMAP: &str = r#"{"milestone": "0.4.0", "next_milestone": "0.5.0", "items": [
    {"id": "roadmap-now-done", "title": "Done", "blurb": "", "horizon": "now", "status": "done",
     "acceptance": [{"criterion": "Met", "test": "tests/a.rs::a", "done": true}]},
    {"id": "roadmap-now-going", "title": "Going", "blurb": "", "horizon": "now", "status": "in-progress",
     "acceptance": [{"criterion": "Met", "test": "tests/a.rs::b", "done": true},
                    {"criterion": "Open", "test": "tests/a.rs::c"}]},
    {"id": "roadmap-now-planned", "title": "Planned", "blurb": "", "horizon": "now",
     "acceptance": [{"criterion": "Open", "test": "tests/a.rs::d"}]},
    {"id": "roadmap-next-a", "title": "Next", "blurb": "", "horizon": "next",
     "acceptance": [{"criterion": "Open", "test": "tests/a.rs::e"}]},
    {"id": "roadmap-later-a", "title": "Later", "blurb": "", "horizon": "later"}
]}"#;

/// A tagline longer than a line of the hero's column.
const TAGLINE: &str = "What the project does, in more words than fit on one line of the \
     hero's column, so the paragraph is as wide as its rules let it be and \
     its width can be read.";

/// A page holding `site_css`, then pyle's stylesheet, then the bar with
/// `class` on it, a hero with a tagline ([`TAGLINE`]), a note, two links ([`ICON_LINK`], then
/// [`PLAIN_LINK`], whose words are in two elements) and two buttons
/// ([`FILLED_BUTTON`], then [`OUTLINED_BUTTON`], holding an icon), the
/// section `#wide` (a paragraph with a code span, a link, and a code span
/// inside a link, then a second paragraph), the section `#narrow` (a paragraph, then a note), the narrow section `#code`
/// (a captioned block of [`LONG_LINE`], tabs `first` and `second`, then two
/// grids of one column 20rem wide, `#block-grid` holding another block of
/// [`LONG_LINE`] and `#tabs-grid` holding six tabs, the first of
/// [`LONG_LINE`]), the wide section `#cards` (a paragraph, then the grids
/// [`TWO_GRID`], [`THREE_GRID`], and [`FOUR_GRID`]), the wide section
/// `#features` (only [`FIRST_GRID`], whose first card is the unreleased
/// feature of [`FEATURE_TITLE`] and whose third is the one of
/// [`LONG_FEATURE_TITLE`]), the narrow section `#figures` (a paragraph, the
/// figure `#figure` of [`WIDE_IMAGE`], one of [`WIDE_SVG`] and one of
/// [`SMALL_SVG`], each inlined through a `<div>`, then a grid of one column
/// 20rem wide, `#figure-grid`, holding a figure of a box 40rem wide), the wide section
/// `#steps` (a step panel of two steps, from [`steps`]), the callout
/// `#callout` (a paragraph, a receipt, a block of code, and a tab of it), a paragraph holding
/// [`INLINE_ICON`], one holding [`INLINE_BUTTON`], one holding [`PILL`],
/// one in the site's [`UTILITY`] color holding a lockup of [`BRAND`], the
/// roadmap [`ROADMAP`], and last the footer [`FOOTER`], with two links and
/// a paragraph.
fn page_with(site_css: &str, class: &'static str) -> String {
    let sections = leptotes::render(move || {
        view! {
            <VersionBar
                current=Snapshot::Release(Version::new(0, 14, 0))
                prefix=Prefix::new("/my-site")
                manifest=Signal::stored(None)
                class
            />
            <Hero title="Project name">
                <HeroTagline slot>{TAGLINE}</HeroTagline>
                <HeroNote slot>"A note."</HeroNote>
                <a href="#source">
                    <Icon path=icons::GITHUB />
                    "Source"
                </a>
                <a href="#docs">
                    <strong>"Read"</strong>
                    " the docs"
                </a>
                <ButtonLink href="#start" attr:id="start" filled=true>"Start"</ButtonLink>
                <ButtonLink href="#more" attr:id="more">
                    <Icon path=icons::GITHUB />
                    "More"
                </ButtonLink>
            </Hero>
            <Section id="wide" title="Wide">
                <Prose>
                    "Run " <code>"pyle add"</code> " as the " <a href="#readme">"README"</a>
                    " says, or read " <a href="#api"><code>"Section"</code></a> "."
                </Prose>
                <Prose>"A second paragraph."</Prose>
            </Section>
            <Section id="narrow" title="Narrow" narrow=true>
                <Prose>"One paragraph."</Prose>
                <Prose note=true>"A note."</Prose>
            </Section>
            <Section id="code" title="Code" narrow=true>
                <CodeBlock code=LONG_LINE caption="Cargo.toml" />
                <CodeTabs tabs=vec![("first", "one".into()), ("second", "two".into())] />
                <div id="block-grid" style=ONE_TRACK>
                    <CodeBlock code=LONG_LINE />
                </div>
                <div id="tabs-grid" style=ONE_TRACK>
                    <CodeTabs tabs=vec![
                        ("Cargo.toml", LONG_LINE.into()),
                        ("build.rs", "".into()),
                        ("main.rs", "".into()),
                        ("model.c4", "".into()),
                        ("pages.yml", "".into()),
                        ("GitHub Actions", "".into()),
                    ] />
                </div>
            </Section>
            <Section id="cards" title="Cards">
                <Prose>"Cards in rows."</Prose>
                <CardGrid attr:id="two">
                    <Card title="Short" attr:id="short-card">
                        <Prose>"One line."</Prose>
                        <CardFoot slot>
                            <CodeBlock code=LONG_LINE />
                        </CardFoot>
                    </Card>
                    <Card title="Long" attr:id="long-card">
                        <Prose>{LONG_WORDS}</Prose>
                        <CardFoot slot>
                            <CodeBlock code="cargo add pyle\ncargo build" />
                        </CardFoot>
                    </Card>
                    {cards(1)}
                </CardGrid>
                <CardGrid columns=Columns::Three attr:id="three">{cards(4)}</CardGrid>
                <CardGrid columns=Columns::Four attr:id="four">{cards(5)}</CardGrid>
            </Section>
            <Section id="features" title="Features">
                <CardGrid>
                    <FeatureCard title="Passkeys" unreleased=true attr:id="feature-card">
                        <Prose>"A line."</Prose>
                        <FeatureLinks slot>
                            <a href="#more">"Read more"</a>
                            <a href="#reference">"Reference"</a>
                        </FeatureLinks>
                    </FeatureCard>
                    {cards(1)}
                    <FeatureCard title=LONG_TITLE unreleased=true attr:id="long-feature">
                        <Prose>"A line."</Prose>
                        <FeatureLinks slot>
                            <a href="#walkthrough">"Step through the walkthrough"</a>
                            <a href="#reference">"Read it in the reference"</a>
                            <a href="#example">"See the example that ships"</a>
                            <a href="#tests">"Find the tests that hold it"</a>
                        </FeatureLinks>
                    </FeatureCard>
                </CardGrid>
            </Section>
            <Section id="figures" title="Figures" narrow=true>
                <Prose>"One paragraph."</Prose>
                <Figure caption=FIGURE_CAPTION attr:id="figure">
                    <img src=WIDE_IMAGE width="1600" height="400" alt="A rectangle" />
                </Figure>
                <Figure caption="Inlined." attr:id="wide-svg"><div inner_html=WIDE_SVG></div></Figure>
                <Figure caption="Small." attr:id="small-svg"><div inner_html=SMALL_SVG></div></Figure>
                <div id="figure-grid" style=ONE_TRACK>
                    <Figure caption="Another."><div style="width: 40rem">"Wide"</div></Figure>
                </div>
            </Section>
            <Section id="steps" title="Steps">
                <StepPanel steps=steps() />
            </Section>
            <Callout id="callout" title="Tested by itself">
                <Prose>"Every run leaves this receipt:"</Prose>
                <Receipt title="Trace" href="receipts/trace.zip">
                    <Prose>"Every step of the run."</Prose>
                </Receipt>
                <CodeBlock code="fn main() {\n    run();\n}" />
                <CodeTabs tabs=vec![("Rust", "fn main() {\n    run();\n}".into())] />
            </Callout>
            <p id="line">"Done " <Icon path=icons::TICK /></p>
            <p id="button-line">"Or " <ButtonLink href="#go">"go"</ButtonLink></p>
            <p id="pill-line">"Diagrams " <Pill>"Unreleased"</Pill></p>
            <p id="brand-line" style=format!("color: {UTILITY}")><Lockup brand=BRAND /></p>
            <RoadmapBoard
                roadmap=Signal::stored(Some(roadmap::Roadmap::from_json(ROADMAP).expect("ROADMAP is a roadmap")))
                repository="https://github.com/padamson/pyle"
            />
            <Footer license="Apache-2.0" links=FOOTER_ROW>
                <Prose attr:id="footer-words">"Unofficial."</Prose>
            </Footer>
        }
    });
    format!(
        "<!doctype html><style>{site_css}</style><style id=\"pyle-styles\">{}</style>{sections}",
        pyle::stylesheet(&Theme::default())
    )
}

/// `count` cards of a title and a line each, for a grid.
fn cards(count: usize) -> impl IntoView {
    (1..=count)
        .map(|n| view! { <Card title=format!("Card {n}")><Prose>"A line."</Prose></Card> })
        .collect_view()
}

/// How wide the element `selector` finds is drawn, padding and border
/// included, in CSS pixels.
async fn drawn_width(page: &Page, selector: &str) -> Result<f64> {
    page.locator(selector)
        .evaluate("(el) => el.getBoundingClientRect().width", ())
        .await
        .with_context(|| format!("measure {selector}"))
}

/// Runs `body` on a page set to `html`.
async fn on(html: String, body: impl AsyncFnOnce(&Page) -> Result<()>) -> Result<()> {
    common::with_page("", async |page: &Page| {
        page.set_content(&html, None)
            .await
            .context("set the page's content")?;
        body(page).await
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tailwind_site_s_utility_outranks_pyle_once_it_names_the_order() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, UTILITY_CLASS);
    on(html, async |page: &Page| {
        expect(page.locator("#version-switcher"))
            .to_have_css("background-color", UTILITY)
            .await
            .context("the bar takes the utility's background")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_the_menu_its_border() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, UTILITY_CLASS);
    on(html, async |page: &Page| {
        expect(page.locator("#version-select"))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the menu keeps pyle's border over the reset's zero")
    })
    .await
}

/// The platform's own control, which Safari draws in place of the menu's
/// box, ignores the menu's corner radius.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_is_drawn_by_pyle_and_not_by_the_platform() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(MENU))
            .to_have_css("appearance", "none")
            .await
            .context("the menu has no appearance of the platform's")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_click_on_the_menu_s_arrow_lands_on_the_menu() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let hit: String = page
            .locator(MENU_ARROW)
            .evaluate(
                "(arrow) => { const r = arrow.getBoundingClientRect(); \
                 return document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2).id; }",
                (),
            )
            .await
            .context("find what is under the arrow's middle")?;
        ensure!(
            hit == "version-select",
            "a click on the arrow lands on {hit:?}"
        );
        Ok(())
    })
    .await
}

/// Where the menu's words end, where its arrow starts and ends, and where
/// its right border starts, in CSS pixels from the left of the page.
async fn menu_and_arrow(page: &Page) -> Result<[f64; 4]> {
    page.locator(MENU)
        .evaluate(
            "(menu) => { const m = menu.getBoundingClientRect(); const s = getComputedStyle(menu); \
             const a = menu.nextElementSibling.getBoundingClientRect(); \
             const border = m.right - parseFloat(s.borderRightWidth); \
             return [border - parseFloat(s.paddingRight), a.left, a.right, border]; }",
            (),
        )
        .await
        .context("measure the menu and its arrow")
}

/// Tailwind's reset zeroes the menu's padding, which would run the version
/// under the arrow.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_s_words_stop_before_its_arrow_under_tailwind_s_reset() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        let [words_end, arrow_start, ..] = menu_and_arrow(page).await?;
        ensure!(
            words_end <= arrow_start,
            "the words end at {words_end}, past the arrow's start at {arrow_start}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_s_arrow_sits_inside_its_border() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [.., arrow_end, border] = menu_and_arrow(page).await?;
        ensure!(
            arrow_end <= border,
            "the arrow ends at {arrow_end}, past the border's start at {border}"
        );
        Ok(())
    })
    .await
}

/// A site's size for the bar's text, outside any layer, so it outranks
/// pyle's 14 pixels.
const OWN_BAR_TEXT_SIZE: &str = "#version-switcher { font-size: 32px; }";

/// The arrow grows with the bar's text, so its room does too.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_s_words_stop_before_its_arrow_in_larger_text() -> Result<()> {
    on(page_with(OWN_BAR_TEXT_SIZE, ""), async |page: &Page| {
        let [words_end, arrow_start, ..] = menu_and_arrow(page).await?;
        ensure!(
            words_end <= arrow_start,
            "the words end at {words_end}, past the arrow's start at {arrow_start}"
        );
        Ok(())
    })
    .await
}

/// The bar's text is 14 pixels under the default theme.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_s_arrow_is_as_wide_and_as_high_as_the_bar_s_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let arrow = page.locator(MENU_ARROW);
        expect(arrow.clone())
            .to_have_css("width", "14px")
            .await
            .context("the arrow is 1em wide")?;
        expect(arrow)
            .to_have_css("height", "14px")
            .await
            .context("the arrow is 1em high")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_s_arrow_is_centered_on_the_menu_s_height() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [menu, arrow]: [f64; 2] = page
            .locator(MENU)
            .evaluate(
                "(menu) => [menu, menu.nextElementSibling].map((el) => { \
                 const r = el.getBoundingClientRect(); return r.y + r.height / 2; })",
                (),
            )
            .await
            .context("measure the menu and its arrow")?;
        ensure!(
            (menu - arrow).abs() < 0.5,
            "the menu's middle is at {menu} and the arrow's at {arrow}"
        );
        Ok(())
    })
    .await
}

/// A positioned box is drawn over a fixed header that sets no `z-index`,
/// while the rest of the bar scrolls under it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_site_s_fixed_header_covers_the_menu_as_it_does_the_rest_of_the_bar() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let on_top: String = page
            .locator(MENU)
            .evaluate(
                "(menu) => { const header = document.createElement('div'); header.id = 'header'; \
                 header.style.cssText = 'position: fixed; inset: 0 0 auto 0; height: 200px; background: white'; \
                 document.body.prepend(header); const m = menu.getBoundingClientRect(); \
                 return document.elementFromPoint(m.x + m.width / 2, m.y + m.height / 2).id; }",
                (),
            )
            .await
            .context("find what is drawn at the menu's middle")?;
        ensure!(on_top == "header", "{on_top:?} is drawn over the header");
        Ok(())
    })
    .await
}

/// The default theme's text, as a computed style.
const PYLE_TEXT: &str = "rgb(31, 35, 40)";

/// A site's color for the bar, outside any layer, so it outranks pyle, and
/// a reset that has a menu take the color around it, as Tailwind 3's does.
const OWN_BAR_COLOR: &str =
    "#version-switcher { color: rgb(255 0 255); } select { color: inherit; }";

/// The menu is on the theme's `surface_strong`, so its words are the
/// theme's `text` whatever color the site gives the bar's.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_s_words_stay_the_theme_s_text_on_a_bar_the_site_recolors() -> Result<()> {
    on(page_with(OWN_BAR_COLOR, ""), async |page: &Page| {
        expect(page.locator(MENU))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the menu's words are the theme's text")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_menu_s_arrow_stays_the_theme_s_text_on_a_bar_the_site_recolors() -> Result<()> {
    on(page_with(OWN_BAR_COLOR, ""), async |page: &Page| {
        expect(page.locator(MENU_ARROW))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the arrow is the theme's text, as the menu's words are")
    })
    .await
}

// Tailwind's reset has links inherit their decoration, which is none.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_the_hero_s_links_underlined() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(PLAIN_LINK))
            .to_have_css("text-decoration-line", "underline")
            .await
            .context("the link keeps pyle's underline over the reset's none")
    })
    .await
}

// Tailwind's reset makes every `<svg>` a block, which would put the icon on
// a line of its own.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_an_icon_in_its_line_of_text() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(INLINE_ICON))
            .to_have_css("display", "inline-block")
            .await
            .context("the icon keeps pyle's display over the reset's block")
    })
    .await
}

/// The icon's own `width` and `height` attributes say 24 pixels, for a page
/// without pyle's stylesheet. With it, the icon is 1.25em square: 20 pixels
/// in 16-pixel text.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_icon_is_1_25em_square_whatever_its_own_attributes_say() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let icon = page.locator(INLINE_ICON);
        expect(icon.clone())
            .to_have_css("width", "20px")
            .await
            .context("the icon is 1.25em wide")?;
        expect(icon)
            .to_have_css("height", "20px")
            .await
            .context("the icon is 1.25em high")
    })
    .await
}

/// The hero's row is a flex container, so a link in it computes to `flex`
/// where its rule says `inline-flex`, and to `block` where it says nothing.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_hero_link_sets_a_gap_between_its_icon_and_its_words() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let link = page.locator(ICON_LINK);
        expect(link.clone())
            .to_have_css("display", "flex")
            .await
            .context("the link is a row")?;
        expect(link.clone())
            .to_have_css("align-items", "center")
            .await
            .context("the icon is centered on its words")?;
        expect(link)
            .to_have_css("column-gap", "8px")
            .await
            .context("the gap is 0.5em of the link's 16-pixel text")
    })
    .await
}

/// A row would set each run of a link's words apart as its own box, with
/// the gap between them.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_hero_link_with_no_icon_stays_one_run_of_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PLAIN_LINK))
            .to_have_css("display", "block")
            .await
            .context("the link is not a row")
    })
    .await
}

/// A section's column is 64rem with its padding inside, whichever way the
/// site's reset has boxes sized. This page has no reset, so the browser's
/// own sizing, which would put the padding outside, is what pyle's rule is
/// up against. The window is wider than the column.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_section_s_column_holds_its_padding_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        for column in [
            ".pyle-version-bar-inner",
            ".pyle-hero-inner",
            "#wide .pyle-section-inner",
            FOOTER_COLUMN,
        ] {
            let width = drawn_width(page, column).await?;
            ensure!(
                (width - 1024.0).abs() < 0.5,
                "{column} is {width}px wide, not 64rem (1024px)"
            );
        }
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_narrow_section_s_column_is_48rem_with_its_padding_inside() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let width = drawn_width(page, NARROW_COLUMN).await?;
        ensure!(
            (width - 768.0).abs() < 0.5,
            "the narrow column is {width}px wide, not 48rem (768px)"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_narrow_section_s_title_starts_1_5rem_inside_its_column() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let inset: f64 = page
            .locator(NARROW_COLUMN)
            .evaluate(
                "(column) => column.firstElementChild.getBoundingClientRect().left \
                 - column.getBoundingClientRect().left",
                (),
            )
            .await
            .context("measure how far inside the column its title starts")?;
        ensure!(
            (inset - 24.0).abs() < 0.5,
            "the title starts {inset}px inside the column, not 1.5rem (24px)"
        );
        Ok(())
    })
    .await
}

/// The wide column is 64rem with 1.5rem of padding on each side. A
/// paragraph that stopped short of it would not line up with the cards or
/// the steps under it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn prose_in_a_wide_section_fills_its_column() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let width = drawn_width(page, PROSE).await?;
        ensure!(
            (width - 976.0).abs() < 0.5,
            "the paragraph is {width}px wide, not 61rem (976px)"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_section_s_title_sits_3rem_below_the_section_s_top() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let above: f64 = page
            .locator(SECTION_TITLE)
            .evaluate(
                "(title) => title.getBoundingClientRect().top \
                 - title.closest('section').getBoundingClientRect().top",
                (),
            )
            .await
            .context("measure the space above the title")?;
        ensure!(
            (above - 48.0).abs() < 0.5,
            "the title is {above}px below the section's top, not 3rem (48px)"
        );
        Ok(())
    })
    .await
}

/// How far below the bottom of each of the wide section's parts the next
/// one starts: the title, then the first paragraph.
async fn gaps_under_the_section_s_parts(page: &Page) -> Result<[f64; 2]> {
    page.locator("#wide .pyle-section-inner")
        .evaluate(
            "(column) => { const [title, first, second] = [...column.children] \
             .map((part) => part.getBoundingClientRect()); \
             return [first.top - title.bottom, second.top - first.bottom]; }",
            (),
        )
        .await
        .context("measure the gaps between the section's parts")
}

/// The browser's own margins on a heading and a paragraph would set the
/// gaps instead.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_section_s_first_part_sits_0_5rem_under_its_title() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [under_the_title, _] = gaps_under_the_section_s_parts(page).await?;
        ensure!(
            (under_the_title - 8.0).abs() < 0.5,
            "the first part is {under_the_title}px under the title, not 0.5rem (8px)"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_section_s_parts_after_the_first_are_1rem_apart() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [_, between] = gaps_under_the_section_s_parts(page).await?;
        ensure!(
            (between - 16.0).abs() < 0.5,
            "the paragraphs are {between}px apart, not 1rem (16px)"
        );
        Ok(())
    })
    .await
}

// Tailwind's reset has a heading inherit the size of the text around it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_section_s_title_1_5rem() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(SECTION_TITLE))
            .to_have_css("font-size", "24px")
            .await
            .context("the title keeps pyle's size over the reset's inherit")
    })
    .await
}

// Tailwind's reset has a heading inherit the weight of the text around it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_section_s_title_bold() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(SECTION_TITLE))
            .to_have_css("font-weight", "700")
            .await
            .context("the title keeps pyle's weight over the reset's inherit")
    })
    .await
}

/// A browser sets `font-family: monospace` alone in a smaller default size,
/// so a code span would shrink if pyle named no other font.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_span_in_prose_is_as_large_as_its_words() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PROSE_CODE))
            .to_have_css("font-size", "16px")
            .await
            .context("the code span is the paragraph's 16-pixel text")
    })
    .await
}

/// The default theme's light `text_muted`, as a computed style.
const PYLE_TEXT_MUTED: &str = "rgb(89, 99, 110)";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn prose_is_in_the_theme_s_muted_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PROSE))
            .to_have_css("color", PYLE_TEXT_MUTED)
            .await
            .context("the paragraph is in text_muted")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn prose_lines_are_1_5_times_its_text_apart() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PROSE))
            .to_have_css("line-height", "24px")
            .await
            .context("the line height is 1.5 of the paragraph's 16-pixel text")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_note_is_0_875rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(NOTE))
            .to_have_css("font-size", "14px")
            .await
            .context("the note is 0.875rem")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_note_s_lines_are_1_25rem_apart() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(NOTE))
            .to_have_css("line-height", "20px")
            .await
            .context("the note's line height is 1.25rem")
    })
    .await
}

/// The default theme's light `text_muted` (89, 99, 110) at 80%, as a
/// computed style: Chromium writes a `color-mix` result in `color()` form.
const PYLE_TEXT_MUTED_FADED: &str = "color(srgb 0.34902 0.388235 0.431373 / 0.8)";

/// Faded from `text_muted`, which prose is drawn in, a note is fainter than
/// the prose above it under any palette; faded from `text`, it was brighter
/// than prose under the default dark one.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_note_is_in_the_theme_s_muted_text_faded_to_80_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(NOTE))
            .to_have_css("color", PYLE_TEXT_MUTED_FADED)
            .await
            .context("the note is in text_muted at 80%")
    })
    .await
}

/// The hero's tagline is prose, which fills the column it is in: 61rem here.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_hero_s_tagline_is_42rem_wide_where_prose_would_fill_the_column() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let width = drawn_width(page, "#hero-tagline").await?;
        ensure!(
            (width - 672.0).abs() < 0.5,
            "the tagline is {width}px wide, not 42rem (672px)"
        );
        Ok(())
    })
    .await
}

/// A long note under the tagline stops where the tagline does. This page's
/// note is a few words, so the limit is read from its style.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_hero_s_note_is_no_wider_than_its_tagline() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator("#hero-note"))
            .to_have_css("max-width", "672px")
            .await
            .context("the note stops at 42rem, as the tagline does")
    })
    .await
}

/// The default theme's light `text_muted` faded to 60%, as a computed
/// style.
const PYLE_TEXT_MUTED_FADED_MORE: &str = "color(srgb 0.34902 0.388235 0.431373 / 0.6)";

/// The hero's note is prose, and prose's rule would draw it in
/// `text_muted`, as bright as the tagline above it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_hero_s_note_is_in_the_theme_s_muted_text_faded_to_60_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator("#hero-note"))
            .to_have_css("color", PYLE_TEXT_MUTED_FADED_MORE)
            .await
            .context("the note is in text_muted at 60%")
    })
    .await
}

/// The default theme's light `accent`, as a computed style.
const PYLE_ACCENT: &str = "rgb(154, 103, 0)";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_section_s_title_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(SECTION_TITLE))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the title is in the accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_span_in_prose_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PROSE_CODE))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the code span is in the accent")
    })
    .await
}

// Tailwind's reset sets code in its own monospace stack.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_code_span_in_prose_in_pyle_s_monospace_fonts() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(PROSE_CODE))
            .to_have_css("font-family", PYLE_MONOSPACE)
            .await
            .context("the code span keeps pyle's font stack")
    })
    .await
}

/// A code span takes the accent, so inside a link it would not look like
/// the link it is.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_span_inside_a_link_in_prose_is_the_link_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LINKED_CODE))
            .to_have_css("color", PYLE_LINK)
            .await
            .context("the linked code span is in the link color")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_link_in_prose_turns_the_theme_s_text_under_the_pointer() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.locator(PROSE_LINK)
            .hover(None)
            .await
            .context("point at the link")?;
        expect(page.locator(PROSE_LINK))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the link under the pointer is in text")
    })
    .await
}

/// The default theme's light `link` color, as a computed style.
const PYLE_LINK: &str = "rgb(9, 105, 218)";

// Tailwind's reset has a link take the color around it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_link_in_prose_the_link_color() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(PROSE_LINK))
            .to_have_css("color", PYLE_LINK)
            .await
            .context("the link keeps the theme's link color")
    })
    .await
}

// Tailwind's reset has a link take the decoration around it, which is none.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_link_in_prose_underlined() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(PROSE_LINK))
            .to_have_css("text-decoration-line", "underline")
            .await
            .context("the link keeps its underline")
    })
    .await
}

/// How far the top of the element `lower` finds is below the bottom of the
/// one `upper` finds, in CSS pixels.
async fn gap_between(page: &Page, upper: &str, lower: &str) -> Result<f64> {
    Ok(drawn_edge(page, lower, "top").await? - drawn_edge(page, upper, "bottom").await?)
}

/// Puts the pointer on the button at `selector`, off or not, and fails
/// unless it is `color` there.
async fn stays_under_the_pointer(page: &Page, selector: &str, color: &str) -> Result<()> {
    let button = page.locator(selector);
    button.hover(None).await.context("point at the button")?;
    let pointed_at: bool = button
        .evaluate("(button) => button.matches(':hover')", ())
        .await
        .context("ask whether the pointer is on the button")?;
    ensure!(pointed_at, "the pointer is not on {selector}");
    expect(button)
        .to_have_css("color", color)
        .await
        .with_context(|| format!("{selector} is {color} under the pointer"))
}

/// Where the `edge` (`top`, `bottom`, `left`, or `right`) of the element
/// `selector` finds is drawn, in CSS pixels from the page's top or left.
async fn drawn_edge(page: &Page, selector: &str, edge: &str) -> Result<f64> {
    page.locator(selector)
        .evaluate(&format!("(el) => el.getBoundingClientRect().{edge}"), ())
        .await
        .with_context(|| format!("measure {selector}"))
}

/// A browser gives a `<figure>` 40 pixels of margin on each side, and
/// none to the `<div>` the tabs are in.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_is_as_wide_as_the_section_s_next_part() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let block = drawn_width(page, CODE_BLOCK).await?;
        let tabs = drawn_width(page, "#code .pyle-section-inner > .pyle-code-tabs").await?;
        ensure!(
            (block - tabs).abs() < 0.5,
            "the block is {block}px wide and the tabs after it {tabs}px"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_line_of_code_longer_than_its_box_does_not_widen_the_page() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [line_end, document, window]: [f64; 3] = page
            .locator(CODE_BOX)
            .evaluate(
                "(box) => [box.getBoundingClientRect().left + box.scrollWidth, \
                 document.documentElement.scrollWidth, document.documentElement.clientWidth]",
                (),
            )
            .await
            .context("measure the line and the page")?;
        ensure!(
            line_end > window,
            "the page's line of code ends {line_end}px across a window of {window}px, \
             so it could not widen the page"
        );
        ensure!(
            document <= window,
            "the page is {document}px wide in a window of {window}px"
        );
        Ok(())
    })
    .await
}

/// A box that clipped its line would keep the page as narrow, with the
/// rest of the line out of reach.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_line_of_code_longer_than_its_box_scrolls_inside_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("overflow-x", "auto")
            .await
            .context("the box scrolls what overflows it sideways")
    })
    .await
}

/// A browser picks its scroll bar's colors from the page's color scheme,
/// and neither a story nor a site with one dark look names one, so the bar
/// would be the dark one made for a light page, on a dark box.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_scroll_bar_is_in_the_theme_s_muted_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css(
                "scrollbar-color",
                &format!("{PYLE_TEXT_MUTED} rgba(0, 0, 0, 0)"),
            )
            .await
            .context("the bar is muted text on a track that does not show")
    })
    .await
}

/// The rest of a long line is reached from the keyboard by scrolling the
/// box, so the box is the next stop after the last link before it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_box_with_a_line_to_scroll_is_the_next_stop_for_the_tab_key() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let last_link_before_it = page.locator("#wide .pyle-prose a[href='#api']");
        last_link_before_it
            .focus()
            .await
            .context("move the focus to the last link before the box")?;
        last_link_before_it
            .press("Tab", None)
            .await
            .context("press Tab")?;
        expect(page.locator(CODE_BOX))
            .to_be_focused()
            .await
            .context("the box holds the focus")
    })
    .await
}

/// A grid's `1fr` track is as wide as its widest item's shortest line, and
/// code does not wrap, so a block that is a grid's item would widen the
/// track to its longest line.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_in_a_grid_stays_as_wide_as_its_track() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let width = drawn_width(page, "#block-grid > .pyle-code-block").await?;
        ensure!(
            (width - 320.0).abs() < 0.5,
            "the block is {width}px wide in a 20rem (320px) track"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn code_tabs_in_a_grid_stay_as_wide_as_their_track() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let width = drawn_width(page, "#tabs-grid > .pyle-code-tabs").await?;
        ensure!(
            (width - 320.0).abs() < 0.5,
            "the tabs are {width}px wide in a 20rem (320px) track"
        );
        Ok(())
    })
    .await
}

/// A browser's own 1em of margin above a `<pre>` would set the gap in
/// place of the caption's 0.5rem below it, since the two collapse into the
/// larger.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_box_sits_0_5rem_under_its_caption() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = gap_between(page, CAPTION, CODE_BOX).await?;
        ensure!(
            (gap - 8.0).abs() < 0.5,
            "the box is {gap}px under the caption, not 0.5rem (8px)"
        );
        Ok(())
    })
    .await
}

/// Under a caption the margin above the box shows, and the one below it
/// shows wherever it cannot collapse into the next part's, as in a grid.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_box_has_no_margin_under_it_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("margin-bottom", "0px")
            .await
            .context("the box has pyle's margin and not the browser's 1em")
    })
    .await
}

/// The browser gives a `<figure>` 1em above and below it, which a section
/// zeroes for its own parts and nothing else does.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_outside_a_section_s_column_has_no_margin_above_it_on_a_site_with_no_reset()
-> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator("#block-grid > .pyle-code-block"))
            .to_have_css("margin-top", "0px")
            .await
            .context("the block has pyle's margin and not the browser's 1em")
    })
    .await
}

// The block's own margin gives way to the section's spacing of its parts.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_first_in_a_section_sits_0_5rem_under_its_title() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BLOCK))
            .to_have_css("margin-top", "8px")
            .await
            .context("the block is 0.5rem (8px) under the title")
    })
    .await
}

/// The default theme's light `code` color, as a computed style.
const PYLE_CODE: &str = "rgb(246, 248, 250)";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_box_is_on_the_theme_s_code_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("background-color", PYLE_CODE)
            .await
            .context("the box is on the code color")
    })
    .await
}

/// The default theme's light `accent` (154, 103, 0) at 50%, 40%, and 30%, as
/// computed styles.
const PYLE_ACCENT_AT_50: &str = "color(srgb 0.603922 0.403922 0 / 0.5)";
const PYLE_ACCENT_AT_40: &str = "color(srgb 0.603922 0.403922 0 / 0.4)";
const PYLE_ACCENT_AT_30: &str = "color(srgb 0.603922 0.403922 0 / 0.3)";
const PYLE_ACCENT_AT_10: &str = "color(srgb 0.603922 0.403922 0 / 0.1)";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_border_is_a_line_in_the_accent_faded_to_40_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("border-top", &format!("1px solid {PYLE_ACCENT_AT_40}"))
            .await
            .context("the border is a solid line in the accent at 40%")
    })
    .await
}

// Tailwind's reset zeroes every element's border.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_code_block_its_border() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the box keeps pyle's border over the reset's none")
    })
    .await
}

/// A radius the default theme does not have, so that corners of a fixed
/// size would not pass for twice the theme's.
const OWN_RADIUS: &str = ":root { --pyle-radius: 3px; }";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_corners_are_twice_the_theme_s_radius() -> Result<()> {
    on(page_with(OWN_RADIUS, ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("border-top-left-radius", "6px")
            .await
            .context("the corners are 6px under a radius of 3px")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_box_has_1rem_of_padding() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("padding", "16px")
            .await
            .context("the box has 1rem of padding on every side")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn plain_code_is_in_the_theme_s_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the code is in text")
    })
    .await
}

/// A browser sets `font-family: monospace` alone in a smaller default size,
/// so the code would be 13 pixels if pyle named no size.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn code_in_a_block_is_0_875rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("font-size", "14px")
            .await
            .context("the code is 0.875rem")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn lines_of_code_are_1_625_times_their_text_apart() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("line-height", "22.75px")
            .await
            .context("the line height is 1.625 of the code's 14-pixel text")
    })
    .await
}

// Tailwind's reset sets a `<pre>` in its own monospace stack.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_code_block_in_pyle_s_monospace_fonts() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(CODE_BOX))
            .to_have_css("font-family", PYLE_MONOSPACE)
            .await
            .context("the box keeps pyle's font stack")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_caption_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CAPTION))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the caption is in the accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_caption_is_set_in_capitals() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CAPTION))
            .to_have_css("text-transform", "uppercase")
            .await
            .context("the caption is drawn in capitals")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_caption_is_0_75rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CAPTION))
            .to_have_css("font-size", "12px")
            .await
            .context("the caption is 0.75rem")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_caption_is_semibold() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CAPTION))
            .to_have_css("font-weight", "600")
            .await
            .context("the caption's weight is 600")
    })
    .await
}

/// Tailwind's reset sets a line at 1.5 times its text, so the caption
/// would be 18 pixels high on a Tailwind site and the browser's own height
/// on another.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_caption_is_one_line_1rem_high() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CAPTION))
            .to_have_css("line-height", "16px")
            .await
            .context("the caption's line height is 1rem")
    })
    .await
}

/// 0.05em of the caption's 12-pixel text.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_code_block_s_caption_has_its_letters_spaced_out() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CAPTION))
            .to_have_css("letter-spacing", "0.6px")
            .await
            .context("the caption's letters are 0.05em apart")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_starts_0_25rem_after_the_one_before_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap: f64 = page
            .locator(TAB_ROW)
            .evaluate(
                "(row) => { const [first, second] = [...row.children] \
                 .map((tab) => tab.getBoundingClientRect()); \
                 return second.left - first.right; }",
                (),
            )
            .await
            .context("measure the tabs")?;
        ensure!(
            (gap - 4.0).abs() < 0.5,
            "the second tab starts {gap}px after the first, not 0.25rem (4px)"
        );
        Ok(())
    })
    .await
}

/// Six tabs are wider than the grid's 20rem track.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tabs_too_many_for_one_row_go_on_to_the_next() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let past: f64 = page
            .locator("#tabs-grid .pyle-code-tablist")
            .evaluate(
                "(row) => Math.max(...[...row.children] \
                 .map((tab) => tab.getBoundingClientRect().right)) \
                 - row.getBoundingClientRect().right",
                (),
            )
            .await
            .context("measure the tabs against their row")?;
        ensure!(
            past < 0.5,
            "a tab ends {past}px past the right end of the row"
        );
        Ok(())
    })
    .await
}

/// The rows are 0.25rem apart, and a tab's line hangs one pixel below its
/// row to cover the line under the last one.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_second_row_of_tabs_starts_3_pixels_under_the_first_row_s_lines() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap: f64 = page
            .locator("#tabs-grid .pyle-code-tablist")
            .evaluate(
                "(row) => { const tabs = [...row.children] \
                 .map((tab) => tab.getBoundingClientRect()); \
                 const second = tabs.find((tab) => tab.top > tabs[0].top); \
                 return second.top - tabs[0].bottom; }",
                (),
            )
            .await
            .context("measure the rows of tabs")?;
        ensure!(
            (gap - 3.0).abs() < 0.5,
            "the second row starts {gap}px under the first, not 3px"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_row_of_tabs_has_a_line_under_it_in_the_accent_at_30_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_ROW))
            .to_have_css("border-bottom", &format!("1px solid {PYLE_ACCENT_AT_30}"))
            .await
            .context("the row's bottom border is the accent at 30%")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_tab_shown_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_SHOWN))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the tab shown is in the accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_tab_shown_has_a_line_under_it_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_SHOWN))
            .to_have_css("border-bottom", &format!("2px solid {PYLE_ACCENT}"))
            .await
            .context("the tab shown is underlined in the accent")
    })
    .await
}

/// The tab's line is drawn over the row's, not above it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_line_under_the_tab_shown_covers_the_row_s_line() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let above: f64 = page
            .locator(TAB_SHOWN)
            .evaluate(
                "(tab) => tab.parentElement.getBoundingClientRect().bottom \
                 - tab.getBoundingClientRect().bottom",
                (),
            )
            .await
            .context("measure the tab against its row")?;
        ensure!(
            above.abs() < 0.5,
            "the tab ends {above}px above the bottom of the row's line"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_not_shown_is_in_the_theme_s_muted_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("color", PYLE_TEXT_MUTED)
            .await
            .context("the tab not shown is in text_muted")
    })
    .await
}

/// It keeps the room of a line, so its label sits level with the shown
/// tab's.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_not_shown_has_a_line_under_it_that_does_not_show() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("border-bottom", "2px solid rgba(0, 0, 0, 0)")
            .await
            .context("the tab not shown has a transparent line under it")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_not_shown_turns_the_theme_s_text_under_the_pointer() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.locator(TAB_NOT_SHOWN)
            .hover(None)
            .await
            .context("point at the tab")?;
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the tab under the pointer is in text")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_tab_shown_stays_in_the_accent_under_the_pointer() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        stays_under_the_pointer(page, TAB_SHOWN, PYLE_ACCENT).await
    })
    .await
}

/// A browser draws a `<button>` on a gray face, which this page has no
/// reset to take away.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_has_no_button_face_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("background-color", "rgba(0, 0, 0, 0)")
            .await
            .context("the tab has nothing behind its label")
    })
    .await
}

/// A browser draws a `<button>` with a border on every side.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_has_no_border_but_the_line_under_it_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let tab = page.locator(TAB_NOT_SHOWN);
        for side in [
            "border-top-width",
            "border-left-width",
            "border-right-width",
        ] {
            expect(tab.clone())
                .to_have_css(side, "0px")
                .await
                .with_context(|| format!("the tab's {side} is zero"))?;
        }
        Ok(())
    })
    .await
}

/// A browser sets a `<button>` in the system's font, whatever the page's.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_is_set_in_the_font_of_the_page_around_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [tab, row]: [String; 2] = page
            .locator(TAB_NOT_SHOWN)
            .evaluate(
                "(tab) => [getComputedStyle(tab).fontFamily, \
                 getComputedStyle(tab.parentElement).fontFamily]",
                (),
            )
            .await
            .context("read the tab's font and its row's")?;
        ensure!(tab == row, "the tab is in {tab:?} in a row in {row:?}");
        Ok(())
    })
    .await
}

/// Tailwind's reset sets a line at 1.5 times its text, which would make
/// the row of tabs taller on a Tailwind site than on another.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_s_label_is_one_line_1rem_high() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("line-height", "16px")
            .await
            .context("the tab's line height is 1rem")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_s_label_is_0_75rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("font-size", "12px")
            .await
            .context("the label is 0.75rem")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_s_label_is_semibold() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("font-weight", "600")
            .await
            .context("the label's weight is 600")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_s_label_has_0_375rem_above_and_below_it_and_0_75rem_beside_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("padding", "6px 12px")
            .await
            .context("the tab's padding is 0.375rem by 0.75rem")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_tab_shows_the_pointer_as_a_hand() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(TAB_NOT_SHOWN))
            .to_have_css("cursor", "pointer")
            .await
            .context("the pointer over a tab is a hand")
    })
    .await
}

/// The row of tabs starts at the panel's left edge, so a round corner
/// there would leave a notch under the first tab.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_panel_s_corner_under_the_first_tab_is_square() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PANEL))
            .to_have_css("border-radius", "0px 8px 8px")
            .await
            .context("the panel's top left corner is square and the rest are round")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_panel_sits_directly_under_the_row_of_tabs() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = gap_between(page, TAB_ROW, PANEL).await?;
        ensure!(
            gap.abs() < 0.5,
            "the panel is {gap}px under the row of tabs"
        );
        Ok(())
    })
    .await
}

/// Why the site has to name the order: pyle's stylesheet arrives after the
/// site's, and a layer named later outranks one named earlier.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn with_no_order_named_pyle_outranks_a_tailwind_utility() -> Result<()> {
    let html = page_with(&tailwind("tailwind-unordered")?, UTILITY_CLASS);
    on(html, async |page: &Page| {
        expect(page.locator("#version-switcher"))
            .to_have_css("background-color", PYLE_SURFACE)
            .await
            .context("the bar keeps the default theme's surface")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_site_with_its_own_layers_ranks_pyle_between_them() -> Result<()> {
    on(page_with(OWN_LAYERS, UTILITY_CLASS), async |page: &Page| {
        expect(page.locator("#version-switcher"))
            .to_have_css("background-color", UTILITY)
            .await
            .context("the utility outranks pyle")?;
        expect(page.locator("#version-select"))
            .to_have_css("border-top-width", "1px")
            .await
            .context("pyle outranks the reset")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_site_s_own_value_for_a_pyle_variable_replaces_the_theme_s() -> Result<()> {
    on(page_with(OWN_SURFACE, ""), async |page: &Page| {
        expect(page.locator("#version-switcher"))
            .to_have_css("background-color", SITE_SURFACE)
            .await
            .context("the bar draws on the surface the site set")
    })
    .await
}

/// The default theme's light `on_accent`, as a computed style.
const PYLE_ON_ACCENT: &str = "rgb(255, 255, 255)";

/// A site's own `accent_hover`, unlike every other color of the default
/// theme's: its light `accent_hover` is its `text`, which would hide a word
/// that turned one in place of the other.
const OWN_ACCENT_HOVER: &str = ":root { --pyle-accent-hover: rgb(1, 2, 3); }";
const SITE_ACCENT_HOVER: &str = "rgb(1, 2, 3)";

// The hero styles the plain links in its row with a rule that names more
// than the button's does, so without giving way a button's words would take
// the hero's accent and underline.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_filled_button_in_the_hero_is_in_the_color_on_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FILLED_BUTTON))
            .to_have_css("color", PYLE_ON_ACCENT)
            .await
            .context("the button's words are on_accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_filled_button_is_on_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FILLED_BUTTON))
            .to_have_css("background-color", PYLE_ACCENT)
            .await
            .context("the button is filled with the accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_filled_button_in_the_hero_is_not_underlined() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FILLED_BUTTON))
            .to_have_css("text-decoration-line", "none")
            .await
            .context("the button's words have no underline")
    })
    .await
}

// The outlined button holds an icon, so the hero's rule for a link with an
// icon reaches it as well as the one for every link.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_outlined_button_in_the_hero_is_not_underlined() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("text-decoration-line", "none")
            .await
            .context("the button's words have no underline")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_filled_button_under_the_pointer_turns_the_accent_hover() -> Result<()> {
    on(page_with(OWN_ACCENT_HOVER, ""), async |page: &Page| {
        let button = page.locator(FILLED_BUTTON);
        button.hover(None).await.context("point at the button")?;
        expect(button)
            .to_have_css("background-color", SITE_ACCENT_HOVER)
            .await
            .context("the button turns accent_hover")
    })
    .await
}

// The hero's link under the pointer turns accent_hover, the color a filled
// button turns: words in it would vanish into the button.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_filled_button_s_words_stay_on_accent_under_the_pointer() -> Result<()> {
    on(page_with(OWN_ACCENT_HOVER, ""), async |page: &Page| {
        let button = page.locator(FILLED_BUTTON);
        button.hover(None).await.context("point at the button")?;
        expect(button)
            .to_have_css("color", PYLE_ON_ACCENT)
            .await
            .context("its words stay on_accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_outlined_button_in_the_hero_is_in_the_theme_s_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the button's words are in text")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_outlined_button_s_words_stay_in_the_theme_s_text_under_the_pointer() -> Result<()> {
    on(page_with(OWN_ACCENT_HOVER, ""), async |page: &Page| {
        let button = page.locator(OUTLINED_BUTTON);
        button.hover(None).await.context("point at the button")?;
        expect(button)
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("its words stay in text")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_outlined_button_s_border_is_a_line_in_the_accent_faded_to_50_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("border-top", &format!("1px solid {PYLE_ACCENT_AT_50}"))
            .await
            .context("the border is a solid line in the accent at 50%")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_outlined_button_under_the_pointer_has_its_border_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let button = page.locator(OUTLINED_BUTTON);
        button.hover(None).await.context("point at the button")?;
        expect(button)
            .to_have_css("border-top-color", PYLE_ACCENT)
            .await
            .context("the border turns the full accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_button_s_corners_are_twice_the_theme_s_radius() -> Result<()> {
    on(page_with(OWN_RADIUS, ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("border-top-left-radius", "6px")
            .await
            .context("the corners are 6px under a radius of 3px")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_button_has_0_625rem_above_and_below_its_words_and_1_25rem_beside_them() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("padding", "10px 20px")
            .await
            .context("the padding is 0.625rem by 1.25rem")
    })
    .await
}

// Outside a row: the hero's row, a flex container itself, would compute
// the button's `inline-flex` as `flex`.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_button_in_a_line_of_text_is_a_row_in_that_line() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(INLINE_BUTTON))
            .to_have_css("display", "inline-flex")
            .await
            .context("the button is a row inside the line")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_button_s_icon_is_centered_on_its_words() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("align-items", "center")
            .await
            .context("the icon is centered on its words")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_button_sets_a_gap_of_0_5rem_between_its_icon_and_its_words() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("column-gap", "8px")
            .await
            .context("the gap is 0.5rem")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_button_s_words_are_semibold() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("font-weight", "600")
            .await
            .context("the words are semibold")
    })
    .await
}

// Tailwind's reset zeroes every element's border.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_button_its_border() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the button keeps pyle's border over the reset's zero")
    })
    .await
}

// Tailwind's reset zeroes every element's padding.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_button_its_padding() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(OUTLINED_BUTTON))
            .to_have_css("padding", "10px 20px")
            .await
            .context("the button keeps pyle's padding over the reset's zero")
    })
    .await
}

/// How many of the cards (or a roadmap's columns) in the grid the selector
/// `grid` finds are in its first row.
async fn first_row(page: &Page, grid: &str) -> Result<usize> {
    page.locator(grid)
        .evaluate(
            "(grid) => { const tops = [...grid.querySelector('.pyle-card-grid-cards').children] \
             .map((card) => card.getBoundingClientRect().top); \
             return tops.filter((top) => top === tops[0]).length; }",
            (),
        )
        .await
        .with_context(|| format!("count the first row of {grid}"))
}

/// The [`first_row`] of `grid` on a window 1280 pixels wide, in a column
/// `width` rem wide.
async fn first_row_in_a_column(width: f64, grid: &str) -> Result<usize> {
    let mut row = 0;
    on(page_with("", ""), async |page: &Page| {
        page.locator(grid)
            .evaluate::<()>(
                &format!("(grid) => {{ grid.style.width = '{width}rem'; }}"),
                (),
            )
            .await
            .context("size the column")?;
        row = first_row(page, grid).await?;
        Ok(())
    })
    .await?;
    Ok(row)
}

/// The [`first_row`] of `grid` in a window `width` pixels wide.
async fn first_row_on_a_window(width: u32, grid: &str) -> Result<usize> {
    let mut row = 0;
    on(page_with("", ""), async |page: &Page| {
        page.set_viewport_size(Viewport { width, height: 800 })
            .await
            .context("size the window")?;
        row = first_row(page, grid).await?;
        Ok(())
    })
    .await?;
    Ok(row)
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn two_columns_are_one_in_a_narrow_column_of_a_wide_window() -> Result<()> {
    let row = first_row_in_a_column(24.0, TWO_GRID).await?;
    ensure!(row == 1, "{row} cards in a row 24rem wide");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn three_columns_are_one_in_a_narrow_column_of_a_wide_window() -> Result<()> {
    let row = first_row_in_a_column(24.0, THREE_GRID).await?;
    ensure!(row == 1, "{row} cards in a row 24rem wide");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn four_columns_are_one_in_a_narrow_column_of_a_wide_window() -> Result<()> {
    let row = first_row_in_a_column(24.0, FOUR_GRID).await?;
    ensure!(row == 1, "{row} cards in a row 24rem wide");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn four_columns_are_two_in_a_narrow_section_of_a_wide_window() -> Result<()> {
    let row = first_row_in_a_column(45.0, FOUR_GRID).await?;
    ensure!(
        row == 2,
        "{row} cards in a row as wide as a narrow section's"
    );
    Ok(())
}

/// A narrow section holds 45rem.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn three_columns_fit_a_narrow_section() -> Result<()> {
    let row = first_row_in_a_column(45.0, THREE_GRID).await?;
    ensure!(
        row == 3,
        "{row} cards in a row as wide as a narrow section's"
    );
    Ok(())
}

/// A callout on a window 768 pixels wide, a tablet held upright, holds
/// 654 of them.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn two_columns_fit_a_callout_on_a_tablet() -> Result<()> {
    let row = first_row_in_a_column(40.875, TWO_GRID).await?;
    ensure!(
        row == 2,
        "{row} cards in a row as wide as a tablet's callout"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn three_columns_fit_a_callout_on_a_tablet() -> Result<()> {
    let row = first_row_in_a_column(40.875, THREE_GRID).await?;
    ensure!(
        row == 3,
        "{row} cards in a row as wide as a tablet's callout"
    );
    Ok(())
}

/// A container's width takes no account of what it holds, so a grid that
/// a centered column sizes by its contents would be drawn 0 wide.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_in_a_centered_flex_column_is_as_wide_as_the_column() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [grid, column]: [f64; 2] = page
            .locator(TWO_GRID)
            .evaluate(
                "(grid) => {
                    const column = document.createElement('div');
                    column.style.cssText =
                        'display: flex; flex-direction: column; align-items: center';
                    grid.replaceWith(column);
                    column.append(grid);
                    return [grid, column].map((el) => el.getBoundingClientRect().width);
                }",
                (),
            )
            .await
            .context("measure the grid in the column")?;
        ensure!(
            column > 0.0 && (grid - column).abs() < 0.5,
            "the grid is {grid}px wide in a column of {column}px"
        );
        Ok(())
    })
    .await
}

/// A callout on a wide window holds 61rem less its padding and border.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn four_columns_fit_a_callout() -> Result<()> {
    let row = first_row_in_a_column(56.875, FOUR_GRID).await?;
    ensure!(row == 4, "{row} cards in a row as wide as a callout's");
    Ok(())
}

// The two feet differ in height, one line against two, so feet that
// started on one line would end on two.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_feet_of_a_row_of_cards_end_on_one_line() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let short = drawn_edge(page, SHORT_CARD_FOOT, "bottom").await?;
        let long = drawn_edge(page, LONG_CARD_FOOT, "bottom").await?;
        ensure!(
            (short - long).abs() < 0.5,
            "the short card's foot ends at {short} and the long card's at {long}"
        );
        Ok(())
    })
    .await
}

/// A grid item is as wide as its widest line unless its track lets it
/// shrink.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_long_line_of_code_leaves_its_card_as_wide_as_the_next() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let short = drawn_width(page, SHORT_CARD).await?;
        let long = drawn_width(page, LONG_CARD).await?;
        ensure!(
            (short - long).abs() < 0.5,
            "the card holding the long line is {short} wide and the other {long}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_cards_in_a_row_are_1_25rem_apart() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [first_right, second_left]: [f64; 2] = page
            .locator(TWO_GRID)
            .evaluate(
                "(grid) => { const cards = grid.querySelector('.pyle-card-grid-cards').children; \
                 return [cards[0].getBoundingClientRect().right, \
                 cards[1].getBoundingClientRect().left]; }",
                (),
            )
            .await
            .context("measure the row")?;
        ensure!(
            (second_left - first_right - 20.0).abs() < 0.5,
            "the cards are {} apart",
            second_left - first_right
        );
        Ok(())
    })
    .await
}

// The foot's margin above it takes up what room the card has to spare, so
// in the tallest card of a row its padding is all that is between it and
// the words above.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_foot_has_1rem_above_what_it_holds() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LONG_CARD_FOOT))
            .to_have_css("padding-top", "16px")
            .await
            .context("the foot's padding is 1rem (16px)")
    })
    .await
}

// A card's parts are in a column, where margins do not collapse, so the
// gap is the title's margin under it and the words' above them together.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_words_sit_0_25rem_under_its_title() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = gap_between(page, LONG_CARD_TITLE, LONG_CARD_WORDS).await?;
        ensure!(
            (gap - 4.0).abs() < 0.5,
            "the words are {gap} under the title"
        );
        Ok(())
    })
    .await
}

/// The browser gives an `<h3>` 1em above it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_title_has_no_margin_above_it_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LONG_CARD_TITLE))
            .to_have_css("margin-top", "0px")
            .await
            .context("the title has pyle's margin and not the browser's 1em")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_title_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LONG_CARD_TITLE))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the title is the theme's accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_title_is_1rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LONG_CARD_TITLE))
            .to_have_css("font-size", "16px")
            .await
            .context("the title is 1rem (16px), not an h3's 1.17em")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_title_is_semibold() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LONG_CARD_TITLE))
            .to_have_css("font-weight", "600")
            .await
            .context("the title is semibold")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_words_are_0_875rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LONG_CARD_WORDS))
            .to_have_css("font-size", "14px")
            .await
            .context("the words are 0.875rem (14px)")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_is_on_the_theme_s_surface() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(SHORT_CARD))
            .to_have_css("background-color", PYLE_SURFACE)
            .await
            .context("the card is on the theme's surface")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_border_is_a_line_in_the_accent_faded_to_30_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(SHORT_CARD))
            .to_have_css("border-top", &format!("1px solid {PYLE_ACCENT_AT_30}"))
            .await
            .context("the border is a solid line in the accent at 30%")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_s_corners_are_three_times_the_theme_s_radius() -> Result<()> {
    on(page_with(OWN_RADIUS, ""), async |page: &Page| {
        expect(page.locator(SHORT_CARD))
            .to_have_css("border-top-left-radius", "9px")
            .await
            .context("the corners are 9px under a radius of 3px")
    })
    .await
}

// Tailwind's reset zeroes every element's border.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_card_its_border() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(SHORT_CARD))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the card keeps pyle's border over the reset's zero")
    })
    .await
}

// Tailwind's reset zeroes every element's padding.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_card_its_padding() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(SHORT_CARD))
            .to_have_css("padding", "20px")
            .await
            .context("the card keeps pyle's 1.25rem padding over the reset's zero")
    })
    .await
}

// The ruling from the sites: their features grid sits 1.5rem under its
// heading, where a section's first part sits 0.5rem under it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_grid_first_in_a_section_sits_1_5rem_under_its_title() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = gap_between(page, FEATURES_TITLE, FIRST_GRID).await?;
        ensure!(
            (gap - 24.0).abs() < 0.5,
            "the grid is {gap} under the title"
        );
        Ok(())
    })
    .await
}

// A section's other parts are 1rem apart.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_card_grid_in_a_section_sits_1_5rem_under_what_is_above_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = gap_between(page, CARDS_PROSE, TWO_GRID).await?;
        ensure!(
            (gap - 24.0).abs() < 0.5,
            "the grid is {gap} under the paragraph"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_two_puts_two_cards_in_a_row_on_a_window_800_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(800, TWO_GRID).await?;
    ensure!(row == 2, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_two_puts_one_card_in_a_row_on_a_window_700_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(700, TWO_GRID).await?;
    ensure!(row == 1, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_three_puts_three_cards_in_a_row_on_a_window_800_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(800, THREE_GRID).await?;
    ensure!(row == 3, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_three_puts_one_card_in_a_row_on_a_window_700_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(700, THREE_GRID).await?;
    ensure!(row == 1, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_four_puts_two_cards_in_a_row_on_a_window_800_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(800, FOUR_GRID).await?;
    ensure!(row == 2, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_four_puts_four_cards_in_a_row_on_a_window_1100_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(1100, FOUR_GRID).await?;
    ensure!(row == 4, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_four_puts_two_cards_in_a_row_on_a_window_700_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(700, FOUR_GRID).await?;
    ensure!(row == 2, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_grid_of_four_puts_one_card_in_a_row_on_a_window_600_pixels_wide() -> Result<()> {
    let row = first_row_on_a_window(600, FOUR_GRID).await?;
    ensure!(row == 1, "{row} cards in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_card_s_title_is_1_125rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FEATURE_TITLE))
            .to_have_css("font-size", "18px")
            .await
            .context("a feature's title is 1.125rem (18px), larger than a card's 1rem")
    })
    .await
}

/// The browser gives an `<h3>` 1em above it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_card_s_title_has_no_margin_above_it_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FEATURE_TITLE))
            .to_have_css("margin-top", "0px")
            .await
            .context("the title has pyle's margin and not the browser's 1em")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_card_s_title_lines_are_1_75rem_apart() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FEATURE_TITLE))
            .to_have_css("line-height", "28px")
            .await
            .context("a feature's title lines are 1.75rem (28px) apart")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_card_s_words_sit_0_25rem_under_its_title() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = gap_between(page, FEATURE_TITLE, FEATURE_WORDS).await?;
        ensure!(
            (gap - 4.0).abs() < 0.5,
            "the words are {gap} under the title"
        );
        Ok(())
    })
    .await
}

/// Beside a title that fills the row the pill would squeeze the title
/// into a narrower column, so it goes under the title, at the row's start.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_with_no_room_beside_a_long_title_goes_under_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let under = gap_between(page, LONG_FEATURE_TITLE, LONG_FEATURE_PILL).await?;
        let indent = drawn_edge(page, LONG_FEATURE_PILL, "left").await?
            - drawn_edge(page, LONG_FEATURE_TITLE, "left").await?;
        ensure!(
            under >= 0.0 && indent.abs() < 0.5,
            "the pill starts {under}px under the title's last line and {indent}px after its start"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_s_links_too_many_for_one_row_go_on_to_the_next() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let (rows, past): (usize, f64) = page
            .locator(LONG_FEATURE_LINKS)
            .evaluate(
                "(row) => { \
                     const boxes = [...row.children].map((a) => a.getBoundingClientRect()); \
                     return [ \
                         new Set(boxes.map((box) => Math.round(box.top))).size, \
                         Math.max(...boxes.map((box) => box.right)) \
                             - row.getBoundingClientRect().right, \
                     ]; \
                 }",
                (),
            )
            .await
            .context("measure the links against their row")?;
        ensure!(
            rows > 1 && past < 0.5,
            "the links are in {rows} row(s), and one ends {past}px past the right end"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_unreleased_feature_s_pill_starts_0_5rem_after_its_title() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = drawn_edge(page, FEATURE_PILL, "left").await?
            - drawn_edge(page, FEATURE_TITLE, "right").await?;
        ensure!(
            (gap - 8.0).abs() < 0.5,
            "the pill starts {gap}px after the title, not 0.5rem (8px)"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_s_links_are_1rem_apart() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gap = drawn_edge(page, FEATURE_SECOND_LINK, "left").await?
            - drawn_edge(page, FEATURE_LINK, "right").await?;
        ensure!(
            (gap - 16.0).abs() < 0.5,
            "the second link starts {gap}px after the first, not 1rem (16px)"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_feature_s_links_the_link_color() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(FEATURE_LINK))
            .to_have_css("color", PYLE_LINK)
            .await
            .context("the link keeps the theme's link color")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_unreleased_feature_s_pill_sits_on_its_title_s_baseline() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let title = baseline(page, FEATURE_TITLE).await?;
        let pill = baseline(page, FEATURE_PILL).await?;
        ensure!(
            (pill - title).abs() < 0.5,
            "the pill's words are {} below the title's",
            pill - title
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_s_links_are_0_75rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FEATURE_LINK))
            .to_have_css("font-size", "12px")
            .await
            .context("a feature's links are 0.75rem (12px)")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_s_links_are_semibold() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FEATURE_LINK))
            .to_have_css("font-weight", "600")
            .await
            .context("a feature's links are semibold")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_s_links_are_in_the_link_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FEATURE_LINK))
            .to_have_css("color", PYLE_LINK)
            .await
            .context("a feature's links are the palette's link color")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_feature_s_link_turns_the_theme_s_text_under_the_pointer() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.locator(FEATURE_LINK)
            .hover(None)
            .await
            .context("point at the link")?;
        expect(page.locator(FEATURE_LINK))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the link under the pointer is in text")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_feature_s_links_underlined() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(FEATURE_LINK))
            .to_have_css("text-decoration-line", "underline")
            .await
            .context("the link keeps its underline")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PILL))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the pill's words are the theme's accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_is_on_the_accent_faded_to_10_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PILL))
            .to_have_css("background-color", PYLE_ACCENT_AT_10)
            .await
            .context("the pill is on the accent at 10%")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_s_border_is_a_line_in_the_accent_faded_to_50_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PILL))
            .to_have_css("border-top", &format!("1px solid {PYLE_ACCENT_AT_50}"))
            .await
            .context("the border is a solid line in the accent at 50%")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_sits_in_its_line_of_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PILL))
            .to_have_css("display", "inline-block")
            .await
            .context("the pill is a box inside the line")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_is_set_in_capitals() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PILL))
            .to_have_css("text-transform", "uppercase")
            .await
            .context("the pill's words are in capitals")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_s_ends_are_round() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [radius, height]: [f64; 2] = page
            .locator(PILL)
            .evaluate(
                "(pill) => [parseFloat(getComputedStyle(pill).borderTopLeftRadius), \
                 pill.getBoundingClientRect().height]",
                (),
            )
            .await
            .context("measure the pill")?;
        ensure!(
            radius >= height / 2.0,
            "the corners are {radius} on a pill {height} high"
        );
        Ok(())
    })
    .await
}

/// A site that sets its corners square.
const OWN_SQUARE_CORNERS: &str = ":root { --pyle-radius: 0px; }";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_pill_is_square_under_a_theme_with_no_radius() -> Result<()> {
    on(page_with(OWN_SQUARE_CORNERS, ""), async |page: &Page| {
        expect(page.locator(PILL))
            .to_have_css("border-top-left-radius", "0px")
            .await
            .context("the pill's corners are square")
    })
    .await
}

// Tailwind's reset zeroes every element's border.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_pill_its_border() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(PILL))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the pill keeps pyle's border over the reset's zero")
    })
    .await
}

const LOCKUP_MARK: &str = "#brand-line .pyle-lockup > .pyle-icon";
const ACCENT_PART: &str = "#brand-line .pyle-wordmark > span >> nth=0";
const PLAIN_PART: &str = "#brand-line .pyle-wordmark > span >> nth=1";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_lockup_s_mark_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(LOCKUP_MARK))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the mark is in the accent, not the line's color")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_accent_part_of_a_wordmark_is_in_the_accent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(ACCENT_PART))
            .to_have_css("color", PYLE_ACCENT)
            .await
            .context("the accent part is in the accent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_plain_part_of_a_wordmark_is_in_the_text_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(PLAIN_PART))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the plain part is in the theme's text, not the line's color")
    })
    .await
}

/// The default palette's status colors, as computed styles.
const PYLE_DONE: &str = "rgb(26, 127, 55)";
const PYLE_IN_PROGRESS: &str = "rgb(154, 103, 0)";
const PYLE_PLANNED: &str = "rgb(89, 99, 110)";

const ROADMAP_COLUMNS: &str = "#roadmap .pyle-card-grid";
const ITEMS: &str = "#roadmap-now .pyle-roadmap-items";
const GOING: &str = "#roadmap-now-going";
const GOING_CRITERIA: &str = "#roadmap-now-going-criteria";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_roadmap_puts_its_three_columns_in_a_row_on_a_wide_window() -> Result<()> {
    let row = first_row_on_a_window(800, ROADMAP_COLUMNS).await?;
    ensure!(row == 3, "{row} columns in the first row");
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_roadmap_puts_one_column_in_a_row_on_a_narrow_window() -> Result<()> {
    let row = first_row_on_a_window(700, ROADMAP_COLUMNS).await?;
    ensure!(row == 1, "{row} columns in the first row");
    Ok(())
}

/// The status of the Now item `id`.
fn status(id: &str) -> String {
    format!("#roadmap-now-{id} [data-status]")
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_done_status_is_in_the_palette_s_done_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(status("done")))
            .to_have_css("color", PYLE_DONE)
            .await
            .context("done is in the palette's done")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_in_progress_status_is_in_the_palette_s_in_progress_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(status("going")))
            .to_have_css("color", PYLE_IN_PROGRESS)
            .await
            .context("in progress is in the palette's in_progress")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_planned_status_is_in_the_palette_s_planned_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(status("planned")))
            .to_have_css("color", PYLE_PLANNED)
            .await
            .context("planned is in the palette's planned")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_status_its_border() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(status("done")))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the status keeps pyle's border over the reset's zero")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_a_criteria_button_its_border() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(format!("{GOING} [data-criteria-button]")))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the button keeps pyle's border over the reset's zero")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_roadmap_s_items_have_no_bullets_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(ITEMS))
            .to_have_css("list-style-type", "none")
            .await
            .context("the items are not a bulleted list")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_roadmap_s_items_start_at_the_column_s_edge_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(ITEMS))
            .to_have_css("padding-left", "0px")
            .await
            .context("the list has none of the browser's indent")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn now_s_progress_bar_is_filled_in_the_palette_s_done_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(".pyle-roadmap-meter-fill"))
            .to_have_css("background-color", PYLE_DONE)
            .await
            .context("the done share is in the palette's done")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_criteria_are_drawn_on_the_theme_s_surface() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(GOING_CRITERIA))
            .to_have_css("background-color", PYLE_SURFACE)
            .await
            .context("the popover is on the surface, not the browser's canvas")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_met_criterion_s_tick_is_in_the_palette_s_done_color() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(format!("{GOING} [data-criterion] svg >> nth=0")))
            .to_have_css("color", PYLE_DONE)
            .await
            .context("the tick is in the palette's done")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_open_criterion_s_box_is_in_the_theme_s_muted_text() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(format!("{GOING} [data-criterion] svg >> nth=1")))
            .to_have_css("color", PYLE_TEXT_MUTED)
            .await
            .context("the box is in the muted text")
    })
    .await
}

/// Opens the item in progress's criteria with its button.
async fn open_criteria(page: &Page) -> Result<()> {
    page.locator(format!("{GOING} [data-criteria-button]"))
        .click(None)
        .await
        .context("click the criteria button")?;
    expect(page.locator(GOING_CRITERIA))
        .to_be_visible()
        .await
        .context("the button opens the item's criteria")
}

/// The item in progress's criteria are closed.
async fn criteria_closed(page: &Page) -> Result<()> {
    expect(page.locator(GOING_CRITERIA))
        .to_be_hidden()
        .await
        .context("the criteria are closed")
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_criteria_button_opens_its_item_s_criteria() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        open_criteria(page).await
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn escape_closes_the_criteria() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        open_criteria(page).await?;
        page.keyboard()
            .press("Escape", None)
            .await
            .context("press Escape")?;
        criteria_closed(page).await
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_close_button_closes_the_criteria() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        open_criteria(page).await?;
        page.locator(format!("{GOING}-criteria [popovertargetaction=hide]"))
            .click(None)
            .await
            .context("click the close button")?;
        criteria_closed(page).await
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_click_outside_the_criteria_closes_them() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        open_criteria(page).await?;
        page.mouse()
            .click(2.0, 2.0, None)
            .await
            .context("click the page's corner")?;
        criteria_closed(page).await
    })
    .await
}

/// A site's own color for each status, set on the root outside any layer,
/// as computed styles. The default palette's planned and in progress match
/// its muted text and its accent, so only a site's own color tells a rule
/// that reads the status's variable from one that reads another.
const OWN_STATUSES: &str = ":root { --pyle-done: rgb(0 128 128); \
    --pyle-in-progress: rgb(128 0 128); --pyle-planned: rgb(128 128 0); }";
const SITE_DONE: &str = "rgb(0, 128, 128)";
const SITE_IN_PROGRESS: &str = "rgb(128, 0, 128)";
const SITE_PLANNED: &str = "rgb(128, 128, 0)";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_site_s_own_done_color_reaches_a_done_status() -> Result<()> {
    on(page_with(OWN_STATUSES, ""), async |page: &Page| {
        expect(page.locator(status("done")))
            .to_have_css("color", SITE_DONE)
            .await
            .context("done is in the color the site set")
    })
    .await
}

/// A window too short for the criteria: a phone on its side.
const SHORT_WINDOW: Viewport = Viewport {
    width: 800,
    height: 120,
};

/// The browser's own popover style scrolls what overflows, so a popover
/// held inside the window scrolls the rest of its criteria into view.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn criteria_taller_than_the_window_end_inside_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.set_viewport_size(SHORT_WINDOW)
            .await
            .context("size the window")?;
        open_criteria(page).await?;
        let bottom: f64 = page
            .locator(GOING_CRITERIA)
            .evaluate("(c) => c.getBoundingClientRect().bottom", ())
            .await
            .context("measure the criteria")?;
        let height = f64::from(SHORT_WINDOW.height);
        ensure!(
            bottom <= height,
            "the criteria end at {bottom}, under {height}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_site_s_own_in_progress_color_reaches_an_in_progress_status() -> Result<()> {
    on(page_with(OWN_STATUSES, ""), async |page: &Page| {
        expect(page.locator(status("going")))
            .to_have_css("color", SITE_IN_PROGRESS)
            .await
            .context("in progress is in the color the site set")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_site_s_own_planned_color_reaches_a_planned_status() -> Result<()> {
    on(page_with(OWN_STATUSES, ""), async |page: &Page| {
        expect(page.locator(status("planned")))
            .to_have_css("color", SITE_PLANNED)
            .await
            .context("planned is in the color the site set")
    })
    .await
}

/// The accent at 15%, as a computed color: an item's hairline.
const PYLE_ACCENT_AT_15: &str = "color(srgb 0.603922 0.403922 0 / 0.15)";

/// A column's first item, with no item above it.
const FIRST_ITEM: &str = "#roadmap-now-done";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_item_after_the_first_has_a_line_above_it_in_the_accent_at_15_percent() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(GOING))
            .to_have_css("border-top", &format!("1px solid {PYLE_ACCENT_AT_15}"))
            .await
            .context("the line is a solid hairline in the accent at 15%")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_column_s_first_item_has_no_line_above_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FIRST_ITEM))
            .to_have_css("border-top-width", "0px")
            .await
            .context("nothing is above the first item to set it off from")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_item_s_line_sits_1rem_under_the_item_before_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [above, line]: [f64; 2] = page
            .locator(GOING)
            .evaluate(
                "(item) => [item.previousElementSibling.getBoundingClientRect().bottom, \
                 item.getBoundingClientRect().top]",
                (),
            )
            .await
            .context("measure the two items")?;
        ensure!(
            (line - above - 16.0).abs() < 0.5,
            "the line is {} under the item before it",
            line - above
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_item_starts_1rem_under_its_line() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(GOING))
            .to_have_css("padding-top", "16px")
            .await
            .context("the item's title is 1rem under its line")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_an_item_its_line() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(GOING))
            .to_have_css("border-top-width", "1px")
            .await
            .context("the item keeps pyle's line over the reset's zero")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_status_s_words_are_0_5625rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(status("done")))
            .to_have_css("font-size", "9px")
            .await
            .context("the status is set a step under a pill")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_status_has_1px_above_and_below_its_words_and_6px_beside_them() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(status("done")))
            .to_have_css("padding", "1px 6px")
            .await
            .context("the status's padding")
    })
    .await
}

/// The item in progress's criteria button.
const CRITERIA_BUTTON: &str = "#roadmap-now-going [data-criteria-button]";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_criteria_button_s_words_are_0_6875rem() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CRITERIA_BUTTON))
            .to_have_css("font-size", "11px")
            .await
            .context("the button's words")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_criteria_button_has_0_25rem_above_and_below_its_words_and_0_5rem_beside_them()
-> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(CRITERIA_BUTTON))
            .to_have_css("padding", "4px 8px")
            .await
            .context("the button's padding")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_criteria_button_s_icon_is_0_75rem_square() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let icon = page.locator(format!("{CRITERIA_BUTTON} .pyle-icon"));
        expect(icon.clone())
            .to_have_css("width", "12px")
            .await
            .context("the icon's width")?;
        expect(icon)
            .to_have_css("height", "12px")
            .await
            .context("the icon's height")
    })
    .await
}

/// Where `selector`'s words sit: the bottom of an empty inline box set at
/// the end of its last line, which rests on the line's baseline.
async fn baseline(page: &Page, selector: &str) -> Result<f64> {
    page.locator(selector)
        .evaluate(
            "(el) => { const probe = document.createElement('span'); \
             probe.style.display = 'inline-block'; el.appendChild(probe); \
             const y = probe.getBoundingClientRect().bottom; probe.remove(); return y; }",
            (),
        )
        .await
        .with_context(|| format!("find the baseline of {selector}"))
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_status_s_words_sit_on_its_title_s_baseline() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let title = baseline(page, &format!("{GOING} .pyle-roadmap-item-title")).await?;
        let status = baseline(page, &status("going")).await?;
        ensure!(
            (status - title).abs() < 0.5,
            "the status's words are {} below the title's",
            status - title
        );
        Ok(())
    })
    .await
}

/// The links in the row of [`FOOTER`].
const FOOTER_ROW: [FooterLink; 2] = [
    FooterLink {
        label: "The source on GitHub",
        href: "#source",
        shows: Shows::Always,
    },
    FooterLink {
        label: "The reference",
        href: "#reference",
        shows: Shows::Always,
    },
];

/// The footer's parts, on the page [`page_with`] draws.
const FOOTER: &str = "#footer";
const FOOTER_COLUMN: &str = "#footer > .pyle-footer-inner";
const FOOTER_LINKS: &str = "#footer-links";
const FOOTER_LINK: &str = "#footer-links a:first-child";
const FOOTER_SECOND_LINK: &str = "#footer-links a:nth-child(2)";
const FOOTER_WORDS: &str = "#footer-words";
const FOOTER_LICENSE: &str = "#footer-license";

/// The default theme's light `border` color, as a computed style.
const PYLE_BORDER: &str = "rgb(208, 212, 217)";

// Tailwind's reset takes every element's border away.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn tailwind_s_reset_leaves_the_footer_its_line_above() -> Result<()> {
    let html = page_with(&tailwind("tailwind-ordered")?, "");
    on(html, async |page: &Page| {
        expect(page.locator(FOOTER))
            .to_have_css("border-top", &format!("1px solid {PYLE_BORDER}"))
            .await
            .context("the footer is set off by a line in the theme's border color")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_footer_s_words_start_where_a_wide_section_s_do() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let indent = drawn_edge(page, FOOTER_WORDS, "left").await?
            - drawn_edge(page, SECTION_TITLE, "left").await?;
        ensure!(
            indent.abs() < 0.5,
            "the footer's words start {indent}px after the section's title"
        );
        Ok(())
    })
    .await
}

/// A browser gives a paragraph a margin of its own, which would add to the
/// column's gap.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_footer_s_parts_are_1rem_apart_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let gaps = [
            gap_between(page, FOOTER_LINKS, FOOTER_WORDS).await?,
            gap_between(page, FOOTER_WORDS, FOOTER_LICENSE).await?,
        ];
        ensure!(
            gaps.iter().all(|gap| (gap - 16.0).abs() < 0.5),
            "the parts are {gaps:?}px apart, not 1rem (16px)"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_footer_s_links_too_many_for_one_row_go_on_0_5rem_under_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.set_viewport_size(Viewport {
            width: 160,
            height: 800,
        })
        .await
        .context("narrow the window")?;
        let under = gap_between(page, FOOTER_LINK, FOOTER_SECOND_LINK).await?;
        ensure!(
            (under - 8.0).abs() < 0.5,
            "the second link starts {under}px under the first, not 0.5rem (8px)"
        );
        Ok(())
    })
    .await
}

/// A browser draws a link in its own blue.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_footer_s_link_is_in_the_theme_s_muted_text_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FOOTER_LINK))
            .to_have_css("color", PYLE_TEXT_MUTED)
            .await
            .context("the link is in the footer's text color")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_footer_s_link_is_not_underlined_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator(FOOTER_LINK))
            .to_have_css("text-decoration-line", "none")
            .await
            .context("a link in the row has no underline")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_footer_s_link_turns_the_theme_s_text_under_the_pointer() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.locator(FOOTER_LINK)
            .hover(None)
            .await
            .context("point at the link")?;
        expect(page.locator(FOOTER_LINK))
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the link under the pointer is in text")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_footer_on_a_page_shorter_than_the_window_sits_at_the_window_s_bottom() -> Result<()> {
    let page = leptotes::render(|| {
        view! {
            <LandingPage current=Snapshot::Dev>
                <Section id="only" title="Only"><Prose>"One line."</Prose></Section>
                <Footer license="Apache-2.0" />
            </LandingPage>
        }
    });
    let html = format!(
        "<!doctype html><style>{}</style>{page}",
        pyle::stylesheet(&Theme::default())
    );
    on(html, async |page: &Page| {
        let under: f64 = page
            .locator(FOOTER)
            .evaluate(
                "(el) => window.innerHeight - el.getBoundingClientRect().bottom",
                (),
            )
            .await
            .context("measure the footer against the window")?;
        ensure!(
            under.abs() < 0.5,
            "the footer ends {under}px above the window's bottom"
        );
        Ok(())
    })
    .await
}

/// The caption of the figure `#figure`, in the narrow section `#figures`.
const FIGURE_CAPTION: &str = "The three crates and what they run.";

/// An image 1600 by 400 pixels, wider than any column on the page.
const WIDE_IMAGE: &str = "data:image/svg+xml,\
     %3Csvg xmlns='http://www.w3.org/2000/svg' width='1600' height='400'%3E\
     %3Crect width='1600' height='400'/%3E%3C/svg%3E";

/// An SVG as wide as that image, and one narrower than any column.
const WIDE_SVG: &str = r#"<svg viewBox="0 0 1600 400" width="1600" height="400"></svg>"#;
const SMALL_SVG: &str = r#"<svg viewBox="0 0 100 50" width="100" height="50"></svg>"#;

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_figure_s_caption_is_its_accessible_name() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let named = GetByRoleOptions::default().name(FIGURE_CAPTION).exact(true);
        expect(page.get_by_role(AriaRole::Figure, Some(named)))
            .to_have_attribute("id", "figure")
            .await
            .context("the figure is found by its caption, as assistive technology names it")
    })
    .await
}

/// How far each side of the image or the SVG is from the inside of its
/// figure's box, as the room to its left and to its right, and its width
/// over its height.
async fn image_in_its_box(page: &Page, image: &str) -> Result<[f64; 3]> {
    page.locator(image)
        .evaluate(
            "async (image) => {
                await image.decode?.();
                const drawn = image.getBoundingClientRect();
                const box = image.closest('.pyle-figure-box');
                const outer = box.getBoundingClientRect();
                const style = getComputedStyle(box);
                const inset = (side) =>
                    parseFloat(style[`padding${side}`]) + parseFloat(style[`border${side}Width`]);
                return [
                    drawn.left - outer.left - inset('Left'),
                    outer.right - inset('Right') - drawn.right,
                    drawn.width / drawn.height,
                ];
            }",
            (),
        )
        .await
        .with_context(|| format!("measure {image} in its box"))
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_image_wider_than_its_figure_is_drawn_to_fit_in_its_own_shape() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        fits_in_its_own_shape(page, "#figure img").await
    })
    .await
}

/// Fails unless `image`, four times as wide as it is high and wider than its
/// box, fills the box's width and keeps its shape.
async fn fits_in_its_own_shape(page: &Page, image: &str) -> Result<()> {
    let [left, right, shape] = image_in_its_box(page, image).await?;
    ensure!(
        left.abs() < 0.5 && right.abs() < 0.5 && (shape - 4.0).abs() < 0.05,
        "{image} is {left}px and {right}px from its box's sides, and {shape} times as wide as \
         it is high, not 4"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_inlined_svg_wider_than_its_figure_is_drawn_to_fit_in_its_own_shape() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        fits_in_its_own_shape(page, "#wide-svg svg").await
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn an_inlined_svg_narrower_than_its_figure_is_centered_in_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [left, right, _] = image_in_its_box(page, "#small-svg svg").await?;
        ensure!(
            left > 1.0 && (left - right).abs() < 0.5,
            "the SVG has {left}px to its left and {right}px to its right"
        );
        Ok(())
    })
    .await
}

/// A browser gives a `<figure>` 40 pixels of margin on each side.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_figure_is_as_wide_as_the_section_s_prose() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let figure = drawn_width(page, "#figure").await?;
        let prose = drawn_width(page, "#figures .pyle-prose").await?;
        ensure!(
            (figure - prose).abs() < 0.5,
            "the figure is {figure}px wide and the prose above it {prose}px"
        );
        Ok(())
    })
    .await
}

/// A grid's item is as wide as its widest part unless it may shrink.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_figure_in_a_grid_stays_as_wide_as_its_track() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let figure = drawn_width(page, "#figure-grid > .pyle-figure").await?;
        ensure!(
            (figure - 320.0).abs() < 0.5,
            "the figure is {figure}px wide in a track of 20rem (320px)"
        );
        Ok(())
    })
    .await
}

/// The browser gives a `<figure>` 1em above and below it, which a section
/// zeroes for its own parts and nothing else does.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_figure_outside_a_section_s_column_has_no_margin_above_it_on_a_site_with_no_reset()
-> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator("#figure-grid > .pyle-figure"))
            .to_have_css("margin-top", "0px")
            .await
            .context("the figure has pyle's margin and not the browser's 1em")
    })
    .await
}

/// The paragraph is narrower than the callout's box, so centering its words
/// does not center it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_callout_s_paragraph_is_centered_in_its_box() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [left, right]: [f64; 2] = page
            .locator("#callout .pyle-callout-box > .pyle-prose")
            .evaluate(
                "(words) => {
                    const inner = words.getBoundingClientRect();
                    const outer = words.parentElement.getBoundingClientRect();
                    return [inner.left - outer.left, outer.right - inner.right];
                }",
                (),
            )
            .await
            .context("measure the paragraph in its box")?;
        ensure!(
            left > 50.0 && (left - right).abs() < 0.5,
            "the paragraph has {left}px to its left and {right}px to its right"
        );
        Ok(())
    })
    .await
}

/// A card inherits the centering of the callout around it.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_receipt_s_words_are_not_centered_by_the_callout_around_it() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator("#callout .pyle-card .pyle-prose"))
            .to_have_css("text-align", "start")
            .await
            .context("the receipt's words start at the card's edge")
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_receipt_s_link_turns_the_theme_s_text_under_the_pointer() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let link = page.locator("#callout .pyle-card-foot a");
        link.hover(None).await.context("point at the link")?;
        expect(link)
            .to_have_css("color", PYLE_TEXT)
            .await
            .context("the link under the pointer is in text")
    })
    .await
}

/// Centered, each line of code would start at a place of its own.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn code_in_a_callout_is_not_centered() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let aligned: Vec<String> = page
            .locator("#callout")
            .evaluate(
                "(callout) => [...callout.querySelectorAll('pre')]
                    .map((code) => getComputedStyle(code).textAlign)",
                (),
            )
            .await
            .context("read how the block's code and the tab's are aligned")?;
        ensure!(
            aligned == ["start", "start"],
            "the block's code and the tab's are aligned {aligned:?}"
        );
        Ok(())
    })
    .await
}

/// Two steps unlike in what they hold: one line of code beside a wide
/// image, then more lines than the box has room for beside a tall one.
fn steps() -> Vec<Step> {
    vec![
        Step {
            label: "Short",
            code: "one();".into(),
            image: WIDE_IMAGE,
            alt: "A rectangle",
        },
        Step {
            label: "Long",
            code: "line();\n".repeat(40).into(),
            image: TALL_IMAGE,
            alt: "A tall rectangle",
        },
    ]
}

/// An image 100 by 1600 pixels.
const TALL_IMAGE: &str = "data:image/svg+xml,\
     %3Csvg xmlns='http://www.w3.org/2000/svg' width='100' height='1600'%3E\
     %3Crect width='100' height='1600'/%3E%3C/svg%3E";

/// The step of `#steps` a reader can see.
const STEP_SHOWN: &str = "#steps .pyle-step:not([hidden])";

/// How far the image of the step shown starts past its code's right edge,
/// and how far its top is below the code's.
async fn image_from_code(page: &Page) -> Result<[f64; 2]> {
    let image = format!("{STEP_SHOWN} img");
    let code = format!("{STEP_SHOWN} pre");
    Ok([
        drawn_edge(page, &image, "left").await? - drawn_edge(page, &code, "right").await?,
        drawn_edge(page, &image, "top").await? - drawn_edge(page, &code, "top").await?,
    ])
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_step_s_image_is_beside_its_code_on_a_wide_window() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [right, down] = image_from_code(page).await?;
        ensure!(
            right > 0.0 && down.abs() < 0.5,
            "the image is {right}px right of the code and {down}px below its top"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_step_s_image_is_under_its_code_on_a_phone() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.set_viewport_size(Viewport {
            width: 390,
            height: 800,
        })
        .await
        .context("narrow the window")?;
        let [right, down] = image_from_code(page).await?;
        ensure!(
            right < 0.0 && down > 100.0,
            "the image is {right}px right of the code and {down}px below its top"
        );
        Ok(())
    })
    .await
}

/// The room is the panel's, not the window's: a narrow column on a wide
/// window has no more of it than a phone.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_step_s_image_is_under_its_code_in_a_narrow_column_of_a_wide_window() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        page.locator("#steps .pyle-section-inner")
            .evaluate::<()>("(column) => { column.style.maxWidth = '24rem'; }", ())
            .await
            .context("narrow the column")?;
        let [right, down] = image_from_code(page).await?;
        ensure!(
            right < 0.0 && down > 100.0,
            "the image is {right}px right of the code and {down}px below its top"
        );
        Ok(())
    })
    .await
}

/// A rule that gives every step a `display` would show the hidden ones,
/// since the browser's own rule for `hidden` is weaker than any author's.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_step_not_shown_takes_no_room() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator("#steps .pyle-step[hidden]"))
            .to_be_hidden()
            .await
            .context("the second step is hidden")
    })
    .await
}

/// The steps are static HTML here, so the test swaps the `hidden`
/// attribute, which is all a pick changes in the step.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_controls_stay_where_they_are_from_one_step_to_the_next() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        let [before, after]: [f64; 2] = page
            .locator("#steps .pyle-step-panel")
            .evaluate(
                "async (panel) => {
                    const top = () => panel.querySelector('.pyle-step-controls')
                        .getBoundingClientRect().top - panel.getBoundingClientRect().top;
                    const [short, long] = panel.querySelectorAll('.pyle-step');
                    const before = top();
                    short.hidden = true;
                    long.hidden = false;
                    const image = long.querySelector('img');
                    image.loading = 'eager';
                    await image.decode();
                    return [before, top()];
                }",
                (),
            )
            .await
            .context("measure the controls on each step")?;
        ensure!(
            before > 0.0 && (before - after).abs() < 0.5,
            "the controls are {before}px down on the short step and {after}px on the long one"
        );
        Ok(())
    })
    .await
}

/// The button of the step shown, and Previous, off on the first step.
const STEP_CURRENT: &str = "#steps .pyle-step-button[aria-current=step]";
const STEP_OFF: &str = "#steps .pyle-step-move[aria-disabled=true]";

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn the_step_shown_s_button_stays_in_the_accent_under_the_pointer() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        stays_under_the_pointer(page, STEP_CURRENT, PYLE_ACCENT).await
    })
    .await
}

#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn previous_does_not_light_up_under_the_pointer_on_the_first_step() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        stays_under_the_pointer(page, STEP_OFF, PYLE_TEXT_MUTED).await
    })
    .await
}

/// The panel writes each step's number, so the list's own would be a
/// second one.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_step_is_numbered_once_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        expect(page.locator("#steps .pyle-step-list"))
            .to_have_css("list-style-type", "none")
            .await
            .context("the list has no numbers of its own")
    })
    .await
}

/// A browser draws a `<button>` on a gray face with a border.
#[tokio::test]
#[ignore = "needs Chromium; run with --run-ignored all"]
async fn a_step_panel_s_buttons_have_no_face_or_border_on_a_site_with_no_reset() -> Result<()> {
    on(page_with("", ""), async |page: &Page| {
        for button in ["#steps .pyle-step-button:not([aria-current])", STEP_OFF] {
            for (property, value) in [
                ("background-color", "rgba(0, 0, 0, 0)"),
                ("border-top-width", "0px"),
            ] {
                expect(page.locator(button))
                    .to_have_css(property, value)
                    .await
                    .with_context(|| format!("{button} has {property} {value}"))?;
            }
        }
        Ok(())
    })
    .await
}
