//! leptotes tests for the code tabs: what their first render holds, and
//! which tab the keys and a change to the tabs pick. What a click does is
//! the browser's, in `crates/pyle-e2e/tests/site.rs`, and what a pick
//! keeps across an edit to the tabs is in `gallery.rs` beside it.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Code, CodeTabs, tab_for_key, tab_shown};

/// The first tab's code: plain text, with what HTML would read as a tag.
const SURVEY: &str = "asbuilt survey > model.c4\n# <workspace> is read with cargo";

/// The second tab's code, highlighted.
const MODEL: &str = "<span style=\"color:#b48ead\">model</span> {}";

/// Three tabs: plain text, highlighted HTML, plain text.
fn tabs() -> Vec<(&'static str, Code)> {
    vec![
        ("survey", SURVEY.into()),
        ("model.c4", Code::html(MODEL)),
        ("check", "asbuilt check".into()),
    ]
}

fn full() -> Dom {
    leptotes::dom(|| view! { <CodeTabs tabs=tabs() /> })
}

#[test]
fn each_tab_is_a_button_saying_its_label_in_the_order_given() {
    let dom = full();
    assert_eq!(
        dom.texts(".pyle-code-tablist[role=tablist] > button.pyle-code-tab[type=button][role=tab]"),
        ["survey", "model.c4", "check"],
        "{dom}"
    );
}

// What the sites' browser tests find a tab by.
#[test]
fn each_tab_carries_its_label_as_data_lang() {
    let dom = full();
    assert_eq!(
        dom.attrs("[role=tab]", "data-lang"),
        [Some("survey"), Some("model.c4"), Some("check")],
        "{dom}"
    );
}

#[test]
fn the_first_tab_starts_selected_and_the_others_do_not() {
    let dom = full();
    assert_eq!(
        dom.attrs("[role=tab]", "aria-selected"),
        [Some("true"), Some("false"), Some("false")],
        "{dom}"
    );
}

// The other tabs are reached with the arrow keys, so a press of Tab goes
// from the row to the panel.
#[test]
fn only_the_first_tab_starts_as_a_stop_for_the_tab_key() {
    let dom = full();
    assert_eq!(
        dom.attrs("[role=tab]", "tabindex"),
        [Some("0"), Some("-1"), Some("-1")],
        "{dom}"
    );
}

#[test]
fn the_right_arrow_picks_the_next_tab() {
    assert_eq!(tab_for_key("ArrowRight", 0, 3), Some(1));
}

#[test]
fn the_right_arrow_on_the_last_tab_picks_the_first() {
    assert_eq!(tab_for_key("ArrowRight", 2, 3), Some(0));
}

#[test]
fn the_left_arrow_picks_the_tab_before() {
    assert_eq!(tab_for_key("ArrowLeft", 2, 3), Some(1));
}

#[test]
fn the_left_arrow_on_the_first_tab_picks_the_last() {
    assert_eq!(tab_for_key("ArrowLeft", 0, 3), Some(2));
}

#[test]
fn home_picks_the_first_tab() {
    assert_eq!(tab_for_key("Home", 2, 3), Some(0));
}

#[test]
fn end_picks_the_last_tab() {
    assert_eq!(tab_for_key("End", 0, 3), Some(2));
}

#[test]
fn any_other_key_picks_no_tab() {
    assert_eq!(tab_for_key("Enter", 1, 3), None);
}

#[test]
fn no_key_picks_a_tab_from_a_row_of_none() {
    assert_eq!(tab_for_key("End", 0, 0), None);
}

#[test]
fn the_tab_picked_stays_shown_while_the_tabs_reach_it() {
    assert_eq!(tab_shown(1, 3), 1);
}

#[test]
fn the_last_tab_is_shown_once_the_tabs_end_before_the_one_picked() {
    assert_eq!(tab_shown(2, 2), 1);
}

#[test]
fn the_panel_starts_on_the_first_tab_s_code() {
    let dom = full();
    assert_eq!(
        dom.find("pre.pyle-code[role=tabpanel]").text_content(),
        SURVEY,
        "{dom}"
    );
}

#[test]
fn a_tab_s_highlighted_html_is_built_into_the_panel() {
    let dom = leptotes::dom(|| view! { <CodeTabs tabs=vec![("model.c4", Code::html(MODEL))] /> });
    assert_eq!(dom.texts("[role=tabpanel] > span"), ["model"], "{dom}");
}

#[test]
fn the_panel_is_named_by_the_tab_it_shows() {
    let dom = full();
    assert_eq!(
        dom.attrs("[role=tabpanel]", "aria-label"),
        [Some("survey")],
        "{dom}"
    );
}

// A panel that holds nothing a reader can tab to takes the focus itself,
// so the Tab key goes from the tabs to their code.
#[test]
fn the_panel_takes_the_keyboard_s_focus() {
    let dom = full();
    assert_eq!(
        dom.attrs("[role=tabpanel]", "tabindex"),
        [Some("0")],
        "{dom}"
    );
}

#[test]
fn the_row_of_tabs_comes_before_the_panel() {
    let dom = full();
    assert_eq!(
        dom.count(
            ":scope > .pyle-code-tabs > .pyle-code-tablist:first-child \
             + pre.pyle-code.pyle-code-panel:last-child"
        ),
        1,
        "{dom}"
    );
}

#[test]
fn tabs_with_no_tab_draw_nothing() {
    let dom = leptotes::dom(|| view! { <CodeTabs tabs=Vec::new() /> });
    assert_eq!(dom.count("*"), 0, "{dom}");
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_tabs() {
    let dom = leptotes::dom(|| view! { <CodeTabs tabs=tabs() class="wide" /> });
    assert_eq!(
        dom.attrs(":scope > div", "class"),
        [Some("pyle-code-tabs wide")],
        "{dom}"
    );
}

#[test]
fn every_class_the_tabs_carry_has_a_rule_in_the_stylesheet() {
    let dom = full();
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
