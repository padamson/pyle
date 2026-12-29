//! What every component's stories share, and the two galleries they are
//! gathered into: pyle's own, and a site's. Compiled only under the
//! `stories` feature.

use leptos::prelude::*;
use pyle_core::{Manifest, Prefix, Snapshot, Version};
use theoria::Stories;

use super::{
    Brand, Code, CodeBlock, DEFAULT_DEV_NOTICE, Hero, HeroTagline, LandingPage, Prose, Section,
    brand_stories, button_link_stories, callout_stories, card_grid_stories, card_stories,
    code_block_stories, code_tabs_stories, feature_card_stories, figure_stories, footer_stories,
    hero_stories, icon_stories, install_stories, landing_page_stories, pill_stories, prose_stories,
    roadmap_stories, section_stories, step_panel_stories, version_bar_stories,
};
use crate::{Palette, PyleStyles, Theme};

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
    /// The site's brand, which the brand's stories draw and the hero opens
    /// with.
    pub brand: Brand,
}

impl Default for StorySite {
    fn default() -> Self {
        Self {
            prefix: "/my-site",
            dev_notice: DEFAULT_DEV_NOTICE,
            theme: Theme::default(),
            brand: brand_stories::SAMPLE,
        }
    }
}

impl StorySite {
    /// The site pyle's own gallery shows where a story draws a brand: the
    /// default's, under pyle's brand. [`Default`] keeps the sample brand,
    /// so a site that has given none is not shown pyle's.
    pub(crate) fn of_pyle() -> Self {
        Self {
            brand: crate::PYLE,
            ..Self::default()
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

/// Each palette `theme` gives, named for the system setting that shows it:
/// light, then dark, for a theme with a dark palette, or its one palette
/// unnamed.
pub(crate) fn palettes(theme: Theme) -> Vec<(Option<&'static str>, Palette)> {
    match theme.dark {
        Some(dark) => vec![(Some("Light"), theme.palette), (Some("Dark"), dark)],
        None => vec![(None, theme.palette)],
    }
}

/// pyle's styles under `theme`, then what `draw` draws once in each of the
/// theme's palettes, side by side, each on its own page color and under
/// its name: the frame for a story that compares light with dark.
pub fn in_each_palette<V: IntoView>(theme: Theme, draw: impl Fn() -> V) -> impl IntoView {
    let boxes = palettes(theme)
        .into_iter()
        .map(|(name, palette)| {
            let style = format!(
                "{}box-sizing: border-box; flex: 1 1 20rem; padding: 1.5rem; \
                 background: var(--pyle-page); color: var(--pyle-text)",
                crate::theme::colors(&palette)
            );
            view! {
                <div style=style>
                    {name.map(|name| view! {
                        <p style="margin: 0 0 1rem; color: var(--pyle-text-muted); font-size: 0.875rem">
                            {name}
                        </p>
                    })}
                    // Erased, since a story's whole view as a type here is deeper
                    // than rustc follows with every Leptos runtime on.
                    {draw().into_any()}
                </div>
            }
        })
        .collect_view();
    framed(
        theme,
        view! { <div style="display: flex; flex-wrap: wrap">{boxes}</div> },
    )
}

/// A whole page as `site` shows it, under the site's theme: the page story.
pub(crate) fn sample_page(site: StorySite) -> impl IntoView {
    view! {
        <PyleStyles theme=site.theme />
        {sample_sections(site)}
    }
}

/// pyle's sections in the order `site` would give them, with no
/// stylesheet of their own: what [`sample_page`] and the theme playground
/// draw. A section added to pyle joins it here.
///
/// The page is an older release, the state in which the bar draws with the
/// most of the theme, with its navigation stubbed as
/// [`version_bar_stories`] has it. The hero opens with the site's brand,
/// and the roadmap, as a release's does, shows main's and says so.
pub(crate) fn sample_sections(site: StorySite) -> impl IntoView {
    let StorySite {
        prefix,
        dev_notice,
        brand,
        ..
    } = site;
    let older = Version::new(0, 14, 0);
    let newest = Version::new(0, 15, 0);
    let bar = version_bar_stories::stubbed_bar(
        Snapshot::Release(older),
        Prefix::new(prefix),
        Some(Manifest::new([older, newest])),
        dev_notice.to_string(),
    );
    view! {
        <LandingPage current=Snapshot::Release(older)>
            {bar}
            <Hero title="What it does, in a few words" brand badges=hero_stories::SAMPLE_BADGES>
                <HeroTagline slot>"How the project does it, in a line or two."</HeroTagline>
                {button_link_stories::sample_buttons()}
            </Hero>
            <Section id="install" title="Install">
                <Prose>
                    "Add " <code>"project-name"</code> " to your dependencies, as the "
                    <a href="#readme">"README"</a> " shows."
                </Prose>
                {install_stories::sample()}
                <CodeBlock
                    code=Code::html(code_block_stories::sample_html())
                    caption="src/main.rs"
                />
            </Section>
            <Section id="features" title="What you get">
                {card_grid_stories::features()}
            </Section>
            <Section id="how-it-works" title="How it works" narrow=true>
                {figure_stories::sample_figure()}
            </Section>
            {step_panel_stories::sample_walkthrough()}
            {callout_stories::sample_callout()}
            {roadmap_stories::sample_board(true)}
            {footer_stories::sample_footer()}
        </LandingPage>
    }
    // Erased, as the bar's own stories are, for rustc's query depth limit.
    .into_any()
}

/// Every component's stories, for pyle's own theoria gallery.
pub fn stories() -> Stories {
    landing_page_stories::for_site(StorySite::of_pyle())
        .into_iter()
        .chain(version_bar_stories::stories())
        .chain(hero_stories::stories())
        .chain(section_stories::stories())
        .chain(prose_stories::stories())
        .chain(code_block_stories::stories())
        .chain(code_tabs_stories::stories())
        .chain(install_stories::stories())
        .chain(button_link_stories::stories())
        .chain(card_stories::stories())
        .chain(feature_card_stories::stories())
        .chain(card_grid_stories::stories())
        .chain(pill_stories::stories())
        .chain(figure_stories::stories())
        .chain(step_panel_stories::stories())
        .chain(callout_stories::stories())
        .chain(roadmap_stories::stories())
        .chain(footer_stories::stories())
        .chain(icon_stories::stories())
        .chain(brand_stories::stories())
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
/// #     "Install/",
/// #     "Button link/",
/// #     "Card/",
/// #     "Feature card/",
/// #     "Card grid/",
/// #     "Pill/",
/// #     "Figure/",
/// #     "Step panel/",
/// #     "Callout/",
/// #     "Roadmap/",
/// #     "Footer/",
/// #     "Icon/",
/// #     "Brand/",
/// # ];
/// # let under = groups.map(|group| names.iter().filter(|name| name.starts_with(group)).count());
/// # assert_eq!(
/// #     (under, names.len()),
/// #     ([1, 5, 3, 2, 2, 2, 2, 7, 1, 2, 2, 3, 1, 2, 1, 2, 2, 3, 1, 4], 48),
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
        .chain(install_stories::for_site(site))
        .chain(button_link_stories::for_site(site))
        .chain(card_stories::for_site(site))
        .chain(feature_card_stories::for_site(site))
        .chain(card_grid_stories::for_site(site))
        .chain(pill_stories::for_site(site))
        .chain(figure_stories::for_site(site))
        .chain(step_panel_stories::for_site(site))
        .chain(callout_stories::for_site(site))
        .chain(roadmap_stories::for_site(site))
        .chain(footer_stories::for_site(site))
        .chain(icon_stories::for_site(site))
        .chain(brand_stories::for_site(site))
        .collect()
}

/// The playgrounds a new site's theme and brand are designed in, for its own
/// theoria gallery: "Theme/Playground" and "Brand/Shape the lockup". They
/// start on pyle's, and Copy gives the site's `Theme` and `Brand`. A site
/// takes them out of its gallery once it has both.
///
/// ```
/// let names: Vec<_> = pyle::playgrounds().iter().map(|story| story.name()).collect();
/// assert_eq!(names, ["Theme/Playground", "Brand/Shape the lockup"]);
/// ```
pub fn playgrounds() -> Vec<theoria::Story> {
    let mut playgrounds = crate::theme::stories::stories();
    playgrounds.push(brand_stories::playground());
    playgrounds
}

#[cfg(test)]
mod tests {
    use super::*;
    use leptotes::Dom;

    use crate::components::test_support::{ONE_LOOK, PLAIN, declarations, styles_of, stylesheets};
    use crate::theme::colors;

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
    fn the_page_story_installs_the_release_it_shows() {
        let dom = leptotes::dom(|| sample_page(StorySite::default()));
        assert_eq!(
            dom.find("#install figure:first-of-type pre").text_content(),
            "[dependencies]\nproject-name = \"0.14.0\"",
            "{dom}"
        );
    }

    #[test]
    fn a_theme_with_a_dark_palette_is_drawn_light_then_dark() {
        let theme = Theme {
            dark: Some(DARK),
            ..ONE_LOOK
        };
        assert_eq!(
            palettes(theme),
            [(Some("Light"), PLAIN), (Some("Dark"), DARK)]
        );
    }

    #[test]
    fn a_theme_with_one_look_is_drawn_once_unnamed() {
        assert_eq!(palettes(ONE_LOOK), [(None, PLAIN)]);
    }

    /// A palette unlike [`PLAIN`] in its page color.
    const DARK: Palette = Palette {
        page: "dark-p",
        ..PLAIN
    };

    /// A box per palette of a theme with a dark one, each holding what is
    /// drawn in it.
    fn boxes() -> Dom {
        leptotes::dom(|| {
            let theme = Theme {
                dark: Some(DARK),
                ..ONE_LOOK
            };
            in_each_palette(theme, || view! { <i>"drawn"</i> })
        })
    }

    /// The boxes in `dom`: whatever holds what is drawn.
    fn each_box(dom: &Dom) -> Vec<leptotes::Element<'_>> {
        dom.find_all("div:has(> i)")
    }

    #[test]
    fn each_palette_s_box_is_named_for_it() {
        let dom = boxes();
        let names: Vec<String> = each_box(&dom)
            .into_iter()
            .map(|drawn| drawn.find("p").text())
            .collect();
        assert_eq!(names, ["Light", "Dark"], "{dom}");
    }

    #[test]
    fn each_palette_s_box_sets_the_palette_s_colors() {
        let dom = boxes();
        let unset: Vec<Vec<String>> = each_box(&dom)
            .into_iter()
            .zip([PLAIN, DARK])
            .map(|(drawn, palette)| {
                let set = declarations(drawn.attr("style"));
                let colors = colors(&palette);
                declarations(Some(&colors))
                    .into_iter()
                    .filter(|declaration| !set.contains(declaration))
                    .map(str::to_string)
                    .collect()
            })
            .collect();
        assert_eq!(unset, [Vec::<String>::new(), Vec::new()], "{dom}");
    }

    #[test]
    fn every_control_redraws_its_story() {
        assert_eq!(stories().sweep_controls(), []);
    }
}
