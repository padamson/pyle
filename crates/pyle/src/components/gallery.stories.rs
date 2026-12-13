//! What every component's stories share, and the two galleries they are
//! gathered into: pyle's own, and a site's. Compiled only under the
//! `stories` feature.

use leptos::prelude::*;
use pyle_core::{Manifest, Prefix, Snapshot, Version};
use theoria::Stories;

use super::{
    Code, CodeBlock, DEFAULT_DEV_NOTICE, Hero, LandingPage, Prose, Section, button_link_stories,
    card_grid_stories, card_stories, code_block_stories, code_tabs_stories, hero_stories,
    icon_stories, landing_page_stories, pill_stories, prose_stories, section_stories,
    version_bar_stories,
};
use crate::{PyleStyles, Theme};

/// A site that mounts pyle's components, for stories that show them as the
/// site's visitors see them. A site's own gallery passes one to
/// [`stories_for`], built from the theme it mounts.
///
/// The default is a site that has chosen nothing: the default theme, light
/// or dark with the system. Build one with `..StorySite::default()`, so
/// that a field a later component adds does not break the site's gallery.
#[derive(Clone, Copy, Debug)]
pub struct StorySite {
    /// The path the site is served under, as [`pyle_core::Prefix::new`]
    /// takes it.
    pub prefix: &'static str,
    /// What the version bar says on main's build.
    pub dev_notice: &'static str,
    /// The site's look.
    pub theme: Theme,
}

impl Default for StorySite {
    fn default() -> Self {
        Self {
            prefix: "/my-site",
            dev_notice: DEFAULT_DEV_NOTICE,
            theme: Theme::default(),
        }
    }
}

/// pyle's styles under `theme`, then `children` on the theme's page color:
/// the frame every story draws a section in. A story of a whole page uses
/// [`crate::LandingPage`] instead.
pub(crate) fn framed(theme: Theme, children: impl IntoView) -> impl IntoView {
    view! {
        <PyleStyles theme />
        <div style="min-height: 7rem; background: var(--pyle-page); color: var(--pyle-text); font-family: var(--pyle-font)">
            {children}
        </div>
    }
}

/// `children` in a column 48rem wide, as a narrow section holds them: the
/// room a story gives a part of a section that has no width of its own.
pub(crate) fn in_a_column(children: impl IntoView) -> impl IntoView {
    view! { <div style="box-sizing: border-box; max-width: 48rem; padding: 1.5rem">{children}</div> }
}

/// A whole page as `site` shows it, under the site's theme: the page story.
pub(crate) fn sample_page(site: StorySite) -> impl IntoView {
    view! {
        <PyleStyles theme=site.theme />
        {sample_sections(site.prefix, site.dev_notice)}
    }
}

/// pyle's sections in the order a site would give them, for a site served
/// under `prefix` whose bar says `dev_notice` on main's build, with no
/// stylesheet of their own: what [`sample_page`] and the theme playground
/// draw. A section added to pyle joins it here.
///
/// The bar starts on an older release, the state that draws with the most
/// of the theme, with its navigation stubbed as [`version_bar_stories`] has
/// it.
pub(crate) fn sample_sections(prefix: &'static str, dev_notice: &'static str) -> impl IntoView {
    let older = Version::new(0, 14, 0);
    let newest = Version::new(0, 15, 0);
    let bar = version_bar_stories::stubbed_bar(
        Snapshot::Release(older),
        Prefix::new(prefix),
        Some(Manifest::new([older, newest])),
        dev_notice.to_string(),
    );
    view! {
        <LandingPage>
            {bar}
            <Hero title="Project name" tagline="What the project does, in a line or two.">
                {button_link_stories::sample_buttons()}
            </Hero>
            <Section id="install" title="Install">
                <Prose>
                    "Add " <code>"project-name"</code> " to your dependencies, as the "
                    <a href="#readme">"README"</a> " shows."
                </Prose>
                <CodeBlock code=code_block_stories::SAMPLE_TEXT caption="Cargo.toml" />
                <CodeBlock
                    code=Code::html(code_block_stories::SAMPLE_HTML)
                    caption="src/main.rs"
                />
            </Section>
            <Section id="features" title="What you get">
                {card_grid_stories::features()}
            </Section>
        </LandingPage>
    }
    // Erased, as the bar's own stories are, for rustc's query depth limit.
    .into_any()
}

/// Every component's stories, for pyle's own theoria gallery.
pub fn stories() -> Stories {
    landing_page_stories::for_site(StorySite::default())
        .into_iter()
        .chain(version_bar_stories::stories())
        .chain(hero_stories::for_site(StorySite::default()))
        .chain(section_stories::stories())
        .chain(prose_stories::stories())
        .chain(code_block_stories::stories())
        .chain(code_tabs_stories::stories())
        .chain(button_link_stories::stories())
        .chain(card_stories::stories())
        .chain(card_grid_stories::stories())
        .chain(pill_stories::stories())
        .chain(icon_stories::stories())
        .chain(crate::theme::stories::stories())
        .collect()
}

/// Every component in each state a visitor can see it in, as `site` shows
/// it, for the site's own theoria gallery:
///
/// ```
/// use pyle::{StorySite, Theme};
///
/// pub fn all_stories() -> theoria::Stories {
///     pyle::stories_for(StorySite {
///         prefix: "/cqa-grader",
///         // The `Theme` the site hands to `PyleStyles`.
///         theme: Theme::default(),
///         ..StorySite::default()
///     })
/// }
/// # let names: Vec<&str> = all_stories().into_iter().map(|story| story.name()).collect();
/// # let groups = [
/// #     "Landing page/",
/// #     "Version bar/",
/// #     "Hero/",
/// #     "Section/",
/// #     "Prose/",
/// #     "Code block/",
/// #     "Code tabs/",
/// #     "Button link/",
/// #     "Card/",
/// #     "Card grid/",
/// #     "Pill/",
/// #     "Icon/",
/// # ];
/// # let under = groups.map(|group| names.iter().filter(|name| name.starts_with(group)).count());
/// # assert_eq!(
/// #     (under, names.len()),
/// #     ([1, 5, 2, 2, 2, 2, 2, 1, 2, 3, 1, 1], 24),
/// #     "{names:?}"
/// # );
/// ```
///
/// Chain the site's own stories onto it:
/// `pyle::stories_for(site).into_iter().chain(my_stories()).collect()`.
pub fn stories_for(site: StorySite) -> Stories {
    landing_page_stories::for_site(site)
        .into_iter()
        .chain(version_bar_stories::for_site(site))
        .chain(hero_stories::for_site(site))
        .chain(section_stories::for_site(site))
        .chain(prose_stories::for_site(site))
        .chain(code_block_stories::for_site(site))
        .chain(code_tabs_stories::for_site(site))
        .chain(button_link_stories::for_site(site))
        .chain(card_stories::for_site(site))
        .chain(card_grid_stories::for_site(site))
        .chain(pill_stories::for_site(site))
        .chain(icon_stories::for_site(site))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_support::{ONE_LOOK, styles_of, stylesheets};

    #[test]
    fn the_page_story_is_styled_by_the_site_s_theme_alone() {
        let dom = leptotes::dom(|| {
            sample_page(StorySite {
                theme: ONE_LOOK,
                ..StorySite::default()
            })
        });
        assert_eq!(stylesheets(&dom), [styles_of(&ONE_LOOK)], "{dom}");
    }

    #[test]
    fn every_control_redraws_its_story() {
        assert_eq!(stories().sweep_controls(), []);
    }
}
