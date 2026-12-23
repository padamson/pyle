//! theoria stories for the footer. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Choice, Story, story};

use super::gallery_stories::{StorySite, framed};
use super::hero_stories::RELEASE;
use super::{Footer, FooterLink, LandingPage, Prose, Shows};
use crate::Snapshot;

/// The links the stories' footer holds: the source, for every build, the
/// roadmap, for main's, and the reference and the crate's page, for a
/// release. Each goes to a place on the story's own page, so a click stays
/// in the gallery.
const SAMPLE_LINKS: [FooterLink; 4] = [
    FooterLink {
        label: "GitHub",
        href: "#source",
        shows: Shows::Always,
    },
    FooterLink {
        label: "Roadmap",
        href: "#roadmap",
        shows: Shows::OnDev,
    },
    FooterLink {
        label: "Docs",
        href: "#docs",
        shows: Shows::OnRelease,
    },
    FooterLink {
        label: "crates.io",
        href: "#crates-io",
        shows: Shows::OnRelease,
    },
];

/// The footer with every part, for a page to end with.
pub(crate) fn sample_footer() -> impl IntoView {
    view! {
        <Footer license="MIT or Apache-2.0" links=SAMPLE_LINKS>
            <Prose>
                "What the site says about itself, such as credits, with a "
                <a href="#credit">"link"</a>
                "."
            </Prose>
        </Footer>
    }
}

/// The footer with every part, on a page that is `current`, as `site`
/// shows it.
fn whole_footer(site: StorySite, current: Snapshot) -> impl IntoView {
    framed(
        site.theme,
        view! { <LandingPage current>{sample_footer()}</LandingPage> },
    )
}

/// The footer as `site` shows it: whole on main's build and on a release,
/// and with only its license.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Footer/On main's build", move || {
            whole_footer(site, Snapshot::Dev)
        })
        .with_description(
            "Every part, on main's build: the links for every build and for main's (GitHub and \
             Roadmap), the site's words, and the license. The page holds nothing else, so the \
             footer sits at the window's bottom.",
        ),
        Story::new("Footer/On a release", move || whole_footer(site, RELEASE)).with_description(
            "The same footer on a release, which draws the links for every build and for a \
             release (GitHub, Docs, and crates.io).",
        ),
        Story::new("Footer/License only", move || {
            framed(site.theme, view! { <Footer license="Apache-2.0" /> })
        }),
    ]
}

/// The footer with every part, to try each of its inputs. It sits in a
/// page, whose build picks the links it draws.
///
/// - `current`: the page's build, main's or a release.
/// - `license`: the end of the line "Licensed under".
/// - `links`: each link's words. Its `shows` and `href` stay as they start
///   (one for every build, one for main's, and two for a release), since
///   theoria has no control for an enum, and a link to elsewhere would
///   leave the gallery.
/// - `words`: what the site says about itself, as text. A site's may hold
///   links too.
///
/// An edit draws the footer again.
#[story(
    name = "Footer/Playground",
    current = Choice::new([Snapshot::Dev, RELEASE]),
    license = "MIT or Apache-2.0",
    links = SAMPLE_LINKS.to_vec(),
    words = "What the site says about itself, such as credits."
)]
fn playground(
    current: Signal<Choice<Snapshot>>,
    license: Signal<String>,
    links: Signal<Vec<FooterLink>>,
    words: Signal<String>,
) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        // Each read here, where it is tracked: the footer is the page's
        // child, and Leptos calls a component's children untracked.
        let (current, license, links, words) = (
            current.get().value(),
            license.get(),
            links.get(),
            words.get(),
        );
        view! {
            <LandingPage current>
                <Footer license links>
                    <Prose>{words}</Prose>
                </Footer>
            </LandingPage>
        }
    })
}

/// pyle's own gallery: the footer under the default theme, and the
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
    fn a_release_picked_in_the_playground_draws_the_release_s_links() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("current").select(1);
            })
        });
        assert_eq!(dom.texts("nav a"), ["GitHub", "Docs", "crates.io"], "{dom}");
    }

    #[test]
    fn a_license_edited_in_the_playground_is_the_one_named() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("license").set_text("MPL-2.0");
            })
        });
        assert_eq!(
            dom.texts("#footer-license"),
            ["Licensed under MPL-2.0."],
            "{dom}"
        );
    }

    #[test]
    fn a_link_s_label_edited_in_the_playground_is_its_words() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("links").item(0).field("label").set_text("Source");
            })
        });
        assert_eq!(dom.texts("nav a"), ["Source", "Roadmap"], "{dom}");
    }

    #[test]
    fn words_edited_in_the_playground_are_the_site_s_words_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("words").set_text("Unofficial.");
            })
        });
        assert_eq!(
            dom.texts(".pyle-prose:not(#footer-license)"),
            ["Unofficial."],
            "{dom}"
        );
    }
}
