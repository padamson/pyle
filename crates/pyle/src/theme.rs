//! A site's look, as the CSS variables pyle's rules are written against,
//! and the one stylesheet that carries the variables and the rules.

use leptos::prelude::*;

use crate::components;

#[cfg(any(test, feature = "stories"))]
#[path = "theme.stories.rs"]
pub(crate) mod stories;

/// A palette: the named colors a pyle component draws with. Each is any CSS
/// color, written into the stylesheet as given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(test, feature = "stories"),
    derive(theoria::StoryArg),
    story_arg(color, seed = DARK)
)]
pub struct Palette {
    /// Behind the whole page.
    pub page: &'static str,
    /// A surface: the background a bar, a panel, or a figure sits on, set
    /// off from the page's.
    pub surface: &'static str,
    /// Behind a control that sits on a surface.
    pub surface_strong: &'static str,
    /// Lines around and between things.
    pub border: &'static str,
    /// Text: the hero's title, the bar's words, plain code in a block, an
    /// outlined [`crate::ButtonLink`]'s words, and a link in prose or in the
    /// footer's row, or a tab, under the pointer.
    pub text: &'static str,
    /// Text set back from a heading: a label, a tagline, a paragraph of
    /// [`crate::Prose`], a tab that is not the one shown, a link in the
    /// footer's row, a figure's caption, the scroll bar of a code block,
    /// and, faded, a note.
    pub text_muted: &'static str,
    /// The accent: the one color used for emphasis, such as a notice and
    /// its link, the hero's links, a section's heading, code in prose, a
    /// code block's caption, the tab or the step shown, a
    /// [`crate::StepPanel`]'s Previous and Next, or a filled
    /// [`crate::ButtonLink`]. Faded, it is the border of a code block and
    /// of an outlined button, which turns the full accent under the
    /// pointer, the border and the tint of a [`crate::Callout`], and the
    /// tint behind the step shown.
    pub accent: &'static str,
    /// The accent under the pointer, on the hero's links, the notice's, a
    /// [`crate::StepPanel`]'s Previous and Next, and a filled button.
    pub accent_hover: &'static str,
    /// Text on the accent: the words of a filled [`crate::ButtonLink`].
    /// They sit on `accent_hover` under the pointer, so it is a color that
    /// reads on both.
    pub on_accent: &'static str,
    /// A link in [`crate::Prose`] or a [`crate::Receipt`]. Under the pointer it turns `text`.
    pub link: &'static str,
    /// Behind a block of code: a [`crate::CodeBlock`]'s box and the panel
    /// of [`crate::CodeTabs`]. Plain code is drawn on it in `text`, and
    /// highlighted code in `syntax` as well, so it is a color both read on.
    pub code: &'static str,
    /// A roadmap item that is planned: its status's words, border, and
    /// tint, in [`crate::Roadmap`]'s Now column.
    pub planned: &'static str,
    /// A roadmap item in progress, as `planned` is drawn.
    pub in_progress: &'static str,
    /// A roadmap item that is done, as `planned` is drawn, and the bar that
    /// counts the Now column's done items.
    pub done: &'static str,
    /// The colors of highlighted code's tokens.
    pub syntax: Syntax,
}

/// The colors of highlighted code's tokens. Highlighted code is code a
/// site's build highlights with `pyle-highlight`, and a token is one piece
/// of it that takes a color of its own: a keyword, a string, a comment, a
/// constant, or a function's or a type's name, each wrapped in a class of
/// its kind. The rest (a variable, a sign, a bracket) is drawn in the
/// palette's `text`. Each is any CSS color, written into the stylesheet as
/// given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(test, feature = "stories"),
    derive(theoria::StoryArg),
    story_arg(color)
)]
pub struct Syntax {
    /// A keyword: `pyle-highlight`'s `Token::Keyword` says what counts as
    /// one, and so on for each field.
    pub keyword: &'static str,
    /// A string.
    pub string: &'static str,
    /// A comment.
    pub comment: &'static str,
    /// A constant.
    pub constant: &'static str,
    /// A function's name.
    pub function: &'static str,
    /// A type's name.
    pub type_name: &'static str,
}

