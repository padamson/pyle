//! The playground pyle's mark is shaped in. Compiled only under the
//! `stories` feature.

use leptos::prelude::*;
use theoria::story;

use super::brand_stories::{accent_marks, lockups};
use super::gallery_stories::in_each_palette;
use super::gate::{MARK, small};
use super::{Brand, PYLE};
use crate::Theme;

/// The mark's settings, each on a slider over the range that draws a whole
/// gate.
mod arg {
    use std::ops::RangeInclusive;

    use theoria::{Bounded, StoryArg};

    use crate::design;

    #[derive(Clone, Debug, StoryArg)]
    #[story_arg(copy = as_mark_holds_it)]
    pub(crate) struct Gate {
        /// How wide each post is at its foot.
        post: Bounded,
        /// How much narrower each post is at its top, up to half its width.
        taper: Bounded,
        /// How far each post's capital, the slab and cushion at its top,
        /// reaches out on each side. 0 is none.
        capital: Bounded,
        /// How many flutes, the grooves down a column, each post has.
        flutes: Bounded,
        /// How wide each flute is, in widths of the strips between them.
        flute: Bounded,
        /// How thick the lintel, the beam across the posts, is.
        lintel: Bounded,
        /// How many dentils the lintel has: a row of blocks under a cornice,
        /// as far apart as they are wide. 0 is a plain lintel.
        dentils: Bounded,
        /// How far the lintel reaches past each post, at its widest.
        overhang: Bounded,
        /// How round the top of the opening is: 0 is square, and 1 half a
        /// circle.
        arch: Bounded,
        /// The space between the lintel and the posts.
        gap: Bounded,
        /// How far the outer corners are rounded, up to half the width of
        /// what each is on.
        corner: Bounded,
    }

    impl Gate {
        pub(crate) fn of(gate: design::Gate) -> Self {
            let slider = |value: f64, range: RangeInclusive<f64>, step: f64| {
                Bounded::new(value)
                    .min(*range.start())
                    .max(*range.end())
                    .step(step)
            };
            let count = |value: u8, range: RangeInclusive<u8>| {
                let (low, high) = range.into_inner();
                slider(value.into(), low.into()..=high.into(), 1.0)
            };
            Self {
                post: slider(gate.post, design::Gate::POST, 0.25),
                taper: slider(gate.taper, design::Gate::TAPER, 0.25),
                capital: slider(gate.capital, design::Gate::CAPITAL, 0.25),
                flutes: count(gate.flutes, design::Gate::FLUTES),
                flute: slider(gate.flute, design::Gate::FLUTE, 0.25),
                lintel: slider(gate.lintel, design::Gate::LINTEL, 0.25),
                dentils: count(gate.dentils, design::Gate::DENTILS),
                overhang: slider(gate.overhang, design::Gate::OVERHANG, 0.25),
                arch: slider(gate.arch, design::Gate::ARCH, 0.05),
                gap: slider(gate.gap, design::Gate::GAP, 0.25),
                corner: slider(gate.corner, design::Gate::CORNER, 0.25),
            }
        }

        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a count's slider holds it to a whole number a u8 can hold"
        )]
        pub(crate) fn drawn(&self) -> design::Gate {
            design::Gate {
                post: self.post.value(),
                taper: self.taper.value(),
                capital: self.capital.value(),
                flutes: self.flutes.value() as u8,
                flute: self.flute.value(),
                lintel: self.lintel.value(),
                dentils: self.dentils.value() as u8,
                overhang: self.overhang.value(),
                arch: self.arch.value(),
                gap: self.gap.value(),
                corner: self.corner.value(),
            }
        }
    }

    /// The settings as `MARK` holds them.
    pub(crate) fn as_mark_holds_it(gate: &Gate) -> String {
        format!("{:#?}", gate.drawn())
    }
}

/// Shape pyle's mark, starting from it as it stands. It draws the lockup at
/// a hero's size and a header's, the mark at 128 pixels, and the small mark,
/// which has no flutes or dentils, at 32 and 16 (a favicon's sizes), in
/// light and in dark.
///
/// To keep a change, paste what Copy gives into `MARK`, in
/// `crates/pyle/src/components/gate.rs`, and run `cargo run -p pyle-brand
/// --example pyle`.
///
/// - `mark`: the gate's settings, in units of the mark's 24-unit square,
///   except the counts, `flute`, and `arch`.
#[story(name = "Brand/Shape the mark", mark = arg::Gate::of(MARK))]
pub(crate) fn mark_playground(mark: Signal<arg::Gate>) -> impl IntoView {
    // Once per edit, not once per palette: `Brand` holds `'static` text, so
    // each path is leaked, for as long as the gallery runs.
    let brand = Memo::new(move |_| {
        let gate = mark.get().drawn();
        Brand {
            mark: gate.path().leak(),
            small_mark: Some(small(gate).path().leak()),
            ..PYLE
        }
    });
    in_each_palette(Theme::default(), move || {
        move || {
            let brand = brand.get();
            view! {
                <div style="display: grid; gap: 1.5rem; justify-items: start">
                    {lockups(brand)}
                    {accent_marks(brand)}
                </div>
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::Gate;

    /// The paths the playground draws, with each of `set`'s settings changed:
    /// two lockups, the mark, and the small mark twice, in each palette.
    fn drawn(set: &'static [(&'static str, f64)]) -> Vec<String> {
        let dom = leptotes::dom(move || {
            mark_playground().view_after(|c| {
                for &(field, value) in set {
                    c.arg("mark").field(field).set_num(value);
                }
            })
        });
        dom.attrs("svg > path", "d")
            .into_iter()
            .map(|path| path.unwrap_or_default().to_string())
            .collect()
    }

    /// What the playground draws for `gate`.
    fn drawn_for(gate: Gate) -> Vec<String> {
        let (mark, small) = (gate.path(), small(gate).path());
        [&mark, &mark, &mark, &small, &small]
            .repeat(2)
            .into_iter()
            .cloned()
            .collect()
    }

    #[test]
    fn the_playground_starts_on_the_mark_pyle_wears() {
        // `PYLE` reads `brand/*.path`, so this also fails when they are out of
        // date: `cargo run -p pyle-brand --example pyle` writes them.
        let (mark, small) = (PYLE.mark, PYLE.small_mark.unwrap());
        assert_eq!(drawn(&[]), [mark, mark, mark, small, small].repeat(2));
    }

    #[test]
    fn each_setting_moved_in_the_playground_is_its_own_in_every_mark() {
        assert_eq!(
            drawn(&[
                ("post", 4.0),
                ("taper", 0.5),
                ("capital", 0.75),
                ("flutes", 2.0),
                ("flute", 2.0),
                ("lintel", 3.0),
                ("dentils", 5.0),
                ("overhang", 0.25),
                ("arch", 0.35),
                ("gap", 1.5),
                ("corner", 1.0),
            ]),
            drawn_for(Gate {
                post: 4.0,
                taper: 0.5,
                capital: 0.75,
                flutes: 2,
                flute: 2.0,
                lintel: 3.0,
                dentils: 5,
                overhang: 0.25,
                arch: 0.35,
                gap: 1.5,
                corner: 1.0,
            })
        );
    }

    #[test]
    fn the_playground_copies_the_settings_as_mark_holds_them() {
        assert_eq!(
            mark_playground().controls().arg("mark").code(),
            format!("{MARK:#?}")
        );
    }
}
