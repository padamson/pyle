//! The line a visitor installs a project's packages with, for the build
//! the page is: main's installs from main, a release its own version.

use leptos::prelude::*;

use super::code_block::{code_figure, escaped};
use super::landing_page::current_snapshot;
use super::{Code, CodeTabs, repo};
use crate::{Commit, Snapshot, Version};

/// The caption over main's line, which no release has published.
const UNRELEASED: &str = "Unreleased: installs from main";

/// One thing a project ships for a visitor to install: a library to
/// depend on, a tool to install, or a GitHub Action to use. An [`Install`]
/// draws the line each one is installed with.
///
/// More kinds will come (a reusable workflow, an agent skill, a template),
/// so a `match` on a package needs an arm for the rest.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(test, feature = "stories"),
    derive(theoria::StoryArg),
    story_arg(seed = Package::Library { name: "project-name", releases: Releases::CratesIo, version: "" })
)]
pub enum Package {
    /// A library a project depends on, by the line in its `Cargo.toml`.
    Library {
        /// The crate's name.
        name: &'static str,
        /// Where its releases come from.
        releases: Releases,
        /// The crate's version on main, which main's line names beside its
        /// `git` (such as `env!("CARGO_PKG_VERSION")` in the crate's own
        /// workspace), so cargo deny does not read it as a wildcard. Empty
        /// leaves it out. A release's line names the release's version.
        version: &'static str,
    },
    /// A tool a visitor installs, by `cargo install`.
    Tool {
        /// The crate's name, which `cargo install` takes.
        name: &'static str,
        /// Where its releases come from.
        releases: Releases,
        /// Whether a crates.io release also has prebuilt binaries that
        /// `cargo binstall` installs, so its line comes second.
        binstall: bool,
    },
    /// A GitHub Action, by the step a workflow uses it in. An Action's
    /// releases are always its repository's tags.
    Action {
        /// The folder in the repository that holds its `action.yml`, such
        /// as `deploy`, or empty for the repository's root.
        path: &'static str,
    },
}

/// Where a [`Package`]'s releases come from.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(any(test, feature = "stories"), derive(theoria::StoryArg))]
pub enum Releases {
    /// crates.io, under the crate's name.
    #[default]
    CratesIo,
    /// The repository's tags, each a version with a `v` (`v0.1.0`).
    GitTags,
}

/// Where a line installs from: main as it stands, the commit main's build
/// is made from, or a release.
#[derive(Clone, Copy)]
enum Source<'a> {
    Main,
    Commit(&'a Commit),
    Release(Version),
}

impl Package {
    /// The tab the package's line goes under beside other packages': the
    /// file or the tool it goes in, `Cargo.toml`, `Shell`, or `GitHub
    /// Actions`. A site's own tab for an [`InstallLine`] takes it too.
    pub fn label(&self) -> &'static str {
        match self {
            Package::Library { .. } => "Cargo.toml",
            Package::Tool { .. } => "Shell",
            Package::Action { .. } => "GitHub Actions",
        }
    }

    /// The language a site's build highlights the line and its example as,
    /// by its file's extension.
    #[cfg(any(test, feature = "stories"))]
    pub(super) fn language(&self) -> &'static str {
        match self {
            Package::Library { .. } => "toml",
            Package::Tool { .. } => "sh",
            Package::Action { .. } => "yaml",
        }
    }

    /// The line that installs the package from `repository` and `source`,
    /// in the pieces it is drawn in.
    fn pieces(&self, repository: &str, source: Source) -> Pieces {
        let repository = repo(repository);
        match *self {
            Package::Library {
                name,
                releases,
                version: main_s,
            } => {
                let dependency = Pieces::default()
                    .plain("[")
                    .token(TYPE_NAME, "dependencies")
                    .plain("]\n")
                    .token(KEYWORD, name)
                    .plain(" = ");
                let from_main = |dependency: Pieces| {
                    let dependency = dependency.plain("{ ");
                    match main_s {
                        "" => dependency,
                        version => dependency.key("version", version).plain(", "),
                    }
                    .key("git", repository)
                };
                match (source, releases) {
                    (Source::Main, _) => from_main(dependency).plain(" }"),
                    (Source::Commit(commit), _) => from_main(dependency)
                        .plain(", ")
                        .key("rev", commit.as_str())
                        .plain(" }"),
                    (Source::Release(version), Releases::CratesIo) => {
                        dependency.token(STRING, format!("\"{version}\""))
                    }
                    (Source::Release(version), Releases::GitTags) => dependency
                        .plain("{ ")
                        .key("version", &version.to_string())
                        .plain(", ")
                        .key("git", repository)
                        .plain(", ")
                        .key("tag", &tag(version))
                        .plain(" }"),
                }
            }
            Package::Tool {
                name,
                releases,
                binstall,
            } => {
                let from = match (source, releases) {
                    (Source::Main, _) => format!("--git {repository} {name}"),
                    (Source::Commit(commit), _) => {
                        format!("--git {repository} --rev {commit} {name}")
                    }
                    (Source::Release(version), Releases::CratesIo) => format!("{name}@{version}"),
                    (Source::Release(version), Releases::GitTags) => {
                        format!("--git {repository} --tag {} {name}", tag(version))
                    }
                };
                let install = Pieces::default()
                    .token(FUNCTION, "cargo")
                    .plain(format!(" install --locked {from}"));
                match (source, releases, binstall) {
                    (Source::Release(version), Releases::CratesIo, true) => install
                        .plain("\n")
                        .token(
                            COMMENT,
                            "# or the release's prebuilt binary, with no compile:",
                        )
                        .plain("\n")
                        .token(FUNCTION, "cargo")
                        .plain(format!(" binstall {name}@{version}")),
                    _ => install,
                }
            }
            Package::Action { path } => {
                let repository = owner_and_name(repository);
                let action = if path.is_empty() {
                    repository.to_string()
                } else {
                    format!("{repository}/{path}")
                };
                let reference = match source {
                    Source::Main => "main".to_string(),
                    Source::Commit(commit) => commit.to_string(),
                    Source::Release(version) => tag(version),
                };
                Pieces::default()
                    .plain("- ")
                    .token(KEYWORD, "uses")
                    .plain(": ")
                    .token(STRING, format!("{action}@{reference}"))
            }
        }
    }
}

