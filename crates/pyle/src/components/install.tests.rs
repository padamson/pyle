//! leptotes tests for Install: the line each package is installed with on
//! each build, and what the first render holds.

use leptos::prelude::*;
use leptotes::Dom;

use super::{Install, InstallLine, Package, Releases, UNRELEASED, caption};
use crate::{Code, CodeBlock, CodeTabs, Commit, LandingPage, Snapshot, Version};

const REPOSITORY: &str = "https://github.com/padamson/pyle";

const RELEASE: Snapshot = Snapshot::Release(Version::new(0, 22, 3));

const LIBRARY: Package = Package::Library {
    name: "pyle",
    releases: Releases::CratesIo,
    version: "",
};

/// A library that names its version on main.
const VERSIONED: Package = Package::Library {
    name: "pyle",
    releases: Releases::GitTags,
    version: "0.1.0",
};

const TOOL: Package = Package::Tool {
    name: "pyle-cli",
    releases: Releases::GitTags,
    binstall: false,
};

const ACTION: Package = Package::Action { path: "deploy" };

const CRATES_IO_TOOL: Package = Package::Tool {
    name: "asbuilt",
    releases: Releases::CratesIo,
    binstall: false,
};

/// A tool on crates.io with prebuilt binaries.
const BINSTALLED: Package = Package::Tool {
    name: "asbuilt",
    releases: Releases::CratesIo,
    binstall: true,
};

/// The commit a page built from main says it is.
const HEAD: &str = "39daf445b0f5c2e1a7d3c9b8e6f4a2d1c0b9e8f7";

fn head() -> Commit {
    HEAD.parse().expect("HEAD is a commit")
}

/// `packages` installed on `current`.
fn on(current: Snapshot, packages: Vec<Package>) -> Dom {
    leptotes::dom(move || {
        view! {
            <LandingPage current>
                <Install repository=REPOSITORY packages=packages.clone() />
            </LandingPage>
        }
    })
}

/// The line drawn for `package` on `current`.
fn drawn(package: Package, current: Snapshot) -> String {
    on(current, vec![package]).find("pre").text_content()
}

/// The line drawn for `package` on `current`, given the build's commit.
fn drawn_at_head(package: Package, current: Snapshot) -> String {
    let dom = leptotes::dom(move || {
        view! {
            <LandingPage current>
                <Install repository=REPOSITORY packages=vec![package] commit=head() />
            </LandingPage>
        }
    });
    dom.find("pre").text_content()
}

/// The line `package` is installed with on `current`, from `repository`.
fn line(package: Package, repository: &str, current: Snapshot) -> String {
    InstallLine::new(repository, package).text(current)
}

/// `code` drawn in a code block on a page that is `current`.
fn block_of(code: Code, current: Snapshot) -> String {
    let dom = leptotes::dom(move || {
        view! {
            <LandingPage current>
                <CodeBlock code=code.clone() />
            </LandingPage>
        }
    });
    dom.find("pre").text_content()
}

#[test]
fn main_s_build_installs_from_main() {
    assert_eq!(
        drawn(LIBRARY, Snapshot::Dev),
        "[dependencies]\npyle = { git = \"https://github.com/padamson/pyle\" }"
    );
}

#[test]
fn a_release_installs_its_own_version() {
    assert_eq!(drawn(LIBRARY, RELEASE), "[dependencies]\npyle = \"0.22.3\"");
}

#[test]
fn a_release_from_a_git_tag_installs_from_its_tag() {
    assert_eq!(
        drawn(TOOL, RELEASE),
        "cargo install --locked --git https://github.com/padamson/pyle --tag v0.22.3 pyle-cli"
    );
}

#[test]
fn each_kind_of_project_shows_its_own_line() {
    let lines = [LIBRARY, TOOL, ACTION].map(|package| drawn(package, Snapshot::Dev));
    assert_eq!(
        lines,
        [
            "[dependencies]\npyle = { git = \"https://github.com/padamson/pyle\" }",
            "cargo install --locked --git https://github.com/padamson/pyle pyle-cli",
            "- uses: padamson/pyle/deploy@main",
        ]
    );
}

// The version keeps cargo deny from reading the git dependency as a
// wildcard.
#[test]
fn a_library_from_a_git_tag_depends_on_its_tag_and_its_version() {
    let library = Package::Library {
        name: "pyle",
        releases: Releases::GitTags,
        version: "",
    };
    assert_eq!(
        line(library, REPOSITORY, RELEASE),
        "[dependencies]\npyle = { version = \"0.22.3\", git = \"https://github.com/padamson/pyle\", \
         tag = \"v0.22.3\" }"
    );
}

