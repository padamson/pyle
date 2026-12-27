//! pyle's own mark as it is designed: a gate drawn from settings, as path
//! data on a 24-unit square. Compiled only under the `stories` feature, so
//! no site ships it: what a site takes is the finished `PYLE`.

use std::fmt::Write;
use std::ops::RangeInclusive;

/// The box a gate fills on the 24-unit square, on both axes.
const NEAR: f64 = 2.0;
const FAR: f64 = 22.0;

/// How far the cornice, the top of a lintel with dentils, reaches past the
/// rest of the lintel.
const CORNICE: f64 = 1.0;

/// A gate: two posts under a lintel (the beam across their tops), as a
/// brand's mark. Each setting is in units of the mark's 24-unit square,
/// except the two counts, `flute`, and `arch`, and every setting in its
/// range draws a whole gate, so a mark is shaped by moving one at a time.
/// One outside its range is drawn at the range's nearest end.
///
/// ```
/// use pyle::design::Gate;
///
/// let gate = Gate { overhang: 0.0, gap: 2.0, ..Gate::PLAIN };
/// assert_eq!(
///     gate.path(),
///     "M22 2L22 6L2 6L2 2ZM18 8L22 8L22 22L18 22ZM6 8L6 22L2 22L2 8Z"
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    /// How wide each post is at its foot.
    pub post: f64,
    /// How much narrower each post is at its top, up to half its width.
    pub taper: f64,
    /// The size of each post's capital, a square slab under the lintel on
    /// a rounded cushion: how far it reaches past the post on each side, as
    /// far as leaves the opening clear. 0 is no capital.
    pub capital: f64,
    /// How many flutes each post has: the grooves down a column, round at
    /// both ends.
    pub flutes: u8,
    /// How wide each flute is, in widths of the strips of post between
    /// them: 1 is as wide as a strip, and 2 twice as wide.
    pub flute: f64,
    /// How thick the lintel is.
    pub lintel: f64,
    /// How many dentils the lintel has: a row of blocks under a cornice (a
    /// slab that reaches out past the rest), as far apart as they are wide,
    /// and square where the lintel is thick enough. 0 is a plain lintel.
    pub dentils: u8,
    /// How far the lintel reaches past each post, at the post's widest.
    pub overhang: f64,
    /// How round the top of the opening is: 0 is square, and 1 half a
    /// circle.
    pub arch: f64,
    /// The space between the lintel and the posts.
    pub gap: f64,
    /// How far the outer corners are rounded, up to half the width of the
    /// post or the lintel each is on.
    pub corner: f64,
}

/// pyle's mark, as its files are drawn. To change it, shape it in the
/// playground, paste what Copy gives here, and run the script
/// (`brand/README.md`).
pub const MARK: Gate = Gate {
    post: 5.0,
    taper: 1.5,
    capital: 0.5,
    flutes: 3,
    flute: 0.5,
    lintel: 5.0,
    dentils: 9,
    overhang: 1.0,
    arch: 0.0,
    gap: 0.0,
    corner: 0.0,
};

/// `mark` for small sizes, such as a favicon's: with no flutes or dentils,
/// which blur there.
#[must_use]
pub const fn small(mark: Gate) -> Gate {
    Gate {
        flutes: 0,
        dentils: 0,
        ..mark
    }
}

/// A corner of an outline: where it is, and how far from it each of its
/// sides starts to round.
type Corner = (f64, f64, f64);

impl Gate {
    /// Two straight posts under a lintel that reaches past them, with no
    /// detail: what a gate starts from, as in `..Gate::PLAIN`.
    pub const PLAIN: Self = Self {
        post: 4.0,
        taper: 0.0,
        capital: 0.0,
        flutes: 0,
        flute: 1.0,
        lintel: 4.0,
        dentils: 0,
        overhang: 2.0,
        arch: 0.0,
        gap: 0.0,
        corner: 0.0,
    };

