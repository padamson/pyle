//! Highlights a site's code snippets at build time, for pyle's code blocks.
//!
//! A site keeps its snippets as files (`snippets/install.sh`), and its
//! build script turns them into a module of constants, each the file's
//! code as HTML with every token in a span of its kind's class
//! (`pyle-token-keyword`). pyle's stylesheet colors those classes from the
//! theme's `Syntax`, and the site hands a constant to a block through
//! `Code::html`. The site's page gets the HTML and none of the highlighter.
//!
//! ```
//! assert_eq!(
//!     pyle_highlight::highlight("let n = 1;", "rs"),
//!     r#"<span class="pyle-token-keyword">let</span> n = <span class="pyle-token-constant">1</span>;"#
//! );
//! ```
//!
//! A site's `build.rs`, with `pyle-highlight` in its `[build-dependencies]`:
//!
//! ```no_run
//! use std::{env, fs, path::Path};
//!
//! fn main() {
//!     println!("cargo:rerun-if-changed=snippets");
//!     let module = pyle_highlight::snippets("snippets").expect("the snippets folder");
//!     let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("snippets.rs");
//!     fs::write(out, module).expect("write snippets.rs");
//! }
//! ```
//!
//! and the module it writes, in the site's code:
//!
//! ```ignore
//! include!(concat!(env!("OUT_DIR"), "/snippets.rs"));
//! ```

use std::collections::HashMap;
use std::fmt::{self, Write};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use syntect::easy::ScopeRangeIterator;
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};

mod token;

pub use token::Token;
use token::token;

/// syntect's own syntaxes, read once.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);

/// `code` as the HTML inside a code block: each token in a span of its
/// kind's class, and the rest as text, escaped, with its line endings made
/// `\n`. `extension` names the language as a file's extension does (`rs`,
/// `sh`, `yaml`); a language syntect has no syntax for (TOML, Turtle) comes
/// back as escaped text.
pub fn highlight(code: &str, extension: &str) -> String {
    let syntaxes = &*SYNTAXES;
    let syntax = syntaxes
        .find_syntax_by_extension(extension)
        .unwrap_or_else(|| syntaxes.find_syntax_plain_text());
    let mut state = ParseState::new(syntax);
    let mut scopes = ScopeStack::new();
    let mut runs = Vec::new();
    // The syntaxes match each line with its newline, so the last line
    // gets one to parse, taken off again below.
    let code = format!("{}\n", code.replace("\r\n", "\n"));
    for line in code.split_inclusive('\n') {
        let ops = state
            .parse_line(line, syntaxes)
            .expect("syntect parses every line of its own syntaxes");
        for (range, op) in ScopeRangeIterator::new(&ops, line) {
            scopes
                .apply(op)
                .expect("syntect's scopes open before they close");
            let text = &line[range];
            let kind = token(scopes.as_slice(), text);
            // A line's newline ends its last piece, and no token holds it.
            match text.strip_suffix('\n') {
                Some(text) => {
                    extend(&mut runs, kind, text);
                    extend(&mut runs, None, "\n");
                }
                None => extend(&mut runs, kind, text),
            }
        }
    }
    if let Some((None, last)) = runs.last_mut() {
        last.pop();
    }
    runs.into_iter()
        .map(|(kind, text)| {
            let text = html_escape::encode_text(&text);
            match kind {
                Some(token) => format!(r#"<span class="{}">{text}</span>"#, token.class()),
                None => text.into_owned(),
            }
        })
        .collect()
}

/// Adds `text` of `kind` to the last run when that run is of the same
/// kind, and as a run of its own otherwise.
fn extend(runs: &mut Vec<(Option<Token>, String)>, kind: Option<Token>, text: &str) {
    match runs.last_mut() {
        Some((last, run)) if *last == kind => run.push_str(text),
        _ if text.is_empty() => {}
        _ => runs.push((kind, text.to_string())),
    }
}

/// Why [`snippets`] could not make its module, naming the file or folder at
/// fault.
#[derive(Debug)]
pub enum Error {
    /// The folder, or a file in it, could not be read.
    Read {
        /// The folder or the file.
        path: PathBuf,
        /// What reading it gave.
        source: io::Error,
    },
    /// A file's name starts with a digit, which a Rust constant's cannot.
    NotAName {
        /// The file.
        file: PathBuf,
    },
    /// Two files' names make one constant's (`a-b.sh` and `a_b.sh`).
    SameName {
        /// The constant both would be.
        constant: String,
        /// The two files, in the order of their names.
        files: [PathBuf; 2],
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Error::NotAName { file } => write!(
                f,
                "{} starts with a digit, which a constant's name cannot",
                file.display()
            ),
            Error::SameName {
                constant,
                files: [first, second],
            } => write!(
                f,
                "{} and {} would both be the constant {constant}",
                first.display(),
                second.display()
            ),
        }
    }
}

// No `source`: `Display` already prints the cause of a `Read` error, and a
// reporter that walks the chain would print it twice.
impl std::error::Error for Error {}

/// A Rust module of one constant per file in `dir`, in the order of their
/// names, each the file's code highlighted for its extension, with its
/// line endings made `\n` and the newlines at its end taken off. A
/// constant is named for its file, upper case, with each character Rust
/// does not take in a name made `_`: `install-dev.sh` is `INSTALL_DEV_SH`.
/// A folder inside `dir` and a hidden file (`.DS_Store`) are left out.
pub fn snippets(dir: impl AsRef<Path>) -> Result<String, Error> {
    let dir = dir.as_ref();
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).map_err(read_at(dir))? {
        let path = entry.map_err(read_at(dir))?.path();
        let hidden = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with('.'));
        if path.is_file() && !hidden {
            paths.push(path);
        }
    }
    paths.sort();
    let mut named: HashMap<String, PathBuf> = HashMap::new();
    let mut module = String::new();
    for path in paths {
        let constant = constant_name(&path);
        if constant.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(Error::NotAName { file: path });
        }
        if let Some(first) = named.get(&constant) {
            return Err(Error::SameName {
                constant,
                files: [first.clone(), path],
            });
        }
        let code = fs::read_to_string(&path).map_err(read_at(&path))?;
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let html = highlight(code.trim_end_matches(['\r', '\n']), extension);
        writeln!(module, "pub const {constant}: &str = {html:?};")
            .expect("a String takes every write");
        named.insert(constant, path);
    }
    Ok(module)
}

fn read_at(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    move |source| Error::Read {
        path: path.to_owned(),
        source,
    }
}

/// The name of the constant that holds the snippet at `path`.
fn constant_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}
