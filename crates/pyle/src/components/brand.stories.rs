//! theoria stories for the brand: the mark, the wordmark, and the lockup,
//! in each of the site's palettes side by side, for iterating on a brand.
//! Compiled only under the `stories` feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::gallery_stories::{StorySite, in_each_palette};
use super::{Brand, Lockup, Mark, PYLE, Wordmark, WordmarkPart};
use crate::Theme;
use crate::theme::{DARK, DEFAULT};

/// What the mark's story shows, for any site's brand.
const MARK_SHOWN: &str = "The mark at 24, 48, and 128 pixels, and the small mark, where the \
                          brand has one, at 12 and 16: in the accent on the page and on a \
                          surface, and in `on_accent` on the accent.";

/// Why pyle's mark is a gate, which only pyle's own gallery says.
const WHY_A_GATE: &str = "pyle is from the Greek πύλη, \"gate\". A landing page is the gate \
                          visitors pass through on the way to a project's book, docs, and crate, \
                          so the mark is a gate: two posts under a lintel (the beam across their \
                          tops). That is also the shape of Π, the first letter of πύλη.";

/// The brand a site's gallery shows until the site gives its own, a
/// made-up project's. Its wordmark has no stylesheet, so its two
/// parts differ by color alone.
pub(crate) const SAMPLE: Brand = Brand {
    name: "Project name",
    mark: "M8 3h8v5H8zM6 10h12v5H6zM3 17h18v5H3z",
    small_mark: None,
    mark_size: "1.25em",
    class: "",
    wordmark: &[
        WordmarkPart {
            text: "Project",
            class: "",
            axes: &[],
            accent: true,
        },
        WordmarkPart {
            text: " name",
            class: "",
            axes: &[],
            accent: false,
        },
    ],
    gap: "0.3em",
};

/// The sizes a mark is drawn at in its story, in pixels: from the smallest
/// it is seen at, beside a line of small text, to an app's icon; and
/// whether it is the small mark there.
const MARK_SIZES: [(u16, bool); 5] = [
    (12, true),
    (16, true),
    (24, false),
    (48, false),
    (128, false),
];

/// What a mark is drawn on in its story, and the color it is drawn in
/// there: the accent on the page and on a surface, and the words on the
/// accent on the accent.
const GROUNDS: [(&str, &str, &str); 3] = [
    ("page", "var(--pyle-page)", "var(--pyle-accent)"),
    ("surface", "var(--pyle-surface)", "var(--pyle-accent)"),
    ("accent", "var(--pyle-accent)", "var(--pyle-on-accent)"),
];

/// `brand`'s mark at each of [`MARK_SIZES`], a row on each of [`GROUNDS`].
fn mark_sizes(brand: Brand) -> impl IntoView {
    GROUNDS
        .map(|(name, ground, ink)| {
            let marks = MARK_SIZES
                .map(|(size, small)| view! { <Mark brand size=format!("{size}px") small /> })
                .collect_view();
            view! {
                <div style=format!(
                    "display: flex; align-items: center; gap: 1rem; padding: 0.75rem; background: {ground}; color: {ink}"
                )>
                    <span style="min-width: 4rem; font-size: 0.75rem">{name}</span>
                    {marks}
                </div>
            }
        })
        .collect_view()
}

/// `brand`'s mark, or its small one, `size` square in the accent.
fn accent_mark(brand: Brand, size: &'static str, small: bool) -> impl IntoView {
    view! {
        <span style="display: flex; color: var(--pyle-accent)">
            <Mark brand size small />
        </span>
    }
}

/// `brand`'s mark at 128 pixels, and its small one at a favicon's 32 and 16,
/// in a row.
pub(crate) fn accent_marks(brand: Brand) -> impl IntoView {
    view! {
        <div style="display: flex; align-items: end; gap: 1.5rem">
            {[("128px", false), ("32px", true), ("16px", true)]
                .map(|(size, small)| accent_mark(brand, size, small))}
        </div>
    }
}

