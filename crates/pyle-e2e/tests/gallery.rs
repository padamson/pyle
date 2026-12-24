//! The theoria gallery built from pyle's stories, in Chromium: that every
//! story renders with pyle's styles, that the code it highlights is what a
//! site's build would hand over, that a story stubs the navigation a site
//! would do, that a pick between a plain code tab and a highlighted one
//! builds or clears the tokens, that a step panel shows the step picked, and what an edit in a playground redraws. A site sets its
//! theme once, so only a playground changes it on an open page, and only
//! the gallery shows it.
//!
//! Every test needs the built gallery and Chromium, so each is `#[ignore]`d
//! and fails, naming the build command, when run without the gallery.
//! Install the browser once, build the gallery, then run:
//!   cargo run --manifest-path crates/pyle-e2e/Cargo.toml --example install-browsers
//!   cargo theoria build
//!   cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --config-file .config/nextest.toml --run-ignored all

mod common;

use std::time::Duration;

use anyhow::{Context, Result, ensure};
use axum::Router;
use playwright_rs::protocol::{Locator, Page};
use playwright_rs::{expect, expect_page};
use pyle::icons::TICK;
use tower_http::services::ServeDir;

/// How long the gallery may take to mount. The browser compiles its wasm
/// first, some 50 MB in the debug build `cargo theoria build` makes, and a
/// test for each core does so at once: 4 seconds on a 14-core laptop, too
/// near the 5 an assertion waits by default.
const MOUNT: Duration = Duration::from_secs(30);

/// Runs `body` on a page showing the gallery, which `body` is given the
/// origin of. Fails when the gallery is not built.
async fn with_gallery(body: impl AsyncFnOnce(&Page, &str) -> Result<()>) -> Result<()> {
    let gallery = common::target_dir().join("theoria/gallery/pyle/dist");
    ensure!(
        gallery.join("index.html").exists(),
        "{} not built; run cargo theoria build",
        gallery.display()
    );
    let origin = common::serve(Router::new().fallback_service(ServeDir::new(&gallery))).await?;
    common::with_page("", async |page: &Page| {
        page.goto(&origin, None).await.context("open the gallery")?;
        // `goto` returns at `load`, which does not wait for the gallery to
        // mount, and a count of the sidebar's entries does not retry.
        expect(page.locator(".theoria-nav a").first())
            .with_timeout(MOUNT)
            .to_be_visible()
            .await
            .context("the gallery mounts its sidebar")?;
        body(page, &origin).await
    })
    .await
}

