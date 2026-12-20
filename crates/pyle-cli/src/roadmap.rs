//! `pyle roadmap check`: a site's `roadmap.json` held against the
//! repository it describes. On top of [`pyle_core::roadmap::check`], which
//! reads no other file, each met criterion's test must be in the tree and
//! run, and every `#[ignore]`d test must either run in a lane, a folder a
//! workflow runs ignored tests in, or say why it is ignored.
//!
//! It reads source, not results: a test that runs is proven by the
//! workflow that runs it, so the check passing and CI green together say
//! every met criterion's test passed.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

use pyle_core::roadmap::{self, Roadmap};
use syn::visit::Visit;

use crate::{Error, io_at};

/// One thing wrong with a roadmap or with the tests it relies on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A problem with the file itself, from [`pyle_core::roadmap::check`].
    Shape(roadmap::Problem),
    /// A met criterion whose test, `<path>::<function>`, does not run.
    Criterion {
        item: String,
        test: String,
        why: Why,
    },
    /// A lane no workflow runs ignored tests in.
    LaneNotRun(PathBuf),
    /// An `#[ignore]`d test in no lane that does not say why.
    IgnoredWithoutReason { file: PathBuf, test: String },
}

/// Why a met criterion's test does not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// It is not a test in the file it names.
    Missing,
    /// Its file does not parse, for the parser's reason.
    NotParsed(String),
    /// It is `#[ignore]`d and in no lane.
    NotRun,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(problem) => write!(f, "{problem}"),
            Self::Criterion { item, test, why } => {
                write!(f, "{item}: a met criterion's test {test} ")?;
                match why {
                    Why::Missing => f.write_str("is not in the tree"),
                    Why::NotParsed(reason) => {
                        write!(f, "is in a file that does not parse: {reason}")
                    }
                    Why::NotRun => f.write_str("is ignored and in no lane"),
                }
            }
            Self::LaneNotRun(lane) => write!(
                f,
                "lane {}: no workflow runs ignored tests in it",
                lane.display()
            ),
            Self::IgnoredWithoutReason { file, test } => write!(
                f,
                "{}::{test} is ignored, in no lane, and gives no reason",
                file.display()
            ),
        }
    }
}

/// What a Rust file holds: its test functions, or the parser's reason it
/// is not Rust.
type Parsed = Result<Vec<Test>, String>;

/// A test function a source file declares.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Test {
    name: String,
    ignored: Option<Ignored>,
}

/// How a test is `#[ignore]`d.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ignored {
    /// `#[ignore]`, or a blank reason.
    Bare,
    /// `#[ignore = "<reason>"]`.
    WithReason,
}

/// Checks the roadmap at `path` against the repository at `root`, with
/// `lanes` the folders, from the root, whose ignored tests a workflow runs.
pub fn check(
    path: &Path,
    root: &Path,
    lanes: &[PathBuf],
    skip: &[PathBuf],
) -> Result<Vec<Problem>, Error> {
    let text = fs::read_to_string(path).map_err(io_at(path))?;
    let (roadmap, shape) = roadmap::read(&text).map_err(|source| Error::Roadmap {
        path: path.to_owned(),
        source,
    })?;
    let skip: Vec<PathBuf> = skip.iter().map(|dir| plain(dir)).collect();
    let mut files = BTreeMap::new();
    rust_files(root, Path::new(""), &skip, &mut files)?;
    let workflows = workflows(&root.join(".github/workflows"))?;
    Ok(problems(&roadmap, shape, &files, &workflows, lanes))
}

/// Reads every Rust file under `root.join(dir)` into `found`, by path from
/// `root`, except under a `skip` folder, a hidden one, or cargo's build
/// folder (a `target` beside a `Cargo.toml`).
fn rust_files(
    root: &Path,
    dir: &Path,
    skip: &[PathBuf],
    found: &mut BTreeMap<PathBuf, Parsed>,
) -> Result<(), Error> {
    let full = root.join(dir);
    for entry in fs::read_dir(&full).map_err(io_at(&full))? {
        let entry = entry.map_err(io_at(&full))?;
        let kind = entry.file_type().map_err(io_at(&entry.path()))?;
        let name = entry.file_name();
        let path = dir.join(&name);
        if skip.contains(&path) {
            continue;
        }
        if kind.is_dir() {
            let build = name == "target" && full.join("Cargo.toml").is_file();
            if !build && !name.to_string_lossy().starts_with('.') {
                rust_files(root, &path, skip, found)?;
            }
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            let bytes = fs::read(entry.path()).map_err(io_at(&entry.path()))?;
            let parsed = String::from_utf8(bytes)
                .map_err(|e| e.to_string())
                .and_then(|source| tests_in(&source));
            found.insert(path, parsed);
        }
    }
    Ok(())
}