/// `brand`'s small mark as a browser draws a favicon: 16 pixels square beside
/// the page's name in a tab, and 32 on a screen with twice the pixels.
fn favicon(brand: Brand) -> impl IntoView {
    view! {
        <div style="display: flex; align-items: center; gap: 1rem">
            <div style="display: inline-flex; align-items: center; gap: 0.5rem; padding: 0.5rem 0.75rem; background: var(--pyle-surface); border-radius: var(--pyle-radius) var(--pyle-radius) 0 0; font-size: 0.75rem">
                {accent_mark(brand, "16px", true)}
                {brand.name}
            </div>
            {accent_mark(brand, "32px", true)}
        </div>
    }
}

/// `brand`'s lockup at the sizes a page draws it: a hero's, and a header's.
pub(crate) fn lockups(brand: Brand) -> impl IntoView {
    view! {
        <div style="display: grid; gap: 1.5rem; justify-items: start">
            <Lockup brand size="3rem" />
            <Lockup brand size="1.5rem" />
        </div>
    }
}

/// The brand as `site` shows it, in each of the site's palettes side by
/// side: its mark at five sizes on three grounds, as a favicon, its
/// wordmark, and its lockup.
pub fn for_site(site: StorySite) -> Vec<Story> {
    described(site, MARK_SHOWN)
}

/// [`for_site`]'s stories, with `mark` as the description of the mark's.
fn described(site: StorySite, mark: &'static str) -> Vec<Story> {
    let StorySite { theme, brand, .. } = site;
    vec![
        Story::new("Brand/Mark", move || {
            in_each_palette(theme, move || mark_sizes(brand))
        })
        .with_description(mark),
        Story::new("Brand/Favicon", move || {
            in_each_palette(theme, move || favicon(brand))
        })
        .with_description(
            "The small mark, where the brand has one, at a favicon's size, 16 pixels beside the page's name in a tab, and at 32, \
             which a screen with twice the pixels draws it from.",
        ),
        Story::new("Brand/Wordmark", move || {
            in_each_palette(theme, move || {
                view! { <div style="font-size: 3rem"><Wordmark brand /></div> }
            })
        }),
        Story::new("Brand/Lockup", move || {
            in_each_palette(theme, move || lockups(brand))
        })
        .with_description("The lockup at a hero's size, 3rem, and at a header's, 1.5rem."),
    ]
}

/// The playground's brand: [`Brand`] as a site writes it, with a list in
/// place of the slice, since theoria has a control for a `Vec` and none
/// for a slice. The hero's playground takes one too.
pub(crate) mod arg {
    use theoria::{Bounded, StoryArg};

    #[derive(Clone, Debug, StoryArg)]
    #[story_arg(seed = Brand::of(super::PYLE), copy = as_a_site_writes_it)]
    pub(crate) struct Brand {
        /// The project's name, which a screen reader reads in place of the
        /// brand.
        name: &'static str,
        /// The mark, as SVG path data on a 24-unit square.
        #[story_arg(lines)]
        mark: &'static str,
        /// A simpler mark for small sizes, such as a favicon's. Off, the
        /// mark is drawn at every size.
        small_mark: Option<SmallMark>,
        /// How tall the mark is in a lockup, in em, so it scales with the
        /// lockup's size.
        #[story_arg(length(min = 0.5, max = 2, step = 0.05, unit = "em"))]
        mark_size: &'static str,
        /// The class the brand's stylesheet sets the wordmark's face on.
        class: &'static str,
        /// The wordmark's parts, in the order they are read.
        wordmark: Vec<Part>,
        /// The space between the mark and the wordmark in a lockup, in em, so
        /// it scales with the lockup's size.
        #[story_arg(length(min = 0, max = 1, step = 0.01, unit = "em"))]
        gap: &'static str,
    }

    /// The small mark, a struct of its own since theoria has no control for
    /// an `Option` of words.
    #[derive(Clone, Debug, StoryArg)]
    #[story_arg(seed = SmallMark { path: "M3 3h18v18H3z" })]
    pub(crate) struct SmallMark {
        /// SVG path data on a 24-unit square.
        #[story_arg(lines)]
        path: &'static str,
    }

