//! `snippets`, on a folder of snippets as a site keeps them.

use std::error::Error as _;
use std::fs;
use std::io::ErrorKind;

use pyle_highlight::{Error, snippets};
use tempfile::TempDir;

/// A folder holding each `(name, code)` as a file.
fn folder(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().expect("a temporary folder");
    for (name, code) in files {
        fs::write(dir.path().join(name), code).expect("write a snippet");
    }
    dir
}

#[test]
fn a_snippet_is_a_constant_named_for_its_file_holding_its_highlighted_code() {
    let dir = folder(&[("install-dev.sh", "cargo add x\n")]);
    assert_eq!(
        snippets(dir.path()).expect("the module"),
        "pub const INSTALL_DEV_SH: &str = \
         \"<span class=\\\"pyle-token-function\\\">cargo</span> add x\";\n"
    );
}

#[test]
fn the_constants_follow_the_order_of_their_file_names() {
    let dir = folder(&[("b.txt", "2"), ("a.txt", "1")]);
    assert_eq!(
        snippets(dir.path()).expect("the module"),
        "pub const A_TXT: &str = \"1\";\npub const B_TXT: &str = \"2\";\n"
    );
}

// A backslash or a quote in the code would end a raw string a site wrote
// with too few `#`s.
#[test]
fn a_snippet_s_backslashes_and_quotes_are_escaped_in_its_constant() {
    let dir = folder(&[("path.txt", r#"C:\ "x""#)]);
    assert_eq!(
        snippets(dir.path()).expect("the module"),
        "pub const PATH_TXT: &str = \"C:\\\\ \\\"x\\\"\";\n"
    );
}

#[test]
fn a_folder_inside_the_snippets_is_left_out() {
    let dir = folder(&[("a.txt", "1")]);
    fs::create_dir(dir.path().join("drafts")).expect("make a folder");
    assert_eq!(
        snippets(dir.path()).expect("the module"),
        "pub const A_TXT: &str = \"1\";\n"
    );
}

#[test]
fn a_folder_that_is_not_there_is_not_found_naming_it() {
    let dir = TempDir::new().expect("a temporary folder");
    let missing = dir.path().join("snippets");
    let err = snippets(&missing).expect_err("no folder");
    assert!(
        matches!(&err, Error::Read { path, source } if *path == missing && source.kind() == ErrorKind::NotFound),
        "{err:?}"
    );
}

// Finder leaves a binary `.DS_Store` in a folder it opens, and an editor
// leaves a swap file.
#[test]
fn a_hidden_file_in_the_snippets_is_left_out() {
    let dir = folder(&[("a.txt", "1")]);
    fs::write(dir.path().join(".DS_Store"), [0x00, 0xff, 0xfe, 0x01]).expect("write a hidden file");
    assert_eq!(
        snippets(dir.path()).expect("the module"),
        "pub const A_TXT: &str = \"1\";\n"
    );
}

#[test]
fn a_snippet_with_windows_line_endings_has_newlines_in_its_constant() {
    let dir = folder(&[("a.txt", "1\r\n2\r\n")]);
    assert_eq!(
        snippets(dir.path()).expect("the module"),
        "pub const A_TXT: &str = \"1\\n2\";\n"
    );
}

#[test]
fn a_file_whose_name_starts_with_a_digit_is_refused_naming_it() {
    let dir = folder(&[("1-install.sh", "cargo add x")]);
    let err = snippets(dir.path()).expect_err("no constant can be named for it");
    assert!(
        matches!(&err, Error::NotAName { file } if file.ends_with("1-install.sh")),
        "{err:?}"
    );
}

#[test]
fn two_files_named_for_one_constant_are_refused_naming_both() {
    let dir = folder(&[("a-b.sh", "1"), ("a_b.sh", "2")]);
    let err = snippets(dir.path()).expect_err("one name for two files");
    assert!(
        matches!(
            &err,
            Error::SameName { constant, files: [first, second] }
                if constant == "A_B_SH" && first.ends_with("a-b.sh") && second.ends_with("a_b.sh")
        ),
        "{err:?}"
    );
}

#[test]
fn a_snippet_that_is_not_text_is_unreadable_naming_it() {
    let dir = folder(&[]);
    fs::write(dir.path().join("logo.png"), [0x89, 0xff, 0xfe]).expect("write a picture");
    let err = snippets(dir.path()).expect_err("no text in it");
    assert!(
        matches!(&err, Error::Read { path, source } if path.ends_with("logo.png") && source.kind() == ErrorKind::InvalidData),
        "{err:?}"
    );
}

// A build script's `expect` prints it, so it is what the site's author
// reads.
#[test]
fn the_error_for_two_files_named_for_one_constant_says_which_and_what() {
    let dir = folder(&[("a-b.sh", "1"), ("a_b.sh", "2")]);
    let err = snippets(dir.path()).expect_err("one name for two files");
    assert_eq!(
        err.to_string(),
        format!(
            "{} and {} would both be the constant A_B_SH",
            dir.path().join("a-b.sh").display(),
            dir.path().join("a_b.sh").display()
        )
    );
}

#[test]
fn the_error_for_a_file_named_with_a_digit_first_says_which() {
    let dir = folder(&[("1.sh", "1")]);
    let err = snippets(dir.path()).expect_err("no constant can be named for it");
    assert_eq!(
        err.to_string(),
        format!(
            "{} starts with a digit, which a constant's name cannot",
            dir.path().join("1.sh").display()
        )
    );
}

#[test]
fn the_error_for_a_folder_that_is_not_there_says_which() {
    let dir = folder(&[]);
    let missing = dir.path().join("snippets");
    let err = snippets(&missing).expect_err("no folder");
    let Error::Read { source, .. } = &err else {
        panic!("{err:?}")
    };
    assert_eq!(
        err.to_string(),
        format!("cannot read {}: {source}", missing.display())
    );
}

// `Display` prints the cause, so a reporter that walks the chain would
// print it twice.
#[test]
fn an_unreadable_folder_s_error_has_no_source() {
    let dir = folder(&[]);
    let err = snippets(dir.path().join("snippets")).expect_err("no folder");
    assert!(err.source().is_none(), "{err:?}");
}
