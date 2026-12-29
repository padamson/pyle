//! The components, each as `<name>.rs` beside its rules (`<name>.css`), its
//! theoria stories (`<name>.stories.rs`, under the `stories` feature), and
//! its leptotes tests (`<name>.tests.rs`). The dotted names are not module
//! names, so each is declared with `#[path]`. `gallery.stories.rs` holds
//! what the stories share and gathers them.

use leptos::prelude::*;

mod brand;
mod button_link;
mod callout;
mod card;
mod card_grid;
mod code_block;
mod code_tabs;
mod feature_card;
mod figure;
mod footer;
mod hero;
mod icon;
mod install;
mod landing_page;
mod pill;
mod prose;
mod roadmap;
mod section;
mod step_panel;
mod version_bar;

pub use brand::{Brand, Lockup, Mark, PYLE, Wordmark, WordmarkPart};
pub use button_link::ButtonLink;
pub use callout::{Callout, Receipt};
pub use card::{Card, CardFoot};
pub use card_grid::{CardGrid, Columns};
pub use code_block::{Code, CodeBlock};
pub use code_tabs::CodeTabs;
pub use feature_card::{FeatureCard, FeatureLinks};
pub use figure::Figure;
pub use footer::{Footer, FooterLink};
pub use hero::{Badge, Hero, HeroNote, HeroTagline, Shows};
pub use icon::{Icon, icons};
pub use install::{Install, InstallLine, Package, Releases};
pub use landing_page::LandingPage;
pub use pill::Pill;
pub use prose::Prose;
pub use roadmap::{Roadmap, RoadmapBoard};
pub use section::Section;
pub use step_panel::{Step, StepPanel};
pub use version_bar::{DEFAULT_DEV_NOTICE, VersionBar, VersionSwitcher};

/// Every component's rules, for the one stylesheet.
pub(crate) const CSS: &[&str] = &[
    landing_page::CSS,
    version_bar::CSS,
    hero::CSS,
    prose::CSS,
    section::CSS,
    code_block::CSS,
    code_tabs::CSS,
    icon::CSS,
    button_link::CSS,
    card::CSS,
    feature_card::CSS,
    card_grid::CSS,
    callout::CSS,
    step_panel::CSS,
    pill::CSS,
    figure::CSS,
    roadmap::CSS,
    footer::CSS,
    brand::CSS,
];

/// A component's own class, then the site's `extra` classes after it, with
/// either left out when blank.
/// The JSON at `url`, read in the browser: `None` when the fetch fails,
/// answers with an error status, or holds something else.
async fn fetch_json<T: serde::de::DeserializeOwned>(url: &str) -> Option<T> {
    let response = gloo_net::http::Request::get(url).send().await.ok()?;
    if !response.ok() {
        return None;
    }
    response.json().await.ok()
}

