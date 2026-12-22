//! theoria stories for the card grid. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Choice, Story, story};

use super::code_block_stories::HIGHLIGHTED;
use super::feature_card_stories::feature;
use super::gallery_stories::{StorySite, framed};
use super::{Card, CardFoot, CardGrid, Columns, Prose, Section};

/// Four features in two columns, as a site lists what it does. The lines
/// above the code differ in length, and the code ends on one line anyway.
pub(crate) fn features() -> impl IntoView {
    view! {
        <CardGrid>
            {feature(
                "A drift check, not a diagram",
                "check surveys in memory and diffs against the committed model. Exit 1 is a \
                 stale model, with the diff and a line for each element or relation that \
                 changed.",
                "check.sh",
                "asbuilt check\n# exit 1: survey, then commit the model\nasbuilt survey",
            )}
            {feature(
                "Re-exports resolved",
                "A pub use chain lands on the module that defines the item.",
                "lib.rs",
                "pub use crate::model::Model;",
            )}
            {feature(
                "Externals from config",
                "Processes, browsers, and services the code talks to are declared once.",
                "asbuilt.toml",
                "[externals]\nchromium = \"playwright-rs\"",
            )}
            {feature(
                "A long line scrolls",
                "A line longer than the card scrolls inside it, and the card keeps its column.",
                "Cargo.toml",
                "pyle = { git = \"https://github.com/padamson/pyle\", rev = \"0123456789abcdef0123456789abcdef01234567\" }",
            )}
        </CardGrid>
    }
}

/// Three rules in three columns, each a title and a paragraph.
fn rules() -> impl IntoView {
    view! {
        <CardGrid columns=Columns::Three>
            <Card title="Only the trace crosses over">
                <Prose>"A trace holds record IRIs and nothing about how the system found them."</Prose>
            </Card>
            <Card title="The baseline never reads the key">
                <Prose>"It sees each question's text and the graph."</Prose>
            </Card>
            <Card title="Same trace, same grade">
                <Prose>"No model, no network. The same pair always gets the same report."</Prose>
            </Card>
        </CardGrid>
    }
}

/// A card for a file the run leaves, with its link in the foot. The link
/// goes to a place on the story's own page, so a click stays in the
/// gallery.
fn download(
    title: &'static str,
    words: &'static str,
    href: &'static str,
    label: &'static str,
) -> impl IntoView {
    view! {
        <Card title>
            <Prose>{words}</Prose>
            <CardFoot slot>
                <Prose>
                    <a href=href>{label}</a>
                </Prose>
            </CardFoot>
        </Card>
    }
}

/// Four files in four columns, each a line and a link to download it.
fn downloads() -> impl IntoView {
    view! {
        <CardGrid columns=Columns::Four>
            {download("Trace", "Step-by-step timeline of the run.", "#trace", "Download .zip")}
            {download("Network HAR", "Every request the run made.", "#har", "Download .har")}
            {download(
                "Accessibility tree",
                "The ARIA snapshot the test asserts, so the page's structure cannot regress \
                 unnoticed.",
                "#aria",
                "Download .txt",
            )}
            {download("Screenshot", "The hero as the test saw it.", "#shot", "Download .png")}
        </CardGrid>
    }
}

/// The card grid as `site` shows it, in a section, in two, three, and four
/// columns. A window narrower than 48rem has one card in a row (40rem for
/// four columns, which go two to a row until 64rem).
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Card grid/Two columns", move || {
            framed(
                site.theme,
                view! { <Section id="features" title="What you get">{features()}</Section> },
            )
        })
        .with_description(HIGHLIGHTED),
        Story::new("Card grid/Three columns", move || {
            framed(
                site.theme,
                view! {
                    <Section id="how-it-works" title="How it works">
                        <Prose>"Benchmark, trace, grade: the loop, and the three rules behind it."</Prose>
                        {rules()}
                    </Section>
                },
            )
        }),
        Story::new("Card grid/Four columns", move || {
            framed(
                site.theme,
                view! { <Section id="receipts" title="Receipts">{downloads()}</Section> },
            )
        }),
    ]
}

/// The ways a site writes `columns`, each labelled with its code.
fn column_counts() -> Choice<Columns> {
    Choice::coded([
        ("Columns::Two", Columns::Two),
        ("Columns::Three", Columns::Three),
        ("Columns::Four", Columns::Four),
    ])
}

/// Six cards in a section, to try how many go in a row. The cards are
/// fixed: theoria has no control for a grid's children.
///
/// - `columns`: how many cards to a row once the page is wide enough.
///
/// An edit draws the grid again.
#[story(name = "Card grid/Playground", columns = column_counts().selected("Columns::Three"))]
fn playground(columns: Signal<Choice<Columns>>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        let columns = columns.get().value();
        view! {
            <Section id="playground" title="Six cards">
                <CardGrid columns>
                    {["One", "Two", "Three", "Four", "Five", "Six"]
                        .map(|title| {
                            view! {
                                <Card title>
                                    <Prose>"A line or two about it."</Prose>
                                </Card>
                            }
                        })}
                </CardGrid>
            </Section>
        }
    })
}

/// pyle's own gallery: the grids under the default theme, and the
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
    fn every_feature_in_two_columns_shows_its_code_highlighted() {
        let story = for_site(StorySite::default()).remove(0);
        let dom = leptotes::dom(move || story.view());
        assert_eq!(
            dom.count(".pyle-card-foot pre.pyle-code > span:first-child"),
            4,
            "{dom}"
        );
    }

    #[test]
    fn the_playground_starts_on_three_columns() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(dom.count(".pyle-card-grid-3"), 1, "{dom}");
    }

    #[test]
    fn columns_picked_in_the_playground_are_the_grid_s() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("columns").select(2);
            })
        });
        assert_eq!(dom.count(".pyle-card-grid-4"), 1, "{dom}");
    }

    #[test]
    fn each_column_count_s_label_picks_the_count_it_names() {
        let picked = ["Columns::Two", "Columns::Three", "Columns::Four"]
            .map(|label| column_counts().selected(label).value());
        assert_eq!(picked, [Columns::Two, Columns::Three, Columns::Four]);
    }

    // The playground's menu and a struct arg's Copy text name each count
    // as the code a site writes.
    #[test]
    fn each_column_count_prints_as_the_code_a_site_writes() {
        let printed = ["Columns::Two", "Columns::Three", "Columns::Four"]
            .map(|label| format!("{:?}", column_counts().selected(label)));
        assert_eq!(printed, ["Columns::Two", "Columns::Three", "Columns::Four"]);
    }
}