    /// One run of the wordmark's letters.
    #[derive(Clone, Debug, StoryArg)]
    #[story_arg(seed = Part { text: "more", class: "", axes: Vec::new(), accent: false })]
    pub(crate) struct Part {
        /// The letters, as they are drawn.
        text: &'static str,
        /// The class the brand's stylesheet sets this part's face on. Blank,
        /// the part is in the wordmark's face.
        class: &'static str,
        /// The settings of the part's face, where it is a variable font.
        axes: Vec<Axis>,
        /// Drawn in the palette's accent, or else in its text color.
        accent: bool,
    }

    /// One axis of a variable font.
    #[derive(Clone, Debug, StoryArg)]
    #[story_arg(seed = Axis::of(("wdth", 100.0)))]
    pub(crate) struct Axis {
        /// The axis's four-letter tag, such as wght (weight) or FLAR (flare).
        tag: &'static str,
        /// Where the part is set on it.
        value: Bounded,
    }

    impl Axis {
        /// A slider over the range the axis has in most fonts, or in pyle's.
        fn of((tag, value): (&'static str, f64)) -> Self {
            let (low, high) = match tag {
                "FLAR" => (0.0, 100.0),
                "wght" => (100.0, 900.0),
                _ => (0.0, 1000.0),
            };
            Self {
                tag,
                value: Bounded::new(value).min(low).max(high).step(1.0),
            }
        }
    }

    impl Part {
        fn of(part: &crate::WordmarkPart) -> Self {
            Self {
                text: part.text,
                class: part.class,
                axes: part.axes.iter().copied().map(Axis::of).collect(),
                accent: part.accent,
            }
        }

        /// The part, its axes leaked as [`Brand::drawn`] leaks the parts.
        fn drawn(&self) -> crate::WordmarkPart {
            let axes: Vec<_> = self
                .axes
                .iter()
                .map(|axis| (axis.tag, axis.value.value()))
                .collect();
            crate::WordmarkPart {
                text: self.text,
                class: self.class,
                axes: axes.leak(),
                accent: self.accent,
            }
        }

        /// The part as a site writes it in a brand's `wordmark`.
        fn written(&self) -> String {
            let axes: String = self
                .axes
                .iter()
                .map(|axis| format!("        ({:?}, {:?}),\n", axis.tag, axis.value.value()))
                .collect();
            let axes = if axes.is_empty() {
                "&[]".to_string()
            } else {
                format!("&[\n{axes}    ]")
            };
            let Self {
                text,
                class,
                accent,
                ..
            } = self;
            format!(
                "WordmarkPart {{\n    text: {text:?},\n    class: {class:?},\n    \
                 axes: {axes},\n    accent: {accent},\n}}"
            )
        }
    }

    impl Brand {
        /// `brand`, as the playground's controls start on it.
        pub(crate) fn of(brand: crate::Brand) -> Self {
            Self {
                name: brand.name,
                mark: brand.mark,
                small_mark: brand.small_mark.map(|path| SmallMark { path }),
                mark_size: brand.mark_size,
                class: brand.class,
                wordmark: brand.wordmark.iter().map(Part::of).collect(),
                gap: brand.gap,
            }
        }

        /// The brand the controls hold, as the components take it. The
        /// parts are leaked, for as long as the gallery runs, as theoria
        /// leaks an edited `&'static str`.
        pub(crate) fn drawn(self) -> crate::Brand {
            crate::Brand {
                name: self.name,
                mark: self.mark,
                small_mark: self.small_mark.map(|small| small.path),
                mark_size: self.mark_size,
                class: self.class,
                wordmark: self
                    .wordmark
                    .iter()
                    .map(Part::drawn)
                    .collect::<Vec<_>>()
                    .leak(),
                gap: self.gap,
            }
        }
    }

