//! leptotes tests for the card grid: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{CardGrid, Columns};
use crate::Card;

/// A grid of three cards (developing, publishing, building), with
/// `columns`.
fn grid_of(columns: Columns) -> Dom {
    leptotes::dom(move || {
        view! {
            <CardGrid columns>
                <Card title="Developing" attr:id="use-developing"><p>"Write a benchmark."</p></Card>
                <Card title="Publishing" attr:id="use-publishing"><p>"Run it in CI."</p></Card>
                <Card title="Building" attr:id="use-building"><p>"Grade a trace."</p></Card>
            </CardGrid>
        }
    })
}

#[test]
fn the_grid_holds_the_site_s_cards_in_the_order_given() {
    let dom = grid_of(Columns::Three);
    assert_eq!(
        dom.attrs(
            ":scope > .pyle-card-grid > .pyle-card-grid-cards > .pyle-card",
            "id"
        ),
        [
            Some("use-developing"),
            Some("use-publishing"),
            Some("use-building")
        ],
        "{dom}"
    );
}

#[test]
fn a_grid_has_two_columns_unless_the_site_asks_for_another() {
    let dom = leptotes::dom(|| {
        view! {
            <CardGrid>
                <Card title="Trace"><p>"Step-by-step timeline of the run."</p></Card>
            </CardGrid>
        }
    });
    assert_eq!(
        dom.root().attr("class"),
        Some("pyle-card-grid pyle-card-grid-2"),
        "{dom}"
    );
}

#[test]
fn a_grid_of_three_columns_carries_the_three_column_class() {
    let dom = grid_of(Columns::Three);
    assert_eq!(
        dom.root().attr("class"),
        Some("pyle-card-grid pyle-card-grid-3"),
        "{dom}"
    );
}

#[test]
fn a_grid_of_four_columns_carries_the_four_column_class() {
    let dom = grid_of(Columns::Four);
    assert_eq!(
        dom.root().attr("class"),
        Some("pyle-card-grid pyle-card-grid-4"),
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_grid() {
    let dom = leptotes::dom(|| {
        view! {
            <CardGrid columns=Columns::Three class="mt-8">
                <Card title="Trace"><p>"Step-by-step timeline of the run."</p></Card>
            </CardGrid>
        }
    });
    assert_eq!(
        dom.root().attr("class"),
        Some("pyle-card-grid pyle-card-grid-3 mt-8"),
        "{dom}"
    );
}

/// asbuilt's and cqa-grader's tests find their grid of rules as `#rules`.
#[test]
fn an_attribute_a_site_spreads_lands_on_the_grid() {
    let dom = leptotes::dom(|| {
        view! {
            <CardGrid attr:id="rules">
                <Card title="Never edit the model"><p>"It is generated."</p></Card>
            </CardGrid>
        }
    });
    assert_eq!(dom.root().attr("id"), Some("rules"), "{dom}");
}

#[test]
fn every_class_a_grid_carries_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| {
        view! {
            <CardGrid columns=Columns::Two><p>"Two"</p></CardGrid>
            <CardGrid columns=Columns::Three><p>"Three"</p></CardGrid>
            <CardGrid columns=Columns::Four><p>"Four"</p></CardGrid>
        }
    });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