impl Syntax {
    /// Each kind of token's color, in the order of [`TOKENS`].
    fn colors(&self) -> [&'static str; 6] {
        [
            self.keyword,
            self.string,
            self.comment,
            self.constant,
            self.function,
            self.type_name,
        ]
    }
}

/// The kinds of token, as `pyle-highlight` names them: a token of a kind
/// carries the class `pyle-token-<kind>` and is drawn in the color
/// `--pyle-syntax-<kind>`.
const TOKENS: [&str; 6] = [
    "keyword",
    "string",
    "comment",
    "constant",
    "function",
    "type-name",
];

/// A theme: a site's whole look, as its palettes, corner radius, and font.
/// `<PyleStyles theme=.../>` writes it to `:root` as
/// `--pyle-*` variables, so a site can also set any one of them in its own
/// CSS, outside any layer or in a layer it ranks above `pyle`. A
/// declaration in a layer ranked below `pyle` (a `base` layer, Tailwind's
/// `theme`) loses to the one written here.
///
/// It holds what the components read today. A field arrives with the first
/// component that needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "stories"), derive(theoria::StoryArg))]
pub struct Theme {
    /// The palette, or the one when the system asks for light if `dark` is
    /// set.
    pub palette: Palette,
    /// The palette when the visitor's system asks for dark, or `None` for
    /// a site that looks the same either way.
    pub dark: Option<Palette>,
    /// How round a control's corners are, as a CSS length. A box, such as
    /// a code block's, has corners twice as round.
    #[cfg_attr(
        any(test, feature = "stories"),
        story_arg(length(min = 0, max = 2, step = 0.125, unit = "rem"))
    )]
    pub radius: &'static str,
    /// The font stack, as CSS `font-family` takes it.
    pub font: &'static str,
}

impl Default for Theme {
    /// A plain look, light or dark with the visitor's system, for a site
    /// that has not chosen one.
    fn default() -> Self {
        DEFAULT
    }
}

/// The default theme's dark palette, GitHub's dark colors, its code's
/// among them.
pub(crate) const DARK: Palette = Palette {
    page: "#0d1117",
    surface: "#161b22",
    surface_strong: "#0d1117",
    border: "#30363d",
    text: "#e6edf3",
    text_muted: "#9198a1",
    accent: "#d29922",
    accent_hover: "#e6edf3",
    on_accent: "#0d1117",
    link: "#4493f8",
    code: "#151b23",
    planned: "#9198a1",
    in_progress: "#d29922",
    done: "#3fb950",
    syntax: Syntax {
        keyword: "#ff7b72",
        string: "#a5d6ff",
        comment: "#9198a1",
        constant: "#79c0ff",
        function: "#d2a8ff",
        type_name: "#ffa657",
    },
};

/// [`Theme::default`] as a constant, for the theme playground's start.
pub(crate) const DEFAULT: Theme = Theme {
    palette: Palette {
        page: "#ffffff",
        surface: "#f6f7f8",
        surface_strong: "#ffffff",
        border: "#d0d4d9",
        text: "#1f2328",
        text_muted: "#59636e",
        accent: "#9a6700",
        accent_hover: "#1f2328",
        on_accent: "#ffffff",
        link: "#0969da",
        code: "#f6f8fa",
        planned: "#59636e",
        in_progress: "#9a6700",
        done: "#1a7f37",
        syntax: Syntax {
            keyword: "#cf222e",
            string: "#0a3069",
            comment: "#59636e",
            constant: "#0550ae",
            function: "#6639ba",
            type_name: "#953800",
        },
    },
    dark: Some(DARK),
    radius: "0.25rem",
    font: "ui-sans-serif, system-ui, sans-serif",
};

