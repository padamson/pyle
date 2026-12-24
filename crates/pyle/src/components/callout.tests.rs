//! leptotes tests for the callout and its receipts: what their first
//! render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Callout, Receipt, download_label};
use crate::{CardGrid, Prose};

/// A callout of a paragraph and two receipts.
fn callout() -> Dom {
    leptotes::dom(|| {
        view! {
            <Callout id="tested" title="Tested by itself">
                <Prose>"Every run leaves these receipts:"</Prose>
                <CardGrid>
                    <Receipt title="Trace" href="receipts/trace.zip">
                        <Prose>"Every step of the run."</Prose>
                    </Receipt>
                    <Receipt title="Network HAR" href="receipts/run.har">
                        <Prose>"Every request the run made."</Prose>
                    </Receipt>
                </CardGrid>
            </Callout>
        }
    })
}

#[test]
fn a_callout_links_each_receipt() {
    let dom = callout();
    assert_eq!(
        dom.attrs("section#tested .pyle-card a", "href"),
        [Some("receipts/trace.zip"), Some("receipts/run.har")],
        "{dom}"
    );
}

#[test]
fn a_receipt_s_link_says_what_kind_of_file_it_downloads() {
    let dom = callout();
    assert_eq!(
        dom.texts(".pyle-card-foot a"),
        ["Download .zip", "Download .har"],
        "{dom}"
    );
}

// Without the attribute, a browser opens a picture or a text file in place
// of the page.
#[test]
fn a_receipt_s_link_saves_the_file() {
    let dom = callout();
    assert_eq!(dom.count(".pyle-card-foot a[download]"), 2, "{dom}");
}

#[test]
fn a_receipt_is_a_card_with_its_title_and_words() {
    let dom = callout();
    assert_eq!(
        (
            dom.texts(".pyle-card > h3"),
            dom.texts(".pyle-card > .pyle-prose")
        ),
        (
            vec!["Trace".to_string(), "Network HAR".to_string()],
            vec![
                "Every step of the run.".to_string(),
                "Every request the run made.".to_string()
            ]
        ),
        "{dom}"
    );
}

#[test]
fn a_callout_is_named_by_its_heading() {
    let dom = callout();
    assert_eq!(
        (
            dom.find(":scope > section").attr("aria-labelledby"),
            dom.texts("h2#tested-title")
        ),
        (Some("tested-title"), vec!["Tested by itself".to_string()]),
        "{dom}"
    );
}

#[test]
fn a_callout_s_box_holds_its_heading_then_what_the_site_put_in_it() {
    let dom = leptotes::dom(|| {
        view! {
            <Callout id="tested" title="Tested by itself">
                <p id="first">"One."</p>
                <p id="second">"Two."</p>
            </Callout>
        }
    });
    assert_eq!(
        dom.attrs(".pyle-callout-box > *", "id"),
        [Some("tested-title"), Some("first"), Some("second")],
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_callout_and_the_receipt() {
    let dom = leptotes::dom(|| {
        view! {
            <Callout id="tested" title="Tested" class="mt-16">
                <Receipt title="Trace" href="trace.zip" class="wide">
                    "Every step."
                </Receipt>
            </Callout>
        }
    });
    assert_eq!(
        (
            dom.find("section").attr("class"),
            dom.find("section .pyle-card").attr("class")
        ),
        (Some("pyle-section mt-16"), Some("pyle-card wide")),
        "{dom}"
    );
}

#[test]
fn every_class_the_callout_carries_has_a_rule_in_the_stylesheet() {
    let dom = callout();
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}

#[test]
fn a_file_with_no_extension_is_only_a_download() {
    assert_eq!(download_label("receipts/LICENSE"), "Download");
}

// A release's folder has dots in its name.
#[test]
fn a_dot_in_a_folder_s_name_is_not_an_extension() {
    assert_eq!(download_label("/pyle/v0.1.0/trace"), "Download");
}

#[test]
fn what_follows_a_file_s_name_in_a_link_is_not_its_extension() {
    let labels = ["trace.zip?run=1.5", "trace.zip#step/2.1"].map(download_label);
    assert_eq!(labels, ["Download .zip", "Download .zip"]);
}

#[test]
fn a_name_that_ends_in_a_dot_has_no_extension() {
    assert_eq!(download_label("receipts/trace."), "Download");
}

#[test]
fn a_version_at_the_end_of_a_file_s_name_is_not_an_extension() {
    let labels = ["trace-v0.1.0", "trace-v0.1.0-rc1"].map(download_label);
    assert_eq!(labels, ["Download", "Download"]);
}

#[test]
fn an_extension_may_hold_a_digit() {
    assert_eq!(download_label("receipts/run.mp4"), "Download .mp4");
}

#[test]
fn a_name_that_starts_with_its_only_dot_has_no_extension() {
    assert_eq!(download_label("receipts/.env"), "Download");
}