#[test]
fn a_tool_from_crates_io_installs_its_own_version() {
    assert_eq!(
        line(CRATES_IO_TOOL, REPOSITORY, RELEASE),
        "cargo install --locked asbuilt@0.22.3"
    );
}

#[test]
fn a_release_with_prebuilt_binaries_adds_the_binstall_line() {
    assert_eq!(
        line(BINSTALLED, REPOSITORY, RELEASE),
        "cargo install --locked asbuilt@0.22.3\n\
         # or the release's prebuilt binary, with no compile:\n\
         cargo binstall asbuilt@0.22.3"
    );
}

// main's build has no prebuilt binaries to install.
#[test]
fn main_s_build_has_no_binstall_line() {
    assert_eq!(
        line(BINSTALLED, REPOSITORY, Snapshot::Dev),
        "cargo install --locked --git https://github.com/padamson/pyle asbuilt"
    );
}

// binstall finds a release's binaries through crates.io.
#[test]
fn a_tool_from_a_git_tag_has_no_binstall_line() {
    let tool = Package::Tool {
        name: "pyle-cli",
        releases: Releases::GitTags,
        binstall: true,
    };
    assert_eq!(line(tool, REPOSITORY, RELEASE), drawn(TOOL, RELEASE));
}

#[test]
fn a_release_uses_an_action_at_its_tag() {
    assert_eq!(
        line(ACTION, REPOSITORY, RELEASE),
        "- uses: padamson/pyle/deploy@v0.22.3"
    );
}

#[test]
fn an_action_at_the_repository_s_root_is_used_by_the_repository_s_name() {
    let action = Package::Action { path: "" };
    assert_eq!(
        line(action, REPOSITORY, Snapshot::Dev),
        "- uses: padamson/pyle@main"
    );
}

#[test]
fn an_action_is_used_by_the_last_two_parts_of_its_repository_s_address() {
    let spellings = [
        "http://github.com/padamson/pyle",
        "https://www.github.com/padamson/pyle",
        "https://github.com/padamson/pyle.git",
    ];
    assert_eq!(
        spellings.map(|repository| line(ACTION, repository, Snapshot::Dev)),
        ["- uses: padamson/pyle/deploy@main"; 3]
    );
}

#[test]
fn a_repository_written_with_a_trailing_slash_is_the_same_repository() {
    let with_slash = "https://github.com/padamson/pyle/";
    assert_eq!(
        [TOOL, ACTION].map(|package| line(package, with_slash, Snapshot::Dev)),
        [TOOL, ACTION].map(|package| line(package, REPOSITORY, Snapshot::Dev))
    );
}

#[test]
fn main_s_build_is_captioned_unreleased() {
    assert_eq!(caption(&[TOOL], Snapshot::Dev), Some(UNRELEASED));
}

#[test]
fn a_library_s_release_is_captioned_with_the_file_its_line_goes_in() {
    assert_eq!(caption(&[LIBRARY], RELEASE), Some("Cargo.toml"));
}

#[test]
fn a_tool_s_release_has_no_caption() {
    assert_eq!(caption(&[TOOL], RELEASE), None);
}

// Each tab is labelled with what a caption would say.
#[test]
fn several_packages_on_a_release_have_no_caption() {
    assert_eq!(caption(&[LIBRARY, TOOL], RELEASE), None);
}

#[test]
fn main_s_caption_is_drawn_over_its_line() {
    let dom = on(Snapshot::Dev, vec![LIBRARY]);
    assert_eq!(dom.texts(".pyle-code-caption"), [UNRELEASED], "{dom}");
}

#[test]
fn one_package_is_drawn_with_no_tab() {
    let dom = on(RELEASE, vec![TOOL]);
    assert_eq!(dom.count("[role=tab]"), 0, "{dom}");
}

#[test]
fn several_packages_are_drawn_as_a_tab_each() {
    let dom = on(RELEASE, vec![LIBRARY, TOOL, ACTION]);
    assert_eq!(
        dom.attrs("[role=tab]", "data-lang"),
        [Some("Cargo.toml"), Some("Shell"), Some("GitHub Actions")],
        "{dom}"
    );
}

#[test]
fn the_first_tab_shows_its_package_s_line() {
    let dom = on(RELEASE, vec![TOOL, LIBRARY]);
    assert_eq!(
        dom.find("pre").text_content(),
        drawn(TOOL, RELEASE),
        "{dom}"
    );
}

#[test]
fn main_s_caption_is_drawn_over_the_tabs() {
    let dom = on(Snapshot::Dev, vec![LIBRARY, ACTION]);
    assert_eq!(
        dom.count(
            ":scope figure.pyle-code-block > figcaption.pyle-code-caption:first-child \
             + .pyle-code-tabs"
        ),
        1,
        "{dom}"
    );
}