/// The text of each workflow in `dir`; none when there is no such folder.
fn workflows(dir: &Path) -> Result<Vec<String>, Error> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(io_at(dir)(err)),
    };
    let mut texts = Vec::new();
    for entry in entries {
        let path = entry.map_err(io_at(dir))?.path();
        if path
            .extension()
            .is_some_and(|ext| ext == "yml" || ext == "yaml")
        {
            texts.push(fs::read_to_string(&path).map_err(io_at(&path))?);
        }
    }
    Ok(texts)
}

/// What is wrong, given the roadmap's shape problems, every Rust file in
/// the tree by path from the root, and the text of each workflow.
fn problems(
    roadmap: &Roadmap,
    shape: Vec<roadmap::Problem>,
    files: &BTreeMap<PathBuf, Parsed>,
    workflows: &[String],
    lanes: &[PathBuf],
) -> Vec<Problem> {
    let steps = steps(workflows);
    let (run, not_run): (Vec<_>, Vec<_>) = lanes
        .iter()
        .map(|lane| (lane, plain(lane)))
        .partition(|(_, plain)| runs_ignored(&steps, plain));
    let in_a_lane = |path: &Path| run.iter().any(|(_, lane)| path.starts_with(lane));
    let mut found: Vec<Problem> = shape.into_iter().map(Problem::Shape).collect();
    for item in &roadmap.items {
        for criterion in item.acceptance.iter().filter(|c| c.done) {
            let Some((path, function)) = criterion.test_location() else {
                continue;
            };
            let why = match files.get(Path::new(path)) {
                Some(Err(reason)) => Some(Why::NotParsed(reason.clone())),
                Some(Ok(tests)) => {
                    let named: Vec<&Test> = tests.iter().filter(|t| t.name == function).collect();
                    if named.is_empty() {
                        Some(Why::Missing)
                    } else if named.iter().any(|t| t.ignored.is_some())
                        && !in_a_lane(Path::new(path))
                    {
                        Some(Why::NotRun)
                    } else {
                        None
                    }
                }
                None => Some(Why::Missing),
            };
            if let Some(why) = why {
                found.push(Problem::Criterion {
                    item: item.id.clone(),
                    test: criterion.test.clone(),
                    why,
                });
            }
        }
    }
    found.extend(
        not_run
            .into_iter()
            .map(|(lane, _)| Problem::LaneNotRun(lane.clone())),
    );
    for (file, parsed) in files {
        let Ok(tests) = parsed else { continue };
        if in_a_lane(file) {
            continue;
        }
        for test in tests.iter().filter(|t| t.ignored == Some(Ignored::Bare)) {
            found.push(Problem::IgnoredWithoutReason {
                file: file.clone(),
                test: test.name.clone(),
            });
        }
    }
    found
}

/// `path` without its `.` parts, so `./crates/e2e` and `crates/e2e` are
/// one folder.
fn plain(path: &Path) -> PathBuf {
    path.components()
        .filter(|part| *part != Component::CurDir)
        .collect()
}

/// The test functions in a Rust source file.
fn tests_in(source: &str) -> Parsed {
    let file = syn::parse_file(source).map_err(|e| e.to_string())?;
    let mut tests = Tests(Vec::new());
    tests.visit_file(&file);
    Ok(tests.0)
}

struct Tests(Vec<Test>);

impl<'ast> Visit<'ast> for Tests {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        let metas: Vec<syn::Meta> = function.attrs.iter().map(|a| a.meta.clone()).collect();
        self.0.extend(test(&metas, &function.sig.ident));
        syn::visit::visit_item_fn(self, function);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        scan(mac.tokens.clone(), &mut self.0);
        syn::visit::visit_macro(self, mac);
    }
}

/// The test a function with these attributes and this name is, if it is
/// one: an attribute whose last name holds `test`, directly or under a
/// `cfg_attr`.
fn test(metas: &[syn::Meta], name: &syn::Ident) -> Option<Test> {
    let applied = applied(metas);
    let is_test = applied.iter().any(|meta| {
        meta.path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident.to_string().contains("test"))
    });
    is_test.then(|| Test {
        name: name.to_string(),
        ignored: applied.iter().find_map(ignore),
    })
}

/// The attributes that apply, with those under a `cfg_attr` in place of
/// it, whose condition is not read: a test ignored in some builds counts
/// as ignored.
fn applied(metas: &[syn::Meta]) -> Vec<syn::Meta> {
    let mut applied = Vec::new();
    for meta in metas {
        match meta {
            syn::Meta::List(list) if list.path.is_ident("cfg_attr") => {
                let inner = list.parse_args_with(
                    syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                );
                applied.extend(inner.into_iter().flatten().skip(1));
            }
            _ => applied.push(meta.clone()),
        }
    }
    applied
}

