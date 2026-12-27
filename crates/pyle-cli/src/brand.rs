//! `pyle brand`: a project's brand files, drawn from one spec.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, io_at, write};

mod glyphs;
pub use glyphs::FontProblem;
use glyphs::{Bounds, EM, Face, num};

/// A brand, as its `brand.toml` gives it, each value checked.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Spec {
    /// The project's name, as a reader who cannot see the brand hears it.
    name: String,
    /// The mark, as SVG path data on a 24-unit square.
    mark: String,
    /// The mark the favicon is drawn from, if not `mark`.
    small_mark: Option<String>,
    /// How tall the mark is beside the wordmark, in ems.
    mark_size: f64,
    /// The space between the mark and the wordmark, in ems.
    gap: f64,
    /// The wordmark's parts, in the order they are read.
    wordmark: Vec<Part>,
    light: Colors,
    dark: Colors,
}

/// One run of the wordmark's letters, set in one font and one color.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Part {
    text: String,
    /// The font file, from the spec's folder.
    font: PathBuf,
    /// Each axis the part sets, by its tag, and its value.
    #[serde(default)]
    axes: BTreeMap<String, f32>,
    /// Drawn in the accent, or else in the text color.
    #[serde(default)]
    accent: bool,
}

/// The brand's colors on one of the theme's palettes, each `#rgb` or
/// `#rrggbb`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Colors {
    accent: String,
    text: String,
}

/// `brand.toml` as written, before its values are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    name: String,
    mark: String,
    small_mark: Option<String>,
    mark_size: String,
    gap: String,
    wordmark: Vec<Part>,
    light: WrittenColors,
    dark: WrittenColors,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenColors {
    accent: String,
    text: String,
}

/// A value in a brand's spec that `pyle brand` refuses, with the text it
/// was given.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The name is blank, or holds a control character.
    Name(String),
    /// The mark at `key`, `mark` or `small_mark`, is not SVG path data.
    Mark { key: &'static str, text: String },
    /// The color at `key`, such as `dark.accent`, is not `#rgb` or
    /// `#rrggbb`.
    Color { key: &'static str, text: String },
    /// The length at `key`, such as `gap`, is not a number of ems from 0
    /// to 100.
    Length { key: &'static str, text: String },
    /// The wordmark has no parts.
    NoWordmark,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(text) => write!(f, "name {text:?} is blank or holds a control character"),
            Self::Mark { key, text } => write!(f, "{key} {text:?} is not SVG path data"),
            Self::Color { key, text } => {
                write!(f, "{key} {text:?} is not a color as #rgb or #rrggbb")
            }
            Self::Length { key, text } => {
                write!(
                    f,
                    "{key} {text:?} is not a length from 0 to 100em, such as \"0.3em\""
                )
            }
            Self::NoWordmark => write!(f, "the wordmark has no parts"),
        }
    }
}

/// Why a brand's spec could not be read: it is not the spec's TOML, or a
/// value in it is refused.
#[derive(Debug)]
pub enum SpecError {
    Toml(toml::de::Error),
    Refused(Refused),
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(err) => write!(f, "{err}"),
            Self::Refused(refused) => write!(f, "{refused}"),
        }
    }
}

impl From<Refused> for SpecError {
    fn from(refused: Refused) -> Self {
        Self::Refused(refused)
    }
}

impl Spec {
    pub(crate) fn parse(text: &str) -> Result<Self, SpecError> {
        let written: Written = toml::from_str(text).map_err(SpecError::Toml)?;
        if written.wordmark.is_empty() {
            return Err(Refused::NoWordmark.into());
        }
        Ok(Self {
            name: name(written.name)?,
            mark: path_data("mark", written.mark)?,
            small_mark: written
                .small_mark
                .map(|text| path_data("small_mark", text))
                .transpose()?,
            mark_size: length("mark_size", written.mark_size)?,
            gap: length("gap", written.gap)?,
            wordmark: written.wordmark,
            light: Colors {
                accent: color("light.accent", written.light.accent)?,
                text: color("light.text", written.light.text)?,
            },
            dark: Colors {
                accent: color("dark.accent", written.dark.accent)?,
                text: color("dark.text", written.dark.text)?,
            },
        })
    }
}

/// `text` in ems, if it is a number of ems at least zero, such as
/// `0.3em`, as a site's `Brand` writes it.
fn length(key: &'static str, text: String) -> Result<f64, Refused> {
    match text.strip_suffix("em").map(str::parse::<f64>) {
        Some(Ok(ems)) if (0.0..=100.0).contains(&ems) => Ok(ems),
        _ => Err(Refused::Length { key, text }),
    }
}

/// `text`, if it is a name a reader can hear: not blank, and with no
/// control character.
fn name(text: String) -> Result<String, Refused> {
    if text.trim().is_empty() || text.chars().any(char::is_control) {
        Err(Refused::Name(text))
    } else {
        Ok(text)
    }
}