    /// The brand as a site's `const` holds it.
    pub(super) fn as_a_site_writes_it(brand: &Brand) -> String {
        let small_mark = brand.small_mark.as_ref().map(|small| small.path);
        let parts: String = brand
            .wordmark
            .iter()
            .map(|part| format!("        {},\n", part.written().replace('\n', "\n        ")))
            .collect();
        let Brand {
            name,
            mark,
            mark_size,
            class,
            gap,
            ..
        } = brand;
        format!(
            "Brand {{\n    name: {name:?},\n    mark: {mark:?},\n    \
             small_mark: {small_mark:?},\n    mark_size: {mark_size:?},\n    \
             class: {class:?},\n    wordmark: &[\n{parts}    ],\n    gap: {gap:?},\n}}"
        )
    }

    /// The two colors a brand is drawn in on one of the theme's palettes.
    #[derive(Clone, Copy, Debug, StoryArg)]
    #[story_arg(color)]
    pub(crate) struct Colors {
        /// The palette's `accent`: the mark, and each part of the wordmark
        /// in the accent.
        pub(crate) accent: &'static str,
        /// The palette's `text`: the rest of the wordmark.
        pub(crate) text: &'static str,
    }

    impl Colors {
        pub(crate) const fn of(palette: crate::Palette) -> Self {
            Self {
                accent: palette.accent,
                text: palette.text,
            }
        }

        /// `palette`, in these colors.
        pub(crate) fn on(self, palette: crate::Palette) -> crate::Palette {
            crate::Palette {
                accent: self.accent,
                text: self.text,
                ..palette
            }
        }
    }
}

/// Shape a brand by hand, starting from pyle's as it stands. It draws the
/// lockup at `size`, the mark at 128 pixels, and the small mark at 32 and
/// 16 (a favicon's sizes), in light and in dark.
///
/// - `brand`: the brand as a site writes it. Copy gives the Rust for a
///   site's `const`. A mark is path data here: pyle's own gallery has a
///   playground that shapes its mark with sliders. `small_mark` is drawn at
///   small sizes in place of `mark`, so change or turn off both.
/// - `light` and `dark`: the `accent` and `text` of the theme's two
///   palettes. The rest of each is the default theme's.
/// - `size`: the lockup's letters, as a CSS length. A site sets it where it
///   places a lockup, so Copy leaves it out.
///
/// The wordmark's face comes from the stylesheet its `class` is in, pyle's
/// `brand/wordmark.css` at the start. A gallery that does not load it draws
/// the letters in the theme's font. Each part's `axes` are the settings of a
/// variable font, and do nothing in a font without them: `wght` is its
/// weight, and `FLAR` how far its strokes widen toward their ends.
#[story(
    name = "Brand/Shape the lockup",
    brand = arg::Brand::of(PYLE),
    light = arg::Colors::of(DEFAULT.palette),
    dark = arg::Colors::of(DARK),
    size = "3rem"
)]
fn playground(
    brand: Signal<arg::Brand>,
    light: Signal<arg::Colors>,
    dark: Signal<arg::Colors>,
    size: Signal<String>,
) -> impl IntoView {
    // Once per edit of the brand, not once per palette: each draw leaks the
    // parts.
    let brand = Memo::new(move |_| brand.get().drawn());
    move || {
        let theme = Theme {
            palette: light.get().on(DEFAULT.palette),
            dark: Some(dark.get().on(DARK)),
            ..DEFAULT
        };
        in_each_palette(theme, move || {
            move || {
                let brand = brand.get();
                view! {
                    <div style="display: grid; gap: 1.5rem; justify-items: start">
                        <Lockup brand size=size.get() />
                        {accent_marks(brand)}
                    </div>
                }
            }
        })
    }
}