/// A package's install line as [`Code`], for a [`crate::CodeBlock`] or a
/// tab of [`CodeTabs`]: the line the build of the
/// [`crate::LandingPage`] around it installs the package with, as
/// [`Install`] draws it, and an optional example of the package in use
/// after it.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Code, CodeTabs, Commit, InstallLine, Package, Releases};
///
/// # let _ = || {
/// let commit: Commit = "39daf445b0f5c2e1a7d3c9b8e6f4a2d1c0b9e8f7".parse().unwrap();
/// let cli = Package::Tool { name: "pyle-cli", releases: Releases::GitTags, binstall: false };
/// let tabs = vec![(
///     "Shell",
///     InstallLine::new("https://github.com/padamson/pyle", cli)
///         .at(commit)
///         .then("pyle add dist --as 0.15.0")
///         .into(),
/// )];
/// view! { <CodeTabs tabs /> }
/// # };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallLine {
    repository: String,
    package: Package,
    commit: Option<Commit>,
    example: Option<Box<Code>>,
}

impl InstallLine {
    /// `package`'s line, from `repository`.
    pub fn new(repository: impl Into<String>, package: Package) -> Self {
        Self {
            repository: repository.into(),
            package,
            commit: None,
            example: None,
        }
    }

    /// The commit main's build is made from, which main's line then pins.
    /// A release's line pins its tag, whatever the commit.
    pub fn at(self, commit: impl Into<Option<Commit>>) -> Self {
        Self {
            commit: commit.into(),
            ..self
        }
    }

    /// Code drawn after the line: an example of the package in use, in the
    /// line's language. As [`Code::html`], it is the site's build's
    /// highlighting of it.
    pub fn then(self, example: impl Into<Code>) -> Self {
        Self {
            example: Some(Box::new(example.into())),
            ..self
        }
    }

    /// The language a site's build highlights the line as.
    #[cfg(test)]
    fn language(&self) -> &'static str {
        self.package.language()
    }

    /// The line and its example as written, on `current`.
    #[cfg(test)]
    fn text(&self, current: Snapshot) -> String {
        let line = self.pieces(current).text();
        match self.example.as_deref() {
            None => line,
            Some(Code::Text(text)) => format!("{line}\n{text}"),
            Some(example) => panic!("a test writes its example as text, not {example:?}"),
        }
    }

    /// The line and its example as highlighted HTML, on `current`.
    pub(super) fn html(&self, current: Snapshot) -> String {
        let line = self.pieces(current).html();
        match self.example.as_deref() {
            None => line,
            Some(example) => format!("{line}\n{}", example.markup(current)),
        }
    }

    /// The line on `current`, in the pieces it is drawn in: a release's
    /// from the release, and main's from the commit, where given.
    fn pieces(&self, current: Snapshot) -> Pieces {
        let source = match (current, &self.commit) {
            (Snapshot::Release(version), _) => Source::Release(version),
            (Snapshot::Dev, Some(commit)) => Source::Commit(commit),
            (Snapshot::Dev, None) => Source::Main,
        };
        self.package.pieces(&self.repository, source)
    }
}

/// The classes `pyle-highlight` gives a token of each kind, which pyle's
/// stylesheet colors from the theme's `syntax`.
const TYPE_NAME: &str = "pyle-token-type-name";
const KEYWORD: &str = "pyle-token-keyword";
const STRING: &str = "pyle-token-string";
const FUNCTION: &str = "pyle-token-function";
const COMMENT: &str = "pyle-token-comment";