/// The palette's colors as `--pyle-*` declarations, one to a line.
pub(crate) fn colors(palette: &Palette) -> String {
    [
        ("page", palette.page),
        ("surface", palette.surface),
        ("surface-strong", palette.surface_strong),
        ("border", palette.border),
        ("text", palette.text),
        ("text-muted", palette.text_muted),
        ("accent", palette.accent),
        ("accent-hover", palette.accent_hover),
        ("on-accent", palette.on_accent),
        ("link", palette.link),
        ("code", palette.code),
        ("planned", palette.planned),
        ("in-progress", palette.in_progress),
        ("done", palette.done),
    ]
    .map(|(name, value)| format!("  --pyle-{name}: {value};\n"))
    .concat()
        + &TOKENS
            .iter()
            .zip(palette.syntax.colors())
            .map(|(kind, value)| format!("  --pyle-syntax-{kind}: {value};\n"))
            .collect::<String>()
}

/// The rule that colors each kind of token.
fn token_rules() -> String {
    TOKENS
        .map(|kind| format!(".pyle-token-{kind} {{\n  color: var(--pyle-syntax-{kind});\n}}\n"))
        .concat()
}

/// pyle's whole stylesheet for `theme`: the theme's variables on `:root`,
/// then every component's rules, all inside the cascade layer `pyle`. A site
/// ranks that layer below its own utilities, so a class the site puts on a
/// pyle component wins.
pub fn stylesheet(theme: &Theme) -> String {
    let mut css = format!("@layer pyle {{\n:root {{\n{}", colors(&theme.palette));
    css += &format!("  --pyle-radius: {};\n", theme.radius);
    css += &format!("  --pyle-font: {};\n}}\n", theme.font);
    if let Some(dark) = &theme.dark {
        css += &format!(
            "@media (prefers-color-scheme: dark) {{\n:root {{\n{}}}\n}}\n",
            colors(dark)
        );
        // On a page pyle draws, what the browser draws itself (scrollbars,
        // a menu's list) goes dark with the palette. A site that mounts a
        // component on its own page keeps the scheme it has.
        css += ":root:has(.pyle-page) {\n  color-scheme: light dark;\n}\n";
    }
    for rules in components::CSS {
        css += rules;
    }
    css + &token_rules() + "}\n"
}

/// Puts pyle's stylesheet in the page. Mount it once, above the first pyle
/// component.
///
/// The rules arrive with the first render, so a client-rendered site shows
/// no unstyled frame. They sit in `@layer pyle`, and a layer declared later
/// outranks one declared earlier, so the site's own stylesheet has to name
/// the order before this component runs (the README shows the line).
#[component]
pub fn PyleStyles(
    /// The site's look; the default is a plain one. A `Theme` or a signal
    /// of one: when the signal changes, the stylesheet is written again and
    /// nothing else on the page is redrawn.
    #[prop(optional, into)]
    theme: Signal<Theme>,
) -> impl IntoView {
    view! { <style id="pyle-styles" inner_html=move || stylesheet(&theme.get())></style> }
}

#[cfg(test)]
mod tests {
    use pyle_highlight::Token;

    use super::*;
    use crate::components::test_support::{ONE_LOOK, PLAIN, styles_of, stylesheets};

    /// The text between the first `{` and the last `}`: what the outermost
    /// block holds.
    fn body(css: &str) -> &str {
        let open = css.find('{').expect("a block");
        let close = css.rfind('}').expect("a closed block");
        &css[open + 1..close]
    }

    /// How deep in blocks the stylesheet is after each character of it.
    fn depths(css: &str) -> Vec<i32> {
        css.chars()
            .scan(0, |depth, c| {
                *depth += match c {
                    '{' => 1,
                    '}' => -1,
                    _ => 0,
                };
                Some(*depth)
            })
            .collect()
    }

