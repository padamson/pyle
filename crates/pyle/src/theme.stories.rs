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
/// The hero's title is in `text`, its tagline in `text_muted`, and its
/// links in `accent`.
///
/// `dark` starts off, so the system's setting changes nothing here. A site
/// that follows the system designs its light palette first, then turns
/// `dark` on, which starts at the default theme's dark palette, and designs
/// that one with the system set to dark.
#[story(name = "Theme/Playground", theme = START)]
fn playground(theme: Signal<Theme>) -> impl IntoView {
    let StorySite {
        prefix, dev_notice, ..
    } = StorySite::default();
    view! {
        <PyleStyles theme />
        {sample_sections(prefix, dev_notice)}
    }
}

pub fn stories() -> Vec<Story> {
    vec![playground()]
}

#[cfg(test)]
mod tests {
    use leptotes::Dom;
    use theoria::{ArgControl, Color, GroupControl};

    use super::*;
    use crate::Palette;
    use crate::components::test_support::{styles_of, stylesheets};

    /// The control of the field `name` in `fields`.
    fn field(fields: GroupControl, name: &str) -> ArgControl {
        fields
            .arg(name)
            .unwrap_or_else(|| panic!("no field `{name}`"))
            .control()
    }

    /// The controls of the fields of the group `control`.
    fn group(control: ArgControl) -> GroupControl {
        let ArgControl::Group(fields) = control else {
            panic!("not a group of controls");
        };
        fields
    }

    /// The playground, built and then given `edit` through its controls
    /// before it is drawn, so what it draws with is read from the theme
    /// when drawn, not when built. `edit` is given the group of the theme's
    /// fields.
    fn drawn_after(edit: impl FnOnce(GroupControl) + Send + Sync + 'static) -> Dom {
        leptotes::dom(move || {
            let story = playground();
            let view = story.view();
            edit(group(story.arg("theme").expect("a theme arg").control()));
            view
        })
    }

    #[test]
    fn the_page_starts_styled_by_the_default_theme_without_its_dark_palette() {
        let dom = drawn_after(|_| {});
        let light = Theme {
            dark: None,
            ..Theme::default()
        };
        assert_eq!(stylesheets(&dom), [styles_of(&light)], "{dom}");
    }

    #[test]
    fn a_color_edited_in_the_palette_is_the_one_the_page_is_styled_with() {
        let dom = drawn_after(|theme| {
            let palette = group(field(theme, "palette"));
            let ArgControl::Color(accent) = field(palette, "accent") else {
                panic!("`accent` did not get the color control");
            };
            accent.set(Color::from("rebeccapurple"));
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
    fn turning_dark_on_styles_the_page_with_the_whole_default_theme() {
        let dom = drawn_after(|theme| {
            let dark = theme.arg("dark").expect("a dark arg");
            dark.switch().expect("`dark` has a switch").set(true);
        });
        assert_eq!(stylesheets(&dom), [styles_of(&DEFAULT)], "{dom}");
    }
}
