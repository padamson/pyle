//! pyle's own landing page in Chromium: the snapshots `scripts/site.sh`
//! builds, deployed with pyle-cli the way a site's workflow does it, and
//! served under `/pyle/` as on GitHub Pages.
//!
//! Every test needs the built snapshots and Chromium, so each is
//! `#[ignore]`d and fails, naming the build command, when run without
//! them. Install the browser once, build the site, then run:
//!   cargo run --manifest-path crates/pyle-e2e/Cargo.toml --example install-browsers
//!   ./scripts/site.sh
//!   cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --config-file .config/nextest.toml --run-ignored all

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use axum::Router;
use playwright_rs::protocol::{
    Animations, Browser, ColorScheme, EmulateMediaOptions, HarContent, Page, ScreenshotOptions,
    StartHarOptions, TracingStartOptions, TracingStopOptions, Viewport,
};
use playwright_rs::{expect, expect_page};
use pyle::{DEFAULT_DEV_NOTICE, Prefix, Snapshot};
use tempfile::TempDir;
use tower_http::services::ServeDir;

/// Where the site is served, as `crates/site` says.
const PREFIX: &str = "/pyle";

/// Each snapshot `scripts/site.sh` builds, as its folder and the snapshot
/// it is: two releases, so one is older, and main's build.
const SNAPSHOTS: [(&str, &str); 3] = [("v0.1.0", "0.1.0"), ("v0.2.0", "0.2.0"), ("dev", "dev")];

/// How many choices the menu holds once the manifest has arrived: every
/// snapshot deployed.
const DEPLOYED: usize = SNAPSHOTS.len();

/// The default theme's colors, as computed styles: the site mounts
/// `PyleStyles` with no theme. Playwright's pages ask for light.
const PAGE: &str = "rgb(255, 255, 255)";
const SURFACE: &str = "rgb(246, 247, 248)";
const DARK_PAGE: &str = "rgb(13, 17, 23)";
const DARK_SURFACE: &str = "rgb(22, 27, 34)";
const TEXT: &str = "rgb(31, 35, 40)";
const DARK_TEXT: &str = "rgb(230, 237, 243)";
const KEYWORD: &str = "rgb(207, 34, 46)";

/// The site, deployed into a fresh folder with pyle-cli, which writes
/// `versions.json` and the root redirect.
fn deploy() -> Result<TempDir> {
    deploy_of(&SNAPSHOTS)
}

/// [`deploy`] with only `snapshots` in it.
fn deploy_of(snapshots: &[(&str, &str)]) -> Result<TempDir> {
    let site = TempDir::new().context("create the site folder")?;
    for (folder, snapshot) in snapshots {
        let build = common::target_dir().join("site").join(folder);
        ensure!(
            build.join("index.html").exists(),
            "{} not built; run ./scripts/site.sh",
            build.display()
        );
        let snapshot: Snapshot = snapshot.parse()?;
        pyle_cli::add(&build, site.path(), &snapshot)?;
    }
    pyle_cli::update(site.path(), &Prefix::new(PREFIX), "pyle")?;
    Ok(site)
}

/// The site, deployed and served under [`PREFIX`]: its folder, which must
/// outlive the test, and the server's origin.
async fn serve_site() -> Result<(TempDir, String)> {
    serve(deploy()?).await
}

/// `site`, served under [`PREFIX`], as [`serve_site`] serves the deploy.
async fn serve(site: TempDir) -> Result<(TempDir, String)> {
    let origin =
        common::serve(Router::new().nest_service(PREFIX, ServeDir::new(site.path()))).await?;
    Ok((site, origin))
}

/// Runs `body` on the deployed site opened at `path`, once the version bar
/// is in the page. `body` is also given the server's origin. `init` runs in
/// the page before any of its own scripts.
async fn with_site(
    path: &str,
    init: &str,
    body: impl AsyncFnOnce(&Page, &str) -> Result<()>,
) -> Result<()> {
    with_deploy(deploy()?, path, init, body).await
}

/// [`with_site`] on `site`, a deploy the test has changed.
async fn with_deploy(
    site: TempDir,
    path: &str,
    init: &str,
    body: impl AsyncFnOnce(&Page, &str) -> Result<()>,
) -> Result<()> {
    let (_site, origin) = serve(site).await?;
    let url = format!("{origin}{path}");
    common::with_page(init, async |page: &Page| {
        page.goto(&url, None)
            .await
            .with_context(|| format!("open {url}"))?;
        expect(page.locator("#version-switcher"))
            .to_be_visible()
            .await
            .context("the page mounts the version bar")?;
        body(page, &origin).await
    })
    .await
}