#[test]
fn no_packages_draw_nothing() {
    let dom = on(Snapshot::Dev, vec![]);
    assert_eq!(dom.count("figure, pre"), 0, "{dom}");
}

#[test]
fn outside_a_page_the_lines_are_main_s() {
    let dom = leptotes::dom(|| view! { <Install repository=REPOSITORY packages=vec![LIBRARY] /> });
    assert_eq!(
        dom.find("pre").text_content(),
        drawn(LIBRARY, Snapshot::Dev),
        "{dom}"
    );
}

#[test]
fn the_site_s_classes_follow_the_block_s_own_for_one_package_or_several() {
    let classes = [vec![LIBRARY], vec![LIBRARY, TOOL]].map(|packages| {
        let dom = leptotes::dom(move || {
            view! { <Install repository=REPOSITORY packages=packages.clone() class="mt-8" /> }
        });
        dom.attrs("figure", "class")
            .into_iter()
            .map(|class| class.map(str::to_string))
            .collect::<Vec<_>>()
    });
    let one = vec![Some("pyle-code-block mt-8".to_string())];
    assert_eq!(classes, [one.clone(), one]);
}

#[test]
fn every_class_install_carries_has_a_rule_in_the_stylesheet() {
    let dom = on(Snapshot::Dev, vec![LIBRARY, TOOL]);
    let css = crate::stylesheet(&crate::Theme::default());
    assert_eq!(
        dom.classes_without_a_rule(&css),
        Vec::<&str>::new(),
        "{dom}"
    );
}

/// Every kind of package, from crates.io and from tags.
const EVERY_KIND: [Package; 9] = [
    LIBRARY,
    Package::Library {
        name: "pyle",
        releases: Releases::GitTags,
        version: "",
    },
    VERSIONED,
    TOOL,
    CRATES_IO_TOOL,
    BINSTALLED,
    Package::Tool {
        name: "pyle-cli",
        releases: Releases::GitTags,
        binstall: true,
    },
    ACTION,
    Package::Action { path: "" },
];

// A site's own snippets are highlighted by pyle-highlight in its build, so
// an install line beside them is colored as that build would color it.
#[test]
fn each_line_is_highlighted_as_a_site_s_build_highlights_its_snippets() {
    let lines = EVERY_KIND.into_iter().flat_map(|package| {
        [None, Some(head())].map(move |commit| InstallLine::new(REPOSITORY, package).at(commit))
    });
    let differ: Vec<(InstallLine, Snapshot, String, String)> = lines
        .flat_map(|line| [Snapshot::Dev, RELEASE].map(move |current| (line.clone(), current)))
        .filter_map(|(line, current)| {
            let ours = line.html(current);
            let build_s = pyle_highlight::highlight(&line.text(current), line.language());
            (ours != build_s).then_some((line, current, ours, build_s))
        })
        .collect();
    assert_eq!(differ, []);
}

#[test]
fn the_line_is_drawn_with_its_tokens() {
    let dom = on(Snapshot::Dev, vec![LIBRARY]);
    assert_eq!(
        dom.texts("pre > span"),
        [
            "dependencies",
            "pyle",
            "git",
            "\"https://github.com/padamson/pyle\""
        ],
        "{dom}"
    );
}

#[test]
fn markup_in_a_package_s_name_is_drawn_as_written() {
    let package = Package::Tool {
        name: "<b>x</b>",
        releases: Releases::CratesIo,
        binstall: false,
    };
    let dom = on(RELEASE, vec![package]);
    assert_eq!(
        (dom.count("pre b"), dom.find("pre").text_content()),
        (0, "cargo install --locked <b>x</b>@0.22.3".to_string()),
        "{dom}"
    );
}

#[test]
fn main_s_build_pins_the_commit_it_was_built_from() {
    assert_eq!(
        drawn_at_head(LIBRARY, Snapshot::Dev),
        format!(
            "[dependencies]\npyle = {{ git = \"https://github.com/padamson/pyle\", rev = \"{HEAD}\" }}"
        )
    );
}

#[test]
fn a_tool_on_main_s_build_installs_the_commit() {
    assert_eq!(
        drawn_at_head(TOOL, Snapshot::Dev),
        format!(
            "cargo install --locked --git https://github.com/padamson/pyle --rev {HEAD} pyle-cli"
        )
    );
}

#[test]
fn an_action_on_main_s_build_is_used_at_the_commit() {
    assert_eq!(
        drawn_at_head(ACTION, Snapshot::Dev),
        format!("- uses: padamson/pyle/deploy@{HEAD}")
    );
}

