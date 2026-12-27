//! An element of this page, cut from the page's own source (`main.rs`) when
//! the site builds, so the example a visitor reads is the code that drew the
//! page.

use crate::walk::dedent;

/// The first element in `source` whose line starts with `open`, through the
/// line that closes it, with the indentation its lines share taken off.
/// `None` when no line starts with `open`, or the element never closes.
pub fn element(source: &str, open: &str) -> Option<String> {
    let mut lines = source
        .lines()
        .skip_while(|line| !line.trim_start().starts_with(open));
    let first = lines.next()?;
    let mut element = vec![first];
    if !first.ends_with("/>") {
        // Its own closing line is the first one indented as it is.
        let indent = &first[..first.len() - first.trim_start().len()];
        loop {
            let line = lines.next()?;
            element.push(line);
            let closes = line
                .strip_prefix(indent)
                .is_some_and(|rest| rest.starts_with("</") || rest.starts_with("/>"));
            if closes {
                break;
            }
        }
    }
    Some(dedent(&element))
}

#[cfg(test)]
mod tests {
    use super::element;

    #[test]
    fn an_element_on_one_line_is_that_line() {
        let source = "view! {\n    <Bar current />\n    <Hero />\n}";

        assert_eq!(element(source, "<Bar"), Some("<Bar current />".to_string()));
    }

    #[test]
    fn an_element_with_children_ends_at_its_own_closing_tag() {
        let source = "
    <Hero title=\"pyle\">
        <Link>
            \"Source\"
        </Link>
    </Hero>
    <Footer />";

        assert_eq!(
            element(source, "<Hero"),
            Some(
                "<Hero title=\"pyle\">\n    <Link>\n        \"Source\"\n    </Link>\n</Hero>"
                    .to_string()
            )
        );
    }

    #[test]
    fn an_element_whose_attributes_take_lines_ends_where_its_tag_does() {
        let source = "    <Roadmap\n        built=roadmap\n    />\n    <Footer />";

        assert_eq!(
            element(source, "<Roadmap"),
            Some("<Roadmap\n    built=roadmap\n/>".to_string())
        );
    }

    /// Git checks the source out with CRLF line endings on Windows.
    #[test]
    fn a_source_with_crlf_line_endings_cuts_to_the_same_code() {
        let source = "    <Hero>\r\n        \"pyle\"\r\n    </Hero>\r\n";

        assert_eq!(
            element(source, "<Hero"),
            Some("<Hero>\n    \"pyle\"\n</Hero>".to_string())
        );
    }

    #[test]
    fn a_line_that_only_mentions_the_element_does_not_start_it() {
        let source = "/// Drawn by <Hero />\n    <Hero title=\"pyle\" />";

        assert_eq!(
            element(source, "<Hero"),
            Some("<Hero title=\"pyle\" />".to_string())
        );
    }

    #[test]
    fn an_element_the_source_lacks_is_none() {
        assert_eq!(element("<Hero />", "<Roadmap"), None);
    }

    #[test]
    fn an_element_that_never_closes_is_none() {
        assert_eq!(element("<Hero>\n    \"pyle\"\n", "<Hero"), None);
    }
}
