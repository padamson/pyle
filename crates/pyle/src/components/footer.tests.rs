//! leptotes tests for the footer: which links a build shows, and what its
//! first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Footer, FooterLink};
use crate::components::hero_stories::RELEASE;
use crate::{LandingPage, Prose, Shows, Snapshot};

/// A link for every build, one for main's build, and one for a release, in
/// that order.
const LINKS: [FooterLink; 3] = [
    FooterLink {
        label: "GitHub",
        href: "/source",
        shows: Shows::Always,
    },
    FooterLink {
        label: "Roadmap",
        href: "#roadmap",
        shows: Shows::OnDev,
    },
    FooterLink {
        label: "crates.io",
        href: "/crates",
        shows: Shows::OnRelease,
    },
];

/// A footer with every part, on a page of `current`.
fn full_on(current: Snapshot) -> Dom {
    leptotes::dom(move || {
        view! {
            <LandingPage current>
                <Footer license="MIT or Apache-2.0" links=LINKS>
                    <Prose attr:id="credits">"Unofficial."</Prose>
                </Footer>
            </LandingPage>
        }
    })
}

/// A footer with every part, on main's build.
fn full() -> Dom {
    full_on(Snapshot::Dev)
}

/// A footer with only its license.
fn bare() -> Dom {
    leptotes::dom(|| view! { <Footer license="Apache-2.0" /> })
}

/// The words of each link in the footer's row, in order.
fn links_drawn(dom: &Dom) -> Vec<String> {
    dom.texts("#footer-links a")
}

#[test]
fn the_footer_is_the_page_s_footer() {
    let dom = bare();
    assert_eq!(
        dom.attrs(":scope > footer", "id"),
        [Some("footer")],
        "{dom}"
    );
}

#[test]
fn the_footer_names_the_license() {
    let dom = bare();
    assert_eq!(
        dom.texts("#footer-license"),
        ["Licensed under Apache-2.0."],
        "{dom}"
    );
}

#[test]
fn the_parts_come_links_the_site_s_words_then_the_license() {
    let dom = full();
    let parts: Vec<_> = dom
        .find_all(".pyle-footer-inner > *")
        .iter()
        .map(|part| part.attr("id"))
        .collect();
    assert_eq!(
        parts,
        [
            Some("footer-links"),
            Some("credits"),
            Some("footer-license")
        ],
        "{dom}"
    );
}

#[test]
fn each_link_goes_where_the_site_says() {
    let dom = full();
    assert_eq!(
        dom.attrs("#footer-links a", "href"),
        [Some("/source"), Some("#roadmap")],
        "{dom}"
    );
}

#[test]
fn main_s_build_draws_the_links_for_every_build_and_for_main_s() {
    let dom = full();
    assert_eq!(links_drawn(&dom), ["GitHub", "Roadmap"], "{dom}");
}

#[test]
fn a_release_draws_the_links_for_every_build_and_for_a_release() {
    let dom = full_on(RELEASE);
    assert_eq!(links_drawn(&dom), ["GitHub", "crates.io"], "{dom}");
}

#[test]
fn a_footer_outside_a_page_draws_only_the_links_for_every_build() {
    let dom = leptotes::dom(|| view! { <Footer license="Apache-2.0" links=LINKS /> });
    assert_eq!(links_drawn(&dom), ["GitHub"], "{dom}");
}

#[test]
fn the_links_are_a_navigation_named_footer() {
    let dom = full();
    assert_eq!(
        dom.attrs("nav.pyle-footer-links", "aria-label"),
        [Some("Footer")],
        "{dom}"
    );
}

#[test]
fn a_footer_with_only_a_license_draws_none_of_its_other_parts() {
    let dom = bare();
    assert_eq!(
        dom.attrs(".pyle-footer-inner > *", "id"),
        [Some("footer-license")],
        "{dom}"
    );
}

#[test]
fn a_footer_whose_links_all_show_on_another_build_draws_no_row_for_them() {
    let dom = leptotes::dom(|| {
        view! {
            <LandingPage current=Snapshot::Dev>
                <Footer license="Apache-2.0" links=[LINKS[2]] />
            </LandingPage>
        }
    });
    assert_eq!(dom.count("nav"), 0, "{dom}");
}

#[test]
fn an_id_from_the_site_renames_the_footer_and_its_parts() {
    let dom = leptotes::dom(|| {
        view! { <Footer license="Apache-2.0" links=LINKS id="colophon" /> }
    });
    assert_eq!(
        (
            dom.attrs(":scope > footer", "id"),
            dom.attrs("nav", "id"),
            dom.attrs("footer p", "id"),
        ),
        (
            vec![Some("colophon")],
            vec![Some("colophon-links")],
            vec![Some("colophon-license")],
        ),
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_footer() {
    let dom = leptotes::dom(|| view! { <Footer license="Apache-2.0" class="mt-16" /> });
    assert_eq!(
        dom.attrs(":scope > footer", "class"),
        [Some("pyle-footer mt-16")],
        "{dom}"
    );
}

#[test]
fn every_class_the_footer_carries_has_a_rule_in_the_stylesheet() {
    let dom = full();
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