/// Waits for the bar to read the deployed manifest: until then the menu
/// lists only main's build and the one being viewed.
async fn manifest_read(page: &Page) -> Result<()> {
    expect(page.locator("#version-select option"))
        .to_have_count(DEPLOYED)
        .await
        .context("every deployed snapshot joins the menu")
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_site_s_root_sends_a_visitor_to_the_newest_release() -> Result<()> {
    let (_site, origin) = serve_site().await?;
    common::with_page("", async |page: &Page| {
        page.goto(&format!("{origin}{PREFIX}/"), None)
            .await
            .context("open the site's root")?;
        expect_page(page)
            .to_have_url(&format!("{origin}{PREFIX}/v0.2.0/"))
            .await
            .context("the redirect lands on v0.2.0")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_bar_lists_every_snapshot_the_deploy_holds() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        manifest_read(page).await?;
        let labels = page
            .locator("#version-select option")
            .all_text_contents()
            .await
            .context("read the menu")?;
        ensure!(
            labels == ["dev (main)", "v0.2.0", "v0.1.0"],
            "the menu lists {labels:?}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn main_s_build_says_it_is_unreleased() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(page.locator(".pyle-version-notice"))
            .to_contain_text(DEFAULT_DEV_NOTICE)
            .await
            .context("the bar says main's build is unreleased")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn main_s_build_links_to_the_newest_release() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(page.locator("#version-switcher a"))
            .to_have_attribute("href", "/pyle/v0.2.0/")
            .await
            .context("the notice links to v0.2.0 under the prefix")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn an_older_release_links_to_the_newest_one() -> Result<()> {
    with_site("/pyle/v0.1.0/", "", async |page: &Page, _| {
        expect(page.locator("#version-switcher a"))
            .to_have_attribute("href", "/pyle/v0.2.0/")
            .await
            .context("the notice links to v0.2.0")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_newest_release_shows_no_notice() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        manifest_read(page).await?;
        expect(page.locator(".pyle-version-notice"))
            .to_have_count(0)
            .await
            .context("no notice on the newest release")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn picking_a_release_opens_its_snapshot() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, origin: &str| {
        manifest_read(page).await?;
        page.locator("#version-select")
            .select_option("0.1.0", None)
            .await
            .context("pick 0.1.0")?;
        expect_page(page)
            .to_have_url(&format!("{origin}/pyle/v0.1.0/"))
            .await
            .context("the browser goes to the snapshot's folder")?;
        // The page there is the build made as 0.1.0, which picks itself.
        expect(page.locator("#version-select"))
            .to_have_value("0.1.0")
            .await
            .context("the snapshot's bar shows 0.1.0")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_build_being_viewed_stays_picked_when_the_manifest_arrives() -> Result<()> {
    with_site("/pyle/v0.1.0/", "", async |page: &Page, _| {
        manifest_read(page).await?;
        expect(page.locator("#version-select"))
            .to_have_value("0.1.0")
            .await
            .context("the menu still shows the build being viewed")
    })
    .await
}

/// A page the browser brings back from its back/forward cache is as the
/// visitor left it, with the version they went to still picked. Playwright
/// runs Chromium with that cache off, so the test leaves the menu on another
/// version the way a restored page would be, and sends the event a restore
/// sends.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_page_the_browser_brings_back_shows_its_own_build_again() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        manifest_read(page).await?;
        let menu = page.locator("#version-select");
        // Setting the value from a script fires no `change`, so nothing
        // navigates.
        let left_on: String = menu
            .evaluate("(menu) => { menu.value = '0.1.0'; return menu.value; }", ())
            .await
            .context("leave the menu on 0.1.0")?;
        ensure!(left_on == "0.1.0", "the menu was left on {left_on:?}");
        page.evaluate_expression(
            "window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }))",
        )
        .await
        .context("send the event a restore sends")?;
        expect(menu)
            .to_have_value("0.2.0")
            .await
            .context("the menu is back on the build being viewed")
    })
    .await
}

/// The commit `scripts/site.sh` built the snapshots from: the checkout's
/// `HEAD`, as the site's `build.rs` reads it.
fn head() -> Result<String> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .context("run git rev-parse HEAD")?;
    ensure!(
        output.status.success(),
        "git rev-parse HEAD failed: {output:?}"
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn main_s_install_line_pins_the_commit_it_was_built_from() -> Result<()> {
    let head = head()?;
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(page.locator("#install pre"))
            .to_contain_text(&format!("rev = \"{head}\""))
            .await
            .context("main's line pins the commit; rebuild with ./scripts/site.sh after a commit")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn main_s_deploy_installs_the_cli_at_the_commit_it_was_built_from() -> Result<()> {
    let head = head()?;
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text(&format!("--rev {head} pyle-cli"))
            .await
            .context("main's deploy installs the CLI at the commit")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn main_s_deploy_step_uses_the_action_at_the_commit_it_was_built_from() -> Result<()> {
    let head = head()?;
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text(&format!("padamson/pyle/deploy@{head}"))
            .await
            .context("main's step uses the Action at the commit")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_s_install_line_depends_on_its_tag() -> Result<()> {
    with_site("/pyle/v0.1.0/", "", async |page: &Page, _| {
        expect(page.locator("#install pre"))
            .to_contain_text("tag = \"v0.1.0\"")
            .await
            .context("a release's line depends on its tag")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_s_deploy_installs_the_cli_from_its_tag() -> Result<()> {
    with_site("/pyle/v0.1.0/", "", async |page: &Page, _| {
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text("--tag v0.1.0 pyle-cli")
            .await
            .context("a release's deploy installs the CLI from its tag")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_s_deploy_step_uses_the_action_at_its_tag() -> Result<()> {
    with_site("/pyle/v0.1.0/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text("padamson/pyle/deploy@v0.1.0")
            .await
            .context("a release's step uses the Action at its tag")
    })
    .await
}

/// pyle draws the Install section's `Cargo.toml` line with its tokens: its
/// table's name and its keys, main's version and the commit among them.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_install_line_is_highlighted() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        let keys = page.locator("#install pre > .pyle-token-keyword");
        // Reading the tokens does not wait for them, and this does.
        expect(keys.clone())
            .to_have_count(4)
            .await
            .context("the line holds its four keys as tokens")?;
        let keys = keys.all_text_contents().await.context("read the keys")?;
        ensure!(
            keys == ["pyle", "version", "git", "rev"],
            "the line's keys are {keys:?}"
        );
        expect(page.locator("#install pre > .pyle-token-type-name"))
            .to_have_text("dependencies")
            .await
            .context("the table's name is a type name")
    })
    .await
}

/// The Deploy section's tabs, each highlighted HTML, and the panel they
/// share.
const FIRST_TAB: &str = "#deploy [role=tab][data-lang='Shell']";
const SECOND_TAB: &str = "#deploy [role=tab][data-lang='GitHub Actions']";
const THIRD_TAB: &str = "#deploy [role=tab][data-lang='versions.json']";
const DEPLOY_PANEL: &str = "#deploy [role=tabpanel]";

/// The keywords in the Deploy section's highlighted step: the YAML's keys.
const DEPLOY_KEYS: &str = "#deploy [role=tabpanel] > .pyle-token-keyword";

/// How far the Deploy section's panel is scrolled sideways, in CSS pixels.
async fn panel_scrolled(page: &Page) -> Result<f64> {
    page.locator(DEPLOY_PANEL)
        .evaluate("(panel) => panel.scrollLeft", ())
        .await
        .context("read how far the panel is scrolled")
}

/// Picks the Deploy section's second tab with a click.
async fn pick_the_second_tab(page: &Page) -> Result<()> {
    page.locator(SECOND_TAB)
        .click(None)
        .await
        .context("pick the GitHub Actions tab")
}

/// Picks the second tab, waits for its code, then picks the first again.
async fn pick_the_first_tab_again(page: &Page) -> Result<()> {
    pick_the_second_tab(page).await?;
    expect(page.locator(DEPLOY_PANEL))
        .to_contain_text("padamson/pyle/deploy@")
        .await
        .context("the panel holds the workflow step")?;
    page.locator(FIRST_TAB)
        .click(None)
        .await
        .context("pick the Shell tab")
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_tabs_open_on_the_first_tab_s_code() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text("pyle add dist --as 0.15.0")
            .await
            .context("the panel holds the shell commands")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn picking_a_tab_shows_its_code() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text("padamson/pyle/deploy@")
            .await
            .context("the panel holds the workflow step")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn picking_a_tab_takes_the_first_tab_s_code_away() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        expect(page.locator(DEPLOY_PANEL))
            .not()
            .to_contain_text("cargo install")
            .await
            .context("the panel no longer holds the shell commands")
    })
    .await
}

/// The site's build highlights the shell commands: `sh` colors only the
/// commands, which are pyle's two.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_shell_tab_s_commands_are_highlighted() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        let commands = page.locator(format!("{DEPLOY_PANEL} > .pyle-token-function"));
        // Reading the tokens does not wait for them, and this does.
        expect(commands.clone())
            .to_have_count(2)
            .await
            .context("the panel holds the two commands as tokens")?;
        let commands = commands
            .all_text_contents()
            .await
            .context("read the panel's commands")?;
        ensure!(
            commands == ["cargo", "pyle"],
            "the panel's commands are {commands:?}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn picking_a_highlighted_tab_builds_its_tokens() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        let keys = page.locator(DEPLOY_KEYS);
        // Reading the tokens does not wait for them, and this does.
        expect(keys.clone())
            .to_have_count(4)
            .await
            .context("the panel holds the step's four keys as tokens")?;
        let keys = keys
            .all_text_contents()
            .await
            .context("read the panel's keys")?;
        ensure!(
            keys == ["uses", "with", "build", "snapshot"],
            "the panel's keys are {keys:?}"
        );
        Ok(())
    })
    .await
}

/// The site's build highlights the workflow step with `pyle-highlight`,
/// and the token rules reach the code inside a tab's panel.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_highlighted_token_is_drawn_in_the_theme_s_syntax_color() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        expect(page.locator(DEPLOY_KEYS).first())
            .to_have_css("color", KEYWORD)
            .await
            .context("the step's first key is in the default theme's keyword color")
    })
    .await
}

/// A handler that showed the second tab whichever one was picked, or a
/// panel that could draw a tab's code only once, would leave the workflow
/// step in place.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn picking_the_first_tab_again_shows_its_code_again() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_first_tab_again(page).await?;
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text("pyle add dist --as 0.15.0")
            .await
            .context("the panel holds the shell commands")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn picking_a_tab_makes_it_the_one_tab_selected() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        // A locator that finds two elements fails, so this is the one.
        expect(page.locator("#deploy [role=tab][aria-selected=true]"))
            .to_have_attribute("data-lang", "GitHub Actions")
            .await
            .context("the only tab selected is the one picked")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_panel_takes_the_name_of_the_tab_picked() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        expect(page.locator(DEPLOY_PANEL))
            .to_have_attribute("aria-label", "GitHub Actions")
            .await
            .context("the panel is named by the tab it shows")
    })
    .await
}

/// Were a pick to put a new button in the tab's place, the focus would fall
/// back to the page, and the next press of Tab would start from its top.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_tab_picked_with_the_keyboard_keeps_the_focus() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        let tab = page.locator(SECOND_TAB);
        tab.focus().await.context("move the focus to the tab")?;
        tab.press("Enter", None)
            .await
            .context("press Enter on it")?;
        expect(tab.clone())
            .to_have_attribute("aria-selected", "true")
            .await
            .context("Enter picks the tab")?;
        expect(tab)
            .to_be_focused()
            .await
            .context("the tab still holds the focus")
    })
    .await
}