/// `text`, if it is SVG path data: a move, then commands, numbers, and
/// the whitespace and commas between them, and nothing else.
fn path_data(key: &'static str, text: String) -> Result<String, Refused> {
    let space = |c: char| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C');
    let path_char =
        |c: char| c.is_ascii_digit() || space(c) || ",.+-eEMmLlHhVvCcSsQqTtAaZz".contains(c);
    let opens_with_a_move = text.trim_start_matches(space).starts_with(['M', 'm']);
    if opens_with_a_move && text.chars().all(path_char) {
        Ok(text)
    } else {
        Err(Refused::Mark { key, text })
    }
}

/// `text`, if it is a CSS hex color: `#` and three or six hex digits.
fn color(key: &'static str, text: String) -> Result<String, Refused> {
    let hex = text.strip_prefix('#').unwrap_or_default();
    if matches!(hex.len(), 3 | 6) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(text)
    } else {
        Err(Refused::Color { key, text })
    }
}

/// The opening of a drawing on `view_box` that is one image, named by the
/// brand.
fn image(spec: &Spec, view_box: &str) -> String {
    let name = html_escape::encode_double_quoted_attribute(&spec.name);
    let title = html_escape::encode_text(&spec.name);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view_box}" role="img" aria-label="{name}"><title>{title}</title>"#
    )
}

/// `mark.svg`: the mark alone, in the light accent, named by the brand.
pub(crate) fn mark_svg(spec: &Spec) -> String {
    let (mark, fill) = (&spec.mark, &spec.light.accent);
    let open = image(spec, "0 0 24 24");
    format!("{open}<path fill=\"{fill}\" d=\"{mark}\"/></svg>\n")
}

/// Where a lockup's pieces sit, in thousandths of an em with y down and
/// the wordmark's baseline at 0.
#[derive(Debug)]
pub(crate) struct Lockup {
    /// The box the drawing shows: the mark and the letters, and a margin.
    view_box: Bounds,
    /// The top of the mark.
    mark_top: f64,
    /// Thousandths of an em to one of the mark's 24 units.
    mark_scale: f64,
    /// Each part that draws something: its outlines, and whether it is in
    /// the accent.
    parts: Vec<(String, bool)>,
}

/// The margin a lockup keeps round its mark and its letters.
const MARGIN: f64 = 40.0;

/// The lockup of `spec`, its parts set in `faces`, one to a part.
pub(crate) fn lockup(spec: &Spec, faces: &[Face]) -> Result<Lockup, (usize, FontProblem)> {
    let mark_size = spec.mark_size * EM;
    let mark_top = -faces[0].cap_height() / 2.0 - mark_size / 2.0;
    let mut covered = Bounds {
        left: 0.0,
        top: mark_top,
        right: mark_size,
        bottom: mark_top + mark_size,
    };
    let mut x = mark_size + spec.gap * EM;
    let mut parts = Vec::with_capacity(faces.len());
    let mut first = 0;
    for group in spec
        .wordmark
        .chunk_by(|a, b| a.font == b.font && a.axes == b.axes)
    {
        let texts: Vec<&str> = group.iter().map(|part| part.text.as_str()).collect();
        let run = faces[first]
            .set(&texts, x)
            .map_err(|problem| (first, problem))?;
        first += group.len();
        x = run.end;
        covered.right = covered.right.max(x);
        for (ink, part) in run.inks.into_iter().zip(group) {
            if let Some(bounds) = ink.bounds {
                covered = covered.union(bounds);
                parts.push((ink.path, part.accent));
            }
        }
    }
    Ok(Lockup {
        view_box: covered.grow(MARGIN),
        mark_top,
        mark_scale: mark_size / 24.0,
        parts,
    })
}

/// A lockup as a drawing in one palette's `colors`, named by the brand.
pub(crate) fn lockup_svg(spec: &Spec, lockup: &Lockup, colors: &Colors) -> String {
    let b = lockup.view_box;
    let view_box = [b.left, b.top, b.right - b.left, b.bottom - b.top]
        .map(num)
        .join(" ");
    let (top, scale) = (num(lockup.mark_top), num(lockup.mark_scale));
    let (mark, accent) = (&spec.mark, &colors.accent);
    let mut svg = image(spec, &view_box);
    let _ = write!(
        svg,
        r#"<path fill="{accent}" transform="translate(0 {top}) scale({scale})" d="{mark}"/>"#
    );
    for (path, in_accent) in &lockup.parts {
        let fill = if *in_accent { accent } else { &colors.text };
        let _ = write!(svg, r#"<path fill="{fill}" d="{path}"/>"#);
    }
    svg.push_str("</svg>\n");
    svg
}

/// `favicon.svg`: the small mark, or the mark of a brand with none, in the
/// light accent, and in the dark accent when the browser prefers a dark
/// scheme.
pub(crate) fn favicon_svg(spec: &Spec) -> String {
    let mark = spec.small_mark.as_ref().unwrap_or(&spec.mark);
    let (light, dark) = (&spec.light.accent, &spec.dark.accent);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><style>path{{fill:{light}}}@media (prefers-color-scheme:dark){{path{{fill:{dark}}}}}</style><path d="{mark}"/></svg>
"#
    )
}

