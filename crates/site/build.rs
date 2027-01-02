//! Passes `SITE_VERSION` and `SITE_COMMIT` to the page with `pyle-build`:
//! the snapshot this build is, and the commit main's install lines pin.
//!
//! Cuts the walkthrough's steps from the test that takes the walk
//! (`src/walk.rs`) into `OUT_DIR/walk.rs`, their code highlighted.
//!
//! Cuts the source of four of the page's elements from `src/main.rs`
//! (`src/example.rs`) into `OUT_DIR/example.rs`, highlighted, for the page
//! to show how it is built.
//!
//! Also highlights the code in `snippets/` with `pyle-highlight`, as a
//! site does, into `OUT_DIR/snippets.rs`, and checks `roadmap.json`, so a
//! roadmap with a problem fails the build rather than reaching a visitor.

use std::{env, fs, path::Path};

#[path = "src/example.rs"]
mod example;
#[path = "src/walk.rs"]
mod walk;

/// The test that takes the walk.
const WALK: &str = "../pyle-e2e/tests/site.rs";

/// The page's own source.
const PAGE: &str = "src/main.rs";

/// The elements of the page shown as its example: the component each one
/// shows, and what its first line starts with.
const EXAMPLE: [(&str, &str); 4] = [
    ("VersionSwitcher", "<VersionSwitcher "),
    ("Hero", "<Hero "),
    ("StepPanel", "<Section id=\"walkthrough\""),
    ("Roadmap", "<Roadmap"),
];

fn main() {
    println!("cargo:rerun-if-changed=snippets");
    let module = pyle_highlight::snippets("snippets").expect("read the snippets folder");
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("snippets.rs");
    fs::write(out, module).expect("write snippets.rs");

    println!("cargo:rerun-if-changed={WALK}");
    let source = fs::read_to_string(WALK).expect("read the walk's source");
    let steps = walk::cut(&source).unwrap_or_else(|err| panic!("{WALK}: {err:?}"));
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("walk.rs");
    let line = 1 + source
        .lines()
        .position(|line| line.trim_start().starts_with(walk::STEP))
        .expect("walk::cut found a step");
    fs::write(out, walk_module(&steps, line)).expect("write walk.rs");

    println!("cargo:rerun-if-changed={PAGE}");
    let source = fs::read_to_string(PAGE).expect("read the page's source");
    let out = Path::new(&env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("example.rs");
    fs::write(out, example_module(&source)).expect("write example.rs");

    println!("cargo:rerun-if-changed=roadmap.json");
    let roadmap = fs::read_to_string("roadmap.json").expect("read roadmap.json");
    match pyle_core::roadmap::check(&roadmap) {
        Ok(problems) if problems.is_empty() => {}
        Ok(problems) => panic!("roadmap.json has problems: {problems:#?}"),
        Err(err) => panic!("roadmap.json: {err}"),
    }

    pyle_build::emit();
}

/// A constant of each step's label, its picture's address on the page, and
/// its code as highlighted HTML, and one of the test's `line` the first step
/// is on.
fn walk_module(steps: &[walk::Cut], line: usize) -> String {
    let rows: String = steps
        .iter()
        .map(|step| {
            let picture = format!("receipts/steps/{}", step.picture);
            let html = pyle_highlight::highlight(&step.code, "rs");
            format!("({:?}, {picture:?}, {html:?}),\n", step.label)
        })
        .collect();
    format!(
        "pub const LINE: usize = {line};\npub const WALK: [(&str, &str, &str); {}] = [\n{rows}];\n",
        steps.len()
    )
}

/// A constant of each component in [`EXAMPLE`] and its element's code as
/// highlighted HTML.
fn example_module(source: &str) -> String {
    let rows: String = EXAMPLE
        .iter()
        .map(|(component, open)| {
            let code = example::element(source, open)
                .unwrap_or_else(|| panic!("{PAGE} has no whole element that starts {open:?}"));
            let html = pyle_highlight::highlight(&code, "rs");
            format!("({component:?}, {html:?}),\n")
        })
        .collect();
    format!(
        "pub const EXAMPLE: [(&str, &str); {}] = [\n{rows}];\n",
        EXAMPLE.len()
    )
}