/// Two tabs of highlighted HTML are drawn in the same `<pre>`, which would
/// keep how far the reader scrolled the first.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_tab_picked_after_another_was_scrolled_opens_at_the_start_of_its_lines() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        // Narrow enough that a line of each tab is wider than the panel.
        page.set_viewport_size(Viewport {
            width: 320,
            height: 800,
        })
        .await
        .context("narrow the window")?;
        pick_the_second_tab(page).await?;
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text("padamson/pyle/deploy@")
            .await
            .context("the panel holds the workflow step")?;
        page.locator(DEPLOY_PANEL)
            .evaluate::<()>("(panel) => { panel.scrollLeft = 100; }", ())
            .await
            .context("scroll the workflow step")?;
        ensure!(
            panel_scrolled(page).await? > 0.0,
            "the workflow step did not scroll"
        );
        page.locator(THIRD_TAB)
            .click(None)
            .await
            .context("pick the versions.json tab")?;
        expect(page.locator(DEPLOY_PANEL))
            .to_contain_text("\"latest\"")
            .await
            .context("the panel holds the manifest")?;
        let scrolled = panel_scrolled(page).await?;
        ensure!(
            scrolled == 0.0,
            "the manifest opens scrolled {scrolled}px in"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_right_arrow_on_a_tab_picks_the_next() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        page.locator(FIRST_TAB)
            .press("ArrowRight", None)
            .await
            .context("press the right arrow on the first tab")?;
        expect(page.locator(SECOND_TAB))
            .to_have_attribute("aria-selected", "true")
            .await
            .context("the second tab is picked")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_right_arrow_on_a_tab_moves_the_focus_to_the_next() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        page.locator(FIRST_TAB)
            .press("ArrowRight", None)
            .await
            .context("press the right arrow on the first tab")?;
        expect(page.locator(SECOND_TAB))
            .to_be_focused()
            .await
            .context("the second tab holds the focus")
    })
    .await
}