    #[test]
    fn the_stylesheet_is_one_block_in_the_pyle_layer() {
        let css = stylesheet(&Theme::default());
        let depths = depths(css.trim_end());
        let closes_early = depths[..depths.len() - 1]
            .iter()
            .skip_while(|d| **d == 0)
            .any(|d| *d == 0);
        assert!(
            css.starts_with("@layer pyle {") && depths.last() == Some(&0) && !closes_early,
            "a rule outside the layer would outrank a site's utilities:\n{css}"
        );
    }

    #[test]
    fn no_rule_is_important() {
        // `!important` reverses layer order, so one would beat the site.
        let css = stylesheet(&Theme::default());
        assert_eq!(css.matches("!important").count(), 0, "{css}");
    }

    // The component rules are `include_str!`ed, so a checkout that turns
    // their line endings into CRLF (Git on Windows, by default) changes the
    // stylesheet; `.gitattributes` keeps `*.css` at LF.
    #[test]
    fn the_stylesheet_has_no_carriage_returns() {
        let css = stylesheet(&Theme::default());
        assert_eq!(css.matches('\r').count(), 0, "{css:?}");
    }

    /// What each block of `css` is opened by: every selector, with a list of
    /// them split, and every at-rule.
    fn openers(css: &str) -> Vec<&str> {
        let mut pieces: Vec<&str> = css.split('{').collect();
        pieces.pop(); // What follows the last `{` opens nothing.
        pieces
            .into_iter()
            .filter_map(|before| before.rsplit(['}', ';']).next())
            .flat_map(|opener| opener.split(','))
            .map(str::trim)
            .collect()
    }

    #[test]
    fn a_list_of_selectors_is_read_as_each_of_them() {
        assert_eq!(
            openers(".a,\nselect { color: red; }\n@media print {\n.b { top: 0; }\n}"),
            [".a", "select", "@media print", ".b"]
        );
    }

    // pyle styles its own elements and no others. The exceptions are the
    // root and the body that hold a `LandingPage`, whose page pyle draws,
    // and the margins of the parts a site puts in a `Section` or a
    // `Footer`, which each spaces (`.pyle-section-inner > *`, say). A pyle class in `:where()`
    // is one whose rule gives way to any other.
    #[test]
    fn every_rule_is_a_pyle_class_or_the_root() {
        let css = stylesheet(&Theme::default());
        let strangers: Vec<&str> = openers(body(&css))
            .into_iter()
            .filter(|selector| {
                !(selector.starts_with(".pyle-")
                    || selector.starts_with(":where(.pyle-")
                    || *selector == ":root"
                    || *selector == ":root:has(.pyle-page)"
                    || *selector == "body:has(.pyle-page)"
                    || selector.starts_with("@media")
                    || selector.starts_with("@container"))
            })
            .collect();
        assert_eq!(strangers, Vec::<&str>::new(), "{css}");
    }

    #[test]
    fn every_variable_a_rule_reads_is_one_the_theme_sets() {
        let css = stylesheet(&ONE_LOOK);
        let unset: Vec<&str> = css
            .split("var(")
            .skip(1)
            .filter_map(|rest| rest.split(')').next())
            .filter(|name| !css.contains(&format!("  {name}: ")))
            .collect();
        assert_eq!(unset, Vec::<&str>::new(), "{css}");
    }

    #[test]
    fn the_theme_s_colors_are_root_variables() {
        assert_eq!(
            colors(&PLAIN),
            "  --pyle-page: p;\n  --pyle-surface: s;\n  --pyle-surface-strong: ss;\n  \
             --pyle-border: b;\n  \
             --pyle-text: t;\n  --pyle-text-muted: tm;\n  --pyle-accent: a;\n  \
             --pyle-accent-hover: ah;\n  --pyle-on-accent: oa;\n  --pyle-link: l;\n  \
             --pyle-code: c;\n  --pyle-planned: pl;\n  --pyle-in-progress: ip;\n  \
             --pyle-done: d;\n  --pyle-syntax-keyword: sk;\n  --pyle-syntax-string: ss;\n  \
             --pyle-syntax-comment: sc;\n  --pyle-syntax-constant: sn;\n  \
             --pyle-syntax-function: sf;\n  --pyle-syntax-type-name: st;\n"
        );
    }

