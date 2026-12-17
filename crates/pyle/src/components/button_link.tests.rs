//! leptotes tests for the button link: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::ButtonLink;
use crate::{Icon, icons};

/// An outlined button with an icon before its words.
fn outlined() -> Dom {
    leptotes::dom(|| {
        view! {
            <ButtonLink href="https://github.com/padamson/pyle">
                <Icon path=icons::GITHUB />
                "Source"
            </ButtonLink>
        }
    })
}

/// A filled button with only words.
fn filled() -> Dom {
    leptotes::dom(|| view! { <ButtonLink href="/docs" filled=true>"Docs"</ButtonLink> })
}

#[test]
fn the_button_is_a_link_to_its_href() {
    let dom = outlined();
    assert_eq!(
        dom.attrs(":scope > a", "href"),
        [Some("https://github.com/padamson/pyle")],
        "{dom}"
    );
}

#[test]
fn the_site_s_icon_and_words_are_the_button_s_content_in_order() {
    let dom = outlined();
    let icon = dom.count("a > svg.pyle-icon:first-child");
    assert_eq!((icon, dom.find("a").text()), (1, "Source".into()), "{dom}");
}

#[test]
fn a_button_not_filled_is_outlined() {
    let dom = outlined();
    assert_eq!(dom.find("a").attr("class"), Some("pyle-button"), "{dom}");
}

#[test]
fn a_filled_button_carries_the_filled_class_after_the_button_s() {
    let dom = filled();
    assert_eq!(
        dom.find("a").attr("class"),
        Some("pyle-button pyle-button-filled"),
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_link() {
    let dom = leptotes::dom(|| {
        view! { <ButtonLink href="/docs" filled=true class="wide">"Docs"</ButtonLink> }
    });
    assert_eq!(
        dom.find("a").attr("class"),
        Some("pyle-button pyle-button-filled wide"),
        "{dom}"
    );
}

/// The rustdoc tells a site to spread an `id`, `aria-label`, and `title`
/// this way, so the link stays the component's root.
#[test]
fn an_attribute_a_site_spreads_lands_on_the_link() {
    let dom = leptotes::dom(|| {
        view! { <ButtonLink href="/architecture" attr:aria-label="Architecture">"AS BUILT"</ButtonLink> }
    });
    assert_eq!(
        dom.find("a").attr("aria-label"),
        Some("Architecture"),
        "{dom}"
    );
}

#[test]
fn every_class_a_button_carries_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| {
        view! {
            <ButtonLink href="/docs" filled=true>"Docs"</ButtonLink>
            <ButtonLink href="/source">"Source"</ButtonLink>
        }
    });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