#[test]
fn a_release_s_line_is_its_tag_s_whatever_the_commit() {
    let differ: Vec<(Package, String, String)> = EVERY_KIND
        .into_iter()
        .map(|package| {
            (
                package,
                drawn_at_head(package, RELEASE),
                drawn(package, RELEASE),
            )
        })
        .filter(|(_, at_head, without)| at_head != without)
        .collect();
    assert_eq!(differ, []);
}

#[test]
fn an_install_line_drawn_as_code_is_the_page_s_build_s() {
    assert_eq!(
        block_of(
            InstallLine::new(REPOSITORY, TOOL).at(head()).into(),
            RELEASE
        ),
        "cargo install --locked --git https://github.com/padamson/pyle --tag v0.22.3 pyle-cli"
    );
}

#[test]
fn an_example_follows_its_install_line() {
    let line = InstallLine::new(REPOSITORY, TOOL).then("pyle add dist --as 0.15.0");
    assert_eq!(
        block_of(line.into(), RELEASE),
        "cargo install --locked --git https://github.com/padamson/pyle --tag v0.22.3 pyle-cli\n\
         pyle add dist --as 0.15.0"
    );
}

#[test]
fn markup_in_an_example_s_text_is_drawn_as_written() {
    let line = InstallLine::new(REPOSITORY, TOOL).then("pyle add <build> &lt;");
    assert_eq!(
        block_of(line.into(), RELEASE),
        "cargo install --locked --git https://github.com/padamson/pyle --tag v0.22.3 pyle-cli\n\
         pyle add <build> &lt;"
    );
}

#[test]
fn install_lines_in_code_tabs_are_the_page_s_build_s() {
    let dom = leptotes::dom(|| {
        let tabs = vec![
            (
                "Shell",
                InstallLine::new(REPOSITORY, TOOL).at(head()).into(),
            ),
            (
                "GitHub Actions",
                InstallLine::new(REPOSITORY, ACTION).at(head()).into(),
            ),
        ];
        view! {
            <LandingPage current=RELEASE>
                <CodeTabs tabs />
            </LandingPage>
        }
    });
    assert_eq!(
        dom.find("[role=tabpanel]").text_content(),
        "cargo install --locked --git https://github.com/padamson/pyle --tag v0.22.3 pyle-cli"
    );
}

/// A Deploy section's examples: commands after a tool's line, and the
/// inputs after an Action's step.
const EXAMPLES: [(Package, &str); 2] = [
    (
        TOOL,
        "pyle add dist --as 0.15.0 --site gh --prefix /my-site --title my-site",
    ),
    (
        ACTION,
        "  with:\n    build: crates/site/dist\n    snapshot: 0.15.0",
    ),
];

// A site highlights its example in its build, apart from the line; the two
// together are colored as one block of the line's language would be.
#[test]
fn a_line_and_its_highlighted_example_are_colored_as_one_block() {
    let differ: Vec<(Package, Snapshot, String, String)> = EXAMPLES
        .into_iter()
        .flat_map(|example| [Snapshot::Dev, RELEASE].map(move |current| (example, current)))
        .filter_map(|((package, example), current)| {
            let bare = InstallLine::new(REPOSITORY, package).at(head());
            let language = bare.language();
            let whole = format!("{}\n{example}", bare.text(current));
            let line = bare.then(Code::html(pyle_highlight::highlight(example, language)));
            let ours = line.html(current);
            let build_s = pyle_highlight::highlight(&whole, language);
            (ours != build_s).then_some((package, current, ours, build_s))
        })
        .collect();
    assert_eq!(differ, []);
}

// The version keeps cargo deny from reading main's git dependency as a
// wildcard.
#[test]
fn a_library_s_version_is_named_on_main_s_build() {
    assert_eq!(
        drawn(VERSIONED, Snapshot::Dev),
        "[dependencies]\npyle = { version = \"0.1.0\", git = \"https://github.com/padamson/pyle\" }"
    );
}

#[test]
fn a_library_s_version_is_named_beside_the_commit() {
    assert_eq!(
        drawn_at_head(VERSIONED, Snapshot::Dev),
        format!(
            "[dependencies]\npyle = {{ version = \"0.1.0\", git = \"https://github.com/padamson/pyle\", \
             rev = \"{HEAD}\" }}"
        )
    );
}

#[test]
fn a_release_names_its_own_version_whatever_main_s() {
    assert_eq!(
        drawn(VERSIONED, RELEASE),
        "[dependencies]\npyle = { version = \"0.22.3\", git = \"https://github.com/padamson/pyle\", \
         tag = \"v0.22.3\" }"
    );
}
