//! What every browser test needs: a server for a folder, and a page in a
//! Chromium that is closed whether or not the test passed.

#![allow(dead_code, reason = "each test binary uses some of these")]

use std::path::PathBuf;

use anyhow::{Context, Result};
use axum::Router;
use playwright_rs::protocol::{Browser, Page, Playwright};
use playwright_rs::{LaunchOptions, expect};
use tempfile::TempDir;
use tower_http::services::ServeDir;

/// The repository's `target/`, where the gallery and the site are built.
pub fn target_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target")
}

/// Serves `app` on a free port of 127.0.0.1 for as long as the test runs,
/// and returns its origin.
pub async fn serve(app: Router) -> Result<String> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .context("bind the server")?;
    let origin = format!("http://{}", listener.local_addr().context("local addr")?);
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    Ok(origin)
}

/// Where pyle's landing page is served, as `crates/site` says.
pub const PREFIX: &str = "/pyle";

/// What shows or links to each of the walk's receipts on that page.
pub const RECEIPT_LINKS: &str = "#walkthrough img, #receipts a[download]";

/// `site`, a deploy of the landing page, served under [`PREFIX`]: its
/// folder, which must outlive the test, and the server's origin.
pub async fn serve_deploy(site: TempDir) -> Result<(TempDir, String)> {
    let origin = serve(Router::new().nest_service(PREFIX, ServeDir::new(site.path()))).await?;
    Ok((site, origin))
}

/// Runs `body` on `site`, a deploy of the landing page, opened at `path`
/// once the version bar is in the page. `body` is also given the server's
/// origin. `init` runs in the page before any of its own scripts.
pub async fn with_deploy(
    site: TempDir,
    path: &str,
    init: &str,
    body: impl AsyncFnOnce(&Page, &str) -> Result<()>,
) -> Result<()> {
    let (_site, origin) = serve_deploy(site).await?;
    let url = format!("{origin}{path}");
    with_page(init, async |page: &Page| {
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

/// Runs `body` on a new page in Chromium, with `init` run in the page
/// before any of its own scripts, and closes the browser whether or not
/// `body` passed.
pub async fn with_page(init: &str, body: impl AsyncFnOnce(&Page) -> Result<()>) -> Result<()> {
    with_browser(async |browser: &Browser| {
        let page = browser.new_page().await.context("new page")?;
        if !init.is_empty() {
            page.add_init_script(init)
                .await
                .context("add the init script")?;
        }
        body(&page).await
    })
    .await
}

/// Runs `body` on a Chromium, and closes it whether or not `body` passed.
///
/// `PYLE_E2E_SINGLE_PROCESS` runs Chromium as one process, for a macOS
/// sandbox that refuses the Mach port its child processes find it by. CI
/// leaves it unset, since Chromium does not support the mode for real use.
pub async fn with_browser(body: impl AsyncFnOnce(&Browser) -> Result<()>) -> Result<()> {
    let pw = Playwright::launch().await.context("launch playwright")?;
    let mut options = LaunchOptions::new();
    if std::env::var_os("PYLE_E2E_SINGLE_PROCESS").is_some() {
        options = options.args(vec!["--single-process".to_owned()]);
    }
    let browser = pw
        .chromium()
        .launch_with_options(options)
        .await
        .context("launch chromium")?;
    let result = body(&browser).await;
    let closed = browser.close().await.context("close browser");
    result.and(closed)
}
