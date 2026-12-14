//! theoria stories for the hero. Compiled only under the `stories` feature.

use leptos::prelude::*;
use theoria::{Choice, Story, story};

use super::brand_stories::{SAMPLE, arg};
use super::button_link_stories::sample_buttons;
use super::gallery_stories::{StorySite, framed};
use super::{Badge, Hero, HeroNote, HeroTagline, LandingPage, Shows};
use crate::{Snapshot, Version};

/// The release the stories' page is when it is not main's build.
pub(crate) const RELEASE: Snapshot = Snapshot::Release(Version::new(0, 15, 0));

/// A badge drawn as shields.io draws one, `label` on grey beside `value` on
/// `color`, written into the page so the gallery loads nothing from the
/// network.
macro_rules! shield {
    ($label:literal, $value:literal, $color:literal) => {
        concat!(
            "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='136' height='20'>",
            "<rect width='64' height='20' fill='%23555'/>",
            "<rect x='64' width='72' height='20' fill='%23",
            $color,
            "'/><g fill='%23fff' font-family='Verdana,sans-serif' font-size='11' text-anchor='middle'>",
            "<text x='32' y='14'>",
            $label,
            "</text><text x='100' y='14'>",
            $value,
            "</text></g></svg>"
        )
    };
}

/// The badges the stories' hero holds, a site's usual three: CI, for every
/// build; crates.io saying unreleased, for main's build, unlinked as there
/// is no page yet; and crates.io with the version, for a release. Each link
/// goes to a place on the story's own page, so a click stays in the
/// gallery.
pub(crate) const SAMPLE_BADGES: [Badge; 3] = [
    Badge {
        src: shield!("CI", "passing", "4c1"),
        alt: "CI",
        href: Some("#ci"),
        shows: Shows::Always,
    },
    Badge {
        src: shield!("crates.io", "unreleased", "9f9f9f"),
        alt: "crates.io: unreleased",
        href: None,
        shows: Shows::OnDev,
    },
    Badge {
        src: shield!("crates.io", "v0.15.0", "007ec6"),
        alt: "crates.io",
        href: Some("#crates-io"),
        shows: Shows::OnRelease,
    },
];

/// The hero with every part, on a page that is `current`, as `site`
/// shows it.
fn whole_hero(site: StorySite, current: Snapshot) -> impl IntoView {
    framed(
        site.theme,
        view! {
            <LandingPage current>
                <Hero title="What it does, in a few words" brand=site.brand badges=SAMPLE_BADGES>
                    <HeroTagline slot>
                        "How the project does it, in a line or two, with "
                        <code>"code"</code>
                        " and a "
                        <a href="#link">"link"</a>
                        "."
                    </HeroTagline>
                    <HeroNote slot>"A detail under it, smaller and fainter."</HeroNote>
                    {sample_buttons()}
                </Hero>
            </LandingPage>
        },
    )
}

/// The hero as `site` shows it: whole on main's build and on a release,
/// and with only its title.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Hero/On main's build", move || {
            whole_hero(site, Snapshot::Dev)
        })
        .with_description(
            "Every part, on main's build: the brand, the title, the tagline, the note, the badges \
             for every build and for main's (CI, and crates.io: unreleased), and the buttons.",
        ),
        Story::new("Hero/On a release", move || whole_hero(site, RELEASE)).with_description(
            "The same hero on a release, which draws the badges for every build and for a \
             release (CI, and the crates.io version).",
        ),
        Story::new("Hero/Title only", move || {
            framed(site.theme, view! { <Hero title="Project name" /> })
        }),
    ]
}

