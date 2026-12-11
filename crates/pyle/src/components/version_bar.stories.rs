//! theoria stories for the version bar. Compiled only under the `stories`
//! feature. pyle's gallery shows the bar under the default theme. A site's
//! look is the site's, so its own gallery shows the same states under its
//! theme, through [`crate::stories_for`].
//!
//! `VersionSwitcher` has no story of its own. It is this bar with the
//! site's `versions.json` fetched, and a gallery serves none, so its story
//! would be "Without the manifest" again. The browser tests drive it on
//! pyle's deployed site.

use leptos::prelude::*;
use pyle_core::{Manifest, Prefix, Snapshot, Version};
use theoria::{Choice, Story, story};

use super::gallery_stories::{StorySite, framed};
use super::{DEFAULT_DEV_NOTICE, VersionBar};

const V13: Version = Version::new(0, 13, 0);
const V14: Version = Version::new(0, 14, 0);
const V15: Version = Version::new(0, 15, 0);

/// What a visitor can arrive at.
struct State {
    /// The story's name.
    name: &'static str,
    /// The build the visitor is viewing.
    current: Snapshot,
    /// The manifest the bar has read by then.
    manifest: Option<Manifest>,
    /// The story's description, for a state the bar alone does not
    /// explain.
    description: Option<&'static str>,
}

fn states() -> [State; 5] {
    let releases = || Some(Manifest::new([V13, V14, V15]));
    [
        State {
            name: "Version bar/On main, with a release to go to",
            current: Snapshot::Dev,
            manifest: releases(),
            description: None,
        },
        State {
            name: "Version bar/On main, before the first release",
            current: Snapshot::Dev,
            manifest: Some(Manifest::default()),
            description: None,
        },
        State {
            name: "Version bar/On an older release",
            current: Snapshot::Release(V13),
            manifest: releases(),
            description: None,
        },
        State {
            name: "Version bar/On the newest release",
            current: Snapshot::Release(V15),
            manifest: releases(),
            description: None,
        },
        State {
            name: "Version bar/Without the manifest",
            current: Snapshot::Release(V14),
            manifest: None,
            description: Some(
                "The story starts on v0.14.0, as the bar is before the site's \
                 `versions.json` has loaded, and for good when it cannot be: a local \
                 preview, a site with nothing deployed, a failed fetch. The bar knows \
                 only main's build and its own, so it lists those two, and it shows \
                 no notice, since it cannot tell whether a newer release exists.",
            ),
        },
    ]
}

/// The bar of the build `current`, with its navigation stubbed. On a site,
/// a pick in its menu or a click on its notice's link opens another page.
/// A story has no other page, so neither opens one: the bar is handed an
/// `on_select`, the link's click is stopped, and a line under the bar says
/// the address a visitor would have landed on. The bar itself stays as it
/// was.
pub(crate) fn stubbed_bar(
    current: Snapshot,
    prefix: Prefix,
    manifest: Option<Manifest>,
    dev_notice: String,
) -> impl IntoView {
    let landed = RwSignal::new(None::<String>);
    let on_select = {
        let prefix = prefix.clone();
        Callback::new(move |snapshot: Snapshot| {
            landed.set(Some(prefix.snapshot_url(&snapshot)));
        })
    };
    let stop_the_link = move |ev: leptos::ev::MouseEvent| {
        let link = event_target::<leptos::web_sys::Element>(&ev)
            .closest("a")
            .ok()
            .flatten();
        if let Some(link) = link {
            ev.prevent_default();
            landed.set(link.get_attribute("href"));
        }
    };
    view! {
        <div on:click=stop_the_link>
            <VersionBar
                current
                prefix
                manifest=Signal::stored(manifest)
                dev_notice
                on_select
            />
        </div>
        {move || {
            landed
                .get()
                .map(|address| {
                    view! {
                        <p style="margin: 0; padding: 1rem 1.5rem; font: 0.875rem ui-monospace, monospace; color: GrayText">
                            <span class="story-lands">
                                {format!("A visitor would land on {address}.")}
                            </span>
                        </p>
                    }
                })
        }}
    }
    // Erased, so the frame's view type stays shallow enough for rustc's
    // query depth limit, which a cold build of the stories exceeds.
    .into_any()
}

