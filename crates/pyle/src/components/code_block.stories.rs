//! theoria stories for the code block. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, StoryArg, story};

use super::gallery_stories::{StorySite, framed, in_a_column};
use super::{Code, CodeBlock};

/// Where a story's highlighted code comes from, for the description of
/// each story that shows some.
pub(crate) const HIGHLIGHTED: &str = "A site's build highlights its code with \
     `pyle-highlight` and hands the HTML over through `Code::html`, and each token \
     takes its color from the theme's `syntax`. The gallery runs that same step here, \
     in the browser; a site's page never does.";

/// A dependency line as plain text.
pub(crate) const SAMPLE_TEXT: &str = "[dependencies]\nproject-name = \"0.1\"";

/// A few lines of Rust with a token of every kind in them. The browser test
/// in `crates/pyle-e2e/tests/gallery.rs` holds a copy.
const SAMPLE_RUST: &str = "// The page, mounted on the body.\nstruct Page;\n\n\
     fn main() {\n    let title = \"pyle\";\n    \
     leptos::mount::mount_to_body(move || title.len() + 1);\n}";

/// A line of Rust, as the playgrounds start.
pub(crate) const LINE_RUST: &str = "let name = \"pyle\";";

/// [`SAMPLE_RUST`] as a site's build would hand it over.
pub(crate) fn sample_html() -> String {
    pyle_highlight::highlight(SAMPLE_RUST, "rs")
}

/// The code block as `site` shows it: plain text, and highlighted HTML
/// under a caption.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Code block/Plain text", move || {
            framed(
                site.theme,
                in_a_column(view! { <CodeBlock code=SAMPLE_TEXT /> }),
            )
        }),
        Story::new("Code block/Highlighted, with a caption", move || {
            framed(
                site.theme,
                in_a_column(
                    view! { <CodeBlock code=Code::html(sample_html()) caption="src/main.rs" /> },
                ),
            )
        })
        .with_description(HIGHLIGHTED),
    ]
}

/// A playground's code as a site keeps it: a file in its `snippets/`
/// folder, or plain text written in place. The playground hands a
/// component what the site's build would, running `pyle-highlight` here in
/// the browser, and Copy gives what the site writes.
#[derive(Clone, Debug, StoryArg)]
#[story_arg(copy = as_a_site_writes_it)]
pub(crate) struct Snippet {
    /// The file in `snippets/` that holds the code, such as `main.rs`.
    /// Its extension picks the language the code is highlighted in.
    /// Empty, the code is plain text, handed over as written.
    file: String,
    /// The code.
    #[story_arg(lines)]
    code: String,
}

impl Snippet {
    /// `code` as plain text.
    pub(crate) fn text(code: &str) -> Self {
        Self::in_file("", code)
    }

    /// `code` in the file `snippets/<file>`.
    pub(crate) fn in_file(file: &str, code: &str) -> Self {
        Self {
            file: file.to_string(),
            code: code.to_string(),
        }
    }

    /// What the site's build hands a component: the code as written, or
    /// highlighted as `pyle_highlight::snippets` highlights its file.
    pub(crate) fn to_code(&self) -> Code {
        if self.file.is_empty() {
            Code::text(&self.code)
        } else {
            Code::html(pyle_highlight::highlight_file(&self.file, &self.code))
        }
    }
}

/// What a site writes for `snippet`: plain text in place, or the constant
/// `pyle_highlight::snippets` makes from its file. For a file it makes no
/// constant of, a comment that says why, which does not build if pasted.
pub(crate) fn as_a_site_writes_it(snippet: &Snippet) -> String {
    if snippet.file.is_empty() {
        return format!("Code::text({:?})", snippet.code);
    }
    match pyle_highlight::constant_name(&snippet.file) {
        Ok(constant) => format!("Code::html(snippets::{constant})"),
        Err(why) => format!("/* pyle_highlight::snippets makes no constant: {why} */"),
    }
}

/// One block, to try a caption and some code before they go into a site.
///
/// - `caption`: the label above the box. Empty, the block has none.
/// - `code`: the code the site hands the block, and the file in
///   `snippets/` that holds it. It starts as a line of Rust in `main.rs`,
///   its keyword and its string in the theme's syntax colors. Empty the
///   file, and the block draws the same code as written.
///
/// A site's build highlights its code with `pyle-highlight` and hands the
/// block the result; the gallery runs that step here, in the browser. Copy
/// gives what the site writes: `Code::text` with the code, or `Code::html`
/// with the constant its build makes from the file, or a comment saying why
/// the build makes none (a hidden file, say, or `404.html`). An edit draws
/// the block again.
#[story(
    name = "Code block/Playground",
    caption = "src/main.rs",
    code = Snippet::in_file("main.rs", LINE_RUST)
)]
fn playground(caption: Signal<String>, code: Signal<Snippet>) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        in_a_column(view! { <CodeBlock code=code.get().to_code() caption=caption.get() /> })
    })
}

