//! The walkthrough's steps, cut from the source of the test that takes the
//! walk (`crates/pyle-e2e/tests/site.rs`) when the site builds, so the code
//! a step shows is the code that ran.

/// What a line that starts a step begins with, before the step's label.
pub const STEP: &str = "// Step: ";

/// The call that takes a step's picture, which ends its code.
const SHOOT: &str = "shoot(";

/// A step of the walk.
#[derive(Debug, PartialEq, Eq)]
pub struct Cut<'a> {
    /// What the step does.
    pub label: &'a str,
    /// The file its picture is written to.
    pub picture: &'a str,
    /// Its code, with the indentation its lines share taken off.
    pub code: String,
}

/// Why the steps cannot be cut from a source.
#[derive(Debug, PartialEq, Eq)]
pub enum Error<'a> {
    /// The source has no step.
    NoSteps,
    /// The step with this label takes no picture.
    NoPicture(&'a str),
}

/// The steps in `source`, in order: each from its `// Step: <label>` line to
/// the `shoot(` line that names its picture. Lines between one step's
/// picture and the next step are left out.
pub fn cut(source: &str) -> Result<Vec<Cut<'_>>, Error<'_>> {
    let mut steps = Vec::new();
    let mut open: Option<(&str, Vec<&str>)> = None;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if let Some(label) = trimmed.strip_prefix(STEP) {
            if let Some((unfinished, _)) = open.replace((label, Vec::new())) {
                return Err(Error::NoPicture(unfinished));
            }
        } else if trimmed.starts_with(SHOOT) {
            if let Some((label, lines)) = open.take() {
                let picture = trimmed.split('"').nth(1).ok_or(Error::NoPicture(label))?;
                steps.push(Cut {
                    label,
                    picture,
                    code: dedent(&lines),
                });
            }
        } else if let Some((_, lines)) = &mut open {
            lines.push(line);
        }
    }
    match open {
        Some((label, _)) => Err(Error::NoPicture(label)),
        None if steps.is_empty() => Err(Error::NoSteps),
        None => Ok(steps),
    }
}

/// `lines` as one text, with the indentation they share taken off.
pub fn dedent(lines: &[&str]) -> String {
    let shared = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|line| line.get(shared..).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::{Cut, Error, cut};

    #[test]
    fn a_step_is_the_code_between_its_label_and_its_picture() {
        let source = "\
        // Step: Open the page
        page.goto(url).await?;
        shoot(page, &steps.join(\"01.png\"), None).await?;
";

        assert_eq!(
            cut(source),
            Ok(vec![Cut {
                label: "Open the page",
                picture: "01.png",
                code: "page.goto(url).await?;".to_string(),
            }])
        );
    }

    #[test]
    fn a_step_s_code_keeps_the_indentation_within_it() {
        let source = "
    // Step: Pick a tab
    page.locator(tab)
        .click()
\x20
        .await?;
    shoot(page, \"01.png\")";

        let steps = cut(source).expect("the step is cut");

        assert_eq!(
            steps[0].code,
            "page.locator(tab)\n    .click()\n\n    .await?;"
        );
    }

    #[test]
    fn code_between_a_picture_and_the_next_step_is_left_out() {
        let source = "
    // Step: One
    one();
    shoot(page, \"01.png\");
    between();

    // Step: Two
    two();
    shoot(page, \"02.png\", Some(\"#deploy\"));
    after();";

        let steps = cut(source).expect("both steps are cut");

        assert_eq!(
            steps
                .iter()
                .map(|step| (step.picture, step.code.as_str()))
                .collect::<Vec<_>>(),
            [("01.png", "one();"), ("02.png", "two();")]
        );
    }

    /// Git checks the test out with CRLF line endings on Windows.
    #[test]
    fn a_source_with_crlf_line_endings_cuts_to_the_same_code() {
        let source = "// Step: One\r\none();\r\ntwo();\r\nshoot(\"01.png\");\r\n";

        let steps = cut(source).expect("the step is cut");

        assert_eq!(
            (steps[0].label, steps[0].code.as_str()),
            ("One", "one();\ntwo();")
        );
    }

    #[test]
    fn a_step_with_no_picture_before_the_next_is_refused() {
        let source = "// Step: One\none();\n// Step: Two\nshoot(\"02.png\");";

        assert_eq!(cut(source), Err(Error::NoPicture("One")));
    }

    #[test]
    fn a_last_step_with_no_picture_is_refused() {
        assert_eq!(cut("// Step: One\none();"), Err(Error::NoPicture("One")));
    }

    #[test]
    fn a_picture_whose_file_is_not_on_its_line_is_refused() {
        let source = "// Step: One\none();\nshoot(\n    \"01.png\",\n);";

        assert_eq!(cut(source), Err(Error::NoPicture("One")));
    }

    #[test]
    fn a_source_with_no_step_is_refused() {
        assert_eq!(cut("one();\nshoot(\"01.png\");"), Err(Error::NoSteps));
    }
}
