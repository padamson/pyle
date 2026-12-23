//! leptotes tests for the figure: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::Figure;

/// A figure of one image.
fn figure() -> Dom {
    leptotes::dom(|| {
        view! {
            <Figure caption="The three crates and what they run.">
                <img src="context.svg" alt="Three boxes" />
            </Figure>
        }
    })
}

// A `<figcaption>` names its figure only as the figure's own child, and
// first or last in it. The browser test
// `a_figure_s_caption_is_its_accessible_name` reads the name.
#[test]
fn a_figure_is_named_by_its_caption() {
    let dom = figure();
    assert_eq!(
        dom.texts(":scope > figure > figcaption:last-child"),
        ["The three crates and what they run."],
        "{dom}"
    );
}

#[test]
fn a_figure_s_drawing_is_in_its_box() {
    let dom = figure();
    assert_eq!(
        dom.attrs("figure > .pyle-figure-box:first-child > img", "src"),
        [Some("context.svg")],
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_figure() {
    let dom = leptotes::dom(|| {
        view! { <Figure caption="A caption." class="mt-16"><i>"drawn"</i></Figure> }
    });
    assert_eq!(
        dom.attrs(":scope > figure", "class"),
        [Some("pyle-figure mt-16")],
        "{dom}"
    );
}

#[test]
fn every_class_the_figure_carries_has_a_rule_in_the_stylesheet() {
    let dom = figure();
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