/// pyle's own gallery: the code block under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use super::*;

    // A box of one line drops the newlines pasted into it, and code nearly
    // always has several.
    #[test]
    fn the_playground_s_code_is_a_box_of_several_lines() {
        let story = playground();
        assert_ne!(story.controls().arg("code").field("code").rows(), None);
    }

    #[test]
    fn a_caption_edited_in_the_playground_is_the_one_drawn() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("caption").set_text("main.rs");
            })
        });
        assert_eq!(dom.texts(".pyle-code-caption"), ["main.rs"], "{dom}");
    }

    // The theme playground draws it, to show every one of `syntax`'s colors.
    #[test]
    fn the_sample_holds_a_token_of_every_kind() {
        let html = sample_html();
        let missing: Vec<pyle_highlight::Token> = pyle_highlight::Token::ALL
            .into_iter()
            .filter(|token| !html.contains(&format!("class=\"{}\"", token.class())))
            .collect();
        assert_eq!(missing, []);
    }

    // The browser tests in crates/pyle-e2e hold what the gallery draws to
    // this file, so the markup they expect is built from the workspace's
    // lock, as the gallery's is. The file ends in a newline, as the
    // whitespace hooks keep every text file.
    #[test]
    fn the_browser_tests_expect_the_sample_as_a_site_s_build_hands_it_over() {
        let expected = include_str!("code_block.sample.html");
        let actual = format!("{}\n", sample_html());
        assert_eq!(
            expected, actual,
            "code_block.sample.html should read:\n{actual}"
        );
    }

    #[test]
    fn the_playground_starts_on_a_line_of_rust_highlighted() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            dom.texts("pre.pyle-code > span"),
            ["let", "\"pyle\""],
            "{dom}"
        );
    }

    // As Rust, `echo` would be no token at all.
    #[test]
    fn code_edited_in_the_playground_is_highlighted_for_its_file_s_extension() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                let code = c.arg("code");
                code.field("code").set_text("echo \"hi\"");
                code.field("file").set_text("install.sh");
            })
        });
        assert_eq!(
            dom.texts("pre.pyle-code > span"),
            ["echo", "\"hi\""],
            "{dom}"
        );
    }

    // Markup typed as plain text is characters, as a site's string is.
    #[test]
    fn code_with_no_file_in_the_playground_is_drawn_as_written_markup_and_all() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                let code = c.arg("code");
                code.field("code").set_text("<b>cargo</b> doc");
                code.field("file").set_text("");
            })
        });
        assert_eq!(
            (
                dom.count("pre.pyle-code *"),
                dom.find("pre.pyle-code").text_content()
            ),
            (0, "<b>cargo</b> doc".to_string()),
            "{dom}"
        );
    }

    // What Copy names is what a site's build declares, holding what the
    // playground drew. The newline at the code's end is one the build
    // takes off.
    #[test]
    fn a_file_copies_as_the_constant_a_site_s_build_makes_of_the_code_drawn() {
        let code = "echo \"hi\" # <x>\n";
        let files = ["main.rs", "install-dev.sh", "deploy.yml", "Cargo.toml"];
        let (copied, declared): (Vec<String>, Vec<String>) = files
            .into_iter()
            .map(|file| {
                let snippet = Snippet::in_file(file, code);
                let Code::Html(html) = snippet.to_code() else {
                    panic!("{file} is handed over as plain text");
                };
                let copy = as_a_site_writes_it(&snippet);
                let constant = copy
                    .strip_prefix("Code::html(snippets::")
                    .and_then(|rest| rest.strip_suffix(')'))
                    .unwrap_or_else(|| panic!("{file} copies as {copy}"));
                let dir = tempfile::tempdir().expect("a temporary folder");
                std::fs::write(dir.path().join(file), code).expect("write the snippet");
                let module = pyle_highlight::snippets(dir.path()).expect("the snippets folder");
                (format!("pub const {constant}: &str = {html:?};\n"), module)
            })
            .unzip();
        assert_eq!(copied, declared);
    }

    #[test]
    fn a_file_the_build_makes_no_constant_of_copies_as_why() {
        let snippet = Snippet::in_file("404.html", "<p>Not found</p>");
        assert_eq!(
            as_a_site_writes_it(&snippet),
            format!(
                "/* pyle_highlight::snippets makes no constant: {} */",
                pyle_highlight::NoConstant::NotAName
            )
        );
    }

    #[test]
    fn the_playground_copies_its_code_as_the_constant_main_rs_makes() {
        let story = playground();
        assert_eq!(
            story.controls().arg("code").code(),
            "Code::html(snippets::MAIN_RS)"
        );
    }

    #[test]
    fn the_playground_copies_code_with_no_file_as_code_text_with_the_code() {
        let story = playground();
        let code = story.controls().arg("code");
        code.field("file").set_text("");
        assert_eq!(code.code(), r#"Code::text("let name = \"pyle\";")"#);
    }
}
