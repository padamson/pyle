//! leptotes tests for what one component does with an event or a change to
//! its inputs, in a real browser: `./scripts/browser-tests.sh -p pyle`. What only the whole page
//! decides (focus, visibility, a key's default action) is in
//! `crates/pyle-e2e`.
#![cfg(target_arch = "wasm32")]

use leptos::prelude::*;
use leptotes::browser::{Page, mount};
use pyle::{Code, CodeTabs, Step, StepPanel};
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

/// A panel of three steps, the last one picked, and the signal it draws
/// them from.
async fn last_of_three_picked() -> (Page, RwSignal<Vec<Step>>) {
    let steps = RwSignal::new(three_steps());
    let page = mount(move || view! { <StepPanel steps /> }).await;
    page.find("li:nth-child(3) > button").click().await;
    (page, steps)
}

#[wasm_bindgen_test]
async fn the_last_step_is_shown_once_the_picked_one_is_taken_out() {
    let (page, steps) = last_of_three_picked().await;
    steps.update(|steps| steps.truncate(2));
    page.settle().await;
    assert_eq!(shown(&page), only(2, "Pick"), "{page}");
}

#[wasm_bindgen_test]
async fn a_step_added_where_the_picked_one_was_taken_out_is_not_shown() {
    let (page, steps) = last_of_three_picked().await;
    steps.update(|steps| steps.truncate(2));
    page.settle().await;
    steps.update(|steps| steps.push(step("New")));
    page.settle().await;
    assert_eq!(page.count(".pyle-step"), 3, "{page}");
    assert_eq!(shown(&page), only(2, "Pick"), "{page}");
}

/// Two highlighted tabs, then one of plain text. A pick between two of one
/// kind updates the panel in place, and one between kinds builds a new one.
fn three_tabs() -> Vec<(&'static str, Code)> {
    vec![
        (
            "main.rs",
            Code::html("<span class=\"pyle-token-keyword\">fn</span> main() {}"),
        ),
        (
            "Cargo.toml",
            Code::html("<span class=\"pyle-token-type\">[package]</span>"),
        ),
        ("Shell", "cargo run".into()),
    ]
}

/// Clicks the tab labelled `label`.
async fn pick_tab(page: &Page, label: &str) {
    page.find(&format!("[role=tab][data-lang='{label}']"))
        .click()
        .await;
}

/// The label of each tab marked selected.
fn selected(page: &Page) -> Vec<String> {
    page.texts("[role=tab][aria-selected=true]")
}

#[wasm_bindgen_test]
async fn picking_a_tab_shows_its_code_in_place_of_the_last() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    pick_tab(&page, "Cargo.toml").await;
    assert_eq!(
        page.text_contents("[role=tabpanel]"),
        ["[package]"],
        "{page}"
    );
}

#[wasm_bindgen_test]
async fn picking_the_first_tab_again_shows_its_code_again() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    pick_tab(&page, "Cargo.toml").await;
    pick_tab(&page, "main.rs").await;
    assert_eq!(
        page.text_contents("[role=tabpanel]"),
        ["fn main() {}"],
        "{page}"
    );
}

#[wasm_bindgen_test]
async fn picking_a_highlighted_tab_after_a_plain_one_builds_its_tokens() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    pick_tab(&page, "Shell").await;
    pick_tab(&page, "main.rs").await;
    assert_eq!(
        page.texts("[role=tabpanel] > .pyle-token-keyword"),
        ["fn"],
        "{page}"
    );
}

#[wasm_bindgen_test]
async fn picking_a_plain_tab_after_a_highlighted_one_leaves_no_token_behind() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    pick_tab(&page, "Shell").await;
    assert_eq!(
        page.text_contents("[role=tabpanel]"),
        ["cargo run"],
        "{page}"
    );
    assert_eq!(page.count("[role=tabpanel] *"), 0, "{page}");
}

#[wasm_bindgen_test]
async fn picking_a_tab_makes_it_the_one_tab_selected() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    pick_tab(&page, "Cargo.toml").await;
    assert_eq!(selected(&page), ["Cargo.toml"], "{page}");
}

#[wasm_bindgen_test]
async fn the_panel_takes_the_name_of_the_tab_picked() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    pick_tab(&page, "Cargo.toml").await;
    assert_eq!(
        page.attrs("[role=tabpanel]", "aria-label"),
        [Some("Cargo.toml".to_string())],
        "{page}"
    );
}

// Each tab but the picked one is skipped, so the next press of Tab goes on
// to the panel.
#[wasm_bindgen_test]
async fn the_picked_tab_is_the_one_stop_for_the_tab_key_in_the_row() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    pick_tab(&page, "Cargo.toml").await;
    assert_eq!(
        page.texts("[role=tab][tabindex='0']"),
        ["Cargo.toml"],
        "{page}"
    );
}

#[wasm_bindgen_test]
async fn the_right_arrow_on_a_tab_picks_the_next() {
    let page = mount(|| view! { <CodeTabs tabs=three_tabs() /> }).await;
    page.find("[data-lang='main.rs']").press("ArrowRight").await;
    assert_eq!(selected(&page), ["Cargo.toml"], "{page}");
}

/// Three tabs, the last one picked, and the signal they are drawn from.
async fn last_of_three_tabs_picked() -> (Page, RwSignal<Vec<(&'static str, Code)>>) {
    let tabs = RwSignal::new(three_tabs());
    let page = mount(move || view! { <CodeTabs tabs /> }).await;
    pick_tab(&page, "Shell").await;
    (page, tabs)
}

#[wasm_bindgen_test]
async fn the_last_tab_is_shown_once_the_picked_one_is_taken_out() {
    let (page, tabs) = last_of_three_tabs_picked().await;
    tabs.update(|tabs| tabs.truncate(2));
    page.settle().await;
    assert_eq!(selected(&page), ["Cargo.toml"], "{page}");
    assert_eq!(page.texts("[role=tabpanel]"), ["[package]"], "{page}");
}

#[wasm_bindgen_test]
async fn a_tab_added_where_the_picked_one_was_taken_out_is_not_shown() {
    let (page, tabs) = last_of_three_tabs_picked().await;
    tabs.update(|tabs| tabs.truncate(2));
    page.settle().await;
    tabs.update(|tabs| tabs.push(("New", "cargo test".into())));
    page.settle().await;
    assert_eq!(page.count("[role=tab]"), 3, "{page}");
    assert_eq!(selected(&page), ["Cargo.toml"], "{page}");
    assert_eq!(page.texts("[role=tabpanel]"), ["[package]"], "{page}");
}