// Each tab but the picked one is skipped, so the next press of Tab goes on
// to the panel.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_picked_tab_is_the_one_stop_for_the_tab_key_in_the_row() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        pick_the_second_tab(page).await?;
        // A locator that finds two elements fails, so this is the one.
        expect(page.locator("#deploy [role=tab][tabindex='0']"))
            .to_have_attribute("data-lang", "GitHub Actions")
            .await
            .context("the picked tab is the row's one stop")
    })
    .await
}

/// Records, each time the page's elements change, whether the bar is in
/// the page while pyle's rules are not. A change the browser could paint
/// between is one this sees.
const WATCH_FOR_AN_UNSTYLED_BAR: &str = r"
    window.__pyleBarUnstyled = false;
    new MutationObserver(() => {
        const styles = document.getElementById('pyle-styles');
        const styled = styles && styles.textContent.includes('.pyle-version-bar');
        if (document.getElementById('version-switcher') && !styled) {
            window.__pyleBarUnstyled = true;
        }
    }).observe(document, { childList: true, subtree: true });
";

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_bar_is_never_in_the_page_without_its_styles() -> Result<()> {
    with_site(
        "/pyle/dev/",
        WATCH_FOR_AN_UNSTYLED_BAR,
        async |page: &Page, _| {
            manifest_read(page).await?;
            let unstyled: bool = page
                .evaluate("window.__pyleBarUnstyled", ())
                .await
                .context("read what the observer saw")?;
            ensure!(!unstyled, "the bar was in the page before pyle's styles");
            Ok(())
        },
    )
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_page_is_the_theme_s_page_color() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        expect(page.locator(".pyle-page"))
            .to_have_css("background-color", PAGE)
            .await
            .context("the page is the default theme's page color")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_browser_s_margin_around_the_page_is_gone() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        expect(page.locator("body"))
            .to_have_css("margin-top", "0px")
            .await
            .context("the body that holds the page has no margin")
    })
    .await
}

