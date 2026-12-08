//! The cascade between a site's stylesheet and pyle's, in Chromium, on
//! static pages: the site's stylesheet, then pyle's (which arrives after
//! the site's, as `PyleStyles` does), then the version bar with a utility
//! class from the site on it, a hero with two links, one of them holding
//! an icon, and an icon in a line of text.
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
use playwright_rs::protocol::Page;
use pyle::{Hero, Icon, Prefix, Snapshot, Theme, Version, VersionBar, icons};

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

/// The icon in a line of text, outside any row.
const INLINE_ICON: &str = "#line .pyle-icon";

/// The bar's menu, and the arrow drawn over its right end.
const MENU: &str = "#version-select";
const MENU_ARROW: &str = ".pyle-version-menu > .pyle-icon";

/// A page holding `site_css`, then pyle's stylesheet, then the bar with
/// `class` on it, a hero with two links ([`ICON_LINK`], then
/// [`PLAIN_LINK`], whose words are in two elements), and a paragraph
/// holding [`INLINE_ICON`].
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
                <a href="#source">
                    <Icon path=icons::GITHUB />
                    "Source"
                </a>
                <a href="#docs">
                    <strong>"Read"</strong>
                    " the docs"
                </a>
            </Hero>
            <p id="line">"Done " <Icon path=icons::TICK /></p>
        }
    });
    format!(
        "<!doctype html><style>{site_css}</style><style id=\"pyle-styles\">{}</style>{sections}",
        pyle::stylesheet(&Theme::default())
    )
}

/// How wide the element `selector` finds is drawn, padding and border
/// included, in CSS pixels.
async fn drawn_width(page: &Page, selector: &str) -> Result<f64> {
    page.locator(selector)
        .evaluate("(el) => el.getBoundingClientRect().width", None::<()>)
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
                None::<()>,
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
            None::<()>,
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
                None::<()>,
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
                None::<()>,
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
        for column in [".pyle-version-bar-inner", ".pyle-hero-inner"] {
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
