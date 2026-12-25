//! leptotes tests for what one component does with an event, in a real
//! browser: `./scripts/browser-tests.sh -p pyle`. What only the whole page
//! decides (focus, visibility, a key's default action) is in
//! `crates/pyle-e2e`.
#![cfg(target_arch = "wasm32")]

use leptos::prelude::*;
use leptotes::browser::{Page, mount};
use pyle::{Step, StepPanel};
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

fn step(label: &'static str) -> Step {
    Step {
        label,
        code: "page.click()".into(),
        image: "data:,",
        alt: "The page",
    }
}

fn three_steps() -> Vec<Step> {
    vec![step("Open"), step("Pick"), step("Read")]
}

/// The label of each step not hidden, and of each button marked current.
fn shown(page: &Page) -> (Vec<Option<String>>, Vec<String>) {
    (
        page.attrs(".pyle-step:not([hidden])", "aria-label"),
        page.texts("[aria-current=step]"),
    )
}

/// What [`shown`] gives when the step labelled `label`, in place `number`,
/// is the only one shown.
fn only(number: usize, label: &str) -> (Vec<Option<String>>, Vec<String>) {
    (
        vec![Some(label.to_string())],
        vec![format!("{number}. {label}")],
    )
}

#[wasm_bindgen_test]
async fn a_step_picked_in_the_list_is_the_only_one_shown() {
    let page = mount(|| view! { <StepPanel steps=three_steps() /> }).await;
    page.find("li:nth-child(3) > button").click().await;
    assert_eq!(shown(&page), only(3, "Read"), "{page}");
}

#[wasm_bindgen_test]
async fn next_shows_the_step_after() {
    let page = mount(|| view! { <StepPanel steps=three_steps() /> }).await;
    page.find(".pyle-step-controls > button:last-child")
        .click()
        .await;
    assert_eq!(shown(&page), only(2, "Pick"), "{page}");
}

#[wasm_bindgen_test]
async fn previous_shows_the_step_before() {
    let page = mount(|| view! { <StepPanel steps=three_steps() /> }).await;
    page.find("li:nth-child(3) > button").click().await;
    page.find(".pyle-step-controls > button:first-child")
        .click()
        .await;
    assert_eq!(shown(&page), only(2, "Pick"), "{page}");
}

#[wasm_bindgen_test]
async fn the_step_shown_is_counted_as_it_changes() {
    let page = mount(|| view! { <StepPanel steps=three_steps() /> }).await;
    page.find("li:nth-child(2) > button").click().await;
    assert_eq!(page.texts("[role=status]"), ["Step 2 of 3"], "{page}");
}

/// A panel of three steps, the last one picked, beside buttons that take
/// that step out and put one back in its place. The lane waits for the page
/// after an action, not after a signal the test sets, hence buttons.
async fn last_of_three_picked() -> Page {
    let steps = RwSignal::new(three_steps());
    let page = mount(move || {
        view! {
            <button id="take-out" on:click=move |_| steps.update(|steps| steps.truncate(2)) />
            <button id="add" on:click=move |_| steps.update(|steps| steps.push(step("New"))) />
            <StepPanel steps />
        }
    })
    .await;
    page.find("li:nth-child(3) > button").click().await;
    page
}

#[wasm_bindgen_test]
async fn the_last_step_is_shown_once_the_picked_one_is_taken_out() {
    let page = last_of_three_picked().await;
    page.find("#take-out").click().await;
    assert_eq!(shown(&page), only(2, "Pick"), "{page}");
}

#[wasm_bindgen_test]
async fn a_step_added_where_the_picked_one_was_taken_out_is_not_shown() {
    let page = last_of_three_picked().await;
    page.find("#take-out").click().await;
    page.find("#add").click().await;
    assert_eq!(page.count(".pyle-step"), 3, "{page}");
    assert_eq!(shown(&page), only(2, "Pick"), "{page}");
}
