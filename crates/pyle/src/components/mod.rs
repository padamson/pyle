//! The components, each as `<name>.rs` beside its rules (`<name>.css`), its
//! theoria stories (`<name>.stories.rs`, under the `stories` feature), and
//! its leptotes tests (`<name>.tests.rs`). The dotted names are not module
//! names, so each is declared with `#[path]`. `gallery.stories.rs` holds
//! what the stories share and gathers them.

mod brand;
mod button_link;
mod card;
mod card_grid;
mod code_block;
mod code_tabs;
mod hero;
mod icon;
mod landing_page;
mod pill;
mod prose;
mod section;
mod version_bar;

pub use brand::{Brand, Lockup, Mark, Wordmark, WordmarkPart};
pub use button_link::ButtonLink;
pub use card::{Card, CardFoot};
pub use card_grid::{CardGrid, Columns};
pub use code_block::{Code, CodeBlock};
pub use code_tabs::CodeTabs;
pub use hero::{Badge, Hero, HeroNote, HeroTagline, Shows};
pub use icon::{Icon, icons};
pub use landing_page::LandingPage;
pub use pill::Pill;
pub use prose::Prose;
pub use section::Section;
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
    card_grid::CSS,
    pill::CSS,
    brand::CSS,
];

/// A component's own class, then the site's `extra` classes after it, with
/// either left out when blank.
fn classes(own: &str, extra: &str) -> String {
    [own.trim(), extra.trim()]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A length a site gave, or `None` when it gave none or a blank one.
fn given(length: Option<&str>) -> Option<&str> {
    length.map(str::trim).filter(|length| !length.is_empty())
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::collections::BTreeSet;

    use leptos::prelude::Set;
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

    /// The story `build` makes, drawn after `edit` is given the control of
    /// its arg `arg`.
    pub(crate) fn drawn_after(
        build: fn() -> theoria::Story,
        arg: &'static str,
        edit: impl FnOnce(theoria::ArgControl) + Send + Sync + 'static,
    ) -> Dom {
        drawn_after_edits(build, move |story| edit(control_of(story, arg)))
    }

    /// The story `build` makes, drawn after `edits` has edited its args.
    /// The story is built and its view taken before the edits, so a value
    /// read once, when the story is built, would be the first one and fail
    /// the test.
    pub(crate) fn drawn_after_edits(
        build: fn() -> theoria::Story,
        edits: impl FnOnce(&theoria::Story) + Send + Sync + 'static,
    ) -> Dom {
        leptotes::dom(move || {
            let story = build();
            let view = story.view();
            edits(&story);
            view
        })
    }

    /// Sets the text box of `story`'s arg `arg` to `value`.
    pub(crate) fn write(story: &theoria::Story, arg: &str, value: &str) {
        let theoria::ArgControl::Text(text) = control_of(story, arg) else {
            panic!("`{arg}` did not get a text box");
        };
        text.set(value.to_string());
    }

    /// Sets `control`, a text box, to `value`.
    pub(crate) fn type_into(control: theoria::ArgControl, value: &str) {
        let theoria::ArgControl::Text(text) = control else {
            panic!("no text box to type {value:?} into");
        };
        text.set(value.to_string());
    }

    /// Selects the variant `label` in `control`, an enum's menu of
    /// variants, and gives back its field `field`.
    pub(crate) fn variant_field(
        control: theoria::ArgControl,
        label: &str,
        field: &str,
    ) -> theoria::Arg {
        let theoria::ArgControl::Variant(variants) = control else {
            panic!("no menu of variants to select `{label}` in");
        };
        let labels = variants.labels();
        let index = labels
            .iter()
            .position(|each| *each == label)
            .unwrap_or_else(|| panic!("no variant `{label}` in {labels:?}"));
        variants.select(index);
        variants
            .arg(field)
            .unwrap_or_else(|| panic!("no field `{field}` in the variant `{label}`"))
    }

    /// Selects the variant `label` in `control`, the menu of a value of
    /// [`crate::Code`], and sets its code to `text`.
    pub(crate) fn write_code(control: theoria::ArgControl, label: &str, text: &str) {
        type_into(variant_field(control, label, "0").control(), text);
    }

    /// The control of `story`'s arg `arg`.
    pub(crate) fn control_of(story: &theoria::Story, arg: &str) -> theoria::ArgControl {
        story
            .arg(arg)
            .unwrap_or_else(|| panic!("no arg `{arg}`"))
            .control()
    }

    /// The alt text of each badge a hero in `dom` draws, in order.
    pub(crate) fn badges_drawn(dom: &Dom) -> Vec<Option<&str>> {
        dom.attrs(".pyle-hero-badges img", "alt")
    }

    /// Every class an element of `dom` carries that has no rule in pyle's stylesheet. A
    /// class renamed in a component and not in its rules leaves that part
    /// unstyled, and no other native test would say so.
    pub(crate) fn unruled_classes(dom: &Dom) -> Vec<String> {
        let css = crate::stylesheet(&crate::Theme::default());
        let classes: BTreeSet<&str> = dom
            .attrs("[class]", "class")
            .into_iter()
            .flatten()
            .flat_map(str::split_whitespace)
            .collect();
        classes
            .into_iter()
            .filter(|class| !css.contains(&format!(".{class} {{")))
            .map(str::to_string)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{classes, given};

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
#[path = "card_grid.stories.rs"]
mod card_grid_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "pill.stories.rs"]
mod pill_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "code_block.stories.rs"]
mod code_block_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "code_tabs.stories.rs"]
mod code_tabs_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "brand.stories.rs"]
mod brand_stories;

#[cfg(any(test, feature = "stories"))]
#[path = "landing_page.stories.rs"]
mod landing_page_stories;

#[cfg(any(test, feature = "stories"))]
pub use gallery_stories::{StorySite, stories, stories_for};