/// Opens the story named `name`, its full name with every `/`, from its
/// sidebar entry, and waits for the sidebar to mark it, so that what a test
/// reads next is that story. Returns the story's link, which the gallery
/// keeps in the address bar while the story is shown. The only place a test
/// opens a story by name.
async fn show(page: &Page, origin: &str, name: &str) -> Result<String> {
    // The link as the gallery writes it, form-encoded but with each `/`
    // left as it is, so it picks out the one entry whose `href` it is.
    let encoded: String = form_urlencoded::byte_serialize(name.as_bytes()).collect();
    let query = format!("?story={}", encoded.replace("%2F", "/"));
    page.locator(format!(r#".theoria-nav a[href="{query}"]"#))
        .click(None)
        .await
        .with_context(|| format!("open the story {name:?}"))?;
    expect(page.locator(".theoria-nav [aria-current=page]"))
        .to_have_attribute("href", &query)
        .await
        .with_context(|| format!("the sidebar marks the story {name:?}"))?;
    Ok(format!("{origin}/{query}"))
}

/// The text box of the playground's control at `path`: the accessible names
/// of the groups it sits in and then its own, so that a field two groups
/// share (each palette's `accent`) is found once. A control's name is its
/// label where it has one (a tab's `label`), and its arg's name otherwise.
fn control(page: &Page, path: &[&str]) -> Locator {
    let (name, groups) = path.split_last().expect("a control's name");
    let scope: String = groups
        .iter()
        .map(|group| format!(r#" [role=group][aria-label="{group}"]"#))
        .collect();
    page.locator(format!(
        r#".theoria-controls{scope} input[type=text][aria-label="{name}"]"#
    ))
}

/// Clicks the button named `name` in the playground's controls, such as
/// "Remove tabs[1]" or "Add to tabs".
async fn click_the_control(page: &Page, name: &str) -> Result<()> {
    page.locator(format!(r#".theoria-controls [aria-label="{name}"]"#))
        .click(None)
        .await
        .with_context(|| format!("click {name}"))
}

/// Waits for the next frame and the task after it, so that a change the
/// last edit set off for later has been made.
async fn after_the_next_frame(page: &Page) -> Result<()> {
    page.evaluate::<()>(
        "new Promise((done) => requestAnimationFrame(() => setTimeout(done)))",
        (),
    )
    .await
    .context("wait for the next frame")
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn every_story_carries_pyle_s_styles_once() -> Result<()> {
    with_gallery(async |page: &Page, _| {
        let entries = page
            .locator(".theoria-nav a")
            .all()
            .await
            .context("list the stories")?;
        ensure!(!entries.is_empty(), "the gallery lists no stories");
        for (index, entry) in entries.iter().enumerate() {
            let name = entry.inner_text().await.context("read a story's name")?;
            entry
                .click(None)
                .await
                .with_context(|| format!("select story {index}, {name:?}"))?;
            expect(entry.clone())
                .to_have_attribute("aria-current", "page")
                .await
                .with_context(|| format!("the sidebar marks story {index}, {name:?}"))?;
            expect(page.locator(".theoria-stage #pyle-styles"))
                .to_have_count(1)
                .await
                .with_context(|| format!("story {index}, {name:?}, carries pyle's styles"))?;
        }
        Ok(())
    })
    .await
}

/// An element's markup without the comments Leptos leaves in it as markers.
const WITHOUT_COMMENTS: &str = "(element) => {
    const copy = element.cloneNode(true);
    const walker = document.createTreeWalker(copy, NodeFilter.SHOW_COMMENT);
    const comments = [];
    while (walker.nextNode()) comments.push(walker.currentNode);
    comments.forEach((comment) => comment.remove());
    return copy.innerHTML;
}";

/// The Rust the story "Code block/Highlighted, with a caption" shows: a
/// copy of `SAMPLE_RUST` in `code_block.stories.rs`, which only the
/// `stories` feature compiles.
const SAMPLE_RUST: &str = "// The page, mounted on the body.\nstruct Page;\n\n\
     fn main() {\n    let title = \"pyle\";\n    \
     leptos::mount::mount_to_body(move || title.len() + 1);\n}";

/// [`SAMPLE_RUST`] as a site's build hands it over, then a newline.
/// `the_browser_tests_expect_the_sample_as_a_site_s_build_hands_it_over`,
/// in `code_block.stories.rs`, holds it to `pyle-highlight` on every OS.
const SAMPLE_HTML: &str = include_str!("../../pyle/src/components/code_block.sample.html");

// The gallery runs `pyle-highlight` in the browser in place of a site's
// build, so what it draws must be what the build would hand over.
#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn code_the_gallery_highlights_is_what_a_site_s_build_would_hand_over() -> Result<()> {
    with_gallery(async |page: &Page, origin| {
        show(page, origin, "Code block/Highlighted, with a caption").await?;
        let code = page.locator(".theoria-stage pre.pyle-code");
        let source = code
            .text_content()
            .await
            .context("read the code")?
            .context("the code block has text")?;
        assert_eq!(
            source, SAMPLE_RUST,
            "the gallery drew every line of the sample"
        );
        // The browser writes the markup back out escaping only `&`, `<`,
        // and `>` in text, as `pyle-highlight` escapes it, and a no-break
        // space as `&nbsp;`, which `pyle-highlight` leaves as it is and the
        // sample has none of.
        let drawn: String = code
            .evaluate(WITHOUT_COMMENTS, ())
            .await
            .context("read the code's markup")?;
        assert_eq!(format!("{drawn}\n"), SAMPLE_HTML);
        Ok(())
    })
    .await
}

/// Opens `name` and picks 0.15.0 in its bar's menu, which on a site would
/// open that release's page. Returns the story's link.
async fn pick_the_newest_release_in(page: &Page, origin: &str, name: &str) -> Result<String> {
    let link = show(page, origin, name).await?;
    page.locator("#version-select")
        .select_option("0.15.0", None)
        .await
        .context("pick 0.15.0")?;
    Ok(link)
}

/// Opens the page story and follows its bar's link to the newest release,
/// an address the gallery does not serve. Returns the story's link.
async fn follow_the_notice_s_link_in_the_page_story(page: &Page, origin: &str) -> Result<String> {
    let link = show(page, origin, "Landing page/A page from pyle's sections").await?;
    page.locator("#version-switcher a")
        .click(None)
        .await
        .context("follow the link to the newest release")?;
    Ok(link)
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_release_picked_in_a_story_s_bar_is_where_the_story_says_a_visitor_would_land()
-> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        pick_the_newest_release_in(page, origin, "Version bar/On an older release").await?;
        expect(page.locator(".story-lands"))
            .to_contain_text("/my-site/v0.15.0/")
            .await
            .context("the story says where the visitor would land")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_release_picked_in_a_story_s_bar_leaves_the_browser_in_the_gallery() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        let link =
            pick_the_newest_release_in(page, origin, "Version bar/On an older release").await?;
        expect(page.locator(".story-lands"))
            .to_be_visible()
            .await
            .context("the pick is reported")?;
        expect_page(page)
            .to_have_url(&link)
            .await
            .context("the browser stays in the gallery")
    })
    .await
}

/// A bar that hands the pick to `on_select` opens no page, so the build
/// being viewed is still the story's.
#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_release_picked_in_a_story_s_bar_leaves_its_menu_on_the_story_s_build() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        pick_the_newest_release_in(page, origin, "Version bar/On an older release").await?;
        expect(page.locator(".story-lands"))
            .to_be_visible()
            .await
            .context("the pick is reported")?;
        expect(page.locator("#version-select"))
            .to_have_value("0.13.0")
            .await
            .context("the menu shows the build the story views")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn the_notice_s_link_in_the_page_story_is_where_the_story_says_a_visitor_would_land()
-> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        follow_the_notice_s_link_in_the_page_story(page, origin).await?;
        expect(page.locator(".story-lands"))
            .to_contain_text("/my-site/v0.15.0/")
            .await
            .context("the story says where the visitor would land")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn following_the_notice_s_link_in_the_page_story_stays_in_the_gallery() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        let link = follow_the_notice_s_link_in_the_page_story(page, origin).await?;
        expect(page.locator(".story-lands"))
            .to_be_visible()
            .await
            .context("the click is reported")?;
        expect_page(page)
            .to_have_url(&link)
            .await
            .context("the browser stays in the gallery")
    })
    .await
}

