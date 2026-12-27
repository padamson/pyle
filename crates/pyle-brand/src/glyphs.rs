//! A wordmark part's letters as outlines: shaped by harfrust from the
//! brand's font at the part's axis settings, and drawn from the font's own
//! outlines, in thousandths of an em with y down and the baseline at 0.

use std::collections::BTreeMap;
use std::fmt::{self, Write};

use harfrust::font::glyph::outline::{DrawMemory, DrawOptions, PathSink};
use harfrust::font::{Font, Variation};
use harfrust::{Buffer, ClusterLevel, GlyphId, ShapeOptions, ShaperFont};

/// The units a lockup is drawn in: a thousandth of an em.
pub(crate) const EM: f64 = 1000.0;

/// What [`crate::draw`] refuses in a wordmark part's font.
#[derive(Debug, PartialEq)]
pub enum FontProblem {
    /// The file is not a TrueType or OpenType font that can be read, such
    /// as a woff2.
    Unreadable,
    /// The part sets an axis the font does not have, by its tag.
    NoAxis(String),
    /// The part sets an axis outside the font's range for it.
    OutOfRange {
        axis: String,
        value: f32,
        min: f32,
        max: f32,
    },
    /// The font has no glyph for a letter of the part.
    NoGlyph(char),
    /// The font has a glyph for a letter of the part, but no outline for it
    /// that can be drawn, as in a bitmap font.
    NoOutline(char),
}

impl fmt::Display for FontProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable => write!(
                f,
                "is not a TrueType or OpenType font; a woff2 will not do, so give the font it was made from"
            ),
            Self::NoAxis(axis) => write!(f, "has no axis {axis:?}"),
            Self::OutOfRange {
                axis,
                value,
                min,
                max,
            } => write!(f, "sets {axis:?} from {min} to {max}, not to {value}"),
            Self::NoGlyph(letter) => write!(f, "has no glyph for {letter:?}"),
            Self::NoOutline(letter) => write!(f, "has no outline for {letter:?}"),
        }
    }
}

/// The box a drawing covers, in the units it is drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) right: f64,
    pub(crate) bottom: f64,
}

impl Bounds {
    /// The box of one point.
    fn point(x: f64, y: f64) -> Self {
        Self {
            left: x,
            top: y,
            right: x,
            bottom: y,
        }
    }

    /// The box covering this one and `other`.
    pub(crate) fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    /// This box with `by` more on every side.
    pub(crate) fn grow(self, by: f64) -> Self {
        Self {
            left: self.left - by,
            top: self.top - by,
            right: self.right + by,
            bottom: self.bottom + by,
        }
    }
}

/// Letters as outlines: SVG path data, and the box it covers.
#[derive(Debug)]
pub(crate) struct Ink {
    pub(crate) path: String,
    pub(crate) bounds: Option<Bounds>,
}

/// Parts' letters set together in their face: each part's ink, and where
/// the pen ends.
#[derive(Debug)]
pub(crate) struct Run {
    pub(crate) inks: Vec<Ink>,
    pub(crate) end: f64,
}

/// A font at a part's axis settings.
pub(crate) struct Face {
    font: Font,
    /// Thousandths of an em to one font unit.
    scale: f64,
}

