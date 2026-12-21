//! theoria stories for Install. Compiled only under the `stories` feature.

use leptos::prelude::*;
use theoria::{Choice, Story, story};

use super::gallery_stories::{StorySite, framed, in_a_column};
use super::hero_stories::RELEASE;
use super::{Code, CodeTabs, Install, InstallLine, LandingPage, Package, Releases};
use crate::{Commit, Snapshot};

/// The repository the stories install from.
const REPOSITORY: &str = "https://github.com/owner/project-name";

/// A library on crates.io.
const LIBRARY: Package = Package::Library {
    name: "project-name",
    releases: Releases::CratesIo,
    version: "",
};

/// What a project that releases from its tags ships: a library, a tool,
/// and an Action.
const FROM_TAGS: [Package; 3] = [
    Package::Library {
        name: "project-name",
        releases: Releases::GitTags,
        version: "0.16.0",
    },
    Package::Tool {
        name: "project-name-cli",
        releases: Releases::GitTags,
        binstall: false,
    },
    Package::Action { path: "deploy" },
];

/// A made-up commit for main's build in the stories to be made from,
/// where a site's build gives its own.
const COMMIT: &str = "39daf445b0f5c2e1a7d3c9b8e6f4a2d1c0b9e8f7";

fn commit() -> Commit {
    COMMIT.parse().expect("COMMIT is a commit")
}

/// An example of each package of [`FROM_TAGS`] after the library in use,
/// as a site keeps it: a command after the tool, and a step's inputs after
/// the Action.
const EXAMPLES: [(Package, &str); 2] = [
    (FROM_TAGS[1], "project-name-cli build --out dist"),
    (
        FROM_TAGS[2],
        "  with:\n    build: dist\n    snapshot: 0.15.0",
    ),
];

/// A library on crates.io, installed as the page around it says, for the
/// sample page's Install section.
pub(crate) fn sample() -> impl IntoView {
    view! { <Install repository=REPOSITORY packages=vec![LIBRARY] /> }
}

/// `packages` from `repository`, in a page that is `current` and built
/// from `commit`.
fn on_a_page(
    current: Snapshot,
    repository: String,
    packages: Vec<Package>,
    commit: Option<Commit>,
) -> impl IntoView {
    view! {
        <LandingPage current>
            {in_a_column(view! { <Install repository packages commit /> })}
        </LandingPage>
    }
}

/// `packages` in a page that is `current` and built from `commit`, under
/// `site`'s theme.
fn installed(
    site: StorySite,
    current: Snapshot,
    packages: Vec<Package>,
    commit: Option<Commit>,
) -> impl IntoView {
    framed(
        site.theme,
        on_a_page(current, REPOSITORY.to_string(), packages, commit),
    )
}

/// The tool's and the Action's lines, each with its example after it, as
/// tabs of a site's own [`CodeTabs`] in a page that is `current`.
fn with_examples(site: StorySite, current: Snapshot) -> impl IntoView {
    let tabs: Vec<(&'static str, Code)> = EXAMPLES
        .into_iter()
        .map(|(package, example)| {
            let example = pyle_highlight::highlight(example, package.language());
            let line = InstallLine::new(REPOSITORY, package)
                .at(commit())
                .then(Code::html(example));
            (package.label(), line.into())
        })
        .collect();
    framed(
        site.theme,
        view! {
            <LandingPage current>
                {in_a_column(view! { <CodeTabs tabs /> })}
            </LandingPage>
        },
    )
}

/// Install as `site` shows it: one library on main's build and on a
/// release, and a project with several packages on each.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Install/On main's build", move || {
            installed(site, Snapshot::Dev, vec![LIBRARY], None)
        })
        .with_description(
            "A library on main's build, which depends on the repository's main, under a \
             caption that says it is unreleased.",
        ),
        Story::new("Install/On main's build, at its commit", move || {
            installed(site, Snapshot::Dev, vec![LIBRARY], Some(commit()))
        })
        .with_description(
            "The same library on main's build, given the commit the build is made from, \
             which its line pins.",
        ),
        Story::new("Install/On a release", move || {
            installed(site, RELEASE, vec![LIBRARY], Some(commit()))
        })
        .with_description("The same library on a release, which depends on its own version."),
        Story::new("Install/Several packages, on main's build", move || {
            installed(site, Snapshot::Dev, FROM_TAGS.to_vec(), None)
        })
        .with_description("A library, a tool, and an Action, a tab each, under main's caption."),
        Story::new("Install/Several packages, on a release", move || {
            installed(site, RELEASE, FROM_TAGS.to_vec(), None)
        })
        .with_description(
            "The same packages on a release from the repository's tags, each installed \
             from the release's tag.",
        ),
        Story::new(
            "Install/An example after each line, on main's build",
            move || with_examples(site, Snapshot::Dev),
        )
        .with_description(
            "A tool and an Action as a site's own code tabs, each install line pinned to \
             a commit main's build is made from and followed by an example of it in use. A site's build \
             highlights each example with `pyle-highlight` and hands it over through \
             `Code::html`; the gallery runs that step here, in the browser.",
        ),
        Story::new(
            "Install/An example after each line, on a release",
            move || with_examples(site, RELEASE),
        )
        .with_description(
            "The same tabs on a release, each line at the release's tag. The examples are \
             highlighted here as a site's build would highlight them.",
        ),
    ]
}

