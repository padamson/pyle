//! theoria stories for the brand: the mark, the wordmark, and the lockup,
//! in each of the site's palettes side by side, for iterating on a brand.
//! Compiled only under the `stories` feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::gallery_stories::{StorySite, in_each_palette};
use super::{Brand, Lockup, Mark, Wordmark, WordmarkPart};

/// The brand pyle's own gallery shows, a made-up project's: a brand is a
/// site's, so pyle copies none. Its wordmark has no stylesheet, so its two
/// parts differ by color alone.
pub(crate) const SAMPLE: Brand = Brand {
    name: "Project name",
    mark: "M8 3h8v5H8zM6 10h12v5H6zM3 17h18v5H3z",
    mark_size: "1.25em",
    class: "",
    wordmark: &[
        WordmarkPart {
            text: "Project",
            class: "",
            accent: true,
        },
        WordmarkPart {
            text: " name",
            class: "",
            accent: false,
        },
    ],
    gap: "0.3em",
};

/// The sizes a mark is drawn at in its story, in pixels: from the smallest
/// it is seen at, beside a line of small text, to an app's icon.
const MARK_SIZES: [u16; 5] = [12, 16, 24, 48, 128];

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
                .map(|size| view! { <Mark brand size=format!("{size}px") /> })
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

/// `brand`'s mark `size` square in the accent, as a browser draws a
/// favicon from the brand's `mark.svg`.
fn accent_mark(brand: Brand, size: &'static str) -> impl IntoView {
    view! {
        <span style="display: flex; color: var(--pyle-accent)">
            <Mark brand size />
        </span>
    }
}

/// `brand`'s mark as a browser draws a favicon: 16 pixels square beside
/// the page's name in a tab, and 32 on a screen with twice the pixels.
fn favicon(brand: Brand) -> impl IntoView {
    view! {
        <div style="display: flex; align-items: center; gap: 1rem">
            <div style="display: inline-flex; align-items: center; gap: 0.5rem; padding: 0.5rem 0.75rem; background: var(--pyle-surface); border-radius: var(--pyle-radius) var(--pyle-radius) 0 0; font-size: 0.75rem">
                {accent_mark(brand, "16px")}
                {brand.name}
            </div>
            {accent_mark(brand, "32px")}
        </div>
    }
}