impl Face {
    /// The font in `data` at `axes`, each an axis's tag and its value.
    pub(crate) fn new(data: Vec<u8>, axes: &BTreeMap<String, f32>) -> Result<Self, FontProblem> {
        let font = Font::new(data, 0).ok_or(FontProblem::Unreadable)?;
        let variations = axes
            .iter()
            .map(|(axis, value)| {
                let found = font
                    .axes()
                    .iter()
                    .find(|found| found.tag().to_string() == *axis)
                    .ok_or_else(|| FontProblem::NoAxis(axis.clone()))?;
                let (min, max) = (found.min_value(), found.max_value());
                if (min..=max).contains(value) {
                    Ok(Variation::new(found.tag(), *value))
                } else {
                    Err(FontProblem::OutOfRange {
                        axis: axis.clone(),
                        value: *value,
                        min,
                        max,
                    })
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let font = font.instance_builder().variations(variations).build();
        let scale = EM / f64::from(font.units_per_em());
        Ok(Self { font, scale })
    }

    /// The height of a capital.
    pub(crate) fn cap_height(&self) -> f64 {
        // A font too old to give one, or that gives 0: 0.7 em, as
        // cqa-grader's gen-brand.py assumed.
        self.font
            .metrics()
            .cap_height
            .map(|height| height.to_f64() * self.scale)
            .filter(|&height| height > 0.0)
            .unwrap_or(0.7 * EM)
    }

    /// `texts` set as one, with the pen starting at `x`, so a pair is
    /// kerned across two of them.
    pub(crate) fn set(&self, texts: &[&str], x: f64) -> Result<Run, FontProblem> {
        let text = texts.concat();
        let mut buffer = Buffer::new();
        buffer.push_str(&text);
        buffer.guess_segment_properties();
        // A cluster to each letter, so a mark the font lacks is not merged
        // into the letter it sits on.
        buffer.set_cluster_level(ClusterLevel::Characters);
        harfrust::shape(
            &ShaperFont::new(&self.font),
            &mut buffer,
            ShapeOptions::new(),
        )
        .map_err(|_| FontProblem::Unreadable)?;
        // A glyph's cluster is the byte offset in `text` of its letter.
        let starts: Vec<usize> = texts
            .iter()
            .scan(0, |at, text| {
                let start = *at;
                *at += text.len();
                Some(start)
            })
            .collect();
        let owner = |cluster: u32| starts.partition_point(|&start| start <= cluster as usize) - 1;
        let letter = |cluster: u32| text[cluster as usize..].chars().next().unwrap_or_default();
        // Shaping gives glyph 0, .notdef, to a letter the font cannot draw.
        if let Some(missing) = buffer.glyph_infos().iter().find(|info| info.glyph_id == 0) {
            return Err(FontProblem::NoGlyph(letter(missing.cluster)));
        }
        let outlines = self.font.outline_glyphs();
        let mut pens: Vec<Pen> = texts.iter().map(|_| Pen::new(self.scale)).collect();
        let mut advance = 0;
        for (info, position) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
            let pen = &mut pens[owner(info.cluster)];
            pen.origin = (
                x + f64::from(advance + position.x_offset) * self.scale,
                -f64::from(position.y_offset) * self.scale,
            );
            let no_outline = || FontProblem::NoOutline(letter(info.cluster));
            outlines
                .get(GlyphId::new(info.glyph_id))
                .ok_or_else(no_outline)?
                .draw(&DrawOptions::new(), DrawMemory::Scratch, pen)
                .map_err(|_| no_outline())?;
            advance += position.x_advance;
        }
        Ok(Run {
            inks: pens.into_iter().map(Pen::ink).collect(),
            end: x + f64::from(advance) * self.scale,
        })
    }
}

/// A number as a drawing writes it.
pub(crate) fn num(x: f64) -> String {
    let written = format!("{x:.2}");
    let written = written.trim_end_matches('0').trim_end_matches('.');
    if written == "-0" {
        "0".into()
    } else {
        written.into()
    }
}

/// Draws glyph outlines into a lockup's path data, from font units to
/// thousandths of an em, and keeps the box they cover.
struct Pen {
    scale: f64,
    origin: (f64, f64),
    path: String,
    bounds: Option<Bounds>,
}

impl Pen {
    fn new(scale: f64) -> Self {
        Self {
            scale,
            origin: (0.0, 0.0),
            path: String::new(),
            bounds: None,
        }
    }

    fn ink(self) -> Ink {
        Ink {
            path: self.path,
            bounds: self.bounds,
        }
    }

    fn draw(&mut self, command: char, points: &[(f32, f32)]) {
        self.path.push(command);
        for (i, &(x, y)) in points.iter().enumerate() {
            let x = self.origin.0 + f64::from(x) * self.scale;
            let y = self.origin.1 - f64::from(y) * self.scale;
            let space = if i == 0 { "" } else { " " };
            let _ = write!(self.path, "{space}{} {}", num(x), num(y));
            let point = Bounds::point(x, y);
            self.bounds = Some(self.bounds.map_or(point, |b| b.union(point)));
        }
    }
}

impl PathSink for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.draw('M', &[(x, y)]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.draw('L', &[(x, y)]);
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.draw('Q', &[(cx0, cy0), (x, y)]);
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.draw('C', &[(cx0, cy0), (cx1, cy1), (x, y)]);
    }
    fn close(&mut self) {
        self.draw('Z', &[]);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    use std::path::{Path, PathBuf};

    /// A font under `tests/fixtures/fonts`, which its README describes.
    ///
    /// The tests compare positions exactly: each is a whole number of font
    /// units times 0.5 (Cabin has 2000 to the em), and the axes are set
    /// only at their ends, where a variation applies whole. An axis set
    /// between its ends would need a tolerance. The unit counts in the
    /// tests' comments are read with `ttx -t hmtx -t GPOS -t OS/2` and
    /// HarfBuzz's `hb-shape`.
    pub(crate) fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fonts")
            .join(name)
    }

    fn face(name: &str, axes: &[(&str, f32)]) -> Result<Face, FontProblem> {
        let axes = axes.iter().map(|(t, v)| (t.to_string(), *v)).collect();
        Face::new(std::fs::read(fixture(name)).unwrap(), &axes)
    }

    /// `text` set alone in `face`: its ink, and where the pen ends.
    pub(crate) fn alone(face: &Face, text: &str, x: f64) -> Result<(Ink, f64), FontProblem> {
        let run = face.set(&[text], x)?;
        let ink = run.inks.into_iter().next().unwrap();
        Ok((ink, run.end))
    }

    fn cabin() -> Face {
        face("cabin.ttf", &[]).unwrap()
    }

    /// How many contours `ink` draws.
    fn contours_in(ink: &Ink) -> usize {
        ink.path.matches('M').count()
    }

    /// How many contours `text` draws in Cabin.
    fn contours(text: &str) -> usize {
        contours_in(&alone(&cabin(), text, 0.0).unwrap().0)
    }

    #[track_caller]
    fn problem(result: Result<Face, FontProblem>) -> FontProblem {
        match result {
            Err(problem) => problem,
            Ok(_) => panic!("expected a FontProblem, got a face"),
        }
    }

    #[test]
    fn a_woff2_is_unreadable() {
        let woff2 = b"wOF2\x00\x01\x00\x00".to_vec();
        assert_eq!(
            problem(Face::new(woff2, &BTreeMap::new())),
            FontProblem::Unreadable
        );
    }

    #[test]
    fn an_axis_the_font_lacks_is_refused_by_its_tag() {
        assert_eq!(
            problem(face("cabin-bold.ttf", &[("wght", 700.0)])),
            FontProblem::NoAxis("wght".into())
        );
    }

    #[test]
    fn an_axis_set_past_its_range_is_refused_with_the_range() {
        assert_eq!(
            problem(face("cabin.ttf", &[("wght", 900.0)])),
            FontProblem::OutOfRange {
                axis: "wght".into(),
                value: 900.0,
                min: 400.0,
                max: 700.0
            }
        );
    }

    #[test]
    fn an_axis_set_below_its_range_is_refused() {
        assert_eq!(
            problem(face("cabin.ttf", &[("wght", 399.0)])),
            FontProblem::OutOfRange {
                axis: "wght".into(),
                value: 399.0,
                min: 400.0,
                max: 700.0
            }
        );
    }

    #[test]
    fn an_axis_may_be_set_to_either_end_of_its_range() {
        for value in [400.0, 700.0] {
            assert!(face("cabin.ttf", &[("wght", value)]).is_ok(), "{value}");
        }
    }

    // Cabin's A advances 1232 units of 2000 at its default weight, 400, and
    // 1250 at 700.
    #[test]
    fn the_axes_set_the_letters() {
        let bold = face("cabin.ttf", &[("wght", 700.0)]).unwrap();
        assert_eq!(alone(&bold, "A", 0.0).unwrap().1, 625.0);
    }

    #[test]
    fn a_run_ends_its_advance_past_where_it_starts() {
        assert_eq!(alone(&cabin(), "A", 100.0).unwrap().1, 716.0);
    }

    // Unkerned, AV advances 1232 + 1220 units; Cabin kerns the pair by 98.
    #[test]
    fn the_letters_are_kerned() {
        assert_eq!(alone(&cabin(), "AV", 0.0).unwrap().1, 1177.0);
    }

    #[test]
    fn texts_set_together_are_kerned_across_their_join() {
        assert_eq!(cabin().set(&["A", "V"], 0.0).unwrap().end, 1177.0);
    }

    #[test]
    fn each_text_set_together_has_its_own_letters() {
        let run = cabin().set(&["H", "", "HH", ""], 0.0).unwrap();
        let counts: Vec<usize> = run.inks.iter().map(contours_in).collect();
        assert_eq!(counts, [1, 0, 2, 0]);
    }

    #[test]
    fn a_letter_the_font_builds_from_parts_is_set() {
        assert_eq!(contours("\u{e9}"), contours("e") + contours("\u{301}"));
    }

    #[test]
    fn a_letter_the_font_lacks_is_refused_by_the_letter() {
        assert_eq!(
            alone(&cabin(), "Az", 0.0).unwrap_err(),
            FontProblem::NoGlyph('z')
        );
    }

    // The fixture has A but not the combining circumflex (U+0302), nor Â.
    #[test]
    fn a_mark_the_font_lacks_is_refused_by_the_mark() {
        assert_eq!(
            alone(&cabin(), "A\u{302}", 0.0).unwrap_err(),
            FontProblem::NoGlyph('\u{302}')
        );
    }

    // é is two bytes, so a missing letter after it is found by its byte
    // offset, not its place among the letters.
    #[test]
    fn a_letter_the_font_lacks_after_a_wide_one_is_refused_by_the_letter() {
        assert_eq!(
            alone(&cabin(), "\u{e9}z", 0.0).unwrap_err(),
            FontProblem::NoGlyph('z')
        );
    }

    #[test]
    fn a_letter_the_font_has_no_outline_for_is_refused_by_the_letter() {
        let face = face("cabin-bold-no-outlines.ttf", &[]).unwrap();
        assert_eq!(
            alone(&face, "HA", 0.0).unwrap_err(),
            FontProblem::NoOutline('H')
        );
    }

    // Cabin's space advances 450 units, and its outline is empty.
    #[test]
    fn a_space_moves_the_pen_and_draws_nothing() {
        let (ink, end) = alone(&cabin(), " ", 0.0).unwrap();
        assert_eq!((end, ink.bounds), (225.0, None));
    }

    #[test]
    fn the_cap_height_is_in_thousandths_of_an_em() {
        let face = face("cabin-bold-cap-height-1300.ttf", &[]).unwrap();
        assert_eq!(face.cap_height(), 650.0);
    }

    #[test]
    fn letters_stand_on_the_baseline_and_rise_above_it() {
        let bounds = alone(&cabin(), "H", 0.0).unwrap().0.bounds.unwrap();
        assert_eq!((bounds.top, bounds.bottom), (-700.0, 0.0));
    }

    // HarfBuzz sets the acute over Cabin's A 616 units back and 420 up, so
    // the two reach from (7, -917) to (609, 0) between them.
    #[test]
    fn a_mark_sits_where_shaping_puts_it() {
        assert_eq!(
            alone(&cabin(), "\u{c1}", 0.0).unwrap().0.bounds,
            Some(Bounds {
                left: 7.0,
                top: -917.0,
                right: 609.0,
                bottom: 0.0
            })
        );
    }

    // Cabin's H advances 1412 units, and its ink runs from 160 to 1252.
    #[test]
    fn each_letter_is_drawn_from_where_the_one_before_it_ends() {
        let bounds = alone(&cabin(), "HH", 100.0).unwrap().0.bounds.unwrap();
        assert_eq!(bounds.right, 1432.0);
    }

    #[test]
    fn a_font_that_gives_no_cap_height_is_taken_as_0_7_em() {
        let face = face("cabin-bold-no-cap-height.ttf", &[]).unwrap();
        assert_eq!(face.cap_height(), 700.0);
    }

    #[test]
    fn letters_are_drawn_from_where_the_run_starts() {
        let left = |x| alone(&cabin(), "H", x).unwrap().0.bounds.unwrap().left;
        assert_eq!(left(100.0) - left(0.0), 100.0);
    }

    #[test]
    fn a_run_s_path_holds_each_letter_s_contours() {
        assert_eq!((contours("H"), contours("HH")), (1, 2));
    }

    #[test]
    fn a_number_is_written_to_two_places_without_trailing_zeros() {
        for (x, written) in [
            (1.0, "1"),
            (1.5, "1.5"),
            (1.25, "1.25"),
            (1.006, "1.01"),
            (-2.5, "-2.5"),
            (-0.001, "0"),
            (0.0, "0"),
            (1200.0, "1200"),
        ] {
            assert_eq!(num(x), written, "{x}");
        }
    }

    fn drawn(draw: impl FnOnce(&mut Pen)) -> Pen {
        let mut pen = Pen::new(0.5);
        pen.origin = (100.0, 10.0);
        draw(&mut pen);
        pen
    }

    #[test]
    fn the_pen_scales_moves_and_turns_each_point_down() {
        let pen = drawn(|pen| {
            pen.move_to(0.0, 0.0);
            pen.line_to(20.0, 40.0);
            pen.quad_to(2.0, 4.0, 6.0, 8.0);
            pen.curve_to(2.0, 4.0, 6.0, 8.0, 10.0, 12.0);
            pen.close();
        });
        assert_eq!(pen.path, "M100 10L110 -10Q101 8 103 6C101 8 103 6 105 4Z");
    }

    #[test]
    fn the_pen_keeps_the_box_its_points_cover() {
        let pen = drawn(|pen| {
            pen.move_to(0.0, 0.0);
            pen.curve_to(-20.0, 4.0, 60.0, 8.0, 10.0, -12.0);
        });
        assert_eq!(
            pen.bounds,
            Some(Bounds {
                left: 90.0,
                top: 6.0,
                right: 130.0,
                bottom: 16.0
            })
        );
    }

    #[test]
    fn each_problem_shows_what_it_refused() {
        for (problem, shown) in [
            (FontProblem::NoAxis("wght".into()), "\"wght\""),
            (FontProblem::NoGlyph('z'), "'z'"),
            (FontProblem::NoOutline('H'), "'H'"),
            (
                FontProblem::OutOfRange {
                    axis: "wght".into(),
                    value: 900.0,
                    min: 400.0,
                    max: 700.0,
                },
                "900",
            ),
        ] {
            let text = problem.to_string();
            assert!(text.contains(shown), "{problem:?} shows {text:?}");
        }
    }

    #[test]
    fn an_axis_out_of_range_shows_its_range() {
        let text = FontProblem::OutOfRange {
            axis: "wght".into(),
            value: 900.0,
            min: 400.0,
            max: 700.0,
        }
        .to_string();
        assert!(text.contains("400") && text.contains("700"), "{text}");
    }
}