/// Clicks the first receipt's link in the story named `name`, and fails
/// unless the story stopped the click, which would save a file the gallery
/// does not have. The listener is added after the story's, so it runs last.
async fn a_receipt_s_click_is_stopped_in(name: &str) -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, name).await?;
        page.evaluate_expression(
            "window.addEventListener('click', (click) => {
                window.__stopped = click.defaultPrevented;
            })",
        )
        .await
        .context("listen for the click")?;
        page.locator(".pyle-card-foot a[download]")
            .first()
            .click(None)
            .await
            .context("click the receipt's link")?;
        let stopped: Option<bool> = page
            .evaluate("window.__stopped ?? null", ())
            .await
            .context("read whether the click was stopped")?;
        ensure!(
            stopped == Some(true),
            "the click in {name} was stopped: {stopped:?}"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_receipt_clicked_in_a_story_saves_nothing() -> Result<()> {
    a_receipt_s_click_is_stopped_in("Callout/With receipts").await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_receipt_clicked_in_the_callout_s_playground_saves_nothing() -> Result<()> {
    a_receipt_s_click_is_stopped_in("Callout/Playground").await
}

/// Records, in `window.__redrawn`, each element of the stage whose children
/// or text change, other than the stylesheet.
const WATCH_FOR_A_REDRAW: &str = r"
    window.__redrawn = [];
    new MutationObserver((records) => {
        for (const record of records) {
            const node = record.target.nodeType === Node.ELEMENT_NODE
                ? record.target
                : record.target.parentElement;
            if (!node) {
                window.__redrawn.push('text taken out of the page');
            } else if (!node.closest('#pyle-styles')) {
                window.__redrawn.push(node.outerHTML.slice(0, 120));
            }
        }
    }).observe(document.querySelector('.theoria-stage'), {
        childList: true,
        characterData: true,
        subtree: true,
    });
";

/// Fails if, by the next frame, anything in the stage has changed since
/// `WATCH_FOR_A_REDRAW` began watching, other than the stylesheet.
async fn nothing_was_redrawn(page: &Page) -> Result<()> {
    after_the_next_frame(page).await?;
    let redrawn: Vec<String> = page
        .evaluate("window.__redrawn", ())
        .await
        .context("read what the observer saw")?;
    ensure!(redrawn.is_empty(), "the edit redrew {redrawn:#?}");
    Ok(())
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn an_edit_to_the_theme_writes_the_stylesheet_again_and_redraws_nothing_else() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, "Theme/Playground").await?;
        page.evaluate_expression(WATCH_FOR_A_REDRAW)
            .await
            .context("watch the stage")?;
        control(page, &["palette", "accent"])
            .fill("#ff0000", None)
            .await
            .context("make the accent red")?;
        // Playwright's text match reads a <style> as empty; its innerText,
        // since it is never rendered, is its text.
        expect(page.locator(".theoria-stage #pyle-styles"))
            .use_inner_text(true)
            .to_contain_text("#ff0000")
            .await
            .context("the stylesheet is written again with the new accent")?;
        nothing_was_redrawn(page).await
    })
    .await
}

