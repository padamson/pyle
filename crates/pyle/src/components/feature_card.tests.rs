//! leptotes tests for the feature card: what its first render holds, and
//! on which builds an unreleased one is drawn.

use leptos::prelude::*;
use leptotes::Dom;

use super::{FeatureCard, FeatureLinks, drawn};
use crate::{CardFoot, LandingPage, Snapshot, Version};

const RELEASE: Snapshot = Snapshot::Release(Version::new(0, 1, 0));

/// Whether an unreleased card, then a released one, is drawn on `current`.
fn drawn_on(current: Option<Snapshot>) -> [bool; 2] {
    [true, false].map(|unreleased| drawn(unreleased, current))
}

#[test]
fn on_main_s_build_every_feature_is_drawn() {
    assert_eq!(drawn_on(Some(Snapshot::Dev)), [true, true]);
}

#[test]
fn on_a_release_only_a_released_feature_is_drawn() {
    assert_eq!(drawn_on(Some(RELEASE)), [false, true]);
}

#[test]
fn outside_a_page_every_feature_is_drawn() {
    assert_eq!(drawn_on(None), [true, true]);
}

/// A feature with words, links, and code, released.
fn full() -> Dom {
    leptotes::dom(|| {
        view! {
            <FeatureCard title="Serve your app from the test">
                <p>"An axum router answers the browser, with no socket."</p>
                <FeatureLinks slot>
                    <a href="#serve-walkthrough">"Step through it"</a>
                    <a href="https://docs.rs/playwright-rs">"Reference"</a>
                </FeatureLinks>
                <CardFoot slot>
                    <pre>"context.route_service(app).await?;"</pre>
                </CardFoot>
            </FeatureCard>
        }
    })
}

/// A feature in no release yet, with words only, on `current`'s page.
fn unreleased_on(current: Snapshot) -> Dom {
    leptotes::dom(move || {
        view! {
            <LandingPage current>
                <FeatureCard title="WebAuthn passkeys" unreleased=true>
                    <p>"A virtual authenticator signs in without a key."</p>
                </FeatureCard>
            </LandingPage>
        }
    })
}

#[test]
fn the_title_is_the_card_s_heading() {
    let dom = full();
    assert_eq!(
        dom.texts(".pyle-feature-card > .pyle-feature-card-head > h3.pyle-card-title"),
        ["Serve your app from the test"],
        "{dom}"
    );
}

#[test]
fn an_unreleased_feature_carries_a_pill() {
    let dom = unreleased_on(Snapshot::Dev);
    assert_eq!(
        dom.texts(".pyle-feature-card-head > h3 + .pyle-pill[data-unreleased-badge]"),
        ["Unreleased"],
        "{dom}"
    );
}

#[test]
fn a_released_feature_carries_no_pill() {
    let dom = full();
    assert_eq!(dom.count(".pyle-pill"), 0, "{dom}");
}

#[test]
fn a_release_s_page_draws_a_released_feature() {
    let dom = leptotes::dom(|| {
        view! {
            <LandingPage current=RELEASE>
                <FeatureCard title="Trace">
                    <p>"Step-by-step timeline of the run."</p>
                </FeatureCard>
            </LandingPage>
        }
    });
    assert_eq!(dom.texts(".pyle-feature-card h3"), ["Trace"], "{dom}");
}

#[test]
fn a_release_s_page_leaves_an_unreleased_feature_out() {
    let dom = unreleased_on(RELEASE);
    assert_eq!(dom.count(".pyle-feature-card"), 0, "{dom}");
}

/// The pill sits beside the heading, so a screen reader and a site's tests
/// name the heading by the feature alone.
#[test]
fn an_unreleased_feature_s_heading_is_its_title_alone() {
    let dom = unreleased_on(Snapshot::Dev);
    assert_eq!(dom.texts(".pyle-card h3"), ["WebAuthn passkeys"], "{dom}");
}

#[test]
fn the_parts_come_title_words_links_then_the_foot() {
    let dom = full();
    assert_eq!(
        dom.count(
            ".pyle-feature-card > .pyle-feature-card-head:first-child + p + .pyle-feature-card-links \
             + .pyle-card-foot:last-child"
        ),
        1,
        "{dom}"
    );
}

#[test]
fn the_links_are_the_site_s_in_the_order_given() {
    let dom = full();
    assert_eq!(
        dom.attrs(".pyle-feature-card-links > a", "href"),
        [
            Some("#serve-walkthrough"),
            Some("https://docs.rs/playwright-rs")
        ],
        "{dom}"
    );
}

#[test]
fn a_feature_given_no_links_draws_no_row_for_them() {
    let dom = unreleased_on(Snapshot::Dev);
    assert_eq!(dom.count(".pyle-feature-card-links"), 0, "{dom}");
}

#[test]
fn a_site_s_classes_follow_pyle_s_on_the_card() {
    let dom = leptotes::dom(|| {
        view! {
            <FeatureCard title="Trace" class="wide">
                <p>"Step-by-step timeline of the run."</p>
            </FeatureCard>
        }
    });
    assert_eq!(
        dom.root().attr("class"),
        Some("pyle-card pyle-feature-card wide"),
        "{dom}"
    );
}

/// The sites' tests find a feature by its `feature-*` id, which
/// the rustdoc tells a site to give this way.
#[test]
fn an_attribute_a_site_spreads_lands_on_the_card() {
    let dom = leptotes::dom(|| {
        view! {
            <FeatureCard title="Re-exports resolved" attr:id="feature-reexports">
                <p>"A pub use chain lands on the module that defines the item."</p>
            </FeatureCard>
        }
    });
    assert_eq!(dom.root().attr("id"), Some("feature-reexports"), "{dom}");
}

#[test]
fn every_class_a_feature_card_carries_has_a_rule_in_the_stylesheet() {
    let dom = leptotes::dom(|| {
        view! {
            <FeatureCard title="WebAuthn passkeys" unreleased=true>
                <p>"A virtual authenticator signs in without a key."</p>
                <FeatureLinks slot>
                    <a href="#passkeys">"Step through it"</a>
                </FeatureLinks>
                <CardFoot slot>
                    <pre>"authenticator.add().await?;"</pre>
                </CardFoot>
            </FeatureCard>
        }
    });
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}
