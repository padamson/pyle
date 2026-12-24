//! theoria stories for the callout and its receipts. Compiled only under
//! the `stories` feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::gallery_stories::{StorySite, framed};
use super::{Callout, CardGrid, Columns, Prose, Receipt};

/// What the stories say of their links.
pub(crate) const STUBBED: &str = "A click on a receipt's link saves nothing here: the gallery has no files \
                       for them.";

/// Four receipts in four columns. A click on a link is stopped, since the
/// gallery has no file to save.
pub(crate) fn sample_receipts() -> impl IntoView {
    view! {
        <CardGrid columns=Columns::Four on:click=|click| click.prevent_default()>
            <Receipt title="Trace" href="receipts/trace.zip">
                <Prose>"Step-by-step timeline of the run."</Prose>
            </Receipt>
            <Receipt title="Network HAR" href="receipts/run.har">
                <Prose>"Every request the run made."</Prose>
            </Receipt>
            <Receipt title="Accessibility tree" href="receipts/aria-snapshot.txt">
                <Prose>
                    "The ARIA snapshot the test asserts, so the page's structure cannot regress "
                    "unnoticed."
                </Prose>
            </Receipt>
            <Receipt title="Screenshot" href="receipts/hero.png">
                <Prose>"The hero as the test saw it."</Prose>
            </Receipt>
        </CardGrid>
    }
}

/// A callout with receipts, for a page to hold.
pub(crate) fn sample_callout() -> impl IntoView {
    view! {
        <Callout id="tested" title="Tested by its own release">
            <Prose>
                "A browser test drives this page in CI, and the page deploys only if it passes. "
                "Every run leaves these receipts:"
            </Prose>
            {sample_receipts()}
            <Prose>
                <a href="#tested">"See the test that leaves these"</a>
            </Prose>
        </Callout>
    }
}

/// The callout as `site` shows it: with receipts, and with words alone.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Callout/With receipts", move || {
            framed(site.theme, sample_callout())
        })
        .with_description(STUBBED),
        Story::new("Callout/Words alone", move || {
            framed(
                site.theme,
                view! {
                    <Callout id="graded" title="Graded in its own CI">
                        <Prose>
                            "On every push, the " <code>"baseline"</code>
                            " test grades a published graph and fails the build unless every "
                            "question passes."
                        </Prose>
                        <Prose>
                            <a href="#graded">"See the CI runs"</a>
                        </Prose>
                    </Callout>
                },
            )
        }),
    ]
}

/// A callout of one receipt, to try their words and the file's name.
///
/// - `title`: the callout's heading.
/// - `receipt`: the receipt's heading.
/// - `href`: where the file is. The link names the kind of file from its
///   end.
///
/// The paragraphs stay as they are: a site gives its own as the children.
/// A click on the link saves nothing here. An edit draws the callout again.
#[story(
    name = "Callout/Playground",
    title = "Tested by its own release",
    receipt = "Trace",
    href = "receipts/trace.zip"
)]
fn playground(
    title: Signal<String>,
    receipt: Signal<String>,
    href: Signal<String>,
) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        // Read here, since Leptos does not track a component's children.
        let (title, receipt, href) = (title.get(), receipt.get(), href.get());
        view! {
            <Callout id="playground" title>
                <Prose>"Every run leaves this receipt:"</Prose>
                <Receipt
                    title=receipt
                    href
                    on:click=|click| click.prevent_default()
                >
                    <Prose>"Step-by-step timeline of the run."</Prose>
                </Receipt>
            </Callout>
        }
    })
}

/// pyle's own gallery: the callouts under the default theme, and the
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
    fn a_title_edited_in_the_playground_is_the_callout_s() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("title").set_text("Graded in CI");
            })
        });
        assert_eq!(dom.texts("h2"), ["Graded in CI"], "{dom}");
    }

    #[test]
    fn a_receipt_s_title_edited_in_the_playground_is_the_card_s() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("receipt").set_text("Network HAR");
            })
        });
        assert_eq!(dom.texts("h3"), ["Network HAR"], "{dom}");
    }

    #[test]
    fn a_file_edited_in_the_playground_is_the_one_linked() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("href").set_text("receipts/hero.png");
            })
        });
        let link = dom.find(".pyle-card-foot a");
        assert_eq!(
            (link.attr("href"), link.text()),
            (Some("receipts/hero.png"), "Download .png".to_string()),
            "{dom}"
        );
    }
}
