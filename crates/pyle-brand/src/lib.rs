//! A brand's files, drawn from the `Brand` and the `Theme` a site already
//! has: [`draw`] writes its mark, its favicon (the small image a browser
//! shows for a site in its tab and its bookmarks), and its lockups as SVG,
//! with the wordmark's letters as outlines.
//!
//! It is for the script that designs a brand, which a project keeps so the
//! design can be changed later. pyle's own is `examples/pyle.rs`, beside this
//! crate's `src/`.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use pyle::{Brand, Palette, Theme};

mod glyphs;
pub use glyphs::FontProblem;
use glyphs::{Bounds, EM, Face, num};

/// What the files are drawn from, each value checked.
#[derive(Clone, Debug, PartialEq)]
struct Spec {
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
#[derive(Clone, Debug, PartialEq)]
struct Part {
    text: String,
    /// The font file.
    font: PathBuf,
    /// Each axis the part sets, by its tag, and its value.
    axes: BTreeMap<String, f32>,
    /// Drawn in the accent, or else in the text color.
    accent: bool,
}

/// The brand's colors on one of the theme's palettes, each `#rgb` or
/// `#rrggbb`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Colors {
    accent: String,
    text: String,
}

/// A value in a brand or its theme that [`draw`] refuses, with the text it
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
    /// There is not one font for each of the wordmark's parts.
    Fonts { parts: usize, fonts: usize },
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
            Self::Fonts { parts, fonts } => write!(
                f,
                "the wordmark's parts number {parts} and the fonts {fonts}; give one font for each part"
            ),
        }
    }
}

/// Why a brand's files could not be drawn.
#[derive(Debug)]
pub enum Error {
    /// A value in the brand or its theme is refused.
    Refused(Refused),
    /// The font at `path` is refused.
    Font { path: PathBuf, problem: FontProblem },
    /// A file operation on `path` failed.
    Io { path: PathBuf, source: io::Error },
    /// Something other than a file is where a drawing goes.
    NotAFile(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refused) => write!(f, "{refused}"),
            Self::Font { path, problem } => write!(f, "{} {problem}", path.display()),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::NotAFile(path) => write!(
                f,
                "{} is not a file; a brand's drawings are written as files",
                path.display()
            ),
        }
    }
}

// No `source`: `Display` already prints the cause of an `Io` error, and a
// reporter that walks the chain would print it twice.
impl std::error::Error for Error {}

impl From<Refused> for Error {
    fn from(refused: Refused) -> Self {
        Self::Refused(refused)
    }
}

fn io_at(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    move |source| Error::Io {
        path: path.to_owned(),
        source,
    }
}

impl Spec {
    /// `brand` on `theme`'s palettes, its wordmark's parts set in `fonts`.
    fn of(brand: &Brand, theme: &Theme, fonts: &[&Path]) -> Result<Self, Refused> {
        let parts = brand.wordmark;
        if parts.is_empty() {
            return Err(Refused::NoWordmark);
        }
        if parts.len() != fonts.len() {
            return Err(Refused::Fonts {
                parts: parts.len(),
                fonts: fonts.len(),
            });
        }
        let colors = |accent, text, palette: Palette| {
            Ok(Colors {
                accent: color(accent, palette.accent.into())?,
                text: color(text, palette.text.into())?,
            })
        };
        Ok(Self {
            name: name(brand.name.into())?,
            mark: path_data("mark", brand.mark.into())?,
            small_mark: brand
                .small_mark
                .map(|text| path_data("small_mark", text.into()))
                .transpose()?,
            mark_size: length("mark_size", brand.mark_size.into())?,
            gap: length("gap", brand.gap.into())?,
            wordmark: parts
                .iter()
                .zip(fonts)
                .map(|(part, font)| Part {
                    text: part.text.into(),
                    font: font.to_path_buf(),
                    axes: part
                        .axes
                        .iter()
                        .map(|&(tag, value)| (tag.to_string(), value as f32))
                        .collect(),
                    accent: part.accent,
                })
                .collect(),
            light: colors("light.accent", "light.text", theme.palette)?,
            dark: colors(
                "dark.accent",
                "dark.text",
                theme.dark.unwrap_or(theme.palette),
            )?,
        })
    }
}

