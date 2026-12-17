//! leptotes tests for prose: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::Prose;

/// A paragraph of prose with a code span and a link in it.
fn full() -> Dom {
    leptotes::dom(|| {
        view! {
            <Prose>
                "Run "
                <code>"pyle add"</code>
                " as the "
                <a href="/docs">"docs"</a>
                " say."
            </Prose>
        }
    })
}

#[test]
fn prose_is_one_paragraph_of_the_site_s_words() {
    let dom = full();
    assert_eq!(
        dom.texts(":scope > p.pyle-prose"),
        ["Run pyle add as the docs say."],
        "{dom}"
    );
}

#[test]
fn a_code_span_stays_code_inside_the_paragraph() {
    let dom = full();
    assert_eq!(dom.texts(".pyle-prose code"), ["pyle add"], "{dom}");
}

#[test]
fn a_link_stays_a_link_inside_the_paragraph() {
    let dom = full();
    assert_eq!(dom.attrs(".pyle-prose a", "href"), [Some("/docs")], "{dom}");
}

#[test]
fn a_paragraph_is_running_text_unless_the_site_makes_it_a_note() {
    let dom = full();
    assert_eq!(dom.count(".pyle-prose-note"), 0, "{dom}");
}

#[test]
fn a_note_is_a_paragraph_of_prose_marked_as_a_note() {
    let dom = leptotes::dom(|| view! { <Prose note=true>"Words."</Prose> });
    assert_eq!(
        dom.count(":scope > p.pyle-prose.pyle-prose-note"),
        1,
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_paragraph() {
    let dom = leptotes::dom(|| view! { <Prose class="small">"Words."</Prose> });
    assert_eq!(
        dom.attrs(":scope > p", "class"),
        [Some("pyle-prose small")],
        "{dom}"
    );
}

#[test]
fn every_class_prose_carries_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| {
        view! {
            <Prose>"Run " <code>"pyle add"</code> "."</Prose>
            <Prose note=true>"See the " <a href="/docs">"docs"</a> "."</Prose>
        }
    });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
