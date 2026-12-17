//! leptotes tests for the landing page frame: what its first render holds,
//! and the build it tells the sections it holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{LandingPage, current_snapshot};
use crate::{Snapshot, Version};

/// The page with two sections, marked so their order can be read.
fn page(class: &'static str) -> Dom {
    leptotes::dom(move || {
        view! {
            <LandingPage current=Snapshot::Dev class>
                <p id="first">"one"</p>
                <p id="second">"two"</p>
            </LandingPage>
        }
    })
}

/// A section that writes the build it was told it is on, or `none`.
#[component]
fn SaysItsBuild() -> impl IntoView {
    let build = current_snapshot().map_or("none".to_string(), |current| current.to_string());
    view! { <p>{build}</p> }
}

#[test]
fn the_sections_appear_in_the_order_the_site_gives_them() {
    let dom = page("");
    assert_eq!(
        dom.attrs("p", "id"),
        [Some("first"), Some("second")],
        "{dom}"
    );
}

#[test]
fn the_sections_sit_inside_the_frame() {
    let dom = page("");
    assert_eq!(dom.count(".pyle-page > p"), dom.count("p"), "{dom}");
}

#[test]
fn nothing_is_drawn_outside_the_frame() {
    let dom = page("");
    assert_eq!(dom.root().attr("class"), Some("pyle-page"), "{dom}");
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_frame() {
    let dom = page("antialiased");
    assert_eq!(
        dom.root().attr("class"),
        Some("pyle-page antialiased"),
        "{dom}"
    );
}

#[test]
fn the_page_tells_its_sections_which_build_it_is() {
    let dom = leptotes::dom(|| {
        view! {
            <LandingPage current=Snapshot::Release(Version::new(0, 15, 0))>
                <SaysItsBuild />
            </LandingPage>
        }
    });
    assert_eq!(dom.texts("p"), ["0.15.0"], "{dom}");
}

#[test]
fn a_section_outside_a_page_is_told_no_build() {
    let dom = leptotes::dom(|| view! { <SaysItsBuild /> });
    assert_eq!(dom.texts("p"), ["none"], "{dom}");
}

#[test]
fn every_class_the_frame_carries_has_a_rule_in_the_stylesheet() {
    let dom = page("");
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
