//! A project's brand, and the three ways a page draws it: the mark alone,
//! the wordmark alone, and the two side by side.

use leptos::prelude::*;

use super::{Icon, classes, given};

/// The brand's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("brand.css");

/// A brand: how a project is drawn where it is named, as a mark, a
/// wordmark, and how the two sit together in a lockup. A site writes its
/// own as a `const` and hands it to [`Mark`], [`Wordmark`], and [`Lockup`].
///
/// The wordmark's faces are the brand's, not pyle's: the site loads the
/// brand's stylesheet and fonts (in `index.html`, and in `theoria.toml`
/// for its gallery), and that stylesheet sets each face on the classes
/// named here. pyle sets only the colors, so a brand stylesheet outside
/// pyle's layer outranks them where it sets its own.
///
/// ```
/// use pyle::{Brand, WordmarkPart};
///
/// const ASBUILT: Brand = Brand {
///     name: "asbuilt",
///     mark: "M14.24 3.21L17.61 1.26L21.97 8.81L18.6 10.76z",
///     small_mark: None,
///     mark_size: "1.25em",
///     class: "wordmark",
///     wordmark: &[
///         WordmarkPart { text: "AS", class: "wordmark-as", axes: &[], accent: true },
///         WordmarkPart { text: "BUILT", class: "wordmark-built", axes: &[("wght", 700.0)], accent: false },
///     ],
///     gap: "0.33em",
/// };
/// # let _ = ASBUILT;
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brand {
    /// The project's name as a reader who cannot see the brand hears it.
    pub name: &'static str,
    /// The mark: the brand's glyph, as SVG path data on a 24-unit square
    /// (`viewBox="0 0 24 24"`), drawn in the color of the text around it.
    pub mark: &'static str,
    /// A simpler mark for sizes at which the mark's detail blurs, such as
    /// a favicon's. `None` is the mark at every size.
    pub small_mark: Option<&'static str>,
    /// How tall the mark is beside the wordmark in a lockup, as a CSS
    /// length in `em`, so it follows the letters' size.
    pub mark_size: &'static str,
    /// The class the brand's stylesheet sets the wordmark's face on, given
    /// to the wordmark's outer element.
    pub class: &'static str,
    /// The wordmark's parts, in the order they are read.
    pub wordmark: &'static [WordmarkPart],
    /// The space between the mark and the wordmark in a lockup, as a CSS
    /// length in `em`.
    pub gap: &'static str,
}

/// pyle's own brand, which its landing page and its gallery wear. pyle is
/// from the Greek for gate, so its mark is one. A script,
/// `crates/pyle-brand/examples/pyle.rs` in pyle's repository, draws both
/// marks.
///
/// Its wordmark is set in Commissioner, which `brand/wordmark.css` declares.
pub const PYLE: Brand = Brand {
    name: "pyle",
    mark: include_str!("../../../../brand/mark.path").trim_ascii(),
    small_mark: Some(include_str!("../../../../brand/small-mark.path").trim_ascii()),
    mark_size: "1em",
    class: "wordmark",
    wordmark: &[WordmarkPart {
        text: "pyle",
        class: "",
        axes: &[("wght", 450.0), ("FLAR", 100.0)],
        accent: false,
    }],
    gap: "0.1em",
};

/// One run of a wordmark's letters, set in one face and one color, such as
/// asbuilt's AS beside its BUILT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WordmarkPart {
    /// The letters, as they are drawn.
    pub text: &'static str,
    /// The class the brand's stylesheet sets this part's face on. Blank,
    /// the part is in the wordmark's face.
    pub class: &'static str,
    /// Each axis of a variable font the part sets, by its four-letter tag,
    /// and its value, such as `("wght", 700.0)`. They replace
    /// the stylesheet's `font-variation-settings` whole, so give every axis
    /// the part needs. Empty, the stylesheet's stand.
    pub axes: &'static [(&'static str, f64)],
    /// Drawn in the palette's `accent`, or else in its `text`.
    pub accent: bool,
}

