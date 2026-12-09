//! A small glyph drawn in the color of the text around it, and the icons
//! pyle's sections use.

use leptos::prelude::*;

use super::classes;

/// The icon's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("icon.css");

/// An icon: a glyph (a small drawn symbol, such as an arrow or a project's
/// logo) from SVG path data, filled in the color of the text around it,
/// so it follows a link's hover color or a heading's accent with no
/// setting of its own. Path data from [`icons`], or a site's own mark.
///
/// An icon has no margin: the space beside it is its container's, as a
/// hero's link sets a gap between an icon and its words.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Hero, Icon, icons};
///
/// # let _ = || {
/// view! {
///     <Hero title="pyle">
///         <a href="https://github.com/padamson/pyle">
///             <Icon path=icons::GITHUB />
///             "Source"
///         </a>
///     </Hero>
/// }
/// # };
/// ```
#[component]
pub fn Icon(
    /// SVG path data on a 24-unit square (`viewBox="0 0 24 24"`).
    #[prop(into)]
    path: TextProp,
    /// The width and height, as a CSS length. Unset or blank, the icon is
    /// 1.25em square, so it scales with the text around it. A size is
    /// written on the element, where it outranks any class: to size an icon
    /// from `class`, leave this unset.
    #[prop(optional, into)]
    size: MaybeProp<String>,
    /// What the icon means, for a reader who cannot see it. Unset or blank,
    /// the icon is decoration beside words that say the same, and assistive
    /// technology skips it.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Classes for the `<svg>`, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let name = move || label.get().filter(|label| !label.trim().is_empty());
    view! {
        <svg
            class=classes("pyle-icon", &class)
            style=move || {
                size.with(|size| {
                    size.as_deref()
                        .filter(|size| !size.trim().is_empty())
                        .map(|size| format!("width: {size}; height: {size}"))
                })
            }
            viewBox="0 0 24 24"
            width="24"
            height="24"
            fill="currentColor"
            aria-hidden=move || name().is_none().then_some("true")
            role=move || name().is_some().then_some("img")
            aria-label=name
        >
            <path d=move || path.get() />
        </svg>
    }
}

/// Declares each icon as a `pub const` and lists them all in `ALL`, so the
/// gallery's icon set shows every one.
macro_rules! icons {
    ($($(#[$doc:meta])* $name:ident = $path:literal;)*) => {
        $($(#[$doc])* pub const $name: &str = $path;)*

        /// Every icon, as its name and its path data.
        #[cfg(any(test, feature = "stories"))]
        pub(crate) const ALL: &[(&str, &str)] = &[$((stringify!($name), $name)),*];
    };
}

/// Path data for the icons pyle's sections draw, each on a 24-unit square,
/// for [`Icon`]'s `path`.
pub mod icons {
    icons! {
        /// GitHub's mark, from Simple Icons (CC0).
        GITHUB = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
        /// docs.rs's mark, from Simple Icons (CC0).
        DOCS_RS = "m22.903 11.728-4.528-1.697V4.945a1.69 1.69 0 0 0-1.097-1.58l-4.687-1.757a1.668 1.668 0 0 0-1.186 0L6.717 3.366a1.687 1.687 0 0 0-1.097 1.58v5.085l-4.528 1.697A1.69 1.69 0 0 0 0 13.308v5.16c0 .638.36 1.224.933 1.51l4.687 2.344a1.68 1.68 0 0 0 1.51 0L12 19.884l4.87 2.438a1.68 1.68 0 0 0 1.51 0l4.687-2.344a1.69 1.69 0 0 0 .933-1.51v-5.16c0-.703-.436-1.331-1.097-1.58zm-6.122-1.66-3.984 1.496V8.367l3.984-1.734zM7.22 4.88 12 3.09l4.781 1.79v.028L12 6.848l-4.781-1.94Zm3.937 13.645-3.984 1.992V16.81l3.984-1.818zm0-5.25-4.781 1.94-4.781-1.94v-.028l4.781-1.79 4.781 1.79zm11.25 5.25-3.984 1.992V16.81l3.984-1.818zm0-5.25-4.781 1.94-4.781-1.94v-.028l4.781-1.79 4.781 1.79z";
        // The rest are pyle's own, under its license: strokes 2.4 units wide.
        /// A tick, for a criterion met. Beside [`BOX`], done and open never
        /// differ by color alone.
        TICK = "M3 12.6 4.7 10.9 9.2 15.4 19.3 5.3 21 7 9.2 18.8Z";
        /// An empty box with round corners, for a criterion still open.
        BOX = "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Zm.4 2.4v13.2h13.2V5.4Z";
        /// A cross, for closing a popover.
        CLOSE = "M4.8 6.5 6.5 4.8 12 10.3 17.5 4.8 19.2 6.5 13.7 12 19.2 17.5 17.5 19.2 12 13.7 6.5 19.2 4.8 17.5 10.3 12Z";
        /// A chevron (a V-shaped arrow) pointing down, for a menu that opens.
        CHEVRON_DOWN = "M6.4 7.5 12 13.1 17.6 7.5 19.3 9.2 12 16.5 4.7 9.2Z";
    }
}

#[cfg(test)]
#[path = "icon.tests.rs"]
mod tests;