/// The tab the code tabs' stage shows as picked.
const PICKED_TAB: &str = ".theoria-stage [role=tab][aria-selected=true]";

/// Opens the code tabs' playground and picks its second and last tab,
/// Shell, in the stage.
async fn pick_shell_in_the_code_tabs_playground(page: &Page, origin: &str) -> Result<()> {
    show(page, origin, "Code tabs/Playground").await?;
    page.locator(".theoria-stage [role=tab][data-lang=Shell]")
        .click(None)
        .await
        .context("pick the Shell tab")
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_tab_picked_in_the_code_tabs_playground_stays_shown_while_its_label_is_edited()
-> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        pick_shell_in_the_code_tabs_playground(page, origin).await?;
        control(page, &["tabs[1]", "label"])
            .fill("Terminal", None)
            .await
            .context("rename the Shell tab")?;
        expect(page.locator(PICKED_TAB))
            .to_have_text("Terminal")
            .await
            .context("the renamed tab is still the one shown")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn the_picked_tab_taken_out_of_the_code_tabs_playground_leaves_the_last_one_shown()
-> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        pick_shell_in_the_code_tabs_playground(page, origin).await?;
        click_the_control(page, "Remove tabs[1]").await?;
        expect(page.locator(PICKED_TAB))
            .to_have_text("main.rs")
            .await
            .context("main.rs, the last tab left, is shown")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_tab_added_where_the_picked_one_was_taken_out_is_not_shown() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        pick_shell_in_the_code_tabs_playground(page, origin).await?;
        click_the_control(page, "Remove tabs[1]").await?;
        click_the_control(page, "Add to tabs").await?;
        // Read once the new tab is drawn, so the pick read is the one after it.
        expect(page.locator(".theoria-stage [role=tab]"))
            .to_have_count(2)
            .await
            .context("the new tab is drawn")?;
        expect(page.locator(PICKED_TAB))
            .to_have_text("main.rs")
            .await
            .context("main.rs is still the one shown")
    })
    .await
}

/// The code tabs' panel on the stage.
const TABS_PANEL: &str = ".theoria-stage [role=tabpanel]";

/// Picks the tab labelled `label` on the stage.
async fn pick_the_tab(page: &Page, label: &str) -> Result<()> {
    page.locator(format!(".theoria-stage [role=tab][data-lang='{label}']"))
        .click(None)
        .await
        .with_context(|| format!("pick the {label} tab"))
}

// "Code tabs/Three tabs" opens on its highlighted main.rs, the sample Rust,
// beside plain Cargo.toml and Shell tabs. pyle's own page has no plain tab
// to hold these two on.
#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn picking_a_highlighted_tab_after_a_plain_one_builds_its_tokens() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, "Code tabs/Three tabs").await?;
        pick_the_tab(page, "Cargo.toml").await?;
        expect(page.locator(TABS_PANEL))
            .to_contain_text("[dependencies]")
            .await
            .context("the panel holds the plain Cargo.toml")?;
        pick_the_tab(page, "main.rs").await?;
        expect(page.locator(TABS_PANEL))
            .to_contain_text("struct Page;")
            .await
            .context("the panel holds the sample Rust again")?;
        let drawn: String = page
            .locator(TABS_PANEL)
            .evaluate(WITHOUT_COMMENTS, ())
            .await
            .context("read the panel's markup")?;
        assert_eq!(format!("{drawn}\n"), SAMPLE_HTML);
        Ok(())
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn picking_a_plain_tab_after_a_highlighted_one_leaves_no_token_behind() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, "Code tabs/Three tabs").await?;
        expect(
            page.locator(format!("{TABS_PANEL} .pyle-token-keyword"))
                .first(),
        )
        .to_be_visible()
        .await
        .context("the panel opens on the highlighted main.rs")?;
        pick_the_tab(page, "Shell").await?;
        expect(page.locator(TABS_PANEL))
            .to_have_text("cargo run")
            .await
            .context("the panel holds the plain Shell")?;
        expect(page.locator(format!("{TABS_PANEL} *")))
            .to_have_count(0)
            .await
            .context("the panel holds text and no element")
    })
    .await
}