/// The hero with every part, to try each of its inputs. It sits in a page,
/// whose build picks the badges it draws.
///
/// - `current`: the page's build, main's or a release.
/// - `title`: the page's heading. Under the brand, which names the
///   project, it says what the project does.
/// - `brand`: the site's brand, drawn as its lockup. The switch takes it
///   away, and a site with no brand gives its name as the title.
/// - `tagline` and `note`: the words of the two slots, as text. A site's
///   may hold `<code>` and links too.
/// - `badges`: each badge's image and its alt text. Its `shows` and `href`
///   stay as they start (a badge for every build, one for main's, and one
///   for a release), since theoria has no control for an enum or an
///   `Option` of text.
///
/// The buttons are a fixed row, the button link's own playground tries
/// one. An edit draws the hero again.
#[story(
    name = "Hero/Playground",
    current = Choice::new([Snapshot::Dev, RELEASE]),
    title = "What it does, in a few words",
    brand = Some(arg::Brand::of(SAMPLE)),
    tagline = "How the project does it, in a line or two.",
    note = "A detail under it, smaller and fainter.",
    badges = SAMPLE_BADGES.to_vec()
)]
fn playground(
    current: Signal<Choice<Snapshot>>,
    title: Signal<String>,
    brand: Signal<Option<arg::Brand>>,
    tagline: Signal<String>,
    note: Signal<String>,
    badges: Signal<Vec<Badge>>,
) -> impl IntoView {
    // Once per edit of the brand, not of every control: each draw leaks
    // the wordmark's parts.
    let brand = Memo::new(move |_| brand.get().map(arg::Brand::drawn));
    framed(StorySite::default().theme, move || {
        // Each read here, where it is tracked: the hero is the page's
        // child, and Leptos calls a component's children untracked.
        let (current, title, brand, tagline, note, badges) = (
            current.get().value(),
            title.get(),
            brand.get(),
            tagline.get(),
            note.get(),
            badges.get(),
        );
        view! {
            <LandingPage current>
                <Hero title brand badges>
                    <HeroTagline slot>{tagline}</HeroTagline>
                    <HeroNote slot>{note}</HeroNote>
                    {sample_buttons()}
                </Hero>
            </LandingPage>
        }
    })
}

/// pyle's own gallery: the hero under the default theme, and the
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
    use crate::components::test_support::{badges_drawn, control_of, drawn_after_edits, write};

    #[test]
    fn the_story_on_main_s_build_draws_the_badges_main_s_build_shows() {
        let dom = leptotes::dom(|| whole_hero(StorySite::default(), Snapshot::Dev));
        assert_eq!(
            badges_drawn(&dom),
            [Some("CI"), Some("crates.io: unreleased")],
            "{dom}"
        );
    }

    #[test]
    fn the_story_on_a_release_draws_the_badges_a_release_shows() {
        let dom = leptotes::dom(|| whole_hero(StorySite::default(), RELEASE));
        assert_eq!(badges_drawn(&dom), [Some("CI"), Some("crates.io")], "{dom}");
    }

    #[test]
    fn the_playground_starts_on_main_s_build() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            badges_drawn(&dom),
            [Some("CI"), Some("crates.io: unreleased")],
            "{dom}"
        );
    }

    #[test]
    fn a_release_picked_in_the_playground_draws_the_release_s_badges() {
        let dom = drawn_after_edits(playground, |story| {
            let ArgControl::Choice(menu) = control_of(story, "current") else {
                panic!("`current` did not get a menu");
            };
            menu.select(1);
        });
        assert_eq!(badges_drawn(&dom), [Some("CI"), Some("crates.io")], "{dom}");
    }

    #[test]
    fn a_title_edited_in_the_playground_is_the_heading_drawn() {
        let dom = drawn_after_edits(playground, |story| write(story, "title", "asbuilt"));
        assert_eq!(dom.texts("#hero-title"), ["asbuilt"], "{dom}");
    }

    #[test]
    fn the_brand_switched_off_in_the_playground_is_not_drawn() {
        let dom = drawn_after_edits(playground, |story| {
            story
                .arg("brand")
                .expect("no arg `brand`")
                .switch()
                .expect("`brand` has a switch")
                .set(false);
        });
        assert_eq!(dom.count("#hero-brand"), 0, "{dom}");
    }

    #[test]
    fn a_tagline_edited_in_the_playground_is_the_tagline_drawn() {
        let dom = drawn_after_edits(playground, |story| write(story, "tagline", "Fast."));
        assert_eq!(dom.texts("#hero-tagline"), ["Fast."], "{dom}");
    }

    #[test]
    fn a_note_edited_in_the_playground_is_the_note_drawn() {
        let dom = drawn_after_edits(playground, |story| write(story, "note", "Unofficial."));
        assert_eq!(dom.texts("#hero-note"), ["Unofficial."], "{dom}");
    }

    #[test]
    fn a_badge_s_alt_edited_in_the_playground_is_its_image_s() {
        let dom = drawn_after_edits(playground, |story| {
            let ArgControl::List(badges) = control_of(story, "badges") else {
                panic!("`badges` did not get a list");
            };
            let ArgControl::Group(fields) = badges.items()[0].control() else {
                panic!("`badges[0]` did not get a group of controls");
            };
            let ArgControl::Text(alt) = fields.arg("alt").expect("no field `alt`").control() else {
                panic!("`alt` did not get a text box");
            };
            alt.set("build".to_string());
        });
        assert_eq!(
            badges_drawn(&dom),
            [Some("build"), Some("crates.io: unreleased")],
            "{dom}"
        );
    }
}
