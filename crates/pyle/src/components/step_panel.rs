//! A step panel: a walkthrough, one step at a time.

use leptos::prelude::*;

use super::{Code, classes, picked_of};

/// The step panel's rules, which [`crate::stylesheet`] puts in `@layer
/// pyle`. A `display` on every `.pyle-step` would show the hidden ones, so
/// the rule that lays a step out leaves them out.
pub(crate) const CSS: &str = include_str!("step_panel.css");

/// A step of a [`StepPanel`]: what it does, its code, and an image of what
/// it saw, such as the screenshot a test took there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What the step does, in a few words. The panel numbers it.
    pub label: &'static str,
    /// The step's code: plain text ([`Code::text`]), or [`Code::html`].
    pub code: Code,
    /// The image's address. One with no leading slash
    /// (`receipts/steps/01.png`) is read against the page's own folder, so
    /// each deployed version shows the images deployed with it.
    pub image: &'static str,
    /// What the image shows, for a reader who cannot see it.
    pub alt: &'static str,
}

/// A step panel: a walkthrough of something that happens in steps, such as
/// a test driving a page, in the room of one step. The steps are a numbered
/// list of buttons, and the one picked shows its code beside an image of
/// what it saw, or above it where the panel has no room for two columns of
/// 20rem, as on a phone. Previous and Next go through them in order. The first is the one shown when the page
/// opens.
///
/// The code and the image are each 18rem tall whatever they hold, so the
/// page under the panel does not move from one step to the next. Longer
/// code scrolls in its box, and the whole image is drawn in its own shape.
/// An image is fetched once its step is shown.
///
/// The panel has no heading of its own, so it goes in a
/// [`crate::Section`], after a line that says what the steps are of:
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Code, Prose, Section, Step, StepPanel};
///
/// # const WALK_01_RS: &str = "";
/// # const WALK_02_RS: &str = "";
/// # let _ = || {
/// view! {
///     <Section id="walkthrough" title="Watch the test drive the page">
///         <Prose>"Every deploy runs this test. Step through what it did and saw."</Prose>
///         <StepPanel steps=vec![
///             Step {
///                 label: "Wait for the page",
///                 code: Code::html(WALK_01_RS),
///                 image: "receipts/steps/01.png",
///                 alt: "The page's hero",
///             },
///             Step {
///                 label: "Pick the Python tab",
///                 code: Code::html(WALK_02_RS),
///                 image: "receipts/steps/02.png",
///                 alt: "The code tabs, on Python",
///             },
///         ] />
///     </Section>
/// }
/// # };
/// ```
#[component]
pub fn StepPanel(
    /// The steps, in order. With none, nothing is drawn. When the steps
    /// change, the step in the place picked stays shown, or the last step
    /// once fewer remain.
    #[prop(into)]
    steps: Signal<Vec<Step>>,
    /// Classes for the panel, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let count = Memo::new(move |_| steps.with(Vec::len));
    let (picked, shown) = picked_of(count.into());
    let class = classes("pyle-step-panel", &class);

    let button = move |index: usize, label: &'static str| {
        view! {
            <li>
                <button
                    type="button"
                    class="pyle-step-button"
                    aria-current=move || (shown.get() == index).then_some("step")
                    on:click=move |_| picked.set(index)
                >
                    {format!("{}. {label}", index + 1)}
                </button>
            </li>
        }
    };
    let panel = move |index: usize, step: Step| {
        view! {
            <div
                class="pyle-step"
                role="group"
                aria-label=step.label
                hidden=move || shown.get() != index
            >
                {step.code.boxed(None)}
                // `loading` goes before `src`: attributes are set in this order,
                // and a browser may fetch the image as `src` is set.
                <img class="pyle-step-image" loading="lazy" src=step.image alt=step.alt />
            </div>
        }
    };
    // Off, a button says so with `aria-disabled`: `disabled` would drop the
    // keyboard's focus as the last step is reached.
    let go = move |words: &'static str, to: Memo<Option<usize>>| {
        view! {
            <button
                type="button"
                class="pyle-step-move"
                aria-disabled=move || to.get().is_none().to_string()
                on:click=move |_| {
                    if let Some(step) = to.get_untracked() {
                        picked.set(step);
                    }
                }
            >
                {words}
            </button>
        }
    };
    let before = Memo::new(move |_| step_before(shown.get()));
    let after = Memo::new(move |_| step_after(shown.get(), count.get()));

    move || {
        let steps = steps.get();
        (!steps.is_empty()).then(|| {
            let buttons = steps
                .iter()
                .enumerate()
                .map(|(index, step)| button(index, step.label))
                .collect_view();
            let panels = steps
                .into_iter()
                .enumerate()
                .map(|(index, step)| panel(index, step))
                .collect_view();
            view! {
                <div class=class.clone()>
                    <ol class="pyle-step-list">{buttons}</ol>
                    {panels}
                    <div class="pyle-step-controls">
                        {go("Previous", before)}
                        <span role="status">
                            {move || format!("Step {} of {}", shown.get() + 1, count.get())}
                        </span>
                        {go("Next", after)}
                    </div>
                </div>
            }
        })
    }
}

/// The step Previous goes to from the one at `shown`: `None` from the
/// first.
fn step_before(shown: usize) -> Option<usize> {
    shown.checked_sub(1)
}

/// The step Next goes to from the one at `shown`, of `count`: `None` from
/// the last.
fn step_after(shown: usize, count: usize) -> Option<usize> {
    Some(shown + 1).filter(|&next| next < count)
}

#[cfg(test)]
#[path = "step_panel.tests.rs"]
mod tests;
