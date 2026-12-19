//! Which kind of token a piece of code is, from the scopes its syntax gives
//! it.

use std::sync::LazyLock;

use syntect::parsing::Scope;

/// A kind of token, each drawn in its own color of the theme's `Syntax`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    /// A word of the language (`fn`, `let`, `return`), a modifier
    /// (`pub`), an operator written as a word (`and`, `as`), a type Rust's
    /// syntax counts among its words (`u32`, `str`), or a key in a YAML map
    /// or a TOML table. A JSON key is a string.
    Keyword,
    /// A string, its quotes included.
    String,
    /// A comment, its marker included.
    Comment,
    /// A number, a constant of the language (`true`), or an escape in a
    /// string.
    Constant,
    /// The name of a function, where it is defined or called, and a
    /// command in a shell.
    Function,
    /// The name of a type, where it is defined or used, but for the types
    /// a syntax counts among its words (Rust's `u32`), and a TOML table's
    /// name (`[dependencies]`).
    TypeName,
}

impl Token {
    /// Every kind, in the order of `Syntax`'s fields.
    pub const ALL: [Token; 6] = [
        Token::Keyword,
        Token::String,
        Token::Comment,
        Token::Constant,
        Token::Function,
        Token::TypeName,
    ];

    /// The kind's name, as its class and its color's variable end:
    /// `pyle-token-keyword`, `--pyle-syntax-keyword`.
    pub fn name(self) -> &'static str {
        match self {
            Token::Keyword => "keyword",
            Token::String => "string",
            Token::Comment => "comment",
            Token::Constant => "constant",
            Token::Function => "function",
            Token::TypeName => "type-name",
        }
    }

    /// The class a highlighted token carries.
    pub fn class(self) -> String {
        format!("pyle-token-{}", self.name())
    }
}

/// The token a piece of code is, from the stack of scopes it sits in, the
/// outermost first. `None` is code drawn in the block's own color.
pub(crate) fn token(stack: &[Scope], text: &str) -> Option<Token> {
    let rule = stack.iter().rev().find_map(|scope| {
        RULES
            .iter()
            .find(|(prefix, _)| prefix.is_prefix_of(*scope))
            .map(|(_, rule)| *rule)
    })?;
    match rule {
        Rule::Is(token) => Some(token),
        Rule::Operator if text.chars().all(char::is_alphabetic) => Some(Token::Keyword),
        Rule::Operator => None,
    }
}

/// What a scope makes the code in it.
#[derive(Clone, Copy)]
enum Rule {
    /// A token of this kind.
    Is(Token),
    /// An operator: a keyword when it is written as a word (`and`, `as`),
    /// and plain when it is written as signs (`==`).
    Operator,
}

/// What a scope makes the code in it, for each scope that names one. The
/// first rule whose scope is a prefix of the code's scope applies, so an
/// exception comes before the rule it is an exception to.
static RULES: LazyLock<Vec<(Scope, Rule)>> = LazyLock::new(|| {
    [
        ("comment", Rule::Is(Token::Comment)),
        ("string", Rule::Is(Token::String)),
        ("constant", Rule::Is(Token::Constant)),
        // An operator is a keyword to most syntaxes.
        ("keyword.operator", Rule::Operator),
        ("keyword", Rule::Is(Token::Keyword)),
        ("storage", Rule::Is(Token::Keyword)),
        ("entity.name.tag", Rule::Is(Token::Keyword)),
        ("entity.name.function", Rule::Is(Token::Function)),
        ("support.function", Rule::Is(Token::Function)),
        ("variable.function", Rule::Is(Token::Function)),
        ("entity.name.type", Rule::Is(Token::TypeName)),
        ("entity.name.class", Rule::Is(Token::TypeName)),
        ("entity.name.struct", Rule::Is(Token::TypeName)),
        ("entity.name.enum", Rule::Is(Token::TypeName)),
        ("entity.name.table", Rule::Is(Token::TypeName)),
        ("entity.name.trait", Rule::Is(Token::TypeName)),
        ("entity.other.inherited-class", Rule::Is(Token::TypeName)),
        ("support.type", Rule::Is(Token::TypeName)),
        ("support.class", Rule::Is(Token::TypeName)),
    ]
    .into_iter()
    .map(|(scope, rule)| (Scope::new(scope).expect("a scope"), rule))
    .collect()
});

#[cfg(test)]
mod tests {
    use super::*;

    /// The stack of `scopes`, the outermost first.
    fn stack(scopes: &[&str]) -> Vec<Scope> {
        scopes
            .iter()
            .map(|scope| Scope::new(scope).expect("a scope"))
            .collect()
    }

    /// The token a word in `scopes` is.
    fn token_of(scopes: &[&str]) -> Option<Token> {
        token(&stack(scopes), "word")
    }

    #[test]
    fn an_operator_written_as_signs_is_drawn_plain_though_its_syntax_calls_it_a_keyword() {
        assert_eq!(
            token(&stack(&["source.rust", "keyword.operator.rust"]), "=="),
            None
        );
    }

    #[test]
    fn an_operator_written_as_a_word_is_a_keyword() {
        assert_eq!(
            token(
                &stack(&["source.python", "keyword.operator.logical.python"]),
                "and"
            ),
            Some(Token::Keyword)
        );
    }

    #[test]
    fn a_string_s_quote_is_part_of_the_string() {
        assert_eq!(
            token_of(&[
                "source.rust",
                "string.quoted.double.rust",
                "punctuation.definition.string.begin.rust"
            ]),
            Some(Token::String)
        );
    }

    #[test]
    fn a_key_in_a_map_is_a_keyword_though_it_sits_in_a_string() {
        assert_eq!(
            token_of(&[
                "source.yaml",
                "string.unquoted.plain.out.yaml",
                "entity.name.tag.yaml"
            ]),
            Some(Token::Keyword)
        );
    }

    #[test]
    fn a_table_s_name_is_a_type_name() {
        assert_eq!(
            token_of(&[
                "source.toml",
                "meta.tag.table.toml",
                "entity.name.table.toml"
            ]),
            Some(Token::TypeName)
        );
    }

    #[test]
    fn a_piece_no_scope_names_is_drawn_plain() {
        assert_eq!(token_of(&["source.rust", "meta.block.rust"]), None);
    }

    #[test]
    fn a_piece_in_no_scope_is_drawn_plain() {
        assert_eq!(token_of(&[]), None);
    }

    #[test]
    fn the_innermost_scope_that_names_a_token_decides() {
        assert_eq!(
            token_of(&[
                "source.rust",
                "comment.block.rust",
                "string.quoted.double.rust"
            ]),
            Some(Token::String)
        );
    }

    #[test]
    fn each_kind_s_class_is_its_name_after_pyle_token() {
        let classes = Token::ALL.map(Token::class);
        assert_eq!(
            classes,
            [
                "pyle-token-keyword",
                "pyle-token-string",
                "pyle-token-comment",
                "pyle-token-constant",
                "pyle-token-function",
                "pyle-token-type-name",
            ]
        );
    }
}