/// `text` in ems, if it is a number of ems at least zero, such as
/// `0.3em`, as a `Brand` writes it.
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
fn mark_svg(spec: &Spec) -> String {
    let (mark, fill) = (&spec.mark, &spec.light.accent);
    let open = image(spec, "0 0 24 24");
    format!("{open}<path fill=\"{fill}\" d=\"{mark}\"/></svg>\n")
}

/// Where a lockup's pieces sit, in thousandths of an em with y down and
/// the wordmark's baseline at 0.
#[derive(Debug)]
struct Lockup {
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
fn lockup(spec: &Spec, faces: &[Face]) -> Result<Lockup, (usize, FontProblem)> {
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
fn lockup_svg(spec: &Spec, lockup: &Lockup, colors: &Colors) -> String {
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
fn favicon_svg(spec: &Spec) -> String {
    let mark = spec.small_mark.as_ref().unwrap_or(&spec.mark);
    let (light, dark) = (&spec.light.accent, &spec.dark.accent);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><style>path{{fill:{light}}}@media (prefers-color-scheme:dark){{path{{fill:{dark}}}}}</style><path d="{mark}"/></svg>
"#
    )
}

/// Writes `brand`'s files into `dir`, and returns their paths in the order
/// they were written: `mark.svg`, the mark alone; `favicon.svg`, the small
/// mark, or else the mark, in the light accent, or the dark one in a dark
/// scheme; and `lockup-light.svg` and `lockup-dark.svg`, the lockup in each
/// of `theme`'s palettes with its letters as outlines, for a page that
/// loads no fonts, such as a README. A theme with no dark palette draws
/// both in the one it has.
///
/// `fonts` holds the font each of the wordmark's parts is set in, in order:
/// TrueType or OpenType files, not woff2, so give the font the woff2 was
/// made from. A part with no `axes` is drawn at its font's defaults: `draw`
/// does not read the stylesheet, so a weight set only there must be in
/// `axes` too. Where anything is refused, nothing is written.
///
/// ```no_run
/// use std::path::Path;
///
/// use pyle::{Brand, Theme, WordmarkPart};
///
/// const BRAND: Brand = Brand {
///     name: "asbuilt",
///     mark: "M14.24 3.21L17.61 1.26L21.97 8.81L18.6 10.76z",
///     small_mark: None,
///     mark_size: "1.25em",
///     class: "wordmark",
///     wordmark: &[WordmarkPart {
///         text: "asbuilt",
///         class: "",
///         axes: &[("wght", 700.0)],
///         accent: false,
///     }],
///     gap: "0.33em",
/// };
///
/// let font = Path::new("brand/fonts-src/Cabin.ttf");
/// for file in pyle_brand::draw(&BRAND, &Theme::default(), &[font], Path::new("brand"))? {
///     println!("wrote {}", file.display());
/// }
/// # Ok::<(), pyle_brand::Error>(())
/// ```
pub fn draw(
    brand: &Brand,
    theme: &Theme,
    fonts: &[&Path],
    dir: &Path,
) -> Result<Vec<PathBuf>, Error> {
    let spec = Spec::of(brand, theme, fonts)?;
    let faces = spec
        .wordmark
        .iter()
        .map(|part| {
            let path = part.font.clone();
            let data = fs::read(&path).map_err(io_at(&path))?;
            Face::new(data, &part.axes).map_err(|problem| Error::Font { path, problem })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let lockup = lockup(&spec, &faces).map_err(|(i, problem)| Error::Font {
        path: spec.wordmark[i].font.clone(),
        problem,
    })?;
    let drawings = [
        ("mark.svg", mark_svg(&spec)),
        ("favicon.svg", favicon_svg(&spec)),
        ("lockup-light.svg", lockup_svg(&spec, &lockup, &spec.light)),
        ("lockup-dark.svg", lockup_svg(&spec, &lockup, &spec.dark)),
    ]
    .map(|(file, svg)| (dir.join(file), dir.join(format!(".{file}.pyle-new")), svg));
    for (path, _, _) in &drawings {
        if fs::symlink_metadata(path).is_ok_and(|meta| !meta.is_file()) {
            return Err(Error::NotAFile(path.clone()));
        }
    }
    let staged = drawings
        .iter()
        .try_for_each(|(_, staging, svg)| fs::write(staging, svg).map_err(io_at(staging)))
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
    use pyle::WordmarkPart;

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

    const A: WordmarkPart = WordmarkPart {
        text: "A",
        class: "",
        axes: &[],
        accent: true,
    };

    const V: WordmarkPart = WordmarkPart {
        text: "V",
        class: "",
        axes: &[("wght", 700.0)],
        accent: false,
    };

    /// What [`draw`] is given, but for the folder.
    struct Given {
        brand: Brand,
        light: Palette,
        dark: Option<Palette>,
        fonts: Vec<&'static str>,
    }

    impl Given {
        fn theme(&self) -> Theme {
            Theme {
                palette: self.light,
                dark: self.dark,
                ..Theme::default()
            }
        }

        fn spec(&self) -> Result<Spec, Refused> {
            let fonts: Vec<&Path> = self.fonts.iter().map(Path::new).collect();
            Spec::of(&self.brand, &self.theme(), &fonts)
        }

        /// Draws the files into `dir`, from the fonts there.
        fn draw_in(&self, dir: &Path) -> Result<Vec<PathBuf>, Error> {
            let fonts: Vec<PathBuf> = self.fonts.iter().map(|font| dir.join(font)).collect();
            let fonts: Vec<&Path> = fonts.iter().map(PathBuf::as_path).collect();
            draw(&self.brand, &self.theme(), &fonts, dir)
        }
    }

    fn given() -> Given {
        let palette = Theme::default().palette;
        Given {
            brand: Brand {
                name: "project-name",
                mark: "M3 3h18v18H3z",
                small_mark: None,
                mark_size: "1em",
                class: "",
                wordmark: &[A, V],
                gap: "0.3em",
            },
            light: Palette {
                accent: "#c0392b",
                text: "#1f2a44",
                ..palette
            },
            dark: Some(Palette {
                accent: "#f2d16b",
                text: "#f3f1e8",
                ..palette
            }),
            fonts: vec!["cabin.ttf", "cabin.ttf"],
        }
    }

    /// [`given`], as `edit` leaves it.
    fn with(edit: impl FnOnce(&mut Given)) -> Given {
        let mut given = given();
        edit(&mut given);
        given
    }

    fn spec() -> Spec {
        given().spec().unwrap()
    }

    /// The spec of [`given`], as `edit` leaves it.
    fn spec_with(edit: impl FnOnce(&mut Given)) -> Spec {
        with(edit).spec().unwrap()
    }

    /// What is refused in [`given`], as `edit` leaves it.
    #[track_caller]
    fn refused(edit: impl FnOnce(&mut Given)) -> Refused {
        with(edit).spec().unwrap_err()
    }

    #[test]
    fn a_mark_that_is_not_path_data_is_refused_in_the_brand() {
        assert_eq!(
            refused(|given| given.brand.mark = "M3 3;"),
            Refused::Mark {
                key: "mark",
                text: "M3 3;".into()
            }
        );
    }

    #[test]
    fn each_color_is_checked_by_its_key() {
        type Edit = fn(&mut Given);
        let edits: [(&str, Edit); 4] = [
            ("light.accent", |given| given.light.accent = "ink"),
            ("light.text", |given| given.light.text = "ink"),
            ("dark.accent", |given| {
                given.dark.as_mut().unwrap().accent = "ink";
            }),
            ("dark.text", |given| {
                given.dark.as_mut().unwrap().text = "ink";
            }),
        ];
        for (key, edit) in edits {
            assert_eq!(
                refused(edit),
                Refused::Color {
                    key,
                    text: "ink".into()
                }
            );
        }
    }

    #[test]
    fn a_theme_with_no_dark_palette_is_drawn_in_its_one_palette_throughout() {
        let spec = spec_with(|given| given.dark = None);
        assert_eq!(spec.dark, spec.light);
    }

    #[test]
    fn a_blank_name_is_refused_in_the_brand() {
        assert_eq!(
            refused(|given| given.brand.name = " "),
            Refused::Name(" ".into())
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
    fn the_mark_is_the_brand_s_path_data() {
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
        let spec = spec_with(|given| given.brand.small_mark = Some("M1 1h22v22H1z"));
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
        assert_eq!(
            refused(|given| given.brand.small_mark = Some("M3 3;")),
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

    /// A folder holding the font [`given`] names.
    fn folder() -> tempfile::TempDir {
        let dir = tempfile::TempDir::new().unwrap();
        fs::copy(
            glyphs::tests::fixture("cabin.ttf"),
            dir.path().join("cabin.ttf"),
        )
        .unwrap();
        dir
    }

    /// The names in `dir`, hidden ones included, sorted.
    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn draw_returns_the_mark_the_favicon_then_the_lockups_in_the_folder_given() {
        let dir = folder();
        assert_eq!(
            given().draw_in(dir.path()).unwrap(),
            [
                "mark.svg",
                "favicon.svg",
                "lockup-light.svg",
                "lockup-dark.svg"
            ]
            .map(|f| dir.path().join(f))
        );
    }

    #[test]
    fn draw_writes_the_mark_the_favicon_and_the_lockups_and_nothing_else() {
        let dir = folder();
        given().draw_in(dir.path()).unwrap();
        assert_eq!(
            names(dir.path()),
            [
                "cabin.ttf",
                "favicon.svg",
                "lockup-dark.svg",
                "lockup-light.svg",
                "mark.svg"
            ]
        );
    }

    // Wiring: each drawing goes to its own file, not another's.
    #[test]
    fn draw_writes_each_drawing_to_its_file() {
        let dir = folder();
        given().draw_in(dir.path()).unwrap();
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
        let dir = folder();
        fs::remove_file(dir.path().join("cabin.ttf")).unwrap();
        match given().draw_in(dir.path()) {
            Err(Error::Io { path, .. }) => assert_eq!(path, dir.path().join("cabin.ttf")),
            other => panic!("expected Error::Io, got {other:?}"),
        }
    }

    #[test]
    fn a_font_that_cannot_be_read_is_refused_by_its_path() {
        let dir = folder();
        fs::write(dir.path().join("cabin.ttf"), "wOF2").unwrap();
        match given().draw_in(dir.path()) {
            Err(Error::Font { path, problem }) => assert_eq!(
                (path, problem),
                (dir.path().join("cabin.ttf"), FontProblem::Unreadable)
            ),
            other => panic!("expected Error::Font, got {other:?}"),
        }
    }

    #[test]
    fn a_letter_a_font_lacks_is_refused_by_the_font_s_path() {
        let dir = folder();
        let given = with(|given| {
            given.brand.wordmark = &[A, WordmarkPart { text: "Vz", ..V }];
            given.fonts[1] = "second.ttf";
        });
        fs::copy(dir.path().join("cabin.ttf"), dir.path().join("second.ttf")).unwrap();
        match given.draw_in(dir.path()) {
            Err(Error::Font { path, problem }) => assert_eq!(
                (path, problem),
                (dir.path().join("second.ttf"), FontProblem::NoGlyph('z'))
            ),
            other => panic!("expected Error::Font, got {other:?}"),
        }
    }

    #[test]
    fn a_refused_font_writes_nothing() {
        let dir = folder();
        fs::write(dir.path().join("cabin.ttf"), "wOF2").unwrap();
        let _ = given().draw_in(dir.path());
        assert_eq!(names(dir.path()), ["cabin.ttf"]);
    }

    // --- the brand's lengths and parts ---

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
            refused(|given| given.brand.gap = "3px"),
            Refused::Length {
                key: "gap",
                text: "3px".into()
            }
        );
    }

    #[test]
    fn the_mark_size_is_checked_as_mark_size() {
        assert_eq!(
            refused(|given| given.brand.mark_size = "1rem"),
            Refused::Length {
                key: "mark_size",
                text: "1rem".into()
            }
        );
    }

    #[test]
    fn a_wordmark_with_no_parts_is_refused() {
        assert_eq!(
            refused(|given| given.brand.wordmark = &[]),
            Refused::NoWordmark
        );
    }

    #[test]
    fn a_wordmark_without_one_font_for_each_part_is_refused_with_both_counts() {
        assert_eq!(
            [
                refused(|given| given.fonts = vec!["cabin.ttf"]),
                refused(|given| given.fonts = vec!["cabin.ttf"; 3]),
            ],
            [1, 3].map(|fonts| Refused::Fonts { parts: 2, fonts })
        );
    }

    #[test]
    fn refused_fonts_show_both_counts() {
        let shown = Refused::Fonts { parts: 2, fonts: 5 }.to_string();
        assert!(shown.contains('2') && shown.contains('5'), "{shown}");
    }

    #[test]
    fn each_error_names_its_path() {
        let path = PathBuf::from("/brand/x");
        for err in [
            Error::Font {
                path: path.clone(),
                problem: FontProblem::Unreadable,
            },
            Error::Io {
                path: path.clone(),
                source: io::Error::other("boom"),
            },
            Error::NotAFile(path),
        ] {
            let shown = err.to_string();
            assert!(shown.contains("/brand/x"), "{err:?} shows {shown:?}");
        }
    }

    // Wiring: a refused value is shown as it shows itself.
    #[test]
    fn an_error_from_a_refused_value_shows_what_was_refused() {
        let shown = Error::from(Refused::Name(" ".into())).to_string();
        assert_eq!(shown, Refused::Name(" ".into()).to_string());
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

    // Cabin's capitals are 700 thousandths of an em tall, so their middle
    // is at -350, and a mark 1em tall reaches 500 above it.
    #[test]
    fn the_mark_is_centred_on_the_middle_of_the_capitals() {
        assert_eq!(laid_out(&spec()).mark_top, -850.0);
    }

    #[test]
    fn the_mark_is_mark_size_tall() {
        let lockup = laid_out(&spec_with(|given| given.brand.mark_size = "1.2em"));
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
        let s = spec_with(|given| given.brand.wordmark = &[A, WordmarkPart { axes: &[], ..V }]);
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
        let lockup = laid_out(&spec_with(|given| given.brand.mark_size = "0.5em"));
        assert_eq!(
            (lockup.view_box.top, lockup.view_box.bottom),
            (-740.0, 40.0)
        );
    }

    #[test]
    fn a_part_a_face_refuses_is_given_by_its_place() {
        let spec = spec_with(|given| given.brand.wordmark = &[A, WordmarkPart { text: "z", ..V }]);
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
        let s = spec_with(|given| given.brand.wordmark = &[A, WordmarkPart { text: "", ..V }]);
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
        let dir = folder();
        let favicon = dir.path().join("favicon.svg");
        fs::create_dir(&favicon).unwrap();
        match given().draw_in(dir.path()) {
            Err(Error::NotAFile(path)) => assert_eq!(path, favicon),
            other => panic!("expected Error::NotAFile, got {other:?}"),
        }
    }

    #[test]
    fn a_refused_drawing_leaves_the_other_as_it_was() {
        let dir = folder();
        fs::write(dir.path().join("mark.svg"), "old").unwrap();
        fs::create_dir(dir.path().join("favicon.svg")).unwrap();
        let _ = given().draw_in(dir.path());
        assert_eq!(
            fs::read_to_string(dir.path().join("mark.svg")).unwrap(),
            "old"
        );
    }
}