/// The browser paints the window with the body's color wherever the page
/// does not reach: past its ends on a scroll, and behind a phone's toolbars.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_window_behind_the_page_is_the_page_s_color() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        expect(page.locator("body"))
            .to_have_css("background-color", PAGE)
            .await
            .context("the body that holds the page has its color")
    })
    .await
}

/// The default theme has a dark palette, so the scrollbars and the menu's
/// list, which the browser draws, are told they may go dark with it.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_browser_s_own_parts_follow_the_system_on_a_page_with_a_dark_palette() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        expect(page.locator("html"))
            .to_have_css("color-scheme", "light dark")
            .await
            .context("the root's scheme is light or dark")
    })
    .await
}

/// Turns the visitor's system to dark, on the page already open.
async fn ask_for_dark(page: &Page) -> Result<()> {
    page.emulate_media(
        EmulateMediaOptions::builder()
            .color_scheme(ColorScheme::Dark)
            .build(),
    )
    .await
    .context("ask for dark")
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_visitor_who_asks_for_dark_gets_the_dark_palette() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        expect(page.locator("#version-switcher"))
            .to_have_css("background-color", SURFACE)
            .await
            .context("the bar starts on the light surface")?;
        ask_for_dark(page).await?;
        expect(page.locator("#version-switcher"))
            .to_have_css("background-color", DARK_SURFACE)
            .await
            .context("the bar moves to the dark surface")?;
        expect(page.locator(".pyle-page"))
            .to_have_css("background-color", DARK_PAGE)
            .await
            .context("the page moves to the dark page color")
    })
    .await
}

/// The drawing reads the theme's variables, so its words stay readable on
/// the dark surface.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_figure_s_words_follow_the_dark_palette() -> Result<()> {
    with_site("/pyle/v0.2.0/", "", async |page: &Page, _| {
        let words = page.locator("#styles figure svg text:text-is('no layer')");
        expect(words.clone())
            .to_have_css("fill", TEXT)
            .await
            .context("the words start in the light palette's text")?;
        ask_for_dark(page).await?;
        expect(words)
            .to_have_css("fill", DARK_TEXT)
            .await
            .context("the words move to the dark palette's text")
    })
    .await
}

/// Where a deploy holds main's roadmap.
fn main_s_roadmap(site: &TempDir) -> std::path::PathBuf {
    site.path().join("dev").join(pyle::roadmap::ROADMAP_FILE)
}

/// The site's oldest release, on `deploy`, which reads main's roadmap.
async fn with_release(deploy: TempDir, body: impl AsyncFnOnce(&Page) -> Result<()>) -> Result<()> {
    with_deploy(deploy, "/pyle/v0.1.0/", "", async |page: &Page, _| {
        body(page).await
    })
    .await
}

/// A deploy whose main has moved on to milestone 9.9.9, so a page that
/// shows it shows main's roadmap and not the one it was built with.
fn deploy_with_main_at_9_9_9() -> Result<TempDir> {
    let site = deploy()?;
    let main = main_s_roadmap(&site);
    let text = std::fs::read_to_string(&main).context("read main's roadmap")?;
    ensure!(
        text.contains("\"milestone\": \"0.1.0\""),
        "main's roadmap names milestone 0.1.0"
    );
    std::fs::write(
        &main,
        text.replace("\"milestone\": \"0.1.0\"", "\"milestone\": \"9.9.9\""),
    )
    .context("move main's milestone")?;
    Ok(site)
}