fn classes(own: &str, extra: &str) -> String {
    [own.trim(), extra.trim()]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Which one of a row of `count` items a visitor has picked, such as a tab
/// or a step: the signal a pick sets, and the item shown. The first starts
/// picked. When the items change, the one in the place picked stays shown,
/// or the last once fewer remain.
fn picked_of(count: Signal<usize>) -> (RwSignal<usize>, Memo<usize>) {
    let picked = RwSignal::new(0_usize);
    let shown = Memo::new(move |_| shown_of(picked.get(), count.get()));
    // Once the items end before the one picked, the last is picked, so an
    // item added later is not shown in its place.
    Effect::new(move || picked.set(shown.get()));
    (picked, shown)
}

/// The item shown of `count` with the one at `picked` picked: that one, or
/// the last once the items end before it.
fn shown_of(picked: usize, count: usize) -> usize {
    picked.min(count.saturating_sub(1))
}

/// A repository's address, without a trailing slash.
fn repo(repository: &str) -> &str {
    repository.trim_end_matches('/')
}

/// A length a site gave, or `None` when it gave none or a blank one.
fn given(length: Option<&str>) -> Option<&str> {
    length.map(str::trim).filter(|length| !length.is_empty())
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::collections::BTreeSet;

    use leptotes::Dom;

    use crate::{Palette, Syntax, Theme};

    /// A palette unlike the default's in every color.
    pub(crate) const PLAIN: Palette = Palette {
        page: "p",
        surface: "s",
        surface_strong: "ss",
        border: "b",
        text: "t",
        text_muted: "tm",
        accent: "a",
        accent_hover: "ah",
        on_accent: "oa",
        link: "l",
        code: "c",
        planned: "pl",
        in_progress: "ip",
        done: "d",
        syntax: Syntax {
            keyword: "sk",
            string: "ss",
            comment: "sc",
            constant: "sn",
            function: "sf",
            type_name: "st",
        },
    };

    /// A theme unlike the default in every field, with no dark palette.
    pub(crate) const ONE_LOOK: Theme = Theme {
        palette: PLAIN,
        dark: None,
        radius: "2px",
        font: "serif",
    };

    /// The `<style>` element `PyleStyles` draws for `theme`, as `stylesheets`
    /// reads one.
    pub(crate) fn styles_of(theme: &Theme) -> (Option<&'static str>, String) {
        (Some("pyle-styles"), crate::stylesheet(theme))
    }

    /// Every `<style>` element in `dom`, as its id and its text.
    pub(crate) fn stylesheets(dom: &Dom) -> Vec<(Option<&str>, String)> {
        dom.attrs("style", "id")
            .into_iter()
            .zip(dom.text_contents("style"))
            .collect()
    }

    /// How assistive technology sees the element `selector` finds in
    /// `dom`: its `role`, its `aria-label`, and its `aria-hidden`.
    pub(crate) fn accessibility<'a>(
        dom: &'a Dom,
        selector: &str,
    ) -> (Option<&'a str>, Option<&'a str>, Option<&'a str>) {
        let element = dom.find(selector);
        (
            element.attr("role"),
            element.attr("aria-label"),
            element.attr("aria-hidden"),
        )
    }

    /// The declarations in a `style` attribute, however Leptos punctuates
    /// it.
    pub(crate) fn declarations(style: Option<&str>) -> BTreeSet<&str> {
        style
            .unwrap_or_default()
            .split(';')
            .map(str::trim)
            .filter(|declaration| !declaration.is_empty())
            .collect()
    }

    /// The alt text of each badge a hero in `dom` draws, in order.
    pub(crate) fn badges_drawn(dom: &Dom) -> Vec<Option<&str>> {
        dom.attrs(".pyle-hero-badges img", "alt")
    }
}

#[cfg(test)]
mod tests {
    use super::{classes, given, shown_of};

    #[test]
    fn the_item_picked_stays_shown_while_the_items_reach_it() {
        assert_eq!(shown_of(1, 3), 1);
    }

    #[test]
    fn the_last_item_is_shown_once_the_items_end_before_the_one_picked() {
        assert_eq!(shown_of(2, 2), 1);
    }

    #[test]
    fn a_component_with_no_classes_from_the_site_has_only_its_own() {
        assert_eq!(classes("pyle-hero", ""), "pyle-hero");
    }

    #[test]
    fn the_site_s_classes_follow_the_component_s_own() {
        assert_eq!(classes("pyle-hero", "mt-8 wide"), "pyle-hero mt-8 wide");
    }

    #[test]
    fn a_part_with_no_class_of_its_own_has_only_the_site_s() {
        assert_eq!(classes("", "wordmark-as"), "wordmark-as");
    }

    #[test]
    fn a_length_given_is_kept() {
        assert_eq!(given(Some("3rem")), Some("3rem"));
    }

    #[test]
    fn a_blank_length_is_none_given() {
        assert_eq!(given(Some(" ")), None);
    }
}

#[cfg(any(test, feature = "stories"))]
#[path = "gallery.stories.rs"]
pub(crate) mod gallery_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "version_bar.stories.rs"]
mod version_bar_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "hero.stories.rs"]
mod hero_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "icon.stories.rs"]
mod icon_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "prose.stories.rs"]
mod prose_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "section.stories.rs"]
mod section_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "button_link.stories.rs"]
mod button_link_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "card.stories.rs"]
mod card_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "feature_card.stories.rs"]
mod feature_card_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "figure.stories.rs"]
mod figure_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "callout.stories.rs"]
mod callout_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "step_panel.stories.rs"]
mod step_panel_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "footer.stories.rs"]
mod footer_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "card_grid.stories.rs"]
mod card_grid_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "pill.stories.rs"]
mod pill_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "roadmap.stories.rs"]
mod roadmap_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "code_block.stories.rs"]
mod code_block_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "code_tabs.stories.rs"]
mod code_tabs_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "install.stories.rs"]
mod install_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "brand.stories.rs"]
mod brand_stories;

#[cfg(any(test, feature = "stories"))]
pub(crate) mod gate;

#[cfg(any(test, feature = "stories"))]
#[path = "gate.stories.rs"]
mod gate_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "landing_page.stories.rs"]
mod landing_page_stories;

#[cfg(any(test, feature = "stories"))]
pub use gallery_stories::{StorySite, in_each_palette, playgrounds, stories, stories_for};
