//! leptotes tests for the code block: what its first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Code, CodeBlock};

/// Two lines of plain text, with what HTML would read as a tag and an
/// entity in them.
const PLAIN: &str =
    "fn largest<T: Ord>(items: &[T]) -> &T {\n    items.iter().max().expect(\"an item\")\n}";

/// A line of highlighted HTML: two token spans and the text between them.
const HIGHLIGHTED: &str =
    "<span style=\"color:#b48ead\">let</span> x = <span style=\"color:#d08770\">1</span>;";

/// A block of plain text under a caption.
fn captioned() -> Dom {
    leptotes::dom(|| view! { <CodeBlock code=PLAIN caption="Cargo.toml" /> })
}

/// A block of plain text and nothing else.
fn bare() -> Dom {
    leptotes::dom(|| view! { <CodeBlock code=PLAIN /> })
}

#[test]
fn plain_text_is_drawn_as_written() {
    let dom = bare();
    assert_eq!(dom.find("pre.pyle-code").text_content(), PLAIN, "{dom}");
}

#[test]
fn a_tag_in_plain_text_builds_no_element() {
    let dom = leptotes::dom(|| view! { <CodeBlock code="<b>bold</b>" /> });
    assert_eq!(
        (dom.count("pre.pyle-code"), dom.count("pre.pyle-code *")),
        (1, 0),
        "{dom}"
    );
}

#[test]
fn code_text_is_the_plain_text_a_string_is() {
    assert_eq!(Code::text(PLAIN), Code::from(PLAIN));
}

/// A block of [`HIGHLIGHTED`].
fn highlighted() -> Dom {
    leptotes::dom(|| view! { <CodeBlock code=Code::html(HIGHLIGHTED) /> })
}

#[test]
fn the_tokens_of_highlighted_html_are_built_in_the_box() {
    let dom = highlighted();
    assert_eq!(dom.texts("pre.pyle-code > span"), ["let", "1"], "{dom}");
}

#[test]
fn highlighted_html_keeps_the_text_between_its_tokens() {
    let dom = highlighted();
    assert_eq!(
        dom.find("pre.pyle-code").text_content(),
        "let x = 1;",
        "{dom}"
    );
}

#[test]
fn the_caption_comes_before_the_box() {
    let dom = captioned();
    assert_eq!(
        dom.count(
            ":scope > figure.pyle-code-block > figcaption.pyle-code-caption:first-child \
             + pre.pyle-code:last-child"
        ),
        1,
        "{dom}"
    );
}

#[test]
fn the_caption_says_what_the_site_gives_it() {
    let dom = captioned();
    assert_eq!(dom.texts(".pyle-code-caption"), ["Cargo.toml"], "{dom}");
}

#[test]
fn a_block_with_no_caption_is_the_box_alone() {
    let dom = bare();
    assert_eq!(
        dom.count(":scope > figure.pyle-code-block > pre.pyle-code:only-child"),
        1,
        "{dom}"
    );
}

#[test]
fn a_block_s_box_is_no_tab_s_panel() {
    let dom = bare();
    assert_eq!(
        (
            dom.attrs("pre", "class"),
            dom.attrs("pre", "role"),
            dom.attrs("pre", "aria-label")
        ),
        (vec![Some("pyle-code")], vec![None], vec![None]),
        "{dom}"
    );
}

// Chromium and Firefox make a box with a line to scroll a stop for the Tab
// key on their own, and WebKit does not, so without this a Safari reader
// could not reach the end of a long line from the keyboard.
#[test]
fn a_block_s_box_takes_the_keyboard_s_focus() {
    let dom = bare();
    assert_eq!(dom.attrs("pre.pyle-code", "tabindex"), [Some("0")], "{dom}");
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_block() {
    let dom = leptotes::dom(|| view! { <CodeBlock code=PLAIN class="wide" /> });
    assert_eq!(
        dom.attrs(":scope > figure", "class"),
        [Some("pyle-code-block wide")],
        "{dom}"
    );
}

#[test]
fn every_class_the_block_carries_has_a_rule_in_the_stylesheet() {
    let dom = captioned();
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
