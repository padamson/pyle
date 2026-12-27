//! leptotes tests for the mark, the wordmark, and the lockup: what their
//! first render holds.

use leptos::prelude::*;

use super::{Brand, Gate, Glyph, Lockup, Mark, Wordmark, WordmarkPart};
use crate::components::test_support::{accessibility, declarations};

/// A mark given as path data.
const SQUARE: &str = "M3 3h18v18H3z";

/// A mark given as settings.
const GATE: Gate = Gate {
    post: 4.0,
    taper: 1.0,
    capital: 0.5,
    flutes: 1,
    flute: 1.0,
    lintel: 3.0,
    dentils: 5,
    overhang: 1.0,
    arch: 0.0,
    gap: 0.0,
    corner: 0.0,
};

/// A brand with a face of its own on the wordmark and on each part, its
/// first part in the accent.
const BRAND: Brand = Brand {
    name: "asbuilt",
    mark: Glyph::Path(SQUARE),
    small_mark: None,
    mark_size: "1.25em",
    class: "wordmark",
    wordmark: &[
        WordmarkPart {
            text: "AS",
            class: "wordmark-as",
            axes: &[],
            accent: true,
        },
        WordmarkPart {
            text: "BUILT",
            class: "wordmark-built",
            axes: &[],
            accent: false,
        },
    ],
    gap: "0.33em",
};

/// A brand whose stylesheet sets no class of its own, so every class it
/// draws is pyle's.
const PLAIN_BRAND: Brand = Brand {
    class: "",
    wordmark: &[
        WordmarkPart {
            text: "CQA",
            class: "",
            axes: &[],
            accent: true,
        },
        WordmarkPart {
            text: "grader",
            class: "",
            axes: &[],
            accent: false,
        },
    ],
    ..BRAND
};

// The mark.

#[test]
fn a_mark_draws_the_brand_s_path() {
    let dom = leptotes::dom(|| view! { <Mark brand=BRAND /> });
    assert_eq!(
        (
            dom.count(":scope > svg.pyle-icon"),
            dom.find("svg > path").attr("d"),
        ),
        (1, Some(SQUARE)),
        "{dom}"
    );
}

#[test]
fn a_mark_given_as_settings_is_drawn_from_them() {
    let brand = Brand {
        mark: Glyph::Gate(GATE),
        ..BRAND
    };
    let dom = leptotes::dom(|| view! { <Mark brand /> <Lockup brand /> });
    let drawn = GATE.path();
    assert_eq!(
        dom.attrs("svg > path", "d"),
        [Some(drawn.as_str()); 2],
        "{dom}"
    );
}

#[test]
fn only_a_mark_asked_for_small_is_the_brand_s_small_mark() {
    let brand = Brand {
        small_mark: Some(Glyph::Path("M1 1h22v22H1z")),
        ..BRAND
    };
    let dom = leptotes::dom(|| {
        view! { <Mark brand /> <Mark brand small=true /> <Lockup brand /> }
    });
    assert_eq!(
        dom.attrs("svg > path", "d"),
        [Some(SQUARE), Some("M1 1h22v22H1z"), Some(SQUARE)],
        "{dom}"
    );
}

#[test]
fn a_small_mark_of_a_brand_with_none_is_its_mark() {
    let dom = leptotes::dom(|| view! { <Mark brand=BRAND small=true /> });
    assert_eq!(dom.find("svg > path").attr("d"), Some(SQUARE), "{dom}");
}

#[test]
fn a_mark_is_an_image_named_by_the_brand() {
    let dom = leptotes::dom(|| view! { <Mark brand=BRAND /> });
    assert_eq!(
        accessibility(&dom, "svg"),
        (Some("img"), Some("asbuilt"), None),
        "{dom}"
    );
}