    pub const POST: RangeInclusive<f64> = 2.0..=6.0;
    pub const TAPER: RangeInclusive<f64> = 0.0..=3.0;
    pub const CAPITAL: RangeInclusive<f64> = 0.0..=2.0;
    pub const FLUTES: RangeInclusive<u8> = 0..=4;
    pub const FLUTE: RangeInclusive<f64> = 0.5..=4.0;
    pub const LINTEL: RangeInclusive<f64> = 2.0..=6.0;
    pub const DENTILS: RangeInclusive<u8> = 0..=12;
    pub const OVERHANG: RangeInclusive<f64> = 0.0..=3.0;
    pub const ARCH: RangeInclusive<f64> = 0.0..=1.0;
    pub const GAP: RangeInclusive<f64> = 0.0..=3.0;
    pub const CORNER: RangeInclusive<f64> = 0.0..=3.0;

    /// The gate as SVG path data: its pieces, all drawn clockwise, so that
    /// where two overlap they fill as one, and its flutes the other way
    /// round, so that they are holes.
    pub fn path(&self) -> String {
        let within = |value: f64, range: RangeInclusive<f64>| {
            let (low, high) = range.into_inner();
            value.clamp(low, high)
        };
        let post = within(self.post, Self::POST);
        let taper = within(self.taper, Self::TAPER).min(post / 2.0);
        let lintel = within(self.lintel, Self::LINTEL);
        let gap = within(self.gap, Self::GAP);
        let corner = within(self.corner, Self::CORNER);

        // The lintel, or with dentils its cornice, the row, and the slab
        // under them.
        let dentils = self.dentils.min(*Self::DENTILS.end());
        let (end, dentil, slab) = if dentils > 0 {
            let end = FAR - CORNICE;
            let wide = (end - 12.0) * 2.0 / f64::from(2 * dentils - 1);
            (end, wide, (lintel - wide.min(lintel / 2.0)) / 2.0)
        } else {
            (FAR, 0.0, lintel)
        };

        // The right post, as widths to each side of its middle. The left is
        // its mirror image, and the opening between them is 2 wide or more.
        let foot = post / 2.0;
        let neck = foot - taper / 2.0;
        let overhang = within(self.overhang, Self::OVERHANG).min(end - 13.0 - post);
        let widest = (end - overhang - 13.0) / 2.0;
        let capital = within(self.capital, Self::CAPITAL).min(widest - neck);
        let head = neck + capital;
        let middle = end - overhang - foot.max(head);

        // A post with no gap over it starts inside the lintel, so no seam
        // shows where they meet.
        let under = NEAR + lintel;
        let joined = gap == 0.0;
        let top = under + gap;
        let neck_at = top + 2.0 * capital;
        let start = if joined { under - slab / 2.0 } else { top };

        let on_lintel = corner.min(slab / 2.0);
        let on_foot = corner.min(foot);
        let under_lintel = if joined {
            on_lintel.min(end - middle - head)
        } else {
            on_lintel
        };
        let on_head = if joined {
            0.0
        } else if capital > 0.0 {
            corner.min(capital)
        } else {
            corner.min(head)
        };

        let mut path = String::new();
        let mut across = |right: [Corner; 2]| {
            outline(&mut path, &[&right[..], &mirror(&right)].concat());
        };
        if dentils > 0 {
            across([(FAR, NEAR, on_lintel), (FAR, NEAR + slab, on_lintel)]);
            across([(end, under - slab, 0.0), (end, under, under_lintel)]);
        } else {
            across([(FAR, NEAR, on_lintel), (FAR, under, under_lintel)]);
        }
        for i in 0..dentils {
            // From the middle of the cornice to the middle of the slab.
            let left = 24.0 - end + f64::from(2 * i) * dentil;
            let (high, low) = (NEAR + slab / 2.0, under - slab / 2.0);
            let block = [
                (left, high, 0.0),
                (left + dentil, high, 0.0),
                (left + dentil, low, 0.0),
                (left, low, 0.0),
            ];
            outline(&mut path, &block);
        }

        let post = [
            (middle - head, start, on_head),
            (middle + head, start, on_head),
            (middle + head, neck_at, capital),
            (middle + neck, neck_at, 0.0),
            (middle + foot, FAR, on_foot),
            (middle - foot, FAR, on_foot),
            (middle - neck, neck_at, 0.0),
            (middle - head, neck_at, capital),
        ];
        both_sides(&mut path, &post);

        let inner = middle - neck;
        let arch = within(self.arch, Self::ARCH) * (inner - 12.0);
        if arch > 0.0 {
            // What fills the opening's corner outside the arch, reaching
            // into the post.
            let fill = [
                (inner - arch, start, 0.0),
                (middle, start, 0.0),
                (middle, top + arch, 0.0),
                (inner, top + arch, 0.0),
                (inner, top, arch),
                (inner - arch, top, 0.0),
            ];
            both_sides(&mut path, &fill);
        }

        // Flutes run where the post is one piece deep and whole: under its
        // capital and its arch, and clear of its rounded corners.
        let flutes = self.flutes.min(*Self::FLUTES.end());
        let high = top + (2.0 * capital).max(arch).max(on_head) + 1.0;
        let low = FAR - on_foot.max(1.0);
        let half = |y: f64| neck + (foot - neck) * (y - neck_at) / (FAR - neck_at);
        // Across the post: a strip, then a flute and a strip for each.
        let flute = within(self.flute, Self::FLUTE);
        let strip = 2.0 / (f64::from(flutes) * (flute + 1.0) + 1.0);
        for i in 0..flutes {
            let near = strip * (f64::from(i) * (flute + 1.0) + 1.0) - 1.0;
            let far = near + strip * flute;
            let end = |y: f64| ((far - near) * half(y) / 2.0).min((low - high) / 2.0);
            let groove = [
                (middle + near * half(high), high, end(high)),
                (middle + near * half(low), low, end(low)),
                (middle + far * half(low), low, end(low)),
                (middle + far * half(high), high, end(high)),
            ];
            both_sides(&mut path, &groove);
        }
        path
    }
}