/// A release build reads main's roadmap from `dev/`, so a visitor to an
/// older release sees what is planned now.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_shows_main_s_roadmap() -> Result<()> {
    with_release(deploy_with_main_at_9_9_9()?, async |page: &Page| {
        expect(page.locator("#roadmap-now h3"))
            .to_have_text("Now · 9.9.9")
            .await
            .context("Now is main's milestone")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_showing_main_s_roadmap_says_so() -> Result<()> {
    with_release(deploy_with_main_at_9_9_9()?, async |page: &Page| {
        expect(page.locator("#roadmap-current"))
            .to_be_visible()
            .await
            .context("the roadmap says it is main's")
    })
    .await
}

/// A deploy with no `dev/roadmap.json` to read (a site whose main is not
/// deployed).
fn deploy_without_main_s_roadmap() -> Result<TempDir> {
    let site = deploy()?;
    std::fs::remove_file(main_s_roadmap(&site)).context("remove main's roadmap from the deploy")?;
    Ok(site)
}

/// A deploy whose `dev/roadmap.json` is not a roadmap (a host's error page
/// served with a 200, say).
fn deploy_with_main_s_roadmap_broken() -> Result<TempDir> {
    let site = deploy()?;
    std::fs::write(main_s_roadmap(&site), "<html></html>").context("break main's roadmap")?;
    Ok(site)
}

/// The roadmap a release was built with.
async fn shows_the_build_s_own_roadmap(page: &Page) -> Result<()> {
    expect(page.locator("#roadmap-now h3"))
        .to_have_text("Now · 0.1.0")
        .await
        .context("Now is the build's own milestone")
}

/// No words saying the roadmap is main's, once a roadmap is drawn: a
/// release draws none until its fetch settles, and a count of none before
/// then would prove nothing.
async fn does_not_call_it_main_s(page: &Page) -> Result<()> {
    expect(page.locator("#roadmap .pyle-roadmap-column"))
        .to_have_count(3)
        .await
        .context("the roadmap is drawn")?;
    expect(page.locator("#roadmap-current"))
        .to_have_count(0)
        .await
        .context("the roadmap does not say it is main's")
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_that_cannot_read_main_s_roadmap_shows_its_own() -> Result<()> {
    with_release(
        deploy_without_main_s_roadmap()?,
        shows_the_build_s_own_roadmap,
    )
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_that_cannot_read_main_s_roadmap_does_not_call_its_own_main_s() -> Result<()> {
    with_release(deploy_without_main_s_roadmap()?, does_not_call_it_main_s).await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_whose_main_roadmap_is_not_a_roadmap_shows_its_own() -> Result<()> {
    with_release(
        deploy_with_main_s_roadmap_broken()?,
        shows_the_build_s_own_roadmap,
    )
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_release_whose_main_roadmap_is_not_a_roadmap_does_not_call_its_own_main_s() -> Result<()>
{
    with_release(
        deploy_with_main_s_roadmap_broken()?,
        does_not_call_it_main_s,
    )
    .await
}

/// Where the build in `folder` holds its receipts, the files the walk below
/// left.
fn receipts_of(folder: &str) -> PathBuf {
    common::target_dir()
        .join("site")
        .join(folder)
        .join("receipts")
}

/// The snapshots the walk's site holds. Its screenshots go on pyle's page,
/// so there is no 0.2.0, which pyle has not released.
const WALKED: [(&str, &str); 2] = [("v0.1.0", "0.1.0"), ("dev", "dev")];

/// The walk's receipts: what the page showed at each step, then the trace,
/// the requests, and the accessibility tree of main's page.
const RECEIPTS: [&str; 8] = [
    "steps/01.png",
    "steps/02.png",
    "steps/03.png",
    "steps/04.png",
    "steps/05.png",
    "trace.zip",
    "run.har",
    "aria-snapshot.txt",
];

/// The walk's window: about the shape of a step panel's image, and narrow
/// enough that the bar's words can be read once the panel shrinks it.
const WALK_WINDOW: Viewport = Viewport {
    width: 720,
    height: 405,
};

/// Writes a screenshot to `file` with the page's animations finished: of
/// the window, or of the element `of` finds.
async fn shoot(page: &Page, file: &Path, of: Option<&str>) -> Result<()> {
    let options = ScreenshotOptions::builder()
        .animations(Animations::Disabled)
        .build();
    let image = match of {
        Some(selector) => page.locator(selector).screenshot(options).await,
        None => page.screenshot(options).await,
    }
    .with_context(|| format!("take {}", file.display()))?;
    // Renamed into place, since the page being walked may be reading it.
    let part = file.with_extension("part");
    fs::write(&part, image).with_context(|| format!("write {}", part.display()))?;
    fs::rename(&part, file).with_context(|| format!("write {}", file.display()))
}

/// Runs `body` on a new page of `browser`, recorded: its trace and its
/// requests go into `receipts`, whether or not `body` passed.
async fn recorded(
    browser: &Browser,
    receipts: &Path,
    body: impl AsyncFnOnce(&Page) -> Result<()>,
) -> Result<()> {
    let file = |name: &str| receipts.join(name).to_string_lossy().into_owned();
    let context = browser.new_context().await.context("new context")?;
    let tracing = context.tracing().await.context("the context's tracing")?;
    tracing
        .start(
            TracingStartOptions::default()
                .name("pyle's landing page")
                .screenshots(true)
                .snapshots(true),
        )
        .await
        .context("start the trace")?;
    // Without the bodies, which would hold the site's wasm once per build
    // opened.
    tracing
        .start_har(
            file("run.har"),
            StartHarOptions::default().content(HarContent::Omit),
        )
        .await
        .context("start the HAR")?;
    let result = async {
        let page = context.new_page().await.context("new page")?;
        body(&page).await
    }
    .await;
    let har = tracing.stop_har().await.context("write the HAR");
    let trace = tracing
        .stop(TracingStopOptions::default().path(file("trace.zip")))
        .await
        .context("write the trace");
    result.and(har).and(trace)
}

/// The addresses in the HAR at `file` whose request failed: refused by the
/// server, or never answered (a status of -1 or 0).
fn failed_requests(file: &Path) -> Result<Vec<String>> {
    let har: serde_json::Value = serde_json::from_slice(&fs::read(file).context("read the HAR")?)
        .context("parse the HAR")?;
    let entries = har["log"]["entries"]
        .as_array()
        .context("the HAR lists its requests")?;
    ensure!(!entries.is_empty(), "the HAR holds no request");
    Ok(entries
        .iter()
        .filter(|entry| !matches!(entry["response"]["status"].as_i64(), Some(200..400)))
        .map(|entry| entry["request"]["url"].to_string())
        .collect())
}

/// Puts the receipts in every build `scripts/site.sh` made. The other
/// tests may be copying those builds, so each file is copied beside
/// `receipts` first and renamed into place, whole or not there at all.
fn publish(receipts: &Path) -> Result<()> {
    let staged = receipts.join("staged");
    for (folder, _) in SNAPSHOTS {
        for receipt in RECEIPTS {
            let to = receipts_of(folder).join(receipt);
            let within = to.parent().context("a receipt is in a folder")?;
            fs::create_dir_all(within).with_context(|| format!("create {}", within.display()))?;
            fs::copy(receipts.join(receipt), &staged).with_context(|| format!("copy {receipt}"))?;
            fs::rename(&staged, &to).with_context(|| format!("write {}", to.display()))?;
        }
    }
    Ok(())
}

/// One visit to main's page: how to install pyle and deploy with it, what
/// the roadmap proves, the dark palette, and the newest release. The walk
/// leaves the receipts that a deployed page shows, so it is one test of
/// several steps. The page shows its code: the site's build cuts each step
/// from its `// Step:` line to the `shoot` that takes its picture
/// (`crates/site/src/walk.rs`). The first and last screenshots show the bar, not the
/// install line checked there, whose end the walk's window would cut off.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn a_visitor_s_walk_leaves_its_receipts_in_every_build() -> Result<()> {
    let head = head()?;
    let site = deploy_of(&WALKED)?;
    let folder = TempDir::new_in(common::target_dir()).context("create the receipts folder")?;
    let receipts = folder.path();
    let steps = receipts.join("steps");
    fs::create_dir(&steps).context("create the steps folder")?;
    // Each page shows this walk's receipts, not an earlier walk's or, in a
    // fresh build, none, which would put a 404 in the HAR.
    let mut app = Router::new().nest_service(PREFIX, ServeDir::new(site.path()));
    for (walked, _) in WALKED {
        let shown = format!("{PREFIX}/{walked}/receipts");
        app = app.nest_service(&shown, ServeDir::new(receipts));
    }
    let origin = common::serve(app).await?;

    // The page asks for its first picture as it opens, so that one is taken
    // once before the recording, on a visit that has none to show.
    common::with_page("", async |page: &Page| {
        page.set_viewport_size(WALK_WINDOW).await?;
        page.goto(&format!("{origin}/pyle/dev/"), None).await?;
        expect(page.locator("#version-switcher"))
            .to_be_visible()
            .await?;
        shoot(page, &steps.join("01.png"), None).await
    })
    .await
    .context("take the first picture")?;

    let walked = common::with_browser(async |browser: &Browser| {
        recorded(browser, receipts, async |page: &Page| {
            page.set_viewport_size(WALK_WINDOW).await?;

            // Step: Open main's page
            page.goto(&format!("{origin}/pyle/dev/"), None).await?;
            expect(page.locator(".pyle-version-notice"))
                .to_contain_text(DEFAULT_DEV_NOTICE)
                .await?;
            // Its link comes with the manifest.
            expect(page.locator("#version-switcher a"))
                .to_have_attribute("href", "/pyle/v0.1.0/")
                .await?;
            expect(page.locator("#install pre"))
                .to_contain_text(&format!("rev = \"{head}\""))
                .await?;
            shoot(page, &steps.join("01.png"), None).await?;
            let tree = page.aria_snapshot(None).await.context("read the tree")?;
            fs::write(receipts.join("aria-snapshot.txt"), tree).context("write the tree")?;

            // Step: Pick the deploy step
            page.locator("#deploy [data-lang='GitHub Actions']")
                .click(None)
                .await?;
            expect(page.locator("#deploy [role=tabpanel]"))
                .to_contain_text(&format!("padamson/pyle/deploy@{head}"))
                .await?;
            shoot(page, &steps.join("02.png"), Some("#deploy")).await?;

            // Step: Read what proves a roadmap item
            page.locator("#roadmap [data-criteria-button]")
                .first()
                .click(None)
                .await?;
            let criteria = page.locator("#roadmap [role=dialog]:popover-open");
            expect(criteria.locator(".pyle-roadmap-test").first())
                .to_contain_text(".rs::")
                .await?;
            shoot(page, &steps.join("03.png"), None).await?;

            // Step: Ask for dark
            criteria
                .locator("[aria-label='Close criteria']")
                .click(None)
                .await?;
            ask_for_dark(page).await?;
            expect(page.locator(".pyle-page"))
                .to_have_css("background-color", DARK_PAGE)
                .await?;
            expect(criteria).to_have_count(0).await?;
            shoot(page, &steps.join("04.png"), None).await?;

            // Step: Go to the newest release
            page.locator("#version-switcher a").click(None).await?;
            expect_page(page)
                .to_have_url(&format!("{origin}/pyle/v0.1.0/"))
                .await?;
            expect(page.locator("#version-select"))
                .to_have_value("0.1.0")
                .await?;
            expect(page.locator("#install pre"))
                .to_contain_text("tag = \"v0.1.0\"")
                .await?;
            shoot(page, &steps.join("05.png"), None).await?;

            // The page's last requests, which the HAR would hold unanswered
            // were the recording to stop now: the manifest, main's roadmap,
            // and the walkthrough's first picture.
            // The bar lists this release and main's build with no manifest,
            // so the browser's own record says when that has been read.
            page.wait_for_function(
                "() => performance.getEntriesByType('resource')
                    .some((entry) => entry.name.endsWith('/versions.json'))",
                None,
            )
            .await
            .context("the manifest is read")?;
            expect(page.locator("#roadmap-current"))
                .to_be_visible()
                .await?;
            let picture = page.locator("#walkthrough img").first();
            picture.scroll_into_view_if_needed().await?;
            picture
                .evaluate::<()>("(picture) => picture.decode()", ())
                .await
                .context("the first picture loads")
        })
        .await?;
        let failed = failed_requests(&receipts.join("run.har"))?;
        ensure!(
            failed.is_empty(),
            "the HAR holds failed requests: {failed:?}"
        );
        Ok(())
    })
    .await;
    if walked.is_err() {
        let kept = folder.keep();
        return walked.with_context(|| format!("the walk's trace is in {}", kept.display()));
    }
    publish(receipts)?;

    for (folder, _) in SNAPSHOTS {
        for receipt in RECEIPTS {
            let file = receipts_of(folder).join(receipt);
            let size = fs::metadata(&file)
                .with_context(|| format!("{} was not left", file.display()))?
                .len();
            ensure!(size > 0, "{} is empty", file.display());
        }
    }
    Ok(())
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_hero_shows_pyle_s_lockup() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(page.locator("#hero-brand"))
            .to_be_visible()
            .await
            .context("the hero draws the lockup")?;
        expect(page.locator("#hero-brand"))
            .to_contain_text("pyle")
            .await
            .context("the lockup names pyle")?;
        // The wordmark falls back to the system's font when the site's
        // build leaves the brand's stylesheet or its font behind.
        let loaded: Vec<String> = page
            .evaluate(
                "document.fonts.ready.then(() => [...document.fonts]\
                 .filter((face) => face.status === 'loaded')\
                 .map((face) => face.family.replaceAll('\"', '')))",
                (),
            )
            .await
            .context("list the faces loaded")?;
        ensure!(
            loaded == ["Commissioner"],
            "the faces loaded are {loaded:?}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_page_s_icon_is_served_with_it() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        let kind: String = page
            .evaluate(
                "fetch(document.querySelector('link[rel=icon]').href)\
                 .then((icon) => `${icon.status} ${icon.headers.get('content-type')}`)",
                (),
            )
            .await
            .context("fetch the icon the page names")?;
        ensure!(kind == "200 image/svg+xml", "the icon came as {kind:?}");
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_example_s_hero_tab_shows_the_code_of_this_page_s_hero() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        let title = page.locator("#hero h1").inner_text().await?;
        page.locator("#example [data-lang='Hero']")
            .click(None)
            .await?;
        expect(page.locator("#example [role=tabpanel]"))
            .to_contain_text(&format!("<Hero title=\"{title}\""))
            .await
            .context("the panel opens on the hero's element")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_example_s_code_is_highlighted() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(
            page.locator("#example [role=tabpanel] [class^='pyle-token-']")
                .first(),
        )
        .to_be_visible()
        .await
        .context("the first tab's code holds a token")
    })
    .await
}

/// The page holds no receipt the walk does not leave, and misses none. The
/// addresses have no leading slash, so each version shows its own.
#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_page_shows_every_receipt_the_walk_leaves() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        let shown: Vec<String> = page
            .evaluate(
                "[...document.querySelectorAll('#walkthrough img, #receipts a[download]')]
                    .map((e) => e.getAttribute('src') ?? e.getAttribute('href'))",
                (),
            )
            .await
            .context("read the page's receipts")?;
        let left = RECEIPTS.map(|receipt| format!("receipts/{receipt}"));
        ensure!(shown == left, "the page shows {shown:?}");
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_walkthrough_links_to_its_first_step_in_this_file() -> Result<()> {
    let first = include_str!("site.rs")
        .lines()
        .position(|line| line.trim_start().starts_with("// Step: "))
        .context("the walk has a step")?;
    let file = format!(
        "https://github.com/padamson/pyle/blob/{}/crates/pyle-e2e/tests/site.rs#L{}",
        head()?,
        first + 1
    );
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(page.locator("#walkthrough .pyle-prose a").first())
            .to_have_attribute("href", &file)
            .await
            .context("the walkthrough's words link to the test")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built site and Chromium; run with --run-ignored all after ./scripts/site.sh"]
async fn the_walkthrough_s_code_is_highlighted() -> Result<()> {
    with_site("/pyle/dev/", "", async |page: &Page, _| {
        expect(
            page.locator("#walkthrough .pyle-step pre > .pyle-token-function")
                .first(),
        )
        .to_have_text("goto")
        .await
        .context("the first call of the first step is a token")
    })
    .await
}
