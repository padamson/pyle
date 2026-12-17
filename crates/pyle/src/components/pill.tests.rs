//! leptotes tests for the pill: what its first render holds.

use leptos::prelude::*;

use super::Pill;

#[test]
fn a_pill_is_a_span_of_the_site_s_words() {
    let dom = leptotes::dom(|| view! { <Pill>"Unreleased"</Pill> });
    assert_eq!(
        (
            dom.count(":scope > span.pyle-pill"),
            dom.find(".pyle-pill").text()
        ),
        (1, "Unreleased".to_string()),
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_pill() {
    let dom = leptotes::dom(|| view! { <Pill class="ml-2">"Unreleased"</Pill> });
    assert_eq!(dom.root().attr("class"), Some("pyle-pill ml-2"), "{dom}");
}

/// asbuilt's and playwright-rust's tests find the Unreleased pill by a
/// data attribute, since their dev banner says "Unreleased" too.
#[test]
fn an_attribute_a_site_spreads_lands_on_the_pill() {
    let dom = leptotes::dom(|| {
        view! { <Pill attr:data-unreleased-badge="">"Unreleased"</Pill> }
    });
    assert_eq!(
        dom.attrs(":scope > span[data-unreleased-badge]", "class"),
        [Some("pyle-pill")],
        "{dom}"
    );
}

#[test]
fn every_class_a_pill_carries_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| view! { <Pill>"Unreleased"</Pill> });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