/// Install, to try a project's packages on each build.
///
/// - `current`: the page's build, main's or a release.
/// - `repository`: the project's repository, which main's lines and a tag's
///   install from.
/// - `packages`: what the project ships to install, a tab each once there
///   are several. Each is a library, a tool, or an Action, with where its
///   releases come from.
/// - `commit`: the commit main's build is made from, which main's lines
///   pin, or `None`.
///
/// An edit draws the lines again.
#[story(
    name = "Install/Playground",
    current = Choice::new([Snapshot::Dev, RELEASE]),
    repository = REPOSITORY,
    packages = FROM_TAGS.to_vec(),
    commit = Choice::labelled([("Some(Commit)", Some(commit())), ("None", None)])
)]
fn playground(
    current: Signal<Choice<Snapshot>>,
    repository: Signal<String>,
    packages: Signal<Vec<Package>>,
    commit: Signal<Choice<Option<Commit>>>,
) -> impl IntoView {
    framed(StorySite::default().theme, move || {
        // Each read here, where it is tracked: Install is the page's child,
        // and Leptos calls a component's children untracked.
        let (current, repository, packages, commit) = (
            current.get().value(),
            repository.get(),
            packages.get(),
            commit.get().value(),
        );
        on_a_page(current, repository, packages, commit)
    })
}

/// pyle's own gallery: Install under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line the playground shows first, after `edit`.
    fn first_line_after(edit: impl FnOnce(&theoria::testing::Controls<'_>)) -> String {
        let dom = leptotes::dom(|| playground().view_after(edit));
        dom.find("pre").text_content()
    }

    #[test]
    fn the_playground_starts_on_main_s_build_at_its_commit() {
        assert_eq!(
            first_line_after(|_| {}),
            format!(
                "[dependencies]\nproject-name = {{ version = \"0.16.0\", git = \"https://github.com/owner/project-name\", \
                 rev = \"{COMMIT}\" }}"
            )
        );
    }

    #[test]
    fn no_commit_picked_in_the_playground_installs_from_main() {
        assert_eq!(
            first_line_after(|c| {
                c.arg("commit").select(1);
            }),
            "[dependencies]\nproject-name = { version = \"0.16.0\", git = \"https://github.com/owner/project-name\" }"
        );
    }

    #[test]
    fn a_release_picked_in_the_playground_installs_its_tag() {
        assert_eq!(
            first_line_after(|c| {
                c.arg("current").select(1);
            }),
            format!(
                "[dependencies]\nproject-name = {{ version = \"{RELEASE}\", \
                 git = \"https://github.com/owner/project-name\", tag = \"v{RELEASE}\" }}"
            )
        );
    }

    #[test]
    fn a_repository_edited_in_the_playground_is_the_one_installed_from() {
        assert_eq!(
            first_line_after(|c| {
                c.arg("repository")
                    .set_text("https://github.com/padamson/pyle");
            }),
            format!(
                "[dependencies]\nproject-name = {{ version = \"0.16.0\", git = \"https://github.com/padamson/pyle\", \
                 rev = \"{COMMIT}\" }}"
            )
        );
    }

    #[test]
    fn a_package_edited_in_the_playground_is_the_one_installed() {
        assert_eq!(
            first_line_after(|c| {
                c.arg("packages").item(0).field("name").set_text("pyle");
            }),
            format!(
                "[dependencies]\npyle = {{ version = \"0.16.0\", git = \"https://github.com/owner/project-name\", \
                 rev = \"{COMMIT}\" }}"
            )
        );
    }

    #[test]
    fn the_playground_starts_with_a_tab_for_each_package() {
        let dom = leptotes::dom(|| playground().view());
        assert_eq!(
            dom.attrs("[role=tab]", "data-lang"),
            [Some("Cargo.toml"), Some("Shell"), Some("GitHub Actions")],
            "{dom}"
        );
    }

    #[test]
    fn a_version_edited_in_the_playground_is_the_one_main_s_line_names() {
        assert_eq!(
            first_line_after(|c| {
                c.arg("packages")
                    .item(0)
                    .field("version")
                    .set_text("0.17.0");
            }),
            format!(
                "[dependencies]\nproject-name = {{ version = \"0.17.0\", \
                 git = \"https://github.com/owner/project-name\", rev = \"{COMMIT}\" }}"
            )
        );
    }
}
