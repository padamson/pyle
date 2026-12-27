//! pyle's own brand: the drawings in `brand/` are the ones its `Brand` gives.

use std::fs;
use std::path::Path;

use pyle::{PYLE, Theme};

#[test]
fn pyle_s_committed_drawings_are_the_ones_its_brand_gives() {
    let brand = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../brand");
    let font = brand.join("fonts-src/Commissioner.ttf");
    let drawn = tempfile::tempdir().unwrap();
    let stale: Vec<_> = pyle_brand::draw(&PYLE, &Theme::default(), &[&font], drawn.path())
        .unwrap()
        .into_iter()
        .filter(|file| {
            let committed = brand.join(file.file_name().unwrap());
            fs::read(committed).ok() != fs::read(file).ok()
        })
        .collect();
    assert!(
        stale.is_empty(),
        "run `cargo run -p pyle-brand --example pyle` and commit what it writes: {stale:?}"
    );
}
