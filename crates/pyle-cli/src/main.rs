use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use pyle_cli::{Error, INDEX_FILE};
use pyle_core::{MANIFEST_FILE, Prefix, Snapshot};

/// Deploy a static site one folder per version, into a directory such as
/// a gh-pages checkout, and draw a brand's files from its spec.
#[derive(Parser)]
#[command(name = "pyle", version = env!("CRATE_VERSION_WITH_BUILD"))]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Copy a build into the site as `dev/` or `v<version>/`, then rewrite
    /// the manifest and the root redirect
    Add {
        /// The built site to copy, such as Trunk's `dist/`
        build: PathBuf,
        /// `dev`, or a release as MAJOR.MINOR.PATCH with no `v`
        #[arg(long = "as", value_name = "SNAPSHOT")]
        snapshot: Snapshot,
        #[command(flatten)]
        site: Site,
    },
    /// Rewrite versions.json and the root redirect from the site's
    /// `v<version>/` folders
    Manifest {
        #[command(flatten)]
        site: Site,
    },
    /// Draw a brand's mark, favicon, and lockups from its spec, into the
    /// spec's folder
    Brand {
        /// The brand's spec, such as `brand/brand.toml`
        spec: PathBuf,
    },
    /// Check a site's roadmap.json against the repository it describes
    Roadmap {
        #[command(subcommand)]
        command: RoadmapCommand,
    },
}

#[derive(Subcommand)]
enum RoadmapCommand {
    /// Check the roadmap's shape, that each met criterion's test is in the
    /// tree and runs, and that every ignored test runs in a lane or says
    /// why it does not
    Check {
        /// The roadmap, such as `crates/site/roadmap.json`
        roadmap: PathBuf,
        /// The repository's root, which a criterion's test path starts from
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// A folder, from the root, whose ignored tests a workflow runs,
        /// such as a browser-test crate; repeat for each
        #[arg(long = "lane", value_name = "DIR")]
        lanes: Vec<PathBuf>,
        /// A folder, from the root, not to read, such as vendored crates;
        /// repeat for each
        #[arg(long, value_name = "DIR")]
        skip: Vec<PathBuf>,
    },
}

#[derive(Args)]
struct Site {
    /// The deployed site, such as a gh-pages checkout
    #[arg(long = "site", value_name = "DIR")]
    dir: PathBuf,
    /// The path the site is served under: `/<repo>` for GitHub project
    /// Pages, `/` for a domain's root
    #[arg(long)]
    prefix: Prefix,
    /// The title of the root redirect page
    #[arg(long)]
    title: String,
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("pyle: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the command; a roadmap with problems exits 1 without an error.
fn run(command: Command) -> Result<ExitCode, Error> {
    match command {
        Command::Roadmap {
            command:
                RoadmapCommand::Check {
                    roadmap,
                    root,
                    lanes,
                    skip,
                },
        } => {
            let problems = pyle_cli::roadmap::check(&roadmap, &root, &lanes, &skip)?;
            for problem in &problems {
                eprintln!("pyle: {}: {problem}", roadmap.display());
            }
            if problems.is_empty() {
                println!("{} has no problems", roadmap.display());
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::FAILURE)
            }
        }
        Command::Add {
            build,
            snapshot,
            site,
        } => {
            let added = pyle_cli::add(&build, &site.dir, &snapshot)?;
            let (build, dest) = (build.display(), added.dest.display());
            if added.replaced {
                println!("replaced {dest} with {build}");
            } else {
                println!("copied {build} to {dest}");
            }
            update(&site)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Manifest { site } => {
            update(&site)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Brand { spec } => {
            for written in pyle_cli::brand(&spec)? {
                println!("wrote {}", written.display());
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Rewrites the site's manifest and root redirect, and says what they hold.
fn update(site: &Site) -> Result<(), Error> {
    let written = pyle_cli::update(&site.dir, &site.prefix, &site.title)?;
    let versions = written.manifest.versions();
    if versions.is_empty() {
        println!("{MANIFEST_FILE} lists no releases");
    } else {
        let list: Vec<String> = versions.iter().map(ToString::to_string).collect();
        println!("{MANIFEST_FILE} lists {}", list.join(", "));
    }
    println!("{INDEX_FILE} redirects to {}", written.redirect);
    Ok(())
}
