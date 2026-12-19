//! Passes `SITE_VERSION` (the snapshot this build is: `dev`, or a release
//! version with no `v`) to the page, `dev` when unset, so a plain build
//! and `trunk serve` need no setup. A value that is not a snapshot fails
//! the build here, where the page would only panic in the browser.
//!
//! Also highlights the code in `snippets/` with `pyle-highlight`, as a
//! site does, into `OUT_DIR/snippets.rs`, and checks `roadmap.json`, so a
//! roadmap with a problem fails the build rather than reaching a visitor.

use std::{env, fs, path::Path};

use pyle_core::Snapshot;

fn main() {
    println!("cargo:rerun-if-changed=snippets");
    let module = pyle_highlight::snippets("snippets").expect("read the snippets folder");
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("snippets.rs");
    fs::write(out, module).expect("write snippets.rs");

    println!("cargo:rerun-if-changed=roadmap.json");
    let roadmap = fs::read_to_string("roadmap.json").expect("read roadmap.json");
    match pyle_core::roadmap::check(&roadmap) {
        Ok(problems) if problems.is_empty() => {}
        Ok(problems) => panic!("roadmap.json has problems: {problems:#?}"),
        Err(err) => panic!("roadmap.json: {err}"),
    }

    println!("cargo:rerun-if-env-changed=SITE_VERSION");
    let version = env::var("SITE_VERSION").unwrap_or_else(|_| "dev".to_string());
    if let Err(err) = version.parse::<Snapshot>() {
        panic!(
            "SITE_VERSION={version:?} is not a snapshot (dev, or a version such as 0.1.0): {err}"
        );
    }
    println!("cargo:rustc-env=SITE_VERSION={version}");
}