#[test]
fn a_size_is_the_mark_s_width_and_height() {
    let dom = leptotes::dom(|| view! { <Mark brand=BRAND size="16px" /> });
    assert_eq!(
        declarations(dom.find("svg").attr("style")),
        ["height: 16px", "width: 16px"].into(),
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_mark() {
    let dom = leptotes::dom(|| view! { <Mark brand=BRAND class="footer-mark" /> });
    assert_eq!(
        dom.find("svg").attr("class"),
        Some("pyle-icon footer-mark"),
        "{dom}"
    );
}

// The wordmark.

#[test]
fn a_wordmark_draws_each_part_s_letters_in_order() {
    let dom = leptotes::dom(|| view! { <Wordmark brand=BRAND /> });
    assert_eq!(
        (
            dom.texts(":scope > .pyle-wordmark > span"),
            dom.find(".pyle-wordmark").text()
        ),
        (
            vec!["AS".to_string(), "BUILT".to_string()],
            "ASBUILT".to_string()
        ),
        "{dom}"
    );
}

#[test]
fn each_part_carries_the_brand_s_class_for_it() {
    let dom = leptotes::dom(|| view! { <Wordmark brand=BRAND /> });
    assert_eq!(
        dom.attrs(".pyle-wordmark > span", "class"),
        [
            Some("pyle-wordmark-accent wordmark-as"),
            Some("wordmark-built")
        ],
        "{dom}"
    );
}

#[test]
fn a_part_with_no_class_and_no_accent_carries_none() {
    let dom = leptotes::dom(|| view! { <Wordmark brand=PLAIN_BRAND /> });
    let classes: Vec<&str> = dom
        .attrs(".pyle-wordmark > span", "class")
        .into_iter()
        .map(Option::unwrap_or_default)
        .collect();
    assert_eq!(classes, ["pyle-wordmark-accent", ""], "{dom}");
}

#[test]
fn the_brand_s_class_then_the_site_s_follow_pyle_s_on_the_wordmark() {
    let dom = leptotes::dom(|| view! { <Wordmark brand=BRAND class="text-5xl" /> });
    assert_eq!(
        dom.root().attr("class"),
        Some("pyle-wordmark wordmark text-5xl"),
        "{dom}"
    );
}

#[test]
fn a_wordmark_is_an_image_named_by_the_brand() {
    let dom = leptotes::dom(|| view! { <Wordmark brand=BRAND /> });
    assert_eq!(
        accessibility(&dom, ".pyle-wordmark"),
        (Some("img"), Some("asbuilt"), None),
        "{dom}"
    );
}

#[test]
fn a_part_s_axes_are_set_on_its_letters_alone() {
    let brand = Brand {
        wordmark: &[
            WordmarkPart {
                text: "py",
                class: "",
                axes: &[("wght", 700.0), ("FLAR", 62.5)],
                accent: true,
            },
            WordmarkPart {
                text: "le",
                class: "",
                axes: &[],
                accent: false,
            },
        ],
        ..BRAND
    };
    let dom = leptotes::dom(|| view! { <Wordmark brand /> });
    assert_eq!(
        dom.attrs(".pyle-wordmark > span", "style")
            .into_iter()
            .map(declarations)
            .collect::<Vec<_>>(),
        [
            [r#"font-variation-settings: "wght" 700, "FLAR" 62.5"#].into(),
            [].into()
        ],
        "{dom}"
    );
}

// The lockup.

#[test]
fn a_lockup_is_the_mark_then_the_wordmark() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND /> });
    assert_eq!(
        (
            dom.count(":scope > .pyle-lockup > svg:first-child + .pyle-wordmark:last-child"),
            dom.find(".pyle-lockup > svg > path").attr("d"),
            dom.texts(".pyle-wordmark > span"),
        ),
        (1, Some(SQUARE), vec!["AS".to_string(), "BUILT".to_string()]),
        "{dom}"
    );
}

#[test]
fn a_lockup_is_one_image_named_by_the_brand() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND /> });
    assert_eq!(
        [
            accessibility(&dom, ".pyle-lockup"),
            accessibility(&dom, ".pyle-lockup > svg"),
            accessibility(&dom, ".pyle-lockup > .pyle-wordmark"),
        ],
        [
            (Some("img"), Some("asbuilt"), None),
            (None, None, Some("true")),
            (None, None, Some("true")),
        ],
        "{dom}"
    );
}

#[test]
fn a_lockup_s_wordmark_carries_the_brand_s_class() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND /> });
    assert_eq!(
        dom.find(".pyle-lockup > span").attr("class"),
        Some("pyle-wordmark wordmark"),
        "{dom}"
    );
}

#[test]
fn a_lockup_s_mark_is_the_brand_s_mark_size() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND /> });
    assert_eq!(
        declarations(dom.find(".pyle-lockup > svg").attr("style")),
        ["height: 1.25em", "width: 1.25em"].into(),
        "{dom}"
    );
}

#[test]
fn a_lockup_s_size_is_its_letters_and_its_gap_the_brand_s() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND size="3rem" /> });
    assert_eq!(
        declarations(dom.root().attr("style")),
        ["font-size: 3rem", "gap: 0.33em"].into(),
        "{dom}"
    );
}

#[test]
fn a_lockup_with_no_size_takes_the_size_of_the_text_around_it() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND /> });
    assert_eq!(
        declarations(dom.root().attr("style")),
        ["gap: 0.33em"].into(),
        "{dom}"
    );
}

#[test]
fn a_lockup_with_a_blank_size_takes_the_size_of_the_text_around_it() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND size=" " /> });
    assert_eq!(
        declarations(dom.root().attr("style")),
        ["gap: 0.33em"].into(),
        "{dom}"
    );
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_lockup() {
    let dom = leptotes::dom(|| view! { <Lockup brand=BRAND class="mb-8" /> });
    assert_eq!(dom.root().attr("class"), Some("pyle-lockup mb-8"), "{dom}");
}

#[test]
fn every_class_the_brand_s_parts_carry_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| {
        view! {
            <Mark brand=PLAIN_BRAND />
            <Wordmark brand=PLAIN_BRAND />
            <Lockup brand=PLAIN_BRAND size="2rem" />
        }
    });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
