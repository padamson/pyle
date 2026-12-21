//! A block of code in a box, with an optional caption above it.

use leptos::prelude::*;

use super::landing_page::current_snapshot;
use super::{InstallLine, classes};
use crate::Snapshot;

/// The code block's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("code_block.css");

/// The code a [`CodeBlock`] or a tab of [`crate::CodeTabs`] shows: plain
/// text, or HTML a site's build has already highlighted. A string is plain
/// text ([`Code::text`], `"cargo doc".into()`, or the string itself where a
/// prop takes `Code`), so a site says [`Code::html`] to have its markup
/// built. More kinds may come, so a `match` on a `Code` needs an arm for
/// the rest.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Code {
    /// Plain text, drawn as written in the theme's `text`: a `<` or an `&`
    /// in it is a character, not markup.
    Text(String),
    /// Highlighted HTML: token `<span>`s that carry their own colors and
    /// the text between them, with no `<pre>` around them. It goes into
    /// the page as written, so it is markup the site's own build made,
    /// never a visitor's text.
    Html(String),
    /// A package's install line, for the page's build, and the example
    /// after it: an [`InstallLine`].
    Install(InstallLine),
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
            code => {
                let html = code.markup(current_snapshot().unwrap_or(Snapshot::Dev));
                view! {
                    <pre class=class role=role aria-label=panel_of tabindex="0" inner_html=html></pre>
                }
                .into_any()
            }
        }
    }

    /// The code as HTML on a page that is `current`: text escaped,
    /// highlighting as it is, and an install line drawn for the build.
    pub(super) fn markup(&self, current: Snapshot) -> String {
        match self {
            Self::Text(text) => escaped(text),
            Self::Html(html) => html.clone(),
            Self::Install(line) => line.html(current),
        }
    }
}

impl From<&str> for Code {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<InstallLine> for Code {
    fn from(line: InstallLine) -> Self {
        Self::Install(line)
    }
}

impl From<String> for Code {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

/// `text` with the characters HTML would read as markup escaped.
pub(super) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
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
    code_figure(&caption, &class, code.boxed(None))
}

/// A code block's frame around `body`, a box or a row of tabs: the
/// `caption` over it, none when empty, and the site's `class` after pyle's
/// own.
pub(super) fn code_figure(caption: &str, class: &str, body: AnyView) -> AnyView {
    let caption = (!caption.is_empty()).then(|| {
        let caption = caption.to_string();
        view! { <figcaption class="pyle-code-caption">{caption}</figcaption> }
    });
    view! { <figure class=classes("pyle-code-block", class)>{caption} {body}</figure> }.into_any()
}

#[cfg(test)]
#[path = "code_block.tests.rs"]
mod tests;
