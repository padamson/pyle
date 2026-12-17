//! leptotes tests for the section: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::Section;

/// A section holding a paragraph and a block after it.
fn full() -> Dom {
    leptotes::dom(|| {
        view! {
            <Section id="install" title="Install">
                <p>"Add it to your project."</p>
                <pre>"cargo add pyle"</pre>
            </Section>
        }
    })
}

#[test]
fn the_title_is_the_section_s_heading() {
    let dom = full();
    assert_eq!(dom.find("h2.pyle-section-title").text(), "Install", "{dom}");
}

#[test]
fn the_section_carries_the_id_the_site_gives_it() {
    let dom = full();
    assert_eq!(
        dom.attrs(":scope > section", "id"),
        [Some("install")],
        "{dom}"
    );
}

#[test]
fn the_site_s_content_follows_the_title_in_the_order_given() {
    let dom = full();
    assert_eq!(
        dom.count(".pyle-section-inner > h2:first-child + p + pre:last-child"),
        1,
        "{dom}"
    );
}

#[test]
fn the_section_is_named_by_its_heading() {
    let dom = leptotes::dom(|| {
        view! {
            <Section id="how-it-works" title="How it works">
                <p>"Survey, model, check."</p>
            </Section>
        }
    });
    assert_eq!(
        (
            dom.attrs(":scope > section", "aria-labelledby"),
            dom.attrs("h2.pyle-section-title", "id")
        ),
        (
            vec![Some("how-it-works-title")],
            vec![Some("how-it-works-title")]
        ),
        "{dom}"
    );
}

#[test]
fn a_section_is_wide_unless_the_site_asks_for_narrow() {
    let dom = full();
    assert_eq!(dom.count(".pyle-section-narrow"), 0, "{dom}");
}

#[test]
fn a_narrow_section_narrows_its_column() {
    let dom = leptotes::dom(|| {
        view! {
            <Section id="install" title="Install" narrow=true>
                <p>"Add it to your project."</p>
            </Section>
        }
    });
    assert_eq!(
        dom.count(".pyle-section-inner.pyle-section-narrow"),
        1,
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_section() {
    let dom = leptotes::dom(|| {
        view! {
            <Section id="install" title="Install" class="tall">
                <p>"Add it to your project."</p>
            </Section>
        }
    });
    assert_eq!(
        dom.attrs(":scope > section", "class"),
        [Some("pyle-section tall")],
        "{dom}"
    );
}

#[test]
fn every_class_the_section_carries_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| {
        view! {
            <Section id="install" title="Install" narrow=true>
                <p>"Add it to your project."</p>
            </Section>
        }
    });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
