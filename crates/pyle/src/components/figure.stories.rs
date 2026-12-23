//! theoria stories for the figure. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, story};

use super::Figure;
use super::gallery_stories::{StorySite, framed, in_a_column};

/// The caption the stories' drawing starts with.
const CAPTION: &str = "What the figure shows, in a sentence or two.";

/// An image 1600 pixels wide, wider than any story's column, in colors of
/// its own.
const WIDE_IMAGE: &str = "data:image/svg+xml,\
    %3Csvg xmlns='http://www.w3.org/2000/svg' width='1600' height='500'%3E\
    %3Crect width='1600' height='500' fill='%23dbeafe'/%3E\
    %3Ccircle cx='800' cy='250' r='180' fill='%231d4ed8'/%3E%3C/svg%3E";

/// Two boxes joined by an arrow, drawn in the theme's colors.
fn drawing() -> impl IntoView {
    view! {
        <svg viewBox="0 0 400 100" width="400" role="img" aria-label="One box points to another">
            <g fill="none" stroke="var(--pyle-accent)" stroke-width="2">
                <rect x="10" y="20" width="130" height="60" rx="6" />
                <rect x="260" y="20" width="130" height="60" rx="6" />
                <path d="M140 50h114M246 42l8 8-8 8" />
            </g>
            <g fill="var(--pyle-text)" font-size="16" text-anchor="middle">
                <text x="75" y="55">"One"</text>
                <text x="325" y="55">"Another"</text>
            </g>
        </svg>
    }
}

/// The figure of the drawing, for a page to hold.
pub(crate) fn sample_figure() -> impl IntoView {
    view! { <Figure caption=CAPTION>{drawing()}</Figure> }
}

/// The figure as `site` shows it: a drawing in the site's colors, and an
/// image wider than its column.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Figure/A drawing in the page", move || {
            framed(site.theme, in_a_column(sample_figure()))
        })
        .with_description(
            "An SVG inlined in the page, centered in the box. It reads the theme's variables, so \
             it is drawn in the site's colors, light or dark.",
        ),
        Story::new("Figure/An image wider than its column", move || {
            framed(
                site.theme,
                in_a_column(view! {
                    <Figure caption=CAPTION>
                        <img src=WIDE_IMAGE alt="A blue circle" />
                    </Figure>
                }),
            )
        })
        .with_description(
            "An image 1600 pixels wide, drawn smaller to fit the box, in its own shape. It keeps \
             its own colors.",
        ),
    ]
}

/// One figure, to try its caption.
///
/// - `caption`: what the figure shows, under the box.
///
/// The drawing stays as it is: a site gives its own as the children. An
/// edit draws the figure again.
#[story(name = "Figure/Playground", caption = CAPTION)]
fn playground(caption: Signal<String>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        in_a_column(view! { <Figure caption=caption.get()>{drawing()}</Figure> })
    })
}

/// pyle's own gallery: the figure under the default theme, and the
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
    fn a_caption_edited_in_the_playground_is_the_one_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("caption").set_text("The three crates.");
            })
        });
        assert_eq!(dom.texts("figcaption"), ["The three crates."], "{dom}");
    }
}
