//! theoria stories for the feature card. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::card_stories::as_wide_as_a_card;
use super::code_block_stories::{HIGHLIGHTED, Snippet};
use super::gallery_stories::{StorySite, framed};
use super::{CardFoot, CodeBlock, FeatureCard, FeatureLinks, Prose};

/// A released feature as a site shows it: a line about it, then its code,
/// highlighted as a site's build highlights the file `snippets/<file>`.
pub(crate) fn feature(
    title: &'static str,
    words: &'static str,
    file: &'static str,
    code: &'static str,
) -> impl IntoView {
    view! {
        <FeatureCard title>
            <Prose>{words}</Prose>
            <CardFoot slot>
                <CodeBlock code=Snippet::in_file(file, code).to_code() />
            </CardFoot>
        </FeatureCard>
    }
}

/// The feature card as `site` shows it: a released feature with a link to
/// read more, and one in no release yet. Each link goes to a place on the
/// story's own page, so a click stays in the gallery.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Feature card/Released, with links", move || {
            framed(
                site.theme,
                as_wide_as_a_card(view! {
                    <FeatureCard title="What changed, drawn">
                        <Prose>
                            "A pull request's check draws the model before and after, with what "
                            "changed in color."
                        </Prose>
                        <FeatureLinks slot>
                            <a href="#views">"See it in the architecture tree"</a>
                            <a href="#reference">"Reference"</a>
                        </FeatureLinks>
                        <CardFoot slot>
                            <CodeBlock code=Snippet::in_file("diff.sh", "asbuilt diff main").to_code() />
                        </CardFoot>
                    </FeatureCard>
                }),
            )
        })
        .with_description(HIGHLIGHTED),
        Story::new("Feature card/Unreleased", move || {
            framed(
                site.theme,
                as_wide_as_a_card(view! {
                    <FeatureCard title="WebAuthn passkeys" unreleased=true>
                        <Prose>
                            "A virtual authenticator signs in without a key, on main's build "
                            "and in no release yet. A release's page leaves this card out."
                        </Prose>
                        <CardFoot slot>
                            <CodeBlock code=Snippet::in_file(
                                "passkey.rs",
                                "let authenticator = context.add_authenticator().await?;",
                            )
                            .to_code() />
                        </CardFoot>
                    </FeatureCard>
                }),
            )
        })
        .with_description(HIGHLIGHTED),
    ]
}

/// One feature card, to try its heading, its words, its mark, its link,
/// and the code in its foot.
///
/// - `title`: the feature's name, the card's heading.
/// - `unreleased`: whether the feature is in no release yet, which puts
///   the pill on the title. Outside a page the card is drawn either way.
/// - `words`: the paragraph under the heading.
/// - `link`: the words of the one link under the paragraph, in a row a
///   site fills with as many as it gives. Its address is fixed, a place on
///   this page.
/// - `foot`: the code in the card's foot, in a code block, and the file in
///   `snippets/` that holds it. It starts as a line of Rust in `serve.rs`,
///   highlighted. Empty the file, and the foot draws the same code as
///   written.
///
/// A site's build highlights a foot's code with `pyle-highlight` and hands
/// the block the result; the gallery runs that step here, in the browser.
/// An edit draws the card again.
#[story(
    name = "Feature card/Playground",
    title = "Serve your app from the test",
    unreleased = true,
    words = "An axum router answers the browser, with no socket.",
    link = "Step through it",
    foot = Snippet::in_file("serve.rs", "context.route_service(app).await?;")
)]
fn playground(
    title: Signal<String>,
    unreleased: Signal<bool>,
    words: Signal<String>,
    link: Signal<String>,
    foot: Signal<Snippet>,
) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        as_wide_as_a_card(view! {
            <FeatureCard title=title.get() unreleased=unreleased.get()>
                <Prose>{move || words.get()}</Prose>
                <FeatureLinks slot>
                    <a href="#serve-walkthrough">{move || link.get()}</a>
                </FeatureLinks>
                <CardFoot slot>
                    {move || view! { <CodeBlock code=foot.get().to_code() /> }}
                </CardFoot>
            </FeatureCard>
        })
    })
}

/// pyle's own gallery: the feature cards under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_feature_card_story_shows_its_code_highlighted() {
        let highlighted = for_site(StorySite::default())
            .into_iter()
            .map(|story| {
                let dom = leptotes::dom(move || story.view());
                dom.count(".pyle-card-foot pre.pyle-code > span")
            })
            .collect::<Vec<_>>();
        assert!(
            highlighted.iter().all(|&tokens| tokens > 0),
            "{highlighted:?}"
        );
    }

    #[test]
    fn the_playground_starts_on_a_line_of_rust_highlighted() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            dom.texts(".pyle-card-foot pre.pyle-code > span"),
            ["route_service", "await"],
            "{dom}"
        );
    }

    #[test]
    fn a_title_edited_in_the_playground_is_the_heading_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("title").set_text("Trace");
            })
        });
        assert_eq!(dom.texts(".pyle-card-title"), ["Trace"], "{dom}");
    }

    #[test]
    fn a_feature_released_in_the_playground_carries_no_pill() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("unreleased").set_bool(false);
            })
        });
        assert_eq!(dom.count(".pyle-pill"), 0, "{dom}");
    }

    #[test]
    fn words_edited_in_the_playground_are_the_paragraph_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("words").set_text("Every request the run made.");
            })
        });
        assert_eq!(
            dom.texts(".pyle-feature-card > .pyle-prose"),
            ["Every request the run made."],
            "{dom}"
        );
    }

    #[test]
    fn a_link_edited_in_the_playground_is_the_link_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("link").set_text("Reference");
            })
        });
        assert_eq!(
            dom.texts(".pyle-feature-card-links > a"),
            ["Reference"],
            "{dom}"
        );
    }

    #[test]
    fn code_edited_in_the_playground_is_the_code_in_the_foot() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("foot").field("code").set_text("cargo test");
            })
        });
        assert_eq!(
            dom.find(".pyle-card-foot .pyle-code-block").text_content(),
            "cargo test",
            "{dom}"
        );
    }
}
