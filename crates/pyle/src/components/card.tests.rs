//! leptotes tests for the card: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Card, CardFoot};

/// A card with a paragraph and a block, and no foot.
fn footless() -> Dom {
    leptotes::dom(|| {
        view! {
            <Card title="Re-exports resolved">
                <p>"A pub use chain lands on the module that defines the item."</p>
                <pre>"pub use crate::model::Model;"</pre>
            </Card>
        }
    })
}

/// A card whose foot is written first among its children, before its
/// paragraph.
fn foot_first() -> Dom {
    leptotes::dom(|| {
        view! {
            <Card title="Trace">
                <CardFoot slot>
                    <a href="#trace">"Download .zip"</a>
                </CardFoot>
                <p>"Step-by-step timeline of the run."</p>
            </Card>
        }
    })
}

#[test]
fn the_title_is_the_card_s_heading() {
    let dom = footless();
    assert_eq!(
        dom.find("h3.pyle-card-title").text(),
        "Re-exports resolved",
        "{dom}"
    );
}

#[test]
fn the_site_s_parts_follow_the_title_in_the_order_given() {
    let dom = footless();
    assert_eq!(
        dom.count(":scope > .pyle-card > h3:first-child + p + pre:last-child"),
        1,
        "{dom}"
    );
}

#[test]
fn a_card_given_no_foot_draws_none() {
    let dom = footless();
    assert_eq!(dom.count(".pyle-card-foot"), 0, "{dom}");
}

#[test]
fn the_foot_holds_what_the_site_puts_in_it() {
    let dom = foot_first();
    assert_eq!(
        dom.attrs(".pyle-card-foot > a", "href"),
        [Some("#trace")],
        "{dom}"
    );
}

#[test]
fn the_foot_is_the_card_s_last_part_wherever_the_site_writes_it() {
    let dom = foot_first();
    assert_eq!(
        dom.count(":scope > .pyle-card > h3:first-child + p + .pyle-card-foot:last-child"),
        1,
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_card() {
    let dom = leptotes::dom(|| {
        view! {
            <Card title="Trace" class="wide">
                <p>"Step-by-step timeline of the run."</p>
            </Card>
        }
    });
    assert_eq!(dom.root().attr("class"), Some("pyle-card wide"), "{dom}");
}

/// The rustdoc tells a site to give a card an `id` this way, for its tests
/// to find the card by.
#[test]
fn an_attribute_a_site_spreads_lands_on_the_card() {
    let dom = leptotes::dom(|| {
        view! {
            <Card title="Re-exports resolved" attr:id="feature-reexports">
                <p>"A pub use chain lands on the module that defines the item."</p>
            </Card>
        }
    });
    assert_eq!(dom.root().attr("id"), Some("feature-reexports"), "{dom}");
}

#[test]
fn every_class_a_card_carries_has_a_rule_in_the_stylesheet() {
    let dom = foot_first();
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
