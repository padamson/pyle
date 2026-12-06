//! theoria stories for the icon. Compiled only under the `stories` feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::gallery_stories::{StorySite, framed};
use super::{Icon, icons};

/// Every icon in [`icons`] beside its name, in the text color of `site`'s
/// theme.
fn icon_set(site: StorySite) -> impl IntoView {
    let rows = icons::ALL
        .iter()
        .copied()
        .map(|(name, path)| {
            view! {
                <li style="display: flex; align-items: center; gap: 0.75rem">
                    <Icon path size="2rem" />
                    <code>{name}</code>
                </li>
            }
        })
        .collect_view();
    framed(
        site.theme,
        view! { <ul style="list-style: none; margin: 0; padding: 1.5rem; display: grid; gap: 1rem">{rows}</ul> },
    )
}

/// One icon from path data, to try a glyph before it goes into a site.
///
/// - `path`: SVG path data on a 24-unit square.
/// - `size`: the width and height, as a CSS length.
/// - `label`: what the icon means. Blank, the icon is decoration.
///
/// An edit to any of them changes the drawn icon in place.
#[story(name = "Icon/Playground", path = icons::GITHUB, size = "4rem", label = "")]
fn playground(path: Signal<String>, size: Signal<String>, label: Signal<String>) -> impl IntoView {
    framed(
        StorySite::default().theme,
        view! {
            <div style="padding: 1.5rem">
                <Icon path size label />
            </div>
        },
    )
}

/// The icon set as `site` shows it.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![Story::new("Icon/The icon set", move || icon_set(site))]
}

/// pyle's own gallery: the icon set under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use theoria::ArgControl;

    use super::*;
    use crate::components::test_support::{declarations, drawn_after};

    /// The playground, drawn after its text box `arg` is set to `value`.
    fn edited(arg: &'static str, value: &'static str) -> leptotes::Dom {
        drawn_after(playground, arg, move |control| {
            let ArgControl::Text(text) = control else {
                panic!("`{arg}` did not get a text box");
            };
            text.set(value.to_string());
        })
    }

    #[test]
    fn the_icon_set_draws_each_icon_beside_its_name() {
        let dom = leptotes::dom(|| icon_set(StorySite::default()));
        let drawn: Vec<_> = dom
            .attrs("li path", "d")
            .into_iter()
            .zip(dom.text_contents("li code"))
            .collect();
        let expected: Vec<_> = icons::ALL
            .iter()
            .map(|&(name, path)| (Some(path), name.to_string()))
            .collect();
        assert_eq!(drawn, expected, "{dom}");
    }

    #[test]
    fn a_path_edited_in_the_playground_is_the_one_drawn() {
        let dom = edited("path", icons::TICK);
        assert_eq!(dom.find("svg > path").attr("d"), Some(icons::TICK), "{dom}");
    }

    #[test]
    fn a_size_edited_in_the_playground_is_the_one_drawn() {
        let dom = edited("size", "1rem");
        assert_eq!(
            declarations(dom.find("svg").attr("style")),
            ["height: 1rem", "width: 1rem"].into(),
            "{dom}"
        );
    }

    #[test]
    fn a_label_edited_in_the_playground_names_the_icon_as_an_image() {
        let dom = edited("label", "GitHub");
        let svg = dom.find("svg");
        assert_eq!(
            (
                svg.attr("aria-hidden"),
                svg.attr("role"),
                svg.attr("aria-label")
            ),
            (None, Some("img"), Some("GitHub")),
            "{dom}"
        );
    }
}
