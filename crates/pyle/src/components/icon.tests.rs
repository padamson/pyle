//! leptotes tests for the icon: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Icon, icons};
use crate::components::test_support::{accessibility, declarations};

#[test]
fn the_path_is_drawn_on_a_24_unit_square_in_the_text_s_color() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK /> });
    let svg = dom.find("svg");
    assert_eq!(
        (
            svg.attr("viewBox"),
            svg.attr("fill"),
            dom.find("svg > path").attr("d")
        ),
        (Some("0 0 24 24"), Some("currentColor"), Some(icons::TICK)),
        "{dom}"
    );
}

#[test]
fn an_icon_without_a_label_is_hidden_from_assistive_technology() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK /> });
    assert_eq!(
        accessibility(&dom, "svg"),
        (None, None, Some("true")),
        "{dom}"
    );
}

#[test]
fn an_icon_with_a_label_is_an_image_named_by_it() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::GITHUB label="GitHub" /> });
    assert_eq!(
        accessibility(&dom, "svg"),
        (Some("img"), Some("GitHub"), None),
        "{dom}"
    );
}

#[test]
fn a_size_is_the_icon_s_width_and_height() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK size="3rem" /> });
    assert_eq!(
        declarations(dom.find("svg").attr("style")),
        ["height: 3rem", "width: 3rem"].into(),
        "{dom}"
    );
}

#[test]
fn an_icon_with_no_size_leaves_it_to_the_stylesheet() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK /> });
    assert_eq!(dom.find("svg").attr("style"), None, "{dom}");
}

/// The stylesheet's 1.25em outranks these attributes; they are what a page
/// without pyle's stylesheet draws, in place of the browser's 300 by 150.
#[test]
fn an_icon_s_own_width_and_height_are_24_pixels() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK /> });
    let svg = dom.find("svg");
    assert_eq!(
        (svg.attr("width"), svg.attr("height")),
        (Some("24"), Some("24")),
        "{dom}"
    );
}

#[test]
fn a_blank_label_leaves_the_icon_decoration() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK label=" " /> });
    assert_eq!(
        accessibility(&dom, "svg"),
        (None, None, Some("true")),
        "{dom}"
    );
}

#[test]
fn a_blank_size_leaves_it_to_the_stylesheet() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK size=" " /> });
    assert_eq!(dom.find("svg").attr("style"), None, "{dom}");
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_icon() {
    let dom = leptotes::dom(|| view! { <Icon path=icons::TICK class="spin" /> });
    assert_eq!(
        dom.find("svg").attr("class"),
        Some("pyle-icon spin"),
        "{dom}"
    );
}

#[test]
fn every_class_the_icon_carries_has_a_rule_in_the_stylesheet() {
    let dom: Dom = leptotes::dom(|| view! { <Icon path=icons::TICK label="Done" size="1rem" /> });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
