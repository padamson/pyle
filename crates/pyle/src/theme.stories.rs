//! The theme playground: a [`Theme`] as one arg, a control for each of its
//! fields, over the components that read it. theoria's panel writes the
//! theme out as the Rust a site pastes in. Compiled only under the
//! `stories` feature.

use leptos::prelude::*;
use theoria::{Story, story};

use crate::components::gallery_stories::{StorySite, sample_sections};
use crate::theme::DEFAULT;
use crate::{PyleStyles, Theme};

/// Where the playground starts: the default theme without its dark palette.
const START: Theme = Theme {
    dark: None,
    ..DEFAULT
};

/// A look to design by hand. It starts as the default theme's light
/// palette, and draws a page of pyle's sections with it. An edit writes the
/// stylesheet again and redraws nothing else.
///
/// The page is drawn on `page`. The bar is on an older release, the state
/// that draws with every field: the bar on `surface`, the label in
/// `text_muted`, the menu on `surface_strong` with `border` and `radius`,
/// the notice in `accent`, and its link in `accent_hover` under the pointer.
/// The hero's lockup has its mark and the wordmark's first part in
/// `accent` and the rest in `text`, its title is in `text`, its tagline in
/// `text_muted`, and its buttons are a filled one, in `on_accent` on
/// `accent` (`accent_hover` under the pointer), and two outlined ones, in
/// `text` inside a faded `accent` border at twice the `radius`. The section's heading is in
/// `accent`, its words in `text_muted`, its code in `accent`, and its link
/// in `link`. Its two code blocks are on `code`, each with a border and a
/// caption in `accent`, at twice the `radius`: the first plain text in
/// `text`, and the second Rust, highlighted, its tokens in `syntax`.
///
/// `dark` starts off, so the system's setting changes nothing here. A site
/// that follows the system designs its light palette first, then turns
/// `dark` on, which starts at the default theme's dark palette, and designs
/// that one with the system set to dark.
#[story(name = "Theme/Playground", theme = START)]
fn playground(theme: Signal<Theme>) -> impl IntoView {
    view! {
        <PyleStyles theme />
        {sample_sections(StorySite::default())}
    }
}

pub fn stories() -> Vec<Story> {
    vec![playground()]
}

#[cfg(test)]
mod tests {
    use theoria::{ArgControl, Bounded};

    use super::*;
    use crate::components::test_support::{styles_of, stylesheets};
    use crate::{Palette, Syntax};

    #[test]
    fn the_page_starts_styled_by_the_default_theme_without_its_dark_palette() {
        let dom = leptotes::dom(|| playground().view());
        let light = Theme {
            dark: None,
            ..Theme::default()
        };
        assert_eq!(stylesheets(&dom), [styles_of(&light)], "{dom}");
    }

    #[test]
    fn a_color_edited_in_the_palette_is_the_one_the_page_is_styled_with() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("theme")
                    .field("palette")
                    .field("accent")
                    .set_color("rebeccapurple");
            })
        });
        let edited = Theme {
            palette: Palette {
                accent: "rebeccapurple",
                ..START.palette
            },
            ..START
        };
        assert_eq!(stylesheets(&dom), [styles_of(&edited)], "{dom}");
    }

    #[test]
    fn a_syntax_color_edited_in_the_palette_is_the_one_the_page_is_styled_with() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("theme")
                    .field("palette")
                    .field("syntax")
                    .field("keyword")
                    .set_color("rebeccapurple");
            })
        });
        let edited = Theme {
            palette: Palette {
                syntax: Syntax {
                    keyword: "rebeccapurple",
                    ..START.palette.syntax
                },
                ..START.palette
            },
            ..START
        };
        assert_eq!(stylesheets(&dom), [styles_of(&edited)], "{dom}");
    }

    #[test]
    fn the_radius_starts_on_a_slider_from_0_to_2_rem_in_eighths() {
        Owner::new().with(|| {
            let ArgControl::Group(theme) =
                playground().arg("theme").expect("a theme arg").control()
            else {
                panic!("`theme` did not get a group of controls");
            };
            let ArgControl::Bounded(radius) =
                theme.arg("radius").expect("a field `radius`").control()
            else {
                panic!("`radius` did not get a slider");
            };
            assert_eq!(
                radius.get_untracked(),
                Bounded::new(0.25).min(0.0).max(2.0).step(0.125)
            );
        });
    }

    #[test]
    fn a_radius_set_in_the_playground_is_written_in_rem() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("theme").field("radius").set_num(0.5);
            })
        });
        let edited = Theme {
            radius: "0.5rem",
            ..START
        };
        assert_eq!(stylesheets(&dom), [styles_of(&edited)], "{dom}");
    }

    #[test]
    fn turning_dark_on_styles_the_page_with_the_whole_default_theme() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("theme").field("dark").set_switch(true);
            })
        });
        assert_eq!(stylesheets(&dom), [styles_of(&DEFAULT)], "{dom}");
    }
}
