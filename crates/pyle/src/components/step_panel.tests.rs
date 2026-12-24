//! leptotes tests for the step panel: what its first render holds, and
//! which step Previous and Next go to. What a click does is the browser's,
//! in `crates/pyle-e2e/tests/gallery.rs`.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Step, StepPanel, step_after, step_before};
use crate::Code;

/// Two steps: one of plain text, with what HTML would read as a tag, and
/// one highlighted.
fn steps() -> Vec<Step> {
    vec![
        Step {
            label: "Open the page",
            code: "page.goto::<Page>(url)".into(),
            image: "receipts/steps/01.png",
            alt: "The page, with its hero",
        },
        Step {
            label: "Pick a tab",
            code: Code::html("<span class=\"pyle-token-function\">click</span>()"),
            image: "receipts/steps/02.png",
            alt: "The Python tab, picked",
        },
    ]
}

fn panel() -> Dom {
    leptotes::dom(|| view! { <StepPanel steps=steps() /> })
}

#[test]
fn each_step_shows_its_code_beside_what_it_saw() {
    let dom = panel();
    let drawn: Vec<(String, Option<&str>)> = dom
        .find_all(".pyle-step")
        .into_iter()
        .map(|step| {
            (
                step.find("pre.pyle-code").text_content(),
                step.find("pre + img").attr("src"),
            )
        })
        .collect();
    assert_eq!(
        drawn,
        [
            (
                "page.goto::<Page>(url)".to_string(),
                Some("receipts/steps/01.png")
            ),
            ("click()".to_string(), Some("receipts/steps/02.png")),
        ],
        "{dom}"
    );
}

#[test]
fn each_step_s_image_says_what_it_shows() {
    let dom = panel();
    assert_eq!(
        dom.attrs(".pyle-step img", "alt"),
        [
            Some("The page, with its hero"),
            Some("The Python tab, picked")
        ],
        "{dom}"
    );
}

#[test]
fn a_step_s_highlighted_code_is_built_into_its_box() {
    let dom = panel();
    assert_eq!(dom.texts(".pyle-step pre > span"), ["click"], "{dom}");
}

#[test]
fn each_step_is_a_numbered_button_in_the_order_given() {
    let dom = panel();
    assert_eq!(
        dom.texts("ol.pyle-step-list > li > button[type=button]"),
        ["1. Open the page", "2. Pick a tab"],
        "{dom}"
    );
}

#[test]
fn each_step_s_group_is_named_by_its_label() {
    let dom = panel();
    assert_eq!(
        dom.attrs(".pyle-step[role=group]", "aria-label"),
        [Some("Open the page"), Some("Pick a tab")],
        "{dom}"
    );
}

#[test]
fn only_the_first_step_starts_shown() {
    let dom = panel();
    assert_eq!(
        dom.attrs(".pyle-step:not([hidden])", "aria-label"),
        [Some("Open the page")],
        "{dom}"
    );
}

#[test]
fn only_the_first_step_s_button_starts_marked_current() {
    let dom = panel();
    assert_eq!(
        dom.attrs(".pyle-step-list button", "aria-current"),
        [Some("step"), None],
        "{dom}"
    );
}

#[test]
fn each_step_s_image_is_marked_to_load_lazily() {
    let dom = panel();
    assert_eq!(dom.count(".pyle-step img[loading=lazy]"), 2, "{dom}");
}

#[test]
fn the_panel_starts_on_step_1_of_as_many_as_there_are() {
    let dom = panel();
    assert_eq!(dom.texts("[role=status]"), ["Step 1 of 2"], "{dom}");
}

#[test]
fn a_panel_starts_with_previous_off_and_next_on() {
    let dom = panel();
    let moves: Vec<(String, Option<&str>)> = dom
        .find_all(".pyle-step-controls > button[type=button]")
        .into_iter()
        .map(|button| (button.text(), button.attr("aria-disabled")))
        .collect();
    assert_eq!(
        moves,
        [
            ("Previous".to_string(), Some("true")),
            ("Next".to_string(), Some("false")),
        ],
        "{dom}"
    );
}

#[test]
fn a_panel_with_no_steps_draws_nothing() {
    let dom = leptotes::dom(|| view! { <StepPanel steps=Vec::new() /> });
    assert_eq!(dom.count("*"), 0, "{dom}");
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_step_panel() {
    let dom = leptotes::dom(|| view! { <StepPanel steps=steps() class="mt-16" /> });
    assert_eq!(
        dom.attrs(":scope > div", "class"),
        [Some("pyle-step-panel mt-16")],
        "{dom}"
    );
}

#[test]
fn every_class_the_step_panel_carries_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| {
        let mut steps = steps();
        // The token's class is the code's, not the panel's.
        steps.truncate(1);
        view! { <StepPanel steps /> }
    });
    assert_ne!(dom.count("[class]"), 0, "{dom}");
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}

#[test]
fn previous_goes_to_the_step_before() {
    assert_eq!(step_before(2), Some(1));
}

#[test]
fn previous_goes_nowhere_from_the_first_step() {
    assert_eq!(step_before(0), None);
}

#[test]
fn next_goes_to_the_step_after() {
    assert_eq!(step_after(1, 3), Some(2));
}

#[test]
fn next_goes_nowhere_from_the_last_step() {
    assert_eq!(step_after(2, 3), None);
}