    #[test]
    fn each_kind_of_token_is_drawn_in_its_syntax_color() {
        let css = stylesheet(&Theme::default());
        let unpainted: Vec<Token> = Token::ALL
            .into_iter()
            .filter(|token| {
                let rule = format!(
                    ".{} {{\n  color: var(--pyle-syntax-{});\n}}",
                    token.class(),
                    token.name()
                );
                !css.contains(&rule)
            })
            .collect();
        assert_eq!(unpainted, [], "{css}");
    }

    #[test]
    fn the_radius_and_font_are_root_variables() {
        let css = stylesheet(&ONE_LOOK);
        assert!(
            css.contains("  --pyle-radius: 2px;\n  --pyle-font: serif;\n}\n"),
            "{css}"
        );
    }

    // Neither the system's query nor a scheme for the browser's own parts.
    #[test]
    fn a_theme_with_one_look_asks_nothing_of_the_system() {
        let css = stylesheet(&ONE_LOOK);
        assert_eq!(css.matches("color-scheme").count(), 0, "{css}");
    }

    // Scoped to a page pyle draws: on the bare root it would turn a site's
    // own page dark under a component it mounts. The browser test
    // `the_browser_s_own_parts_follow_the_system_on_a_page_with_a_dark_palette`
    // sees it applied.
    #[test]
    fn a_theme_with_a_dark_palette_lets_the_browser_s_parts_follow_the_system() {
        let css = stylesheet(&Theme {
            dark: Some(PLAIN),
            ..ONE_LOOK
        });
        assert_eq!(
            css.matches(":root:has(.pyle-page) {\n  color-scheme: light dark;\n}\n")
                .count(),
            1,
            "{css}"
        );
    }

    // Same selector, same layer: the later block wins, so the dark one has
    // to follow the light one. The browser test
    // `a_visitor_who_asks_for_dark_gets_the_dark_palette` sees it applied.
    #[test]
    fn the_dark_palette_is_set_after_the_light_one_under_the_system_s_query() {
        let dark = Palette {
            surface: "dark-s",
            ..PLAIN
        };
        let css = stylesheet(&Theme {
            dark: Some(dark),
            ..ONE_LOOK
        });
        let light = css.find("  --pyle-surface: s;\n");
        let dark =
            css.find("@media (prefers-color-scheme: dark) {\n:root {\n  --pyle-page: p;\n  --pyle-surface: dark-s;\n");
        assert!(light.is_some() && light < dark, "{css}");
    }

    // Set after the view is built and before it is drawn: a stylesheet
    // written once, when the view is built, would hold the default.
    #[test]
    fn the_stylesheet_is_read_from_the_theme_signal_when_drawn() {
        let dom = leptotes::dom(|| {
            let theme = RwSignal::new(Theme::default());
            let view = view! { <PyleStyles theme /> };
            theme.set(ONE_LOOK);
            view
        });
        assert_eq!(stylesheets(&dom), [styles_of(&ONE_LOOK)], "{dom}");
    }

    #[test]
    fn the_styles_component_with_no_theme_carries_the_default_stylesheet() {
        let dom = leptotes::dom(|| view! { <PyleStyles /> });
        assert_eq!(stylesheets(&dom), [styles_of(&Theme::default())], "{dom}");
    }

    #[test]
    fn the_styles_component_carries_the_theme_s_stylesheet() {
        let dom = leptotes::dom(|| view! { <PyleStyles theme=ONE_LOOK /> });
        assert_eq!(stylesheets(&dom), [styles_of(&ONE_LOOK)], "{dom}");
    }
}