/// The mark: a brand's glyph alone, in the color of the text around it, as
/// a page's footer or a site's favicon shows it. It is named by the
/// brand's `name`, so a reader who cannot see it hears whose it is.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Brand, Mark};
///
/// # const BRAND: Brand = Brand {
/// #     name: "project-name", mark: "M3 3h18v18H3z", small_mark: None, mark_size: "1em",
/// #     class: "", wordmark: &[], gap: "0.3em",
/// # };
/// # let _ = || {
/// view! { <Mark brand=BRAND size="2rem" /> }
/// # };
/// ```
#[component]
pub fn Mark(
    /// The brand whose mark this is.
    brand: Brand,
    /// The width and height, as a CSS length. Unset or blank, the mark is
    /// 1.25em square, as an [`Icon`] is.
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// Draws the brand's `small_mark`, where it has one.
    #[prop(optional)]
    small: bool,
    /// Classes for the `<svg>`, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let glyph = brand.small_mark.filter(|_| small).unwrap_or(brand.mark);
    view! { <Icon path=glyph size label=brand.name class /> }
}

/// The wordmark: the project's name set in the brand's faces, its parts in
/// the `accent` or in `text`. It is one image named by the brand's `name`,
/// so a reader hears the name and not its parts.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Brand, Wordmark};
///
/// # const BRAND: Brand = Brand {
/// #     name: "project-name", mark: "M3 3h18v18H3z", small_mark: None, mark_size: "1em",
/// #     class: "", wordmark: &[], gap: "0.3em",
/// # };
/// # let _ = || {
/// view! { <footer>"Built with " <Wordmark brand=BRAND /></footer> }
/// # };
/// ```
#[component]
pub fn Wordmark(
    /// The brand whose wordmark this is.
    brand: Brand,
    /// Classes for the wordmark, after pyle's and the brand's.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    wordmark(brand, &class, true)
}

/// The lockup: a brand's mark and its wordmark side by side, `gap` apart,
/// the mark in the `accent` and `mark_size` tall, as a hero opens with it.
/// It is one image named by the brand's `name`.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Brand, Lockup};
///
/// # const BRAND: Brand = Brand {
/// #     name: "project-name", mark: "M3 3h18v18H3z", small_mark: None, mark_size: "1em",
/// #     class: "", wordmark: &[], gap: "0.3em",
/// # };
/// # let _ = || {
/// view! { <Lockup brand=BRAND size="3rem" /> }
/// # };
/// ```
#[component]
pub fn Lockup(
    /// The brand to draw.
    brand: Brand,
    /// The letters' size, as a CSS length, from which the mark and the gap
    /// take theirs. Unset or blank, the lockup takes the size of the text
    /// around it.
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// Classes for the lockup, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let gap = brand.gap;
    let style = move || {
        size.with(|size| {
            let size = given(size.as_deref())
                .map(|size| format!("font-size: {size}; "))
                .unwrap_or_default();
            format!("{size}gap: {gap}")
        })
    };
    view! {
        <span class=classes("pyle-lockup", &class) role="img" aria-label=brand.name style=style>
            <Icon path=brand.mark size=brand.mark_size />
            {wordmark(brand, "", false)}
        </span>
    }
}

/// The wordmark's span, with pyle's class, the brand's, then `extra`, and
/// its parts, each a span of its letters with the brand's class for it.
/// `named`, it is an image named by the brand; otherwise it is hidden from
/// assistive technology, as the lockup's is beside a name of its own.
fn wordmark(brand: Brand, extra: &str, named: bool) -> impl IntoView + use<> {
    let class = classes(&classes("pyle-wordmark", brand.class), extra);
    let parts = brand
        .wordmark
        .iter()
        .map(|part| {
            let own = if part.accent {
                "pyle-wordmark-accent"
            } else {
                ""
            };
            view! { <span class=classes(own, part.class) style=variations(part.axes)>{part.text}</span> }
        })
        .collect_view();
    view! {
        <span
            class=class
            role=named.then_some("img")
            aria-label=named.then_some(brand.name)
            aria-hidden=(!named).then_some("true")
        >
            {parts}
        </span>
    }
}

/// The declaration that sets a variable font's `axes`, or `None` where there
/// are none to set.
fn variations(axes: &[(&str, f64)]) -> Option<String> {
    let set: Vec<String> = axes
        .iter()
        .map(|(tag, value)| format!("\"{tag}\" {value}"))
        .collect();
    (!set.is_empty()).then(|| format!("font-variation-settings: {}", set.join(", ")))
}

#[cfg(test)]
#[path = "brand.tests.rs"]
mod tests;
