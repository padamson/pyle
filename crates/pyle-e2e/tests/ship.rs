//! The one build of pyle's landing page that is about to be deployed, as
//! `scripts/site.sh ship <snapshot>` leaves it: a release build, holding
//! the receipts of the walk in `site.rs`. The Pages workflow runs these
//! before it deploys; `site.rs` tests the page itself, on debug builds.
//!
//! The `ship` feature keeps them out of a plain run of the browser tests,
//! whose walk leaves the receipts this build needs. After that run:
//!   ./scripts/site.sh ship dev
//!   cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --config-file .config/nextest.toml --run-ignored all --features ship -E 'binary(ship)'

mod common;

use std::fs;

use anyhow::{Context, Result, ensure};
use playwright_rs::expect;
use playwright_rs::protocol::Page;
use pyle::{Prefix, Snapshot};
use tempfile::TempDir;

use common::{PREFIX, RECEIPT_LINKS};

/// Runs `body` on the build that ships, deployed with pyle-cli and opened at
/// its own address. A release goes beside main's page, whose roadmap it
/// reads. `body` is also given the snapshot the build's folder is named for.
async fn with_the_build_that_ships(
    body: impl AsyncFnOnce(&Page, &Snapshot) -> Result<()>,
) -> Result<()> {
    let ship = common::target_dir().join("site/ship");
    let builds: Vec<String> = fs::read_dir(&ship)
        .with_context(|| format!("list {}; run ./scripts/site.sh ship dev", ship.display()))?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_>>()?;
    let [folder] = builds.as_slice() else {
        anyhow::bail!("one build ships at a time, not {builds:?}");
    };
    let snapshot: Snapshot = folder.strip_prefix('v').unwrap_or(folder).parse()?;

    let site = TempDir::new().context("create the site folder")?;
    pyle_cli::add(&ship.join(folder), site.path(), &snapshot)?;
    if snapshot != Snapshot::Dev {
        let main = common::target_dir().join("site/dev");
        pyle_cli::add(&main, site.path(), &Snapshot::Dev)?;
    }
    pyle_cli::update(site.path(), &Prefix::new(PREFIX), "pyle")?;
    common::with_deploy(
        site,
        &format!("{PREFIX}/{folder}/"),
        "",
        async |page: &Page, _| body(page, &snapshot).await,
    )
    .await
}

#[tokio::test]
#[ignore = "needs the build that ships and Chromium; run as this file's first lines say"]
async fn the_build_that_ships_is_the_snapshot_its_folder_names() -> Result<()> {
    with_the_build_that_ships(async |page: &Page, snapshot: &Snapshot| {
        expect(page.locator("#version-select"))
            .to_have_value(&snapshot.to_string())
            .await
            .context("the bar shows the snapshot being deployed")
    })
    .await
}

/// Fetches each receipt, since the page asks for a step's picture only when
/// it is shown, and for a download only when it is clicked.
#[tokio::test]
#[ignore = "needs the build that ships and Chromium; run as this file's first lines say"]
async fn the_build_that_ships_opens_with_its_receipts() -> Result<()> {
    with_the_build_that_ships(async |page: &Page, _| {
        let receipts: Vec<(String, u16, u64)> = page
            .evaluate(
                "(links) => Promise.all(
                    [...document.querySelectorAll(links)]
                        .map(async (e) => {
                            const answer = await fetch(e.src ?? e.href);
                            return [answer.url, answer.status, (await answer.blob()).size];
                        }))",
                RECEIPT_LINKS,
            )
            .await
            .context("fetch the page's receipts")?;
        ensure!(!receipts.is_empty(), "the page names no receipt");
        let missing: Vec<_> = receipts
            .iter()
            .filter(|(_, status, size)| *status != 200 || *size == 0)
            .collect();
        ensure!(
            missing.is_empty(),
            "not served (address, status, size): {missing:?}"
        );
        Ok(())
    })
    .await
}

/// The page fetches the manifest and, on a release, main's roadmap after it
/// mounts, so the test waits for both: the browser's record of the one, and
/// the roadmap, which a release draws once the other has been answered.
#[tokio::test]
#[ignore = "needs the build that ships and Chromium; run as this file's first lines say"]
async fn every_request_the_build_that_ships_makes_is_answered() -> Result<()> {
    with_the_build_that_ships(async |page: &Page, _| {
        page.wait_for_function(
            "() => performance.getEntriesByType('resource')
                .some((entry) => entry.name.endsWith('/versions.json'))",
            None,
        )
        .await
        .context("the manifest is asked for")?;
        expect(page.locator("#roadmap .pyle-roadmap-column").first())
            .to_be_visible()
            .await
            .context("the roadmap is drawn")?;
        let answers: Vec<(String, u16)> = page
            .evaluate(
                "performance.getEntriesByType('resource').map((e) => [e.name, e.responseStatus])",
                (),
            )
            .await
            .context("list the page's requests")?;
        let failed: Vec<_> = answers
            .iter()
            .filter(|(_, status)| *status != 200)
            .collect();
        ensure!(failed.is_empty(), "these failed: {failed:?}");
        Ok(())
    })
    .await
}
