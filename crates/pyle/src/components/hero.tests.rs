//! leptotes tests for the hero: which badges a build shows, and what its
//! first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Badge, Hero, HeroNote, HeroTagline, Shows};
use crate::components::hero_stories::RELEASE;
use crate::components::test_support::badges_drawn;
use crate::{Brand, Glyph, LandingPage, Snapshot};

/// Whether a badge that `shows` is drawn on main's build, on a release,
/// and with no build known, in that order.
fn shown(shows: Shows) -> [bool; 3] {
    [Some(Snapshot::Dev), Some(RELEASE), None].map(|current| shows.on(current))
}

#[test]
fn a_badge_for_every_build_shows_on_each_and_with_none_known() {
    assert_eq!(shown(Shows::Always), [true, true, true]);
}

#[test]
fn a_badge_for_main_s_build_shows_only_there() {
    assert_eq!(shown(Shows::OnDev), [true, false, false]);
}

#[test]
fn a_badge_for_a_release_shows_only_on_one() {
    assert_eq!(shown(Shows::OnRelease), [false, true, false]);
}

/// A brand for the hero to open with.
const BRAND: Brand = Brand {
    name: "pyle",
    mark: Glyph::Path("M3 3h18v18H3z"),
    small_mark: None,
    mark_size: "1em",
    class: "",
    wordmark: &[],
    gap: "0.3em",
};

/// A badge for every build, linked; one for main's build, unlinked; and one
/// for a release, linked: one of each kind, in that order.
const BADGES: [Badge; 3] = [
    Badge {
        src: "ci.svg",
        alt: "CI",
        href: Some("/ci"),
        shows: Shows::Always,
    },
    Badge {
        src: "unreleased.svg",
        alt: "crates.io: unreleased",
        href: None,
        shows: Shows::OnDev,
    },
    Badge {
        src: "version.svg",
        alt: "crates.io",
        href: Some("/crates"),
        shows: Shows::OnRelease,
    },
];

/// A hero with every part filled in, on a page of `current`.
fn full_on(current: Snapshot) -> Dom {
    leptotes::dom(move || {
        view! {
            <LandingPage current>
                <Hero title="pyle" brand=BRAND badges=BADGES>
                    <HeroTagline slot>
                        "Landing pages from " <a href="/leptos">"Leptos"</a> " "
                        <code>"view!"</code>
                    </HeroTagline>
                    <HeroNote slot>"Not on crates.io."</HeroNote>
                    <a href="/source">"Source"</a>
                </Hero>
            </LandingPage>
        }
    })
}

/// A hero with every part filled in, on main's build.
fn full() -> Dom {
    full_on(Snapshot::Dev)
}

/// A hero with only its title.
fn bare() -> Dom {
    leptotes::dom(|| view! { <Hero title="pyle" /> })
}

#[test]
fn the_hero_is_the_page_s_header() {
    let dom = bare();
    assert_eq!(dom.attrs(":scope > header", "id"), [Some("hero")], "{dom}");
}

#[test]
fn the_title_is_the_page_s_heading() {
    let dom = full();
    assert_eq!(dom.find("h1#hero-title").text(), "pyle", "{dom}");
}

#[test]
fn the_parts_come_brand_title_tagline_note_badges_then_the_row() {
    let dom = full();
    let parts: Vec<_> = dom
        .find_all(".pyle-hero-inner > *")
        .iter()
        .map(|part| part.attr("id"))
        .collect();
    assert_eq!(
        parts,
        [
            Some("hero-brand"),
            Some("hero-title"),
            Some("hero-tagline"),
            Some("hero-note"),
            Some("hero-badges"),
            None,
        ],
        "{dom}"
    );
}

#[test]
fn the_brand_is_the_site_s_lockup() {
    let dom = full();
    assert_eq!(dom.count("#hero-brand.pyle-lockup"), 1, "{dom}");
}

