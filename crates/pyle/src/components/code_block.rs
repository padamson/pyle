//! A block of code in a box, with an optional caption above it.

use leptos::prelude::*;

use super::classes;

/// The code block's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("code_block.css");

/// The code a [`CodeBlock`] or a tab of [`crate::CodeTabs`] shows: plain
/// text, or HTML a site's build has already highlighted. A string is plain
/// text ([`Code::text`], `"cargo doc".into()`, or the string itself where a
/// prop takes `Code`), so a site says [`Code::html`] to have its markup
/// built.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(test, feature = "stories"),
    derive(theoria::StoryArg),
    story_arg(seed = Code::text("fn main() {}"))
)]
pub enum Code {
    /// Plain text, drawn as written in the theme's `text`: a `<` or an `&`
    /// in it is a character, not markup.
    Text(#[cfg_attr(any(test, feature = "stories"), story_arg(lines))] String),
    /// Highlighted HTML: token `<span>`s that carry their own colors and
    /// the text between them, with no `<pre>` around them. It goes into
    /// the page as written, so it is markup the site's own build made,
    /// never a visitor's text.
    Html(#[cfg_attr(any(test, feature = "stories"), story_arg(lines))] String),
}

impl Code {
    /// Plain text, as [`Code::Text`] takes it: what a string gives, named
    /// beside [`Code::html`].
    ///
    /// ```
    /// use pyle::Code;
    ///
    /// assert_eq!(Code::text("a < b"), Code::Text("a < b".to_string()));
    /// ```
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    /// Highlighted HTML, as [`Code::Html`] takes it.
    pub fn html(html: impl Into<String>) -> Self {
        Self::Html(html.into())
    }

    /// The box this code is drawn in. `panel_of` is the label of the tab
    /// whose panel the box is, or `None` for a block's own box.
    pub(super) fn boxed(self, panel_of: Option<&'static str>) -> AnyView {
        let (class, role) = match panel_of {
            Some(_) => ("pyle-code pyle-code-panel", Some("tabpanel")),
            None => ("pyle-code", None),
        };
        match self {
            Self::Text(text) => view! {
                <pre class=class role=role aria-label=panel_of tabindex="0">
                    {text}
                </pre>
            }
            .into_any(),
            Self::Html(html) => view! {
                <pre class=class role=role aria-label=panel_of tabindex="0" inner_html=html></pre>
            }
            .into_any(),
        }
    }
}

impl From<&str> for Code {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for Code {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// A code block: lines of code set apart from the words around them, in a
/// box on the theme's `code` color and a monospace font. A line too long
/// for the box scrolls inside it. A caption is a short label above the box
/// that says what the code is, such as the file it goes in.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Code, CodeBlock};
///
/// # const INSTALL_TOML: &str = "";
/// # let _ = || {
/// view! {
///     <CodeBlock code="cargo add cqa-grader" />
///     <CodeBlock code=Code::html(INSTALL_TOML) caption="Cargo.toml" />
/// }
/// # };
/// ```
#[component]
pub fn CodeBlock(
    /// The code: plain text ([`Code::text`], or a string), or
    /// [`Code::html`].
    #[prop(into)]
    code: Code,
    /// The caption above the box. Unset or empty, the block has none.
    #[prop(optional, into)]
    caption: String,
    /// Classes for the block, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let caption = (!caption.is_empty())
        .then(|| view! { <figcaption class="pyle-code-caption">{caption}</figcaption> });
    view! {
        <figure class=classes("pyle-code-block", &class)>{caption} {code.boxed(None)}</figure>
    }
}

#[cfg(test)]
#[path = "code_block.tests.rs"]
mod tests;
