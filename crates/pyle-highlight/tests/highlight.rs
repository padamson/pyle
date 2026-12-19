//! `highlight`, called as a site's build script calls it.

use pyle_highlight::highlight;

#[test]
fn each_token_is_wrapped_in_the_class_of_its_kind() {
    assert_eq!(
        highlight("fn main() {}", "rs"),
        r#"<span class="pyle-token-keyword">fn</span> <span class="pyle-token-function">main</span>() {}"#
    );
}

// A string's quotes and its letters are three pieces to the parser.
#[test]
fn neighbouring_pieces_of_one_kind_share_a_span() {
    assert_eq!(
        highlight(r#"let s = "ab";"#, "rs"),
        r#"<span class="pyle-token-keyword">let</span> s = <span class="pyle-token-string">"ab"</span>;"#
    );
}

#[test]
fn the_code_s_text_is_escaped() {
    assert_eq!(
        highlight(r#"a < b && "<""#, "rs"),
        r#"a &lt; b &amp;&amp; <span class="pyle-token-string">"&lt;"</span>"#
    );
}

#[test]
fn code_in_a_language_with_no_syntax_is_escaped_text() {
    assert_eq!(
        highlight("<#pyle> a <#Library> .", "ttl"),
        "&lt;#pyle&gt; a &lt;#Library&gt; ."
    );
}

#[test]
fn a_toml_key_is_a_keyword_and_its_value_a_string() {
    assert_eq!(
        highlight("pyle = { rev = \"<sha>\" }", "toml"),
        r#"<span class="pyle-token-keyword">pyle</span> = { <span class="pyle-token-keyword">rev</span> = <span class="pyle-token-string">"&lt;sha&gt;"</span> }"#
    );
}

#[test]
fn a_toml_table_s_name_is_a_type_name() {
    assert_eq!(
        highlight("[dependencies]", "toml"),
        r#"[<span class="pyle-token-type-name">dependencies</span>]"#
    );
}

#[test]
fn the_code_keeps_its_lines_and_gains_no_newline() {
    assert_eq!(highlight("a\n\nb", "txt"), "a\n\nb");
}

#[test]
fn a_windows_line_ending_comes_out_as_a_newline() {
    assert_eq!(
        highlight("// c\r\nx", "rs"),
        "<span class=\"pyle-token-comment\">// c</span>\nx"
    );
}

#[test]
fn an_operator_written_as_a_word_is_a_keyword_and_one_written_as_a_sign_is_not() {
    assert_eq!(
        highlight("a and b == c", "py"),
        r#"a <span class="pyle-token-keyword">and</span> b == c"#
    );
}

#[test]
fn a_comment_runs_to_the_end_of_its_line_and_no_further() {
    assert_eq!(
        highlight("// c\nx", "rs"),
        "<span class=\"pyle-token-comment\">// c</span>\nx"
    );
}

/// The class of the span around `word` in `code` highlighted for
/// `extension`, or `None` when `word` is drawn plain.
fn kind_of(code: &str, extension: &str, word: &str) -> Option<String> {
    let html = highlight(code, extension);
    let end = html.find(&format!("\">{word}</span>"))?;
    let start = html[..end].rfind("class=\"")? + "class=\"".len();
    Some(html[start..end].to_string())
}

#[test]
fn a_rust_modifier_is_a_keyword() {
    assert_eq!(
        kind_of("pub fn f() {}", "rs", "pub").as_deref(),
        Some("pyle-token-keyword")
    );
}

#[test]
fn a_python_flow_word_is_a_keyword() {
    assert_eq!(
        kind_of("return 1", "py", "return").as_deref(),
        Some("pyle-token-keyword")
    );
}

#[test]
fn rust_s_own_types_are_keywords() {
    assert_eq!(
        kind_of("let n: u32 = 1;", "rs", "u32").as_deref(),
        Some("pyle-token-keyword")
    );
}

#[test]
fn an_operator_written_as_a_word_in_rust_is_a_keyword() {
    assert_eq!(
        kind_of("x as u8", "rs", "as").as_deref(),
        Some("pyle-token-keyword")
    );
}

#[test]
fn a_key_in_a_yaml_map_is_a_keyword() {
    assert_eq!(
        kind_of("key: value", "yaml", "key").as_deref(),
        Some("pyle-token-keyword")
    );
}

#[test]
fn a_value_in_a_yaml_map_is_a_string() {
    assert_eq!(
        kind_of("key: value", "yaml", "value").as_deref(),
        Some("pyle-token-string")
    );
}

#[test]
fn a_key_in_a_json_object_is_a_string() {
    assert_eq!(
        kind_of(r#"{"key": 1}"#, "json", r#""key""#).as_deref(),
        Some("pyle-token-string")
    );
}

#[test]
fn a_number_is_a_constant() {
    assert_eq!(
        kind_of(r#"{"key": 1}"#, "json", "1").as_deref(),
        Some("pyle-token-constant")
    );
}

#[test]
fn a_constant_of_the_language_is_a_constant() {
    assert_eq!(
        kind_of("let t = true;", "rs", "true").as_deref(),
        Some("pyle-token-constant")
    );
}

#[test]
fn an_escape_in_a_string_is_a_constant() {
    assert_eq!(
        kind_of(r#"let s = "a\nb";"#, "rs", r"\n").as_deref(),
        Some("pyle-token-constant")
    );
}

#[test]
fn a_shell_comment_is_a_comment() {
    assert_eq!(
        kind_of("cargo add x # one crate", "sh", "# one crate").as_deref(),
        Some("pyle-token-comment")
    );
}

#[test]
fn a_command_in_a_shell_is_a_function() {
    assert_eq!(
        kind_of("cargo add x", "sh", "cargo").as_deref(),
        Some("pyle-token-function")
    );
}

#[test]
fn a_function_python_provides_is_a_function() {
    assert_eq!(
        kind_of("print(x)", "py", "print").as_deref(),
        Some("pyle-token-function")
    );
}

#[test]
fn a_function_s_name_where_it_is_called_in_rust_is_a_function() {
    assert_eq!(
        kind_of("s.len()", "rs", "len").as_deref(),
        Some("pyle-token-function")
    );
}

#[test]
fn a_struct_s_name_is_a_type_name() {
    assert_eq!(
        kind_of("struct Page;", "rs", "Page").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn an_enum_s_name_is_a_type_name() {
    assert_eq!(
        kind_of("enum Kind {}", "rs", "Kind").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_trait_s_name_is_a_type_name() {
    assert_eq!(
        kind_of("trait Draw {}", "rs", "Draw").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_type_alias_s_name_is_a_type_name() {
    assert_eq!(
        kind_of("type Id = u32;", "rs", "Id").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_type_of_rust_s_library_is_a_type_name() {
    assert_eq!(
        kind_of("let s: String = t;", "rs", "String").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_java_class_s_name_is_a_type_name() {
    assert_eq!(
        kind_of("class Page {}", "java", "Page").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_java_interface_s_name_is_a_type_name() {
    assert_eq!(
        kind_of("interface Draw {}", "java", "Draw").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_class_of_java_s_library_is_a_type_name() {
    assert_eq!(
        kind_of("String s;", "java", "String").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_class_a_python_class_extends_is_a_type_name() {
    assert_eq!(
        kind_of("class Page(Base):\n    pass", "py", "Base").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_generic_type_in_c_sharp_is_a_type_name() {
    assert_eq!(
        kind_of("var l = new List<int>();", "cs", "List").as_deref(),
        Some("pyle-token-type-name")
    );
}

#[test]
fn a_variable_is_drawn_plain() {
    assert_eq!(kind_of("let n = m;", "rs", "m"), None);
}