/// The story of a step panel of three steps.
const WALKTHROUGH: &str = "Step panel/A walkthrough";

/// Fails unless the step labelled `label` is the one step on the stage a
/// reader can see, and the one its button marks as current.
async fn the_step_shown_is(page: &Page, label: &str) -> Result<()> {
    let shown = page.locator(".theoria-stage .pyle-step:visible");
    expect(shown.clone())
        .to_have_count(1)
        .await
        .with_context(|| format!("one step is shown, {label:?}"))?;
    expect(shown)
        .to_have_attribute("aria-label", label)
        .await
        .with_context(|| format!("the step shown is {label:?}"))?;
    expect(page.locator(".theoria-stage [aria-current=step]"))
        .to_contain_text(label)
        .await
        .with_context(|| format!("the button marked current is {label:?}"))
}

/// Clicks the button on the stage whose words hold `words`.
async fn click_the_button(page: &Page, words: &str) -> Result<()> {
    page.locator(format!(".theoria-stage button:has-text('{words}')"))
        .click(None)
        .await
        .with_context(|| format!("click {words}"))
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_step_picked_in_the_list_is_the_only_one_shown() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, WALKTHROUGH).await?;
        click_the_button(page, "3. Read the notice").await?;
        the_step_shown_is(page, "Read the notice").await
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn next_shows_the_step_after_and_previous_the_one_before() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, WALKTHROUGH).await?;
        click_the_button(page, "Next").await?;
        the_step_shown_is(page, "Pick an older version").await?;
        click_the_button(page, "Previous").await?;
        the_step_shown_is(page, "Wait for the page").await
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn the_step_shown_is_counted_as_it_changes() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, WALKTHROUGH).await?;
        click_the_button(page, "Next").await?;
        expect(page.locator(".theoria-stage [role=status]"))
            .to_have_text("Step 2 of 3")
            .await
            .context("the count is of the step shown")
    })
    .await
}

// `disabled` on the button would drop the focus as the last step is
// reached, and the keyboard's place in the page with it.
#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn next_keeps_the_keyboard_s_focus_on_the_last_step_and_goes_no_further() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, WALKTHROUGH).await?;
        let next = page.locator(".theoria-stage button:has-text('Next')");
        next.focus().await.context("focus Next")?;
        for _ in 0..3 {
            page.keyboard()
                .press("Enter", None)
                .await
                .context("press Enter")?;
        }
        the_step_shown_is(page, "Read the notice").await?;
        expect(next.clone())
            .to_have_attribute("aria-disabled", "true")
            .await
            .context("Next is off")?;
        expect(next)
            .to_be_focused()
            .await
            .context("Next has the focus")
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_step_picked_in_the_playground_stays_shown_while_its_label_is_edited() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, "Step panel/Playground").await?;
        click_the_button(page, "2. Pick an older version").await?;
        control(page, &["steps[1]", "label"])
            .fill("Open the menu", None)
            .await
            .context("rename the second step")?;
        the_step_shown_is(page, "Open the menu").await
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn a_step_added_where_the_picked_one_was_taken_out_is_not_shown() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, "Step panel/Playground").await?;
        click_the_button(page, "2. Pick an older version").await?;
        click_the_control(page, "Remove steps[1]").await?;
        the_step_shown_is(page, "Wait for the page").await?;
        click_the_control(page, "Add to steps").await?;
        // Read once the new step is drawn, so the step read is the one after it.
        expect(page.locator(".theoria-stage .pyle-step"))
            .to_have_count(2)
            .await
            .context("the new step is drawn")?;
        the_step_shown_is(page, "Wait for the page").await
    })
    .await
}

#[tokio::test]
#[ignore = "needs the built gallery and Chromium; run with --run-ignored all after cargo theoria build"]
async fn an_edit_to_the_icon_s_path_changes_its_path_data_and_redraws_nothing() -> Result<()> {
    with_gallery(async |page: &Page, origin: &str| {
        show(page, origin, "Icon/Playground").await?;
        page.evaluate_expression(WATCH_FOR_A_REDRAW)
            .await
            .context("watch the stage")?;
        control(page, &["path"])
            .fill(TICK, None)
            .await
            .context("give the icon the tick's path")?;
        expect(page.locator(".theoria-stage .pyle-icon path"))
            .to_have_attribute("d", TICK)
            .await
            .context("the icon draws the tick")?;
        nothing_was_redrawn(page).await
    })
    .await
}