/// `corners` seen from the other side, in the order that keeps them
/// clockwise.
fn mirror(corners: &[Corner]) -> Vec<Corner> {
    corners
        .iter()
        .rev()
        .map(|&(x, y, round)| (24.0 - x, y, round))
        .collect()
}

/// Draws the outline through `right`, on the gate's right, and its mirror
/// image on the left.
fn both_sides(path: &mut String, right: &[Corner]) {
    outline(path, right);
    outline(path, &mirror(right));
}

/// Draws the closed outline through `corners`, clockwise. Corners at one
/// place are drawn as one, rounded as the most rounded of them is.
fn outline(path: &mut String, corners: &[Corner]) {
    let mut places: Vec<Corner> = Vec::with_capacity(corners.len());
    for &(x, y, round) in corners {
        match places.iter_mut().find(|at| (at.0, at.1) == (x, y)) {
            Some(at) => at.2 = at.2.max(round),
            None => places.push((x, y, round)),
        }
    }
    let toward = |from: Corner, to: Corner| {
        let (x, y) = (to.0 - from.0, to.1 - from.1);
        let length = x.hypot(y);
        (x / length, y / length)
    };
    for (i, &at) in places.iter().enumerate() {
        let before = places[(i + places.len() - 1) % places.len()];
        let after = places[(i + 1) % places.len()];
        let (x, y, round) = at;
        let (into, out) = (toward(before, at), toward(at, after));
        let command = if i == 0 { 'M' } else { 'L' };
        let (start_x, start_y) = (num(x - into.0 * round), num(y - into.1 * round));
        let _ = write!(path, "{command}{start_x} {start_y}");
        if round > 0.0 {
            // The circle that meets both sides `round` from the corner.
            let turn = into.0 * out.1 - into.1 * out.0;
            let ahead = into.0 * out.0 + into.1 * out.1;
            let r = num(round * (1.0 + ahead) / turn.abs());
            let clockwise = u8::from(turn.is_sign_positive());
            let (end_x, end_y) = (num(x + out.0 * round), num(y + out.1 * round));
            let _ = write!(path, "A{r} {r} 0 0 {clockwise} {end_x} {end_y}");
        }
    }
    path.push('Z');
}

/// `value` to a thousandth of a unit.
fn num(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

#[cfg(test)]
#[path = "gate.tests.rs"]
mod tests;