#[test]
fn the_tagline_holds_the_site_s_link_and_code() {
    let dom = full();
    assert_eq!(
        (
            dom.attrs("#hero-tagline a", "href"),
            dom.texts("#hero-tagline code")
        ),
        (vec![Some("/leptos")], vec!["view!".to_string()]),
        "{dom}"
    );
}

#[test]
fn the_note_holds_the_site_s_words() {
    let dom = full();
    assert_eq!(dom.texts("#hero-note"), ["Not on crates.io."], "{dom}");
}

#[test]
fn the_tagline_and_the_note_are_prose() {
    let dom = full();
    assert_eq!(
        dom.count("#hero-tagline.pyle-prose, #hero-note.pyle-prose"),
        2,
        "{dom}"
    );
}

#[test]
fn on_main_s_build_the_hero_draws_the_badges_for_every_build_and_for_main_s() {
    let dom = full_on(Snapshot::Dev);
    assert_eq!(
        badges_drawn(&dom),
        [Some("CI"), Some("crates.io: unreleased")],
        "{dom}"
    );
}

#[test]
fn on_a_release_the_hero_draws_the_badges_for_every_build_and_for_a_release() {
    let dom = full_on(RELEASE);
    assert_eq!(badges_drawn(&dom), [Some("CI"), Some("crates.io")], "{dom}");
}

#[test]
fn outside_a_page_the_hero_draws_only_the_badges_for_every_build() {
    let dom = leptotes::dom(|| view! { <Hero title="pyle" badges=BADGES /> });
    assert_eq!(badges_drawn(&dom), [Some("CI")], "{dom}");
}

#[test]
fn a_badge_with_a_link_is_its_image_inside_the_link() {
    let dom = full_on(RELEASE);
    assert_eq!(
        dom.attrs(".pyle-hero-badges > a", "href"),
        [Some("/ci"), Some("/crates")],
        "{dom}"
    );
}

#[test]
fn a_badge_with_no_link_is_its_image_alone() {
    let dom = full_on(Snapshot::Dev);
    assert_eq!(
        dom.attrs(".pyle-hero-badges > img", "src"),
        [Some("unreleased.svg")],
        "{dom}"
    );
}

#[test]
fn a_hero_with_no_badge_for_its_build_draws_no_badge_row() {
    let dom = leptotes::dom(|| {
        view! {
            <LandingPage current=RELEASE>
                <Hero title="pyle" badges=[BADGES[1]] />
            </LandingPage>
        }
    });
    assert_eq!(dom.count(".pyle-hero-badges"), 0, "{dom}");
}

#[test]
fn the_site_s_links_go_in_the_row_under_the_badges() {
    let dom = full();
    assert_eq!(
        dom.attrs(".pyle-hero-actions a", "href"),
        [Some("/source")],
        "{dom}"
    );
}

#[test]
fn a_hero_with_only_a_title_draws_none_of_its_other_parts() {
    let dom = bare();
    assert_eq!(
        dom.attrs(".pyle-hero-inner > *", "id"),
        [Some("hero-title")],
        "{dom}"
    );
}

#[test]
fn an_id_given_names_the_hero_and_each_of_its_parts() {
    let dom = leptotes::dom(|| {
        view! {
            <LandingPage current=Snapshot::Dev>
                <Hero title="pyle" id="top" brand=BRAND badges=BADGES>
                    <HeroTagline slot>"Landing pages."</HeroTagline>
                    <HeroNote slot>"Not on crates.io."</HeroNote>
                </Hero>
            </LandingPage>
        }
    });
    assert_eq!(
        dom.attrs("header, header [id]", "id"),
        [
            Some("top"),
            Some("top-brand"),
            Some("top-title"),
            Some("top-tagline"),
            Some("top-note"),
            Some("top-badges"),
        ],
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_header() {
    let dom = leptotes::dom(|| view! { <Hero title="pyle" class="tall" /> });
    assert_eq!(
        dom.attrs(":scope > header", "class"),
        [Some("pyle-hero tall")],
        "{dom}"
    );
}

#[test]
fn every_class_the_hero_carries_has_a_rule_in_the_stylesheet() {
    let dom = full();
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
