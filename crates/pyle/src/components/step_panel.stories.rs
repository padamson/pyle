//! theoria stories for the step panel. Compiled only under the `stories`
//! feature.

use leptos::prelude::*;
use theoria::{Story, StoryArg, story};

use super::code_block_stories::{HIGHLIGHTED, Snippet};
use super::gallery_stories::{StorySite, framed};
use super::{Prose, Section, Step, StepPanel};

/// A wide image of a page: a bar over a title and two buttons.
const PAGE: &str = "data:image/svg+xml,\
    %3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 800 400'%3E\
    %3Crect width='800' height='400' fill='%23f8fafc'/%3E\
    %3Crect width='800' height='48' fill='%231e293b'/%3E\
    %3Crect x='200' y='130' width='400' height='48' rx='6' fill='%23334155'/%3E\
    %3Crect x='250' y='230' width='140' height='48' rx='8' fill='%231d4ed8'/%3E\
    %3Crect x='410' y='230' width='140' height='48' rx='8' fill='%23cbd5e1'/%3E%3C/svg%3E";

/// A square image of a menu, open, with its second line picked.
const MENU: &str = "data:image/svg+xml,\
    %3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 400 400'%3E\
    %3Crect width='400' height='400' fill='%23f8fafc'/%3E\
    %3Crect x='60' y='40' width='280' height='320' rx='8' fill='%23e2e8f0'/%3E\
    %3Crect x='60' y='140' width='280' height='70' fill='%231d4ed8'/%3E%3C/svg%3E";

/// A very wide image: one strip across a page.
const STRIP: &str = "data:image/svg+xml,\
    %3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1200 120'%3E\
    %3Crect width='1200' height='120' fill='%23fef3c7'/%3E\
    %3Crect x='40' y='45' width='760' height='30' rx='6' fill='%2392400e'/%3E%3C/svg%3E";

/// Code longer than its box, in both directions.
const LONG_CODE: &str = "let page = browser.new_page().await?;\n\
    page.goto(\"https://example.com/my-project/\", None).await?;\n\n\
    // The page fetches its versions once it has mounted, so wait for the menu they fill.\n\
    let menu = page.locator(\"#versions\");\n\
    expect(menu.clone())\n    .to_be_visible()\n    .await?;\n\
    expect(page.locator(\"h1\"))\n    .to_have_text(\"My project\")\n    .await?;\n\n\
    let shot = page.screenshot(None).await?;\n\
    std::fs::write(\"receipts/steps/01.png\", shot)?;";

/// A step of a walkthrough of a test, its code highlighted.
fn step(label: &'static str, code: &str, image: &'static str, alt: &'static str) -> Step {
    Step {
        label,
        code: Snippet::in_file("walk.rs", code).to_code(),
        image,
        alt,
    }
}

/// A section of three steps, whose code and images differ in size.
pub(crate) fn sample_walkthrough() -> impl IntoView {
    let steps = vec![
        step(
            "Wait for the page",
            LONG_CODE,
            PAGE,
            "The page's hero, with two buttons",
        ),
        step(
            "Pick an older version",
            "menu.select_option(\"v0.1.0\", None).await?;",
            MENU,
            "The version menu, open on its second line",
        ),
        step(
            "Read the notice",
            "expect(page.locator(\".notice\"))\n    .to_contain_text(\"older version\")\n    .await?;",
            STRIP,
            "The notice across the top of the page",
        ),
    ];
    view! {
        <Section id="walkthrough" title="Watch the test drive the page">
            <Prose>"Each step shows the test's code and what the browser saw."</Prose>
            <StepPanel steps />
        </Section>
    }
}

/// The step panel as `site` shows it: a walkthrough of three steps, in a
/// section.
pub fn for_site(site: StorySite) -> Vec<Story> {
    vec![
        Story::new("Step panel/A walkthrough", move || {
            framed(site.theme, sample_walkthrough())
        })
        .with_description(HIGHLIGHTED),
    ]
}

/// A step as a site writes it, its code a [`Snippet`].
#[derive(Clone, Debug, StoryArg)]
#[story_arg(copy = as_a_site_writes_it, seed = SampleStep::added())]
struct SampleStep {
    /// What the step does.
    label: &'static str,
    /// The step's code, and the file in `snippets/` that holds it.
    code: Snippet,
    /// The gallery's image.
    #[story_arg(skip)]
    image: &'static str,
    /// The file a site would have in its place, for Copy.
    #[story_arg(skip)]
    file: &'static str,
    /// What the image shows.
    alt: &'static str,
}