/// The bar as `site` shows it on the build `current`, over the site's page
/// color, with its navigation stubbed.
fn on_site(
    site: StorySite,
    current: Snapshot,
    manifest: Option<Manifest>,
    dev_notice: String,
) -> impl IntoView {
    framed(
        site.theme,
        stubbed_bar(current, Prefix::new(site.prefix), manifest, dev_notice),
    )
}

/// The bar with the inputs a site sets on it:
///
/// - `current`: the build being viewed, main's or a release.
/// - `newest`: the newest release the manifest lists, or none for a site
///   with no release yet.
/// - `dev_notice`: what the bar says on main's build. It is drawn only
///   while `current` is `dev`.
///
/// The site's path is `/my-site`. `class` is left out, since a site's
/// classes take effect only under the site's own stylesheet, which this
/// gallery does not have. `on_select` is the story's own: a pick opens no
/// page, and the line under the bar says where a visitor would land.
///
/// It starts on `dev`, where the bar shows everything it can. An edit draws
/// the bar again.
#[story(
    name = "Version bar/Playground",
    current = Choice::new([
        Snapshot::Dev,
        Snapshot::Release(V13),
        Snapshot::Release(V14),
        Snapshot::Release(V15),
    ]),
    newest = Choice::labelled([
        ("none yet", None),
        ("0.13.0", Some(V13)),
        ("0.14.0", Some(V14)),
        ("0.15.0", Some(V15)),
    ])
    .selected("0.15.0"),
    dev_notice = DEFAULT_DEV_NOTICE
)]
fn playground(
    current: Signal<Choice<Snapshot>>,
    newest: Signal<Choice<Option<Version>>>,
    dev_notice: Signal<String>,
) -> impl IntoView {
    let site = StorySite::default();
    move || {
        on_site(
            site,
            current.get().value(),
            Some(Manifest::new(newest.get().value())),
            dev_notice.get(),
        )
        .into_any()
    }
}

/// The version bar in each state a visitor can arrive at, as `site` shows
/// it.
pub fn for_site(site: StorySite) -> Vec<Story> {
    states()
        .into_iter()
        .map(|state| {
            let story = Story::new(state.name, move || {
                on_site(
                    site,
                    state.current,
                    state.manifest.clone(),
                    site.dev_notice.to_string(),
                )
            });
            match state.description {
                Some(description) => story.with_description(description),
                None => story,
            }
        })
        .collect()
}

/// pyle's own gallery: the states under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use theoria::{ArgControl, Story};

    use super::*;
    use crate::components::test_support::{control_of, drawn_after_edits};
    use crate::components::version_bar::NOTICE_WORDS;

    /// Picks the option at `index` in the menu of `story`'s arg `arg`.
    fn choose(story: &Story, arg: &str, index: usize) {
        let ArgControl::Choice(menu) = control_of(story, arg) else {
            panic!("`{arg}` did not get a menu");
        };
        menu.select(index);
    }

    #[test]
    fn a_build_picked_in_the_playground_is_the_one_the_bar_shows() {
        let dom = drawn_after_edits(playground, |story| choose(story, "current", 2));
        assert_eq!(
            dom.attrs("option[selected]", "value"),
            [Some("0.14.0")],
            "{dom}"
        );
    }

    #[test]
    fn no_release_picked_in_the_playground_leaves_main_s_build_alone_in_the_menu() {
        let dom = drawn_after_edits(playground, |story| choose(story, "newest", 0));
        assert_eq!(dom.attrs("option", "value"), [Some("dev")], "{dom}");
    }

    #[test]
    fn words_edited_in_the_playground_are_what_the_bar_says_on_main_s_build() {
        let dom = drawn_after_edits(playground, |story| {
            let ArgControl::Text(words) = control_of(story, "dev_notice") else {
                panic!("`dev_notice` did not get a text box");
            };
            words.set(String::from("Not released yet."));
        });
        assert_eq!(dom.find(NOTICE_WORDS).text(), "Not released yet.", "{dom}");
    }

    #[test]
    fn a_story_s_bar_says_nothing_of_where_a_visitor_lands_until_one_moves() {
        let dom = leptotes::dom(|| {
            on_site(
                StorySite::default(),
                Snapshot::Release(V13),
                None,
                String::new(),
            )
        });
        assert_eq!(dom.count(".story-lands"), 0, "{dom}");
    }
}
