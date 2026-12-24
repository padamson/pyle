//! Names the commit a binary was built from in `--version`, for every build
//! but the release. pyle has no releases, so a site's deploy log names the
//! pyle commit it ran.

fn main() {
    build_commit::emit(&build_commit::Options {
        // The workspace crate the CLI compiles. An edit to one left out
        // neither marks the version `-dirty` nor re-runs this script.
        sources: &["../pyle-core/Cargo.toml", "../pyle-core/src"],
        repo_root: "../..",
        env_name: "CRATE_VERSION_WITH_BUILD",
    });
}