/// Writes the brand's files from the spec at `spec`, into the spec's
/// folder, and returns their paths in the order they were written:
/// `mark.svg`, the mark alone; `favicon.svg`, the favicon (the small
/// image a browser shows for a site in its tab and its bookmarks), which
/// is the small mark, or else the mark, in the light accent, or the dark
/// one in a dark scheme; and
/// `lockup-light.svg` and `lockup-dark.svg`, the lockup in each palette's
/// colors with its letters as outlines, for a page that loads no fonts.
pub fn brand(spec: &Path) -> Result<Vec<PathBuf>, Error> {
    let text = fs::read_to_string(spec).map_err(io_at(spec))?;
    let parsed = Spec::parse(&text).map_err(|source| Error::Spec {
        path: spec.to_owned(),
        source,
    })?;
    let dir = spec.parent().unwrap_or(Path::new(""));
    let font = |part: &Part| dir.join(&part.font);
    let faces = parsed
        .wordmark
        .iter()
        .map(|part| {
            let path = font(part);
            let data = fs::read(&path).map_err(io_at(&path))?;
            Face::new(data, &part.axes).map_err(|problem| Error::Font { path, problem })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let lockup = lockup(&parsed, &faces).map_err(|(i, problem)| Error::Font {
        path: font(&parsed.wordmark[i]),
        problem,
    })?;
    let drawings = [
        ("mark.svg", mark_svg(&parsed)),
        ("favicon.svg", favicon_svg(&parsed)),
        (
            "lockup-light.svg",
            lockup_svg(&parsed, &lockup, &parsed.light),
        ),
        (
            "lockup-dark.svg",
            lockup_svg(&parsed, &lockup, &parsed.dark),
        ),
    ]
    .map(|(file, svg)| (dir.join(file), dir.join(format!(".{file}.pyle-new")), svg));
    for (path, _, _) in &drawings {
        if fs::symlink_metadata(path).is_ok_and(|meta| !meta.is_file()) {
            return Err(Error::NotAFile(path.clone()));
        }
    }
    let staged = drawings
        .iter()
        .try_for_each(|(_, staging, svg)| write(staging, svg.clone()))
        .and_then(|()| {
            drawings
                .iter()
                .try_for_each(|(path, staging, _)| fs::rename(staging, path).map_err(io_at(path)))
        });
    if let Err(err) = staged {
        // Best effort: the error that stopped the write is the one to report.
        for (_, staging, _) in &drawings {
            let _ = fs::remove_file(staging);
        }
        return Err(err);
    }
    Ok(drawings.into_iter().map(|(path, _, _)| path).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use glyphs::tests::alone;

    #[test]
    fn six_hex_digits_are_a_color() {
        assert_eq!(color("dark.accent", "#c0392B".into()), Ok("#c0392B".into()));
    }

    #[test]
    fn three_hex_digits_are_a_color() {
        assert_eq!(color("dark.accent", "#fa0".into()), Ok("#fa0".into()));
    }

    #[test]
    fn a_color_that_is_not_hex_is_refused_by_its_key_and_text() {
        for text in [
            "red", "c0392b", "#c0392", "#c0392g", "#c0392b}", "#", "#ffff", "",
        ] {
            assert_eq!(
                color("dark.accent", text.into()),
                Err(Refused::Color {
                    key: "dark.accent",
                    text: text.into()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn every_command_and_every_form_of_number_is_path_data() {
        let text = "M1.5e-2,3 L-4+5 H1V2C1 2 3 4 5 6S1 2 3 4Q1 2 3 4T1 2A1 1 0 0 1 2 2Z \
                    m.5 1l1 1h1v1c1 1 1 1 1 1s1 1 1 1q1 1 1 1t1 1a1 1 0 0 1 1 1E2z";
        assert_eq!(path_data("mark", text.into()), Ok(text.into()));
    }

    #[test]
    fn text_that_is_not_path_data_is_refused_by_its_text() {
        for text in [
            "",
            " ",
            r#"<path d="M3 3"/>"#,
            "M3 3;",
            "url(#a)",
            "M3\u{a0}3",
        ] {
            assert_eq!(
                path_data("mark", text.into()),
                Err(Refused::Mark {
                    key: "mark",
                    text: text.into()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn path_data_may_break_over_lines_and_tabs() {
        let text = "\n\tM3 3h18\r\n\tv18\x0CH3z\n";
        assert_eq!(path_data("mark", text.into()), Ok(text.into()));
    }

    #[test]
    fn path_data_that_does_not_open_with_a_move_is_refused() {
        for text in ["e", "1 2", "zz", "L1 1", "z M3 3"] {
            assert_eq!(
                path_data("mark", text.into()),
                Err(Refused::Mark {
                    key: "mark",
                    text: text.into()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_name_is_its_text() {
        assert_eq!(name("cqa-grader".into()), Ok("cqa-grader".into()));
    }

    #[test]
    fn a_blank_name_or_one_with_a_control_character_is_refused() {
        for text in ["", "  ", "a\u{1}b", "a\nb", "a\tb", "a\u{7f}"] {
            assert_eq!(
                name(text.into()),
                Err(Refused::Name(text.into())),
                "{text:?}"
            );
        }
    }

    const SPEC: &str = r##"
name = "project-name"
mark = "M3 3h18v18H3z"
mark_size = "1em"
gap = "0.3em"

[[wordmark]]
text = "A"
font = "cabin.ttf"
accent = true

[[wordmark]]
text = "V"
font = "cabin.ttf"
axes = { wght = 700 }

[light]
accent = "#c0392b"
text = "#1f2a44"

[dark]
accent = "#f2d16b"
text = "#f3f1e8"
"##;

    fn spec() -> Spec {
        Spec::parse(SPEC).unwrap()
    }

    /// What `Spec::parse` refused in `text`.
    #[track_caller]
    fn refused(text: &str) -> Refused {
        match Spec::parse(text) {
            Err(SpecError::Refused(refused)) => refused,
            other => panic!("expected SpecError::Refused, got {other:?}"),
        }
    }

    /// The text at the span of the TOML error `Spec::parse` gives for
    /// `text`.
    #[track_caller]
    fn toml_error_at(text: &str) -> &str {
        match Spec::parse(text) {
            Err(SpecError::Toml(err)) => &text[err.span().expect("a span")],
            other => panic!("expected SpecError::Toml, got {other:?}"),
        }
    }

    #[test]
    fn a_mark_that_is_not_path_data_is_refused_in_the_spec() {
        assert_eq!(
            refused(&SPEC.replace("M3 3h18v18H3z", "M3 3;")),
            Refused::Mark {
                key: "mark",
                text: "M3 3;".into()
            }
        );
    }

    #[test]
    fn a_color_that_is_not_hex_is_refused_in_the_spec_by_its_key() {
        assert_eq!(
            refused(&SPEC.replace("#f2d16b", "gold")),
            Refused::Color {
                key: "dark.accent",
                text: "gold".into()
            }
        );
    }

    #[test]
    fn the_light_accent_is_checked_as_light_accent() {
        assert_eq!(
            refused(&SPEC.replace("#c0392b", "red")),
            Refused::Color {
                key: "light.accent",
                text: "red".into()
            }
        );
    }

    #[test]
    fn a_blank_name_is_refused_in_the_spec() {
        assert_eq!(
            refused(&SPEC.replace("\"project-name\"", "\" \"")),
            Refused::Name(" ".into())
        );
    }

    #[test]
    fn a_mark_written_over_lines_is_read() {
        let text = SPEC.replace("\"M3 3h18v18H3z\"", "\"\"\"\nM3 3h18\nv18H3z\"\"\"");
        assert_eq!(Spec::parse(&text).unwrap().mark, "M3 3h18\nv18H3z");
    }

    #[test]
    fn a_key_the_spec_does_not_know_is_refused_at_the_key() {
        assert_eq!(
            toml_error_at(&format!("{SPEC}\n[sepia]\naccent = \"#000\"\n")),
            "sepia"
        );
    }

    #[test]
    fn a_key_a_palette_does_not_know_is_refused_at_the_key() {
        assert_eq!(
            toml_error_at(&SPEC.replace("[dark]", "[dark]\nbackground = \"#000\"")),
            "background"
        );
    }

    #[test]
    fn each_refusal_shows_the_text_it_refused() {
        for (refused, quoted) in [
            (Refused::Name("a\u{1}b".into()), r#""a\u{1}b""#),
            (
                Refused::Mark {
                    key: "mark",
                    text: "e".into(),
                },
                r#""e""#,
            ),
            (
                Refused::Color {
                    key: "dark.accent",
                    text: "gold".into(),
                },
                r#""gold""#,
            ),
            (
                Refused::Length {
                    key: "gap",
                    text: "3px".into(),
                },
                r#""3px""#,
            ),
        ] {
            let shown = refused.to_string();
            assert!(shown.contains(quoted), "{refused:?} shows {shown:?}");
        }
    }

    #[test]
    fn a_refused_color_shows_its_key() {
        let shown = Refused::Color {
            key: "dark.accent",
            text: "gold".into(),
        }
        .to_string();
        assert!(shown.contains("dark.accent"), "{shown}");
    }

    #[test]
    fn a_refused_mark_shows_its_key() {
        let shown = Refused::Mark {
            key: "small_mark",
            text: "e".into(),
        }
        .to_string();
        assert!(shown.contains("small_mark"), "{shown}");
    }

    #[test]
    fn a_refused_length_shows_its_key() {
        let shown = Refused::Length {
            key: "mark_size",
            text: "3px".into(),
        }
        .to_string();
        assert!(shown.contains("mark_size"), "{shown}");
    }

    #[test]
    fn a_spec_error_shows_what_was_refused() {
        let shown = SpecError::Refused(Refused::Mark {
            key: "mark",
            text: "e".into(),
        })
        .to_string();
        assert!(shown.contains(r#""e""#), "{shown}");
    }

    // Wiring: a TOML error is shown as toml shows it, with its line.
    #[test]
    fn a_spec_error_from_toml_is_shown_as_toml_shows_it() {
        let err = toml::from_str::<Written>("=").err().unwrap();
        assert_eq!(SpecError::Toml(err.clone()).to_string(), err.to_string());
    }

    /// The SVG, parsed as a browser parses one inline in a page.
    fn parse_svg(svg: &str) -> scraper::Html {
        scraper::Html::parse_fragment(svg)
    }

    fn select<'a>(doc: &'a scraper::Html, css: &str) -> scraper::ElementRef<'a> {
        let selector = scraper::Selector::parse(css).unwrap();
        let mut found = doc.select(&selector);
        let first = found.next().unwrap_or_else(|| panic!("no {css}"));
        assert!(found.next().is_none(), "more than one {css}");
        first
    }

    fn attr(svg: &str, css: &str, name: &str) -> Option<String> {
        select(&parse_svg(svg), css).attr(name).map(str::to_string)
    }

    fn text(svg: &str, css: &str) -> String {
        select(&parse_svg(svg), css).text().collect()
    }

    /// The names of the SVG's elements, in document order.
    fn elements(svg: &str) -> Vec<String> {
        let doc = parse_svg(svg);
        select(&doc, "svg")
            .descendants()
            .filter_map(scraper::ElementRef::wrap)
            .map(|e| e.value().name().to_string())
            .collect()
    }

    fn named(name: &str) -> Spec {
        Spec {
            name: name.into(),
            ..spec()
        }
    }

    // A browser reads a standalone .svg as XML, where an HTML parse forgives
    // what XML does not: a missing namespace, and `viewBox` in the wrong
    // case. So the root's opening is held as text.
    #[test]
    fn each_drawing_opens_as_an_svg_document_on_a_24_unit_square() {
        for svg in [mark_svg(&spec()), favicon_svg(&spec())] {
            assert!(
                svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24""#),
                "{svg}"
            );
        }
    }

    #[test]
    fn the_mark_is_drawn_in_the_light_accent() {
        assert_eq!(
            attr(&mark_svg(&spec()), "path", "fill").as_deref(),
            Some("#c0392b")
        );
    }

    #[test]
    fn the_mark_is_the_spec_s_path_data() {
        assert_eq!(
            attr(&mark_svg(&spec()), "path", "d").as_deref(),
            Some("M3 3h18v18H3z")
        );
    }

    #[test]
    fn the_mark_is_an_image_named_by_the_brand() {
        let svg = mark_svg(&named("cqa & \"grader\""));
        assert_eq!(
            (attr(&svg, "svg", "role"), attr(&svg, "svg", "aria-label")),
            (Some("img".into()), Some("cqa & \"grader\"".into())),
            "{svg}"
        );
    }

    #[test]
    fn the_mark_has_the_brand_s_name_as_its_title() {
        let svg = mark_svg(&named("cqa <&> </title> grader"));
        assert_eq!(
            text(&svg, "svg > title"),
            "cqa <&> </title> grader",
            "{svg}"
        );
    }

    #[test]
    fn the_mark_holds_its_title_and_its_path_and_nothing_else() {
        assert_eq!(elements(&mark_svg(&spec())), ["svg", "title", "path"]);
    }

    /// The favicon's colors are its stylesheet, so the rules are the claim.
    fn favicon_style() -> String {
        text(&favicon_svg(&spec()), "svg > style")
    }

    #[test]
    fn the_favicon_fills_the_mark_with_the_light_accent() {
        let style = favicon_style();
        assert!(style.starts_with("path{fill:#c0392b}"), "{style}");
    }

    #[test]
    fn the_favicon_fills_it_with_the_dark_accent_in_a_dark_scheme() {
        let style = favicon_style();
        assert!(
            style.ends_with("@media (prefers-color-scheme:dark){path{fill:#f2d16b}}"),
            "{style}"
        );
    }

    #[test]
    fn the_favicon_draws_the_spec_s_path_data() {
        assert_eq!(
            attr(&favicon_svg(&spec()), "path", "d").as_deref(),
            Some("M3 3h18v18H3z")
        );
    }

    #[test]
    fn a_brand_s_small_mark_is_its_favicon_s_alone() {
        let text = SPEC.replacen("mark_size", "small_mark = \"M1 1h22v22H1z\"\nmark_size", 1);
        let spec = Spec::parse(&text).unwrap();
        assert_eq!(
            [
                mark_svg(&spec),
                favicon_svg(&spec),
                lockup_svg(&spec, &laid_out(&spec), &spec.light),
            ]
            .map(|svg| attr(&svg, "path:first-of-type", "d")),
            ["M3 3h18v18H3z", "M1 1h22v22H1z", "M3 3h18v18H3z"].map(|d| Some(d.to_string()))
        );
    }

    #[test]
    fn a_small_mark_that_is_not_path_data_is_refused_by_its_key() {
        let text = SPEC.replacen("mark_size", "small_mark = \"M3 3;\"\nmark_size", 1);
        assert_eq!(
            refused(&text),
            Refused::Mark {
                key: "small_mark",
                text: "M3 3;".into()
            }
        );
    }

    #[test]
    fn the_favicon_holds_its_style_and_its_path_and_nothing_else() {
        assert_eq!(elements(&favicon_svg(&spec())), ["svg", "style", "path"]);
    }

    /// A brand folder with `brand.toml` holding `spec`, and the font it
    /// names.
    fn folder(spec: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("brand.toml");
        fs::write(&path, spec).unwrap();
        fs::copy(
            glyphs::tests::fixture("cabin.ttf"),
            dir.path().join("cabin.ttf"),
        )
        .unwrap();
        (dir, path)
    }

    #[test]
    fn brand_returns_the_mark_the_favicon_then_the_lockups_beside_the_spec() {
        let (dir, spec) = folder(SPEC);
        assert_eq!(
            brand(&spec).unwrap(),
            [
                "mark.svg",
                "favicon.svg",
                "lockup-light.svg",
                "lockup-dark.svg"
            ]
            .map(|f| dir.path().join(f))
        );
    }

    // Wiring: each drawing goes to its own file, not another's.
    #[test]
    fn brand_writes_each_drawing_to_its_file() {
        let (dir, spec) = folder(SPEC);
        brand(&spec).unwrap();
        let read = |f: &str| fs::read_to_string(dir.path().join(f)).unwrap();
        let s = self::spec();
        let lockup = laid_out(&s);
        assert_eq!(
            [
                "mark.svg",
                "favicon.svg",
                "lockup-light.svg",
                "lockup-dark.svg"
            ]
            .map(read),
            [
                mark_svg(&s),
                favicon_svg(&s),
                lockup_svg(&s, &lockup, &s.light),
                lockup_svg(&s, &lockup, &s.dark)
            ]
        );
    }

    #[test]
    fn a_missing_font_is_an_io_error_naming_it() {
        let (dir, spec) = folder(SPEC);
        fs::remove_file(dir.path().join("cabin.ttf")).unwrap();
        match brand(&spec) {
            Err(Error::Io { path, .. }) => assert_eq!(path, dir.path().join("cabin.ttf")),
            other => panic!("expected Error::Io, got {other:?}"),
        }
    }

    #[test]
    fn a_font_that_cannot_be_read_is_refused_by_its_path() {
        let (dir, spec) = folder(SPEC);
        fs::write(dir.path().join("cabin.ttf"), "wOF2").unwrap();
        match brand(&spec) {
            Err(Error::Font { path, problem }) => assert_eq!(
                (path, problem),
                (dir.path().join("cabin.ttf"), FontProblem::Unreadable)
            ),
            other => panic!("expected Error::Font, got {other:?}"),
        }
    }

    #[test]
    fn a_letter_a_font_lacks_is_refused_by_the_font_s_path() {
        let (dir, spec) = folder(&SPEC.replace(
            "text = \"V\"\nfont = \"cabin.ttf\"",
            "text = \"Vz\"\nfont = \"second.ttf\"",
        ));
        fs::copy(dir.path().join("cabin.ttf"), dir.path().join("second.ttf")).unwrap();
        match brand(&spec) {
            Err(Error::Font { path, problem }) => assert_eq!(
                (path, problem),
                (dir.path().join("second.ttf"), FontProblem::NoGlyph('z'))
            ),
            other => panic!("expected Error::Font, got {other:?}"),
        }
    }

    #[test]
    fn a_refused_font_writes_nothing() {
        let (dir, spec) = folder(SPEC);
        fs::write(dir.path().join("cabin.ttf"), "wOF2").unwrap();
        let _ = brand(&spec);
        assert_eq!(crate::tests::names(dir.path()), ["brand.toml", "cabin.ttf"]);
    }

    // --- the spec's lockup keys ---

    #[test]
    fn a_length_is_its_number_of_ems() {
        assert_eq!(length("gap", "0.3em".into()), Ok(0.3));
    }

    #[test]
    fn a_length_of_zero_ems_is_read() {
        assert_eq!(length("gap", "0em".into()), Ok(0.0));
    }

    #[test]
    fn a_length_of_a_hundred_ems_is_read() {
        assert_eq!(length("gap", "100em".into()), Ok(100.0));
    }

    #[test]
    fn a_length_past_a_hundred_ems_is_refused() {
        assert_eq!(
            length("gap", "100.01em".into()),
            Err(Refused::Length {
                key: "gap",
                text: "100.01em".into()
            })
        );
    }

    #[test]
    fn a_length_not_in_ems_or_below_zero_is_refused_by_its_key_and_text() {
        for text in [
            "0.3px", "0.3", "em", "-1em", "1 em", " 1em", "NaNem", "infem", "",
        ] {
            assert_eq!(
                length("gap", text.into()),
                Err(Refused::Length {
                    key: "gap",
                    text: text.into()
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn the_gap_is_checked_as_gap() {
        assert_eq!(
            refused(&SPEC.replace("\"0.3em\"", "\"3px\"")),
            Refused::Length {
                key: "gap",
                text: "3px".into()
            }
        );
    }

    #[test]
    fn the_mark_size_is_checked_as_mark_size() {
        assert_eq!(
            refused(&SPEC.replace("\"1em\"", "\"1rem\"")),
            Refused::Length {
                key: "mark_size",
                text: "1rem".into()
            }
        );
    }

    #[test]
    fn a_wordmark_with_no_parts_is_refused() {
        let text = format!(
            "wordmark = []\n{}",
            &SPEC[..SPEC.find("[[wordmark]]").unwrap()]
        ) + &SPEC[SPEC.find("[light]").unwrap()..];
        assert_eq!(refused(&text), Refused::NoWordmark);
    }

    #[test]
    fn a_part_is_read_with_its_font_its_axes_and_its_color() {
        assert_eq!(
            spec().wordmark[1],
            Part {
                text: "V".into(),
                font: "cabin.ttf".into(),
                axes: BTreeMap::from([("wght".into(), 700.0)]),
                accent: false
            }
        );
    }

    #[test]
    fn a_part_that_says_nothing_has_no_axes_and_is_in_the_text_color() {
        let text = SPEC.replace("axes = { wght = 700 }\n", "");
        let part = &Spec::parse(&text).unwrap().wordmark[1];
        assert_eq!((part.axes.is_empty(), part.accent), (true, false));
    }

    #[test]
    fn the_text_colors_are_checked_by_their_keys() {
        for (color, key) in [("#1f2a44", "light.text"), ("#f3f1e8", "dark.text")] {
            assert_eq!(
                refused(&SPEC.replace(color, "ink")),
                Refused::Color {
                    key,
                    text: "ink".into()
                }
            );
        }
    }

    #[test]
    fn a_key_a_part_does_not_know_is_refused_at_the_key() {
        assert_eq!(
            toml_error_at(&SPEC.replace("accent = true", "accent = true\nsize = 2")),
            "size"
        );
    }

    // --- the lockup ---

    /// The spec's parts, each set in its fixture font.
    fn faces(spec: &Spec) -> Vec<Face> {
        spec.wordmark
            .iter()
            .map(|part| {
                let data = fs::read(glyphs::tests::fixture(part.font.to_str().unwrap())).unwrap();
                Face::new(data, &part.axes).unwrap()
            })
            .collect()
    }

    fn laid_out(spec: &Spec) -> Lockup {
        lockup(spec, &faces(spec)).unwrap()
    }

    /// `text` as a spec, with its values checked.
    fn parsed(text: &str) -> Spec {
        Spec::parse(text).unwrap()
    }

    // Cabin's capitals are 700 thousandths of an em tall, so their middle
    // is at -350, and a mark 1em tall reaches 500 above it.
    #[test]
    fn the_mark_is_centred_on_the_middle_of_the_capitals() {
        assert_eq!(laid_out(&spec()).mark_top, -850.0);
    }

    #[test]
    fn the_mark_is_mark_size_tall() {
        let lockup = laid_out(&parsed(&SPEC.replace("\"1em\"", "\"1.2em\"")));
        assert_eq!(lockup.mark_scale * 24.0, 1200.0);
    }

    #[test]
    fn the_first_part_starts_a_gap_past_the_mark() {
        let s = spec();
        let lockup = laid_out(&s);
        assert_eq!(
            lockup.parts[0].0,
            alone(&faces(&s)[0], "A", 1300.0).unwrap().0.path
        );
    }

    // Cabin kerns AV by 98 units. Parts in one font at the same axes are
    // shaped together, as a browser shapes spans in one face, so the V
    // starts at 1300 + (1232 - 98) / 2.
    #[test]
    fn parts_in_one_face_are_kerned_across_their_join() {
        let s = parsed(&SPEC.replace("axes = { wght = 700 }\n", ""));
        let lockup = laid_out(&s);
        assert_eq!(
            lockup.parts[1].0,
            alone(&faces(&s)[1], "V", 1867.0).unwrap().0.path
        );
    }

    // Cabin kerns AV, but parts in different faces are shaped apart, as a
    // browser shapes them, so the V follows the A's whole advance:
    // 1300 + 1232 / 2.
    #[test]
    fn each_part_starts_where_the_one_before_it_ends_unkerned() {
        let s = spec();
        let lockup = laid_out(&s);
        assert_eq!(
            lockup.parts[1].0,
            alone(&faces(&s)[1], "V", 1916.0).unwrap().0.path
        );
    }

    #[test]
    fn each_part_keeps_whether_it_is_in_the_accent() {
        let accents: Vec<bool> = laid_out(&spec()).parts.iter().map(|p| p.1).collect();
        assert_eq!(accents, [true, false]);
    }

    // The mark runs from -850 to 150, the letters from -700 to 0, and the
    // V (in the bold, 1238 of 2000 units) ends at 1300 + 616 + 619.
    #[test]
    fn the_view_box_holds_the_mark_and_the_letters_and_a_margin() {
        assert_eq!(
            laid_out(&spec()).view_box,
            Bounds {
                left: -40.0,
                top: -890.0,
                right: 2575.0,
                bottom: 190.0
            }
        );
    }

    #[test]
    fn the_view_box_reaches_letters_taller_than_the_mark() {
        let lockup = laid_out(&parsed(&SPEC.replace("\"1em\"", "\"0.5em\"")));
        assert_eq!(
            (lockup.view_box.top, lockup.view_box.bottom),
            (-740.0, 40.0)
        );
    }

    #[test]
    fn a_part_a_face_refuses_is_given_by_its_place() {
        let text = SPEC.replace("text = \"V\"", "text = \"z\"");
        let spec = Spec::parse(&text).unwrap();
        assert_eq!(
            lockup(&spec, &faces(&spec)).unwrap_err(),
            (1, FontProblem::NoGlyph('z'))
        );
    }

    fn drawn(spec: &Spec, colors: &Colors) -> String {
        lockup_svg(spec, &laid_out(spec), colors)
    }

    fn light() -> String {
        let s = spec();
        drawn(&s, &s.light)
    }

    #[test]
    fn a_lockup_opens_as_an_svg_document_on_its_view_box() {
        let svg = light();
        assert!(
            svg.starts_with(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -890 2615 1080""#
            ),
            "{svg}"
        );
    }

    #[test]
    fn a_lockup_is_an_image_named_by_the_brand() {
        let svg = light();
        assert_eq!(
            (
                attr(&svg, "svg", "role"),
                attr(&svg, "svg", "aria-label"),
                text(&svg, "svg > title")
            ),
            (
                Some("img".into()),
                Some("project-name".into()),
                "project-name".into()
            )
        );
    }

    #[test]
    fn a_lockup_holds_its_title_its_mark_and_a_path_for_each_part() {
        assert_eq!(elements(&light()), ["svg", "title", "path", "path", "path"]);
    }

    /// The `n`th path's attribute `name`, counting from 1.
    fn path_attr(svg: &str, n: usize, name: &str) -> Option<String> {
        attr(svg, &format!("path:nth-of-type({n})"), name)
    }

    #[test]
    fn the_lockup_s_mark_is_the_spec_s_path_data_in_the_accent() {
        let svg = light();
        assert_eq!(
            (path_attr(&svg, 1, "d"), path_attr(&svg, 1, "fill")),
            (Some("M3 3h18v18H3z".into()), Some("#c0392b".into()))
        );
    }

    #[test]
    fn the_lockup_s_mark_is_scaled_to_its_size_and_moved_to_its_top() {
        assert_eq!(
            path_attr(&light(), 1, "transform").as_deref(),
            Some("translate(0 -850) scale(41.67)")
        );
    }

    #[test]
    fn each_part_is_its_outlines_in_the_accent_or_the_text_color() {
        let s = spec();
        let lockup = laid_out(&s);
        let svg = lockup_svg(&s, &lockup, &s.light);
        assert_eq!(
            [2, 3].map(|n| (path_attr(&svg, n, "d"), path_attr(&svg, n, "fill"))),
            [
                (Some(lockup.parts[0].0.clone()), Some("#c0392b".into())),
                (Some(lockup.parts[1].0.clone()), Some("#1f2a44".into()))
            ]
        );
    }

    #[test]
    fn the_dark_lockup_is_in_the_dark_colors() {
        let s = spec();
        let svg = drawn(&s, &s.dark);
        assert_eq!(
            [1, 2, 3].map(|n| path_attr(&svg, n, "fill")),
            [
                Some("#f2d16b".into()),
                Some("#f2d16b".into()),
                Some("#f3f1e8".into())
            ]
        );
    }

    #[test]
    fn a_part_that_draws_nothing_has_no_path() {
        let s = Spec::parse(&SPEC.replace("text = \"V\"", "text = \"\"")).unwrap();
        let svg = drawn(&s, &s.light);
        assert_eq!(elements(&svg), ["svg", "title", "path", "path"]);
    }

    #[test]
    fn a_lockup_s_name_is_escaped() {
        let name = "cqa <&> </title> \"grader\"";
        let s = named(name);
        let svg = drawn(&s, &s.light);
        assert_eq!(
            (attr(&svg, "svg", "aria-label"), text(&svg, "svg > title")),
            (Some(name.into()), name.into())
        );
    }

    #[test]
    fn a_folder_where_a_drawing_goes_is_refused_by_its_path() {
        let (dir, spec) = folder(SPEC);
        let favicon = dir.path().join("favicon.svg");
        fs::create_dir(&favicon).unwrap();
        match brand(&spec) {
            Err(Error::NotAFile(path)) => assert_eq!(path, favicon),
            other => panic!("expected Error::NotAFile, got {other:?}"),
        }
    }

    #[test]
    fn a_refused_drawing_leaves_the_other_as_it_was() {
        let (dir, spec) = folder(SPEC);
        fs::write(dir.path().join("mark.svg"), "old").unwrap();
        fs::create_dir(dir.path().join("favicon.svg")).unwrap();
        let _ = brand(&spec);
        assert_eq!(
            fs::read_to_string(dir.path().join("mark.svg")).unwrap(),
            "old"
        );
    }

    #[test]
    fn a_spec_that_does_not_parse_is_a_spec_error_naming_it() {
        let (_dir, spec) = folder(&SPEC.replace("mark =", "marks ="));
        match brand(&spec) {
            Err(Error::Spec { path, .. }) => assert_eq!(path, spec),
            other => panic!("expected Error::Spec, got {other:?}"),
        }
    }

    #[test]
    fn a_missing_spec_is_an_io_error_naming_it() {
        let (dir, _) = folder(SPEC);
        let missing = dir.path().join("missing.toml");
        match brand(&missing) {
            Err(Error::Io { path, .. }) => assert_eq!(path, missing),
            other => panic!("expected Error::Io, got {other:?}"),
        }
    }
}