/// An install line in pieces, each with the class of the token it is, or
/// none for text between tokens.
#[derive(Default)]
struct Pieces(Vec<(Option<&'static str>, String)>);

impl Pieces {
    /// Text that is no token.
    fn plain(mut self, text: impl Into<String>) -> Self {
        self.0.push((None, text.into()));
        self
    }

    /// A token of the kind `class` names.
    fn token(mut self, class: &'static str, text: impl Into<String>) -> Self {
        self.0.push((Some(class), text.into()));
        self
    }

    /// A TOML key and its quoted string value.
    fn key(self, key: &'static str, value: &str) -> Self {
        self.token(KEYWORD, key)
            .plain(" = ")
            .token(STRING, format!("\"{value}\""))
    }

    /// The line as written.
    #[cfg(test)]
    fn text(&self) -> String {
        self.0.iter().map(|(_, text)| text.as_str()).collect()
    }

    /// The line as HTML: each token in a span of its class, and all of it
    /// escaped.
    fn html(&self) -> String {
        self.0
            .iter()
            .map(|(class, text)| {
                let text = escaped(text);
                match class {
                    Some(class) => format!(r#"<span class="{class}">{text}</span>"#),
                    None => text,
                }
            })
            .collect()
    }
}

/// The caption over `packages`' lines on `current`.
fn caption(packages: &[Package], current: Snapshot) -> Option<&'static str> {
    match (current, packages) {
        (Snapshot::Dev, _) => Some(UNRELEASED),
        (Snapshot::Release(_), [library @ Package::Library { .. }]) => Some(library.label()),
        (Snapshot::Release(_), _) => None,
    }
}

/// `owner/name`, the last two parts of a repository's address, which a
/// workflow's `uses:` names it by.
fn owner_and_name(repository: &str) -> &str {
    let repository = repository.trim_end_matches(".git");
    let name_starts = repository.rfind('/').unwrap_or(0);
    let owner_starts = repository[..name_starts]
        .rfind('/')
        .map_or(0, |slash| slash + 1);
    &repository[owner_starts..]
}

/// The tag a release is published under: its version with a `v`,
/// `v0.1.0`, as a release workflow's `v*` tags are.
fn tag(version: Version) -> String {
    format!("v{version}")
}

/// Install: the line a visitor installs each of a project's packages with,
/// for the build the [`crate::LandingPage`] around it is (its `current`).
/// Main's build installs from the repository's main, under a caption that
/// says it is unreleased, and a release installs its own version, from
/// crates.io or from its tag. One package's line is drawn in a
/// [`crate::CodeBlock`]; several are drawn as [`CodeTabs`], one tab each. With no
/// packages, nothing is drawn. Outside a page, which knows no build, the
/// lines are main's.
///
/// Each line is colored from the theme's `syntax` as `pyle-highlight`
/// colors a site's snippets. It draws no heading: a site puts it in a
/// [`crate::Section`] with the words around it.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Install, LandingPage, Package, Releases, Section, Snapshot};
///
/// # let _ = || {
/// view! {
///     <LandingPage current=Snapshot::Dev>
///         <Section id="install" title="Install" narrow=true>
///             <Install
///                 repository="https://github.com/padamson/pyle"
///                 packages=vec![
///                     Package::Library {
///                         name: "pyle",
///                         releases: Releases::GitTags,
///                         version: env!("CARGO_PKG_VERSION"),
///                     },
///                     Package::Action { path: "deploy" },
///                 ]
///             />
///         </Section>
///     </LandingPage>
/// }
/// # };
/// ```
#[component]
pub fn Install(
    /// The project's repository, such as `https://github.com/padamson/pyle`.
    #[prop(into)]
    repository: String,
    /// What the project ships to install, in the order the tabs are drawn.
    #[prop(into)]
    packages: Vec<Package>,
    /// The commit main's build is made from, which main's lines then pin.
    /// Unset, they install from main as it is when installed.
    #[prop(into, default = None)]
    commit: Option<Commit>,
    /// Classes for the block, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let current = current_snapshot().unwrap_or(Snapshot::Dev);
    let caption = caption(&packages, current).unwrap_or_default();
    let mut tabs: Vec<(&'static str, Code)> = packages
        .iter()
        .map(|package| {
            let line = InstallLine::new(repository.clone(), *package).at(commit.clone());
            (package.label(), line.into())
        })
        .collect();
    let body = match tabs.len() {
        0 => return None,
        1 => tabs.remove(0).1.boxed(None),
        _ => view! { <CodeTabs tabs /> }.into_any(),
    };
    Some(code_figure(caption, &class, body))
}

#[cfg(test)]
#[path = "install.tests.rs"]
mod tests;
