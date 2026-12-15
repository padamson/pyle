//! `pyle brand`: a project's brand files, drawn from one spec.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, io_at, write};

/// A brand, as its `brand.toml` gives it, each value checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Spec {
    /// The project's name, as a reader who cannot see the brand hears it.
    name: String,
    /// The mark, as SVG path data on a 24-unit square.
    mark: String,
    light: Colors,
    dark: Colors,
}

/// The brand's colors on one of the theme's palettes, each `#rgb` or
/// `#rrggbb`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Colors {
    accent: String,
}

/// `brand.toml` as written, before its values are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    name: String,
    mark: String,
    light: WrittenColors,
    dark: WrittenColors,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenColors {
    accent: String,
}

/// A value in a brand's spec that `pyle brand` refuses, with the text it
/// was given.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The name is blank, or holds a control character.
    Name(String),
    /// The mark is not SVG path data.
    Mark(String),
    /// The color at `key`, such as `dark.accent`, is not `#rgb` or
    /// `#rrggbb`.
    Color { key: &'static str, text: String },
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(text) => write!(f, "name {text:?} is blank or holds a control character"),
            Self::Mark(text) => write!(f, "mark {text:?} is not SVG path data"),
            Self::Color { key, text } => {
                write!(f, "{key} {text:?} is not a color as #rgb or #rrggbb")
            }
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
        Ok(Self {
            name: name(written.name)?,
            mark: path_data(written.mark)?,
            light: Colors {
                accent: color("light.accent", written.light.accent)?,
            },
            dark: Colors {
                accent: color("dark.accent", written.dark.accent)?,
            },
        })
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
fn path_data(text: String) -> Result<String, Refused> {
    let space = |c: char| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C');
    let path_char =
        |c: char| c.is_ascii_digit() || space(c) || ",.+-eEMmLlHhVvCcSsQqTtAaZz".contains(c);
    let opens_with_a_move = text.trim_start_matches(space).starts_with(['M', 'm']);
    if opens_with_a_move && text.chars().all(path_char) {
        Ok(text)
    } else {
        Err(Refused::Mark(text))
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

/// `mark.svg`: the mark alone, in the light accent, named by the brand.
pub(crate) fn mark_svg(spec: &Spec) -> String {
    let name = html_escape::encode_double_quoted_attribute(&spec.name);
    let title = html_escape::encode_text(&spec.name);
    let (mark, fill) = (&spec.mark, &spec.light.accent);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" role="img" aria-label="{name}"><title>{title}</title><path fill="{fill}" d="{mark}"/></svg>
"#
    )
}

/// `favicon.svg`: the mark in the light accent, and in the dark accent
/// when the browser prefers a dark scheme.
pub(crate) fn favicon_svg(spec: &Spec) -> String {
    let mark = &spec.mark;
    let (light, dark) = (&spec.light.accent, &spec.dark.accent);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><style>path{{fill:{light}}}@media (prefers-color-scheme:dark){{path{{fill:{dark}}}}}</style><path d="{mark}"/></svg>
"#
    )
}

/// Writes the brand's files from the spec at `spec`, into the spec's
/// folder, and returns their paths in the order they were written:
/// `mark.svg`, the mark alone, and `favicon.svg`, the favicon (the small
/// image a browser shows for a site in its tab and its bookmarks), which
/// is the mark in the light accent, or the dark one in a dark scheme.
pub fn brand(spec: &Path) -> Result<Vec<PathBuf>, Error> {
    let text = fs::read_to_string(spec).map_err(io_at(spec))?;
    let parsed = Spec::parse(&text).map_err(|source| Error::Spec {
        path: spec.to_owned(),
        source,
    })?;
    let dir = spec.parent().unwrap_or(Path::new(""));
    let drawings = [
        ("mark.svg", mark_svg(&parsed)),
        ("favicon.svg", favicon_svg(&parsed)),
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
        assert_eq!(path_data(text.into()), Ok(text.into()));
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
                path_data(text.into()),
                Err(Refused::Mark(text.into())),
                "{text:?}"
            );
        }
    }

    #[test]
    fn path_data_may_break_over_lines_and_tabs() {
        let text = "\n\tM3 3h18\r\n\tv18\x0CH3z\n";
        assert_eq!(path_data(text.into()), Ok(text.into()));
    }

    #[test]
    fn path_data_that_does_not_open_with_a_move_is_refused() {
        for text in ["e", "1 2", "zz", "L1 1", "z M3 3"] {
            assert_eq!(
                path_data(text.into()),
                Err(Refused::Mark(text.into())),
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

[light]
accent = "#c0392b"

[dark]
accent = "#f2d16b"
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
            Refused::Mark("M3 3;".into())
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
            (Refused::Mark("e".into()), r#""e""#),
            (
                Refused::Color {
                    key: "dark.accent",
                    text: "gold".into(),
                },
                r#""gold""#,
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
    fn a_spec_error_shows_what_was_refused() {
        let shown = SpecError::Refused(Refused::Mark("e".into())).to_string();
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
        let svg = mark_svg(&named("cqa <&> grader"));
        assert_eq!(text(&svg, "svg > title"), "cqa <&> grader", "{svg}");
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
    fn the_favicon_holds_its_style_and_its_path_and_nothing_else() {
        assert_eq!(elements(&favicon_svg(&spec())), ["svg", "style", "path"]);
    }

    /// A brand folder with `brand.toml` holding `spec`.
    fn folder(spec: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("brand.toml");
        fs::write(&path, spec).unwrap();
        (dir, path)
    }

    #[test]
    fn brand_returns_the_mark_then_the_favicon_beside_the_spec() {
        let (dir, spec) = folder(SPEC);
        assert_eq!(
            brand(&spec).unwrap(),
            [dir.path().join("mark.svg"), dir.path().join("favicon.svg")]
        );
    }

    // Wiring: each drawing goes to its own file, not the other's.
    #[test]
    fn brand_writes_each_drawing_to_its_file() {
        let (dir, spec) = folder(SPEC);
        brand(&spec).unwrap();
        let read = |f: &str| fs::read_to_string(dir.path().join(f)).unwrap();
        assert_eq!(
            (read("mark.svg"), read("favicon.svg")),
            (mark_svg(&self::spec()), favicon_svg(&self::spec()))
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