/// `brand`'s lockup at the sizes a page draws it: a hero's, and a header's.
fn lockups(brand: Brand) -> impl IntoView {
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
    let StorySite { theme, brand, .. } = site;
    vec![
        Story::new("Brand/Mark", move || {
            in_each_palette(theme, move || mark_sizes(brand))
        })
        .with_description(
            "The mark at 12, 16, 24, 48, and 128 pixels: in the accent on the page and on a \
             surface, and in `on_accent` on the accent.",
        ),
        Story::new("Brand/Favicon", move || {
            in_each_palette(theme, move || favicon(brand))
        })
        .with_description(
            "The mark at a favicon's size, 16 pixels beside the page's name in a tab, and at 32, \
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
    use theoria::StoryArg;

    use crate::WordmarkPart;

    #[derive(Clone, Debug, StoryArg)]
    #[story_arg(seed = Brand::of(super::SAMPLE))]
    pub(crate) struct Brand {
        /// The project's name, which a screen reader reads in place of the
        /// brand.
        name: &'static str,
        /// The mark, as SVG path data on a 24-unit square.
        #[story_arg(lines)]
        mark: &'static str,
        /// How tall the mark is in a lockup, in em, so it scales with the
        /// lockup's size.
        #[story_arg(length(min = 0.5, max = 2, step = 0.05, unit = "em"))]
        mark_size: &'static str,
        /// The class the brand's stylesheet sets the wordmark's face on.
        class: &'static str,
        /// The wordmark's parts, in the order they are read.
        wordmark: Vec<WordmarkPart>,
        /// The space between the mark and the wordmark in a lockup, in em, so
        /// it scales with the lockup's size.
        #[story_arg(length(min = 0, max = 1, step = 0.01, unit = "em"))]
        gap: &'static str,
    }

    impl Brand {
        /// `brand`, as the playground's controls start on it.
        pub(crate) fn of(brand: crate::Brand) -> Self {
            Self {
                name: brand.name,
                mark: brand.mark,
                mark_size: brand.mark_size,
                class: brand.class,
                wordmark: brand.wordmark.to_vec(),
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
                mark_size: self.mark_size,
                class: self.class,
                wordmark: self.wordmark.leak(),
                gap: self.gap,
            }
        }
    }
}

/// Design a brand by hand. The playground draws its lockup at `size`, and
/// its mark at 16 pixels (a favicon's size), in the default theme's light
/// and dark palettes side by side. It starts on pyle's sample brand.
///
/// - `brand`: one control for each of [`Brand`]'s fields. Add and Remove
///   change how many parts the wordmark has. Copy gives the brand as Rust
///   to paste into a site's `const`, except that the wordmark's parts come
///   out as a list, `[..]`, which the `const` writes as `&[..]`.
/// - `size`: how large the lockup's letters are, as a CSS length. It is not
///   part of the brand, so Copy leaves it out: a site sets it each time it
///   places a lockup (`3rem` in a hero, say, and `1.5rem` in a header). The
///   mark's size and the gap are in `em`, so they scale with it.
///
/// The wordmark's faces come from the brand's stylesheet, which pyle's
/// gallery does not load, so here its parts differ only in color. A site's
/// gallery loads its stylesheet and shows the faces.
///
/// An edit draws the brand again.
#[story(name = "Brand/Playground", brand = arg::Brand::of(SAMPLE), size = "3rem")]
fn playground(brand: Signal<arg::Brand>, size: Signal<String>) -> impl IntoView {
    // Once per edit, not once per palette: each draw leaks the parts.
    let brand = Memo::new(move |_| brand.get().drawn());
    in_each_palette(StorySite::default().theme, move || {
        move || {
            let brand = brand.get();
            view! {
                <div style="display: grid; gap: 1.5rem; justify-items: start">
                    <Lockup brand size=size.get() />
                    {accent_mark(brand, "16px")}
                </div>
            }
        }
    })
}

/// pyle's own gallery: the sample brand under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use leptotes::Dom;
    use theoria::{ArgControl, GroupControl};

    use super::*;
    use crate::components::test_support::{
        ONE_LOOK, control_of, declarations, drawn_after_edits, styles_of, stylesheets, write,
    };

    /// The control of the field `name` of the playground's brand.
    fn field(story: &Story, name: &str) -> ArgControl {
        let ArgControl::Group(fields) = control_of(story, "brand") else {
            panic!("`brand` did not get a group of controls");
        };
        fields
            .arg(name)
            .unwrap_or_else(|| panic!("no field `{name}` in `brand`"))
            .control()
    }

    /// The playground's wordmark part at `index`, as its group of controls.
    fn part(story: &Story, index: usize) -> GroupControl {
        let ArgControl::List(parts) = field(story, "wordmark") else {
            panic!("`wordmark` did not get a list");
        };
        let ArgControl::Group(fields) = parts.items()[index].control() else {
            panic!("`wordmark[{index}]` did not get a group of controls");
        };
        fields
    }

    /// Sets the text box of the brand's field `name` to `value`.
    fn write_field(story: &Story, name: &str, value: &str) {
        let ArgControl::Text(text) = field(story, name) else {
            panic!("`{name}` did not get a text box");
        };
        text.set(value.to_string());
    }

    /// Sets the slider of the brand's field `name` to `value`.
    fn slide_field(story: &Story, name: &str, value: f64) {
        let ArgControl::Bounded(number) = field(story, name) else {
            panic!("`{name}` did not get a slider");
        };
        number.update(|number| *number = number.with_value(value));
    }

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
    fn every_brand_story_is_styled_by_the_site_s_theme() {
        let drawn = drawn_for_site();
        let styled: Vec<_> = drawn.iter().map(stylesheets).collect();
        assert_eq!(styled, vec![vec![styles_of(&ONE_LOOK)]; 4]);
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
        let dom = drawn_after_edits(playground, |story| write_field(story, "name", "asbuilt"));
        assert_eq!(lockup(&dom).attr("aria-label"), Some("asbuilt"), "{dom}");
    }

    #[test]
    fn a_mark_edited_in_the_playground_is_the_one_drawn() {
        let dom = drawn_after_edits(playground, |story| {
            write_field(story, "mark", "M1 1h22v22H1z")
        });
        assert_eq!(
            dom.attrs("svg > path", "d"),
            [Some("M1 1h22v22H1z"); 4],
            "{dom}"
        );
    }

    #[test]
    fn a_mark_size_set_on_its_slider_is_the_lockup_s_mark_in_em() {
        let dom = drawn_after_edits(playground, |story| slide_field(story, "mark_size", 1.5));
        assert_eq!(
            declarations(lockup(&dom).find("svg").attr("style")),
            ["height: 1.5em", "width: 1.5em"].into(),
            "{dom}"
        );
    }

    #[test]
    fn a_gap_set_on_its_slider_is_the_lockup_s_in_em() {
        let dom = drawn_after_edits(playground, |story| slide_field(story, "gap", 0.5));
        assert_eq!(
            declarations(lockup(&dom).attr("style")),
            ["font-size: 3rem", "gap: 0.5em"].into(),
            "{dom}"
        );
    }

    #[test]
    fn a_class_edited_in_the_playground_is_the_wordmark_s() {
        let dom = drawn_after_edits(playground, |story| write_field(story, "class", "wordmark"));
        assert_eq!(
            lockup(&dom).find(":scope > span").attr("class"),
            Some("pyle-wordmark wordmark"),
            "{dom}"
        );
    }

    #[test]
    fn a_part_edited_in_the_playground_is_the_one_drawn() {
        let dom = drawn_after_edits(playground, |story| {
            let fields = part(story, 1);
            let (ArgControl::Text(text), ArgControl::Text(class), ArgControl::Bool(accent)) = (
                fields.arg("text").expect("a text field").control(),
                fields.arg("class").expect("a class field").control(),
                fields.arg("accent").expect("an accent field").control(),
            ) else {
                panic!("`wordmark[1]` did not get text boxes and a checkbox");
            };
            text.set("grader".to_string());
            class.set("wordmark-grader".to_string());
            accent.set(true);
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
                (Some("pyle-wordmark-accent"), "Project".to_string()),
                (
                    Some("pyle-wordmark-accent wordmark-grader"),
                    "grader".to_string()
                ),
            ],
            "{dom}"
        );
    }

    #[test]
    fn a_size_edited_in_the_playground_is_the_lockup_s_letters() {
        let dom = drawn_after_edits(playground, |story| write(story, "size", "5rem"));
        assert_eq!(
            declarations(lockup(&dom).attr("style")),
            ["font-size: 5rem", "gap: 0.3em"].into(),
            "{dom}"
        );
    }
}