/// Finds the tests in a macro call's tokens, which syn leaves unparsed:
/// attributes, then `fn` and a name. A `fn` whose name is a macro
/// variable (`$name`) names no test.
fn scan(tokens: proc_macro2::TokenStream, found: &mut Vec<Test>) {
    use proc_macro2::{Delimiter, TokenTree};
    let mut metas = Vec::new();
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Punct(punct) if punct.as_char() == '#' => {
                if let Some(TokenTree::Group(group)) = tokens.peek()
                    && group.delimiter() == Delimiter::Bracket
                {
                    metas.extend(syn::parse2::<syn::Meta>(group.stream()));
                    tokens.next();
                }
            }
            TokenTree::Ident(ident) if ident == "fn" => {
                if let Some(TokenTree::Ident(name)) = tokens.peek() {
                    found.extend(test(&metas, name));
                }
                metas.clear();
            }
            TokenTree::Ident(ident)
                if ["pub", "async", "unsafe", "const", "extern"]
                    .iter()
                    .any(|word| ident == word) => {}
            TokenTree::Group(group) => {
                scan(group.stream(), found);
                metas.clear();
            }
            _ => metas.clear(),
        }
    }
}

/// How `meta` ignores a test, if it is an `ignore`.
fn ignore(meta: &syn::Meta) -> Option<Ignored> {
    if !meta.path().is_ident("ignore") {
        return None;
    }
    let reason = match meta {
        syn::Meta::NameValue(syn::MetaNameValue {
            value:
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(reason),
                    ..
                }),
            ..
        }) => reason.value(),
        _ => String::new(),
    };
    Some(if reason.trim().is_empty() {
        Ignored::Bare
    } else {
        Ignored::WithReason
    })
}

/// One step of a workflow: the folders its commands run in (its
/// `working-directory`, and each `cd`), and each of its lines as words.
#[derive(Debug, Default)]
struct Step {
    folders: Vec<PathBuf>,
    lines: Vec<Vec<String>>,
}

/// The steps of the workflows, read as text: a step is a line that starts
/// a list item (`- `) and the lines indented under it. `\` continuations
/// are joined, and comments and `name:` lines left out.
fn steps(workflows: &[String]) -> Vec<Step> {
    let mut steps = Vec::new();
    for workflow in workflows {
        let joined = workflow.replace("\\\r\n", " ").replace("\\\n", " ");
        let mut step: Option<(usize, Step)> = None;
        for line in joined.lines() {
            let text = uncommented(line).trim();
            if text.is_empty() {
                continue;
            }
            let indent = line.len() - line.trim_start().len();
            let item = text == "-" || text.starts_with("- ");
            if item || step.as_ref().is_none_or(|(at, _)| indent <= *at) {
                steps.extend(step.take().map(|(_, step)| step));
                step = Some((indent, Step::default()));
            }
            let (_, current) = step.as_mut().expect("set above");
            let key = text.trim_start_matches('-').trim_start();
            if key.starts_with("name:") {
                continue;
            }
            if let Some(folder) = key.strip_prefix("working-directory:") {
                current.folders.push(plain(Path::new(folder.trim())));
            }
            let words = words(key);
            for pair in words.windows(2) {
                if pair[0] == "cd" {
                    current.folders.push(plain(Path::new(&pair[1])));
                }
            }
            current.lines.push(words);
        }
        steps.extend(step.map(|(_, step)| step));
    }
    steps
}

/// `line` up to a `#` that starts a comment: one at its start or after a
/// space, outside quotes.
fn uncommented(line: &str) -> &str {
    let mut quote = None;
    let mut after_space = true;
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(open), _) if c == open => quote = None,
            (None, '#') if after_space => return &line[..at],
            _ => {}
        }
        after_space = c.is_whitespace();
    }
    line
}

/// A line's words: split at spaces and `=`, with quotes and shell
/// punctuation trimmed.
fn words(line: &str) -> Vec<String> {
    line.split(|c: char| c.is_whitespace() || c == '=')
        .map(|word| word.trim_matches(['"', '\'', ';', '&', '|', '(', ')']))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether one of the steps runs ignored tests in `lane`, a plain path: a
/// line that runs them, in a step whose folder is the lane or naming the
/// lane or a file in it. The root is no lane.
fn runs_ignored(steps: &[Step], lane: &Path) -> bool {
    let names_lane = |path: &Path| path == lane || path.parent() == Some(lane);
    !lane.as_os_str().is_empty()
        && steps.iter().any(|step| {
            let in_lane = step.folders.iter().any(|folder| names_lane(folder));
            step.lines.iter().any(|words| {
                runs_ignored_tests(words)
                    && (in_lane || words.iter().any(|word| names_lane(&plain(Path::new(word)))))
            })
        })
}

/// Whether a command's words run ignored tests: nextest's `--run-ignored`
/// with any value but `default`, or `cargo test`'s `--ignored` or
/// `--include-ignored`.
fn runs_ignored_tests(words: &[String]) -> bool {
    words
        .iter()
        .enumerate()
        .any(|(at, word)| match word.as_str() {
            "--ignored" | "--include-ignored" => true,
            "--run-ignored" => words.get(at + 1).is_some_and(|value| value != "default"),
            _ => false,
        })
}

#[cfg(test)]
#[path = "roadmap.tests.rs"]
mod tests;
