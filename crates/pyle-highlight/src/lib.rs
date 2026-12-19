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

/// bat's syntaxes, through two-face, read once: syntect's own and more,
/// TOML among them.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

/// `code` as the HTML inside a code block: each token in a span of its
/// kind's class, and the rest as text, escaped, with its line endings made
/// `\n`. `extension` names the language as a file's extension does (`rs`,
/// `sh`, `toml`, `yaml`); a language with no syntax here (Turtle) comes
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
    /// No constant can be named for a file ([`NoConstant::NotAName`]).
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
            Error::NotAName { file } => {
                write!(f, "no constant can be named for {}", file.display())
            }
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
/// line endings made `\n` and the newlines at its end taken off. Each
/// constant is named by [`constant_name`], which leaves out a hidden file
/// (`.DS_Store`). A folder inside `dir` is left out too.
pub fn snippets(dir: impl AsRef<Path>) -> Result<String, Error> {
    let dir = dir.as_ref();
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).map_err(read_at(dir))? {
        let path = entry.map_err(read_at(dir))?.path();
        if path.is_file() {
            paths.push(path);
        }
    }
    paths.sort();
    let mut named: HashMap<String, PathBuf> = HashMap::new();
    let mut module = String::new();
    for path in paths {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let constant = match constant_name(&name) {
            Ok(constant) => constant,
            Err(NoConstant::Hidden) => continue,
            Err(NoConstant::NotAName | NoConstant::NotAFileName) => {
                return Err(Error::NotAName { file: path });
            }
        };
        if let Some(first) = named.get(&constant) {
            return Err(Error::SameName {
                constant,
                files: [first.clone(), path],
            });
        }
        let code = fs::read_to_string(&path).map_err(read_at(&path))?;
        let html = highlight_file(&path, &code);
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

/// The code of the file at `path` as [`snippets`] highlights it: for the
/// file's extension, or its whole name where it has none (`Makefile`),
/// with the newlines at its end taken off.
///
/// ```
/// assert_eq!(
///     pyle_highlight::highlight_file("snippets/main.rs", "let n = 1;\n"),
///     pyle_highlight::highlight("let n = 1;", "rs")
/// );
/// ```
pub fn highlight_file(path: impl AsRef<Path>, code: &str) -> String {
    let path = path.as_ref();
    let language = path
        .extension()
        .or_else(|| path.file_name())
        .and_then(|e| e.to_str())
        .unwrap_or("");
    highlight(code.trim_end_matches(['\r', '\n']), language)
}

/// Why [`snippets`] makes no constant for a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoConstant {
    /// A hidden file (`.env`), which [`snippets`] leaves out.
    Hidden,
    /// A name with a folder in it (`ci/deploy.yml`), or no name at all:
    /// [`snippets`] reads only the files in its own folder.
    NotAFileName,
    /// A name that makes no Rust name: one that starts with a digit
    /// (`404.html`), or makes `_` alone (`-`). [`snippets`] refuses its
    /// file.
    NotAName,
}

impl fmt::Display for NoConstant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NoConstant::Hidden => "a hidden file is left out",
            NoConstant::NotAFileName => "only a file in the snippets folder is read",
            NoConstant::NotAName => "no constant can be named for the file",
        })
    }
}

impl std::error::Error for NoConstant {}

/// The name of the constant [`snippets`] makes for the file named
/// `file_name` in its folder: the name upper case, with each character but
/// an ASCII letter or digit made `_`.
///
/// ```
/// use pyle_highlight::{NoConstant, constant_name};
///
/// assert_eq!(constant_name("install-dev.sh"), Ok("INSTALL_DEV_SH".to_string()));
/// assert_eq!(constant_name("404.html"), Err(NoConstant::NotAName));
/// ```
pub fn constant_name(file_name: &str) -> Result<String, NoConstant> {
    if Path::new(file_name).file_name() != Some(file_name.as_ref()) {
        return Err(NoConstant::NotAFileName);
    }
    if file_name.starts_with('.') {
        return Err(NoConstant::Hidden);
    }
    let constant: String = file_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();
    if constant == "_" || constant.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(NoConstant::NotAName);
    }
    Ok(constant)
}