impl SampleStep {
    /// The step Add gives.
    fn added() -> Self {
        Self {
            label: "Read the notice",
            code: Snippet::in_file("walk_03.rs", "let notice = page.locator(\".notice\");"),
            image: STRIP,
            file: "receipts/steps/03.png",
            alt: "The notice",
        }
    }

    /// What the site hands the panel.
    fn to_step(&self) -> Step {
        Step {
            label: self.label,
            code: self.code.to_code(),
            image: self.image,
            alt: self.alt,
        }
    }
}

/// What a site writes for `step`. The image is the gallery's own, so the
/// copy names a file a site would have.
fn as_a_site_writes_it(step: &SampleStep) -> String {
    format!(
        "Step {{ label: {:?}, code: {}, image: {:?}, alt: {:?} }}",
        step.label,
        super::code_block_stories::as_a_site_writes_it(&step.code),
        step.file,
        step.alt,
    )
}

/// The steps a site gives, to try them before they go into a site. Each
/// has its `label`, its `code` (with the file in `snippets/` that holds
/// it, and an empty file makes it plain text), and its `alt`, what the
/// image shows, which is read out in the image's place. The images stay as
/// they are, since the gallery has no files of a site's. Add and Remove
/// change how many steps there are.
///
/// A site's build highlights its code with `pyle-highlight` and hands each
/// step the result; the gallery runs that step here, in the browser. An
/// edit draws the panel again, and the step picked stays shown.
#[story(
    name = "Step panel/Playground",
    steps = vec![
        SampleStep {
            label: "Wait for the page",
            code: Snippet::in_file("walk_01.rs", "let page = browser.new_page().await?;"),
            image: PAGE,
            file: "receipts/steps/01.png",
            alt: "The page's hero, with two buttons",
        },
        SampleStep {
            label: "Pick an older version",
            code: Snippet::in_file("walk_02.rs", "let menu = page.locator(\"#versions\");"),
            image: MENU,
            file: "receipts/steps/02.png",
            alt: "The version menu, open on its second line",
        },
    ]
)]
fn playground(steps: Signal<Vec<SampleStep>>) -> impl IntoView {
    let steps = Memo::new(move |_| {
        steps.with(|steps| steps.iter().map(SampleStep::to_step).collect::<Vec<_>>())
    });
    framed(
        StorySite::default().theme,
        view! {
            <Section id="playground" title="Watch the test drive the page">
                <StepPanel steps />
            </Section>
        },
    )
}

/// pyle's own gallery: the step panel under the default theme, and the
/// playground.
pub fn stories() -> Vec<Story> {
    let mut stories = for_site(StorySite::default());
    stories.push(playground());
    stories
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_s_label_edited_in_the_playground_is_its_button_s() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("steps").item(0).field("label").set_text("Open it");
            })
        });
        assert_eq!(
            dom.texts("ol button"),
            ["1. Open it", "2. Pick an older version"],
            "{dom}"
        );
    }

    #[test]
    fn a_step_s_alt_edited_in_the_playground_is_its_image_s() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("steps").item(1).field("alt").set_text("A menu");
            })
        });
        assert_eq!(
            dom.attrs("img", "alt"),
            [Some("The page's hero, with two buttons"), Some("A menu")],
            "{dom}"
        );
    }

    #[test]
    fn a_step_s_code_edited_in_the_playground_is_highlighted_in_its_box() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                let code = c.arg("steps").item(1).field("code");
                code.field("code").set_text("let x = \"hi\";");
            })
        });
        let shown = dom.find(".pyle-step[hidden] pre");
        assert_eq!(shown.text_content(), "let x = \"hi\";", "{dom}");
        assert_eq!(shown.texts("span"), ["let", "\"hi\""], "{dom}");
    }

    #[test]
    fn a_step_added_in_the_playground_is_drawn_after_the_others() {
        let dom = leptotes::dom(|| {
            playground().view_after(|c| {
                c.arg("steps").add();
            })
        });
        assert_eq!(
            dom.texts("ol button"),
            [
                "1. Wait for the page",
                "2. Pick an older version",
                "3. Read the notice"
            ],
            "{dom}"
        );
    }

    #[test]
    fn the_playground_copies_each_step_as_a_site_writes_it() {
        let code = playground().controls().arg("steps").code();
        let copy = code.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(
            copy,
            r#"vec![ Step { label: "Wait for the page", code: Code::html(snippets::WALK_01_RS), image: "receipts/steps/01.png", alt: "The page's hero, with two buttons" }, Step { label: "Pick an older version", code: Code::html(snippets::WALK_02_RS), image: "receipts/steps/02.png", alt: "The version menu, open on its second line" }, ]"#
        );
    }
}
