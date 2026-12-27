//! Draws pyle's own brand from its design: `cargo run -p pyle-brand
//! --example pyle` writes its files into `brand/`, at the root of the
//! repository. `mark.path` and `small-mark.path` are what `pyle::PYLE` takes
//! its marks from, and the SVG files are the mark, the favicon, and the
//! lockup in light and in dark.

use std::error::Error;
use std::fs;
use std::path::Path;

use pyle::design::{MARK, small};
use pyle::{Brand, PYLE, Theme};

fn main() -> Result<(), Box<dyn Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../brand");
    // `Brand` holds `'static` text, and the script ends once it has drawn.
    let mark: &'static str = MARK.path().leak();
    let small_mark: &'static str = small(MARK).path().leak();
    let brand = Brand {
        mark,
        small_mark: Some(small_mark),
        ..PYLE
    };
    let font = dir.join("fonts-src/Commissioner.ttf");
    for file in pyle_brand::draw(&brand, &Theme::default(), &[&font], &dir)? {
        println!("wrote {}", file.display());
    }
    for (name, path) in [("mark.path", mark), ("small-mark.path", small_mark)] {
        let file = dir.join(name);
        fs::write(&file, format!("{path}\n"))?;
        println!("wrote {}", file.display());
    }
    Ok(())
}