/// pyle's own gallery: pyle's brand under the default theme, with why its
/// mark is a gate, and the playground.
pub fn stories() -> Vec<Story> {
    // Leaked once, as the gallery starts: a description is `'static`.
    let mark = format!("{WHY_A_GATE}\n\n{MARK_SHOWN}").leak();
    let mut stories = described(StorySite::of_pyle(), mark);
    stories.push(super::gate_stories::mark_playground());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use leptotes::Dom;

    use super::*;
    use crate::components::test_support::{ONE_LOOK, declarations, styles_of, stylesheets};

    /// The first lockup in the playground's light palette.
    fn lockup(dom: &Dom) -> leptotes::Element<'_> {
        dom.find_all(".pyle-lockup").swap_remove(0)
    }

    /// A site unlike the default in its theme and its brand's name.
    fn site() -> StorySite {
        StorySite {
            theme: ONE_LOOK,
            brand: Brand {
                name: "cqa-grader",
                ..SAMPLE
            },
            ..StorySite::default()
        }
    }

    /// Every one of the site's brand stories, drawn.
    fn drawn_for_site() -> Vec<Dom> {
        for_site(site())
            .into_iter()
            .map(|story| leptotes::dom(move || story.view()))
            .collect()
    }

    #[test]
    fn every_brand_story_draws_the_site_s_brand() {
        let names: BTreeSet<String> = drawn_for_site()
            .iter()
            .flat_map(|dom| dom.attrs("[aria-label]", "aria-label"))
            .map(|name| name.unwrap_or_default().to_string())
            .collect();
        assert_eq!(names, ["cqa-grader".to_string()].into());
    }

    #[test]
    fn a_site_that_gives_no_brand_is_shown_the_made_up_one() {
        let dom = leptotes::dom(|| for_site(StorySite::default()).remove(3).view());
        assert_eq!(
            lockup(&dom).attr("aria-label"),
            Some("Project name"),
            "{dom}"
        );
    }

    #[test]
    fn every_brand_story_is_styled_by_the_site_s_theme() {
        let drawn = drawn_for_site();
        let styled: Vec<_> = drawn.iter().map(stylesheets).collect();
        assert_eq!(styled, vec![vec![styles_of(&ONE_LOOK)]; 4]);
    }

    #[test]
    fn only_pyle_s_own_gallery_says_why_the_mark_is_a_gate() {
        let says_why = |stories: Vec<Story>| {
            stories
                .iter()
                .filter(|story| {
                    story
                        .description()
                        .is_some_and(|text| text.contains(WHY_A_GATE))
                })
                .map(Story::name)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            (says_why(stories()), says_why(for_site(site()))),
            (vec!["Brand/Mark"], vec![])
        );
    }

    #[test]
    fn the_mark_is_drawn_at_five_sizes_on_each_ground() {
        let dom = leptotes::dom(|| mark_sizes(SAMPLE));
        let rows: Vec<Vec<&str>> = dom
            .find_all(":scope > div")
            .into_iter()
            .map(|row| {
                row.attrs("svg", "style")
                    .into_iter()
                    .flat_map(declarations)
                    .filter(|declaration| declaration.starts_with("width"))
                    .collect()
            })
            .collect();
        let sizes = vec![
            "width: 12px",
            "width: 16px",
            "width: 24px",
            "width: 48px",
            "width: 128px",
        ];
        assert_eq!(rows, vec![sizes; 3], "{dom}");
    }

    #[test]
    fn the_mark_is_in_the_accent_on_the_page_and_a_surface_and_in_on_accent_on_the_accent() {
        let dom = leptotes::dom(|| mark_sizes(SAMPLE));
        let grounds: Vec<(String, BTreeSet<&str>)> = dom
            .find_all(":scope > div")
            .into_iter()
            .map(|row| {
                let colors = declarations(row.attr("style"))
                    .into_iter()
                    .filter(|declaration| {
                        declaration.starts_with("background") || declaration.starts_with("color")
                    })
                    .collect();
                (row.find("span").text(), colors)
            })
            .collect();
        assert_eq!(
            grounds,
            [
                (
                    "page".to_string(),
                    ["background: var(--pyle-page)", "color: var(--pyle-accent)"].into()
                ),
                (
                    "surface".to_string(),
                    [
                        "background: var(--pyle-surface)",
                        "color: var(--pyle-accent)"
                    ]
                    .into()
                ),
                (
                    "accent".to_string(),
                    [
                        "background: var(--pyle-accent)",
                        "color: var(--pyle-on-accent)"
                    ]
                    .into()
                ),
            ],
            "{dom}"
        );
    }

    #[test]
    fn the_favicon_and_the_mark_s_smallest_sizes_are_the_small_mark() {
        let small = PYLE.small_mark;
        let is_small = |dom: &Dom| -> Vec<bool> {
            dom.attrs("svg > path", "d")
                .into_iter()
                .map(|path| path == small)
                .collect()
        };
        assert_eq!(
            (
                is_small(&leptotes::dom(|| favicon(PYLE))),
                is_small(&leptotes::dom(|| mark_sizes(PYLE))),
            ),
            (vec![true; 2], [true, true, false, false, false].repeat(3))
        );
    }

    #[test]
    fn the_favicon_is_the_mark_at_16_and_32_pixels() {
        let dom = leptotes::dom(|| favicon(SAMPLE));
        let sizes: Vec<_> = dom
            .attrs("svg", "style")
            .into_iter()
            .map(declarations)
            .collect();
        assert_eq!(
            sizes,
            [
                ["height: 16px", "width: 16px"].into(),
                ["height: 32px", "width: 32px"].into(),
            ],
            "{dom}"
        );
    }

    #[test]
    fn a_name_edited_in_the_playground_names_the_lockup() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("brand").field("name").set_text("asbuilt");
            })
        });
        assert_eq!(lockup(&dom).attr("aria-label"), Some("asbuilt"), "{dom}");
    }

    #[test]
    fn the_playground_starts_on_pyle_s_mark_as_the_stories_show_it() {
        let shown = leptotes::dom(|| for_site(StorySite::of_pyle()).remove(3).view());
        let start = leptotes::dom(|| playground().view());
        assert_eq!(
            lockup(&start).attrs("svg > path", "d"),
            lockup(&shown).attrs("svg > path", "d"),
            "{start}"
        );
    }

    #[test]
    fn a_mark_typed_as_path_data_in_the_playground_is_the_one_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("brand").field("small_mark").set_switch(false);
                c.arg("brand").field("mark").set_text("M1 1h22v22H1z");
            })
        });
        assert_eq!(
            dom.attrs("svg > path", "d"),
            [Some("M1 1h22v22H1z"); 8],
            "{dom}"
        );
    }

    #[test]
    fn a_color_set_in_the_playground_is_its_palette_s_alone() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("light").field("accent").set_color("#111111");
                c.arg("dark").field("text").set_color("#eeeeee");
            })
        });
        let boxes: Vec<_> = dom
            .find_all("div:has(> p)")
            .into_iter()
            .map(|drawn| {
                let set = declarations(drawn.attr("style"));
                (
                    set.contains("--pyle-accent: #111111"),
                    set.contains("--pyle-text: #eeeeee"),
                )
            })
            .collect();
        assert_eq!(boxes, [(true, false), (false, true)], "{dom}");
    }

    #[test]
    fn the_playground_copies_the_brand_as_a_site_writes_it() {
        assert_eq!(
            playground().controls().arg("brand").code(),
            arg::as_a_site_writes_it(&arg::Brand::of(PYLE))
        );
    }

    #[test]
    fn a_brand_with_a_small_mark_and_axes_is_copied_as_a_site_writes_it() {
        let brand = Brand {
            mark: "M3 3h18v18H3z",
            small_mark: Some("M1 1h22v22H1z"),
            ..PYLE
        };
        assert_eq!(
            arg::as_a_site_writes_it(&arg::Brand::of(brand)),
            r#"Brand {
    name: "pyle",
    mark: "M3 3h18v18H3z",
    small_mark: Some("M1 1h22v22H1z"),
    mark_size: "1em",
    class: "wordmark",
    wordmark: &[
        WordmarkPart {
            text: "pyle",
            class: "",
            axes: &[
                ("wght", 450.0),
                ("FLAR", 100.0),
            ],
            accent: false,
        },
    ],
    gap: "0.1em",
}"#
        );
    }

    #[test]
    fn a_brand_with_no_small_mark_and_no_axes_is_copied_as_a_site_writes_it() {
        assert_eq!(
            arg::as_a_site_writes_it(&arg::Brand::of(SAMPLE)),
            r#"Brand {
    name: "Project name",
    mark: "M8 3h8v5H8zM6 10h12v5H6zM3 17h18v5H3z",
    small_mark: None,
    mark_size: "1.25em",
    class: "",
    wordmark: &[
        WordmarkPart {
            text: "Project",
            class: "",
            axes: &[],
            accent: true,
        },
        WordmarkPart {
            text: " name",
            class: "",
            axes: &[],
            accent: false,
        },
    ],
    gap: "0.3em",
}"#
        );
    }

    #[test]
    fn a_small_mark_edited_in_the_playground_is_the_favicon_s_alone() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("brand")
                    .field("small_mark")
                    .field("path")
                    .set_text("M1 1h22v22H1z");
            })
        });
        let small: Vec<bool> = dom
            .attrs("svg > path", "d")
            .into_iter()
            .map(|path| path == Some("M1 1h22v22H1z"))
            .collect();
        assert_eq!(small, [false, false, true, true].repeat(2), "{dom}");
    }

    #[test]
    fn a_mark_size_set_in_the_playground_is_the_lockup_s_mark_in_em() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("brand").field("mark_size").set_num(1.5);
            })
        });
        assert_eq!(
            declarations(lockup(&dom).find("svg").attr("style")),
            ["height: 1.5em", "width: 1.5em"].into(),
            "{dom}"
        );
    }

    #[test]
    fn a_gap_set_in_the_playground_is_the_lockup_s_in_em() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("brand").field("gap").set_num(0.5);
            })
        });
        assert_eq!(
            declarations(lockup(&dom).attr("style")),
            ["font-size: 3rem", "gap: 0.5em"].into(),
            "{dom}"
        );
    }

    #[test]
    fn a_class_edited_in_the_playground_is_the_wordmark_s() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("brand").field("class").set_text("lettering");
            })
        });
        assert_eq!(
            lockup(&dom).find(":scope > span").attr("class"),
            Some("pyle-wordmark lettering"),
            "{dom}"
        );
    }

    #[test]
    fn a_part_edited_in_the_playground_is_the_one_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("brand").field("wordmark").add();
                let part = c.arg("brand").field("wordmark").item(1);
                part.field("text").set_text("grader");
                part.field("class").set_text("wordmark-grader");
                part.field("accent").set_bool(true);
            })
        });
        let wordmark = lockup(&dom).find(".pyle-wordmark");
        let parts: Vec<_> = wordmark
            .attrs("span", "class")
            .into_iter()
            .zip(wordmark.texts("span"))
            .collect();
        assert_eq!(
            parts,
            [
                (Some(""), "pyle".to_string()),
                (
                    Some("pyle-wordmark-accent wordmark-grader"),
                    "grader".to_string()
                ),
            ],
            "{dom}"
        );
    }

    #[test]
    fn an_axis_moved_or_added_in_the_playground_is_set_on_its_part() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                let axes = c.arg("brand").field("wordmark").item(0).field("axes");
                axes.item(0).field("value").set_num(550.0);
                axes.add();
                axes.item(2).field("tag").set_text("opsz");
                axes.item(2).field("value").set_num(90.0);
            })
        });
        assert_eq!(
            declarations(lockup(&dom).find(".pyle-wordmark > span").attr("style")),
            [r#"font-variation-settings: "wght" 550, "FLAR" 100, "opsz" 90"#].into(),
            "{dom}"
        );
    }

    #[test]
    fn a_size_edited_in_the_playground_is_the_lockup_s_letters() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("size").set_text("5rem");
            })
        });
        assert_eq!(
            declarations(lockup(&dom).attr("style")),
            ["font-size: 5rem", "gap: 0.1em"].into(),
            "{dom}"
        );
    }
}
