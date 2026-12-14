//! Blocks of code behind a row of tabs, one shown at a time.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::{Code, classes};

/// The tabs' rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("code_tabs.css");

/// Code tabs: several blocks of code in the room of one. A tab is one of a
/// row of labels above the box, and picking it shows its code there. The
/// first tab is the one shown when the page opens.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::{Code, CodeTabs};
///
/// # const MODEL_C4: &str = "";
/// # let _ = || {
/// view! {
///     <CodeTabs tabs=vec![
///         ("survey", "asbuilt survey > model.c4".into()),
///         ("model.c4", Code::html(MODEL_C4)),
///     ] />
/// }
/// # };
/// ```
#[component]
pub fn CodeTabs(
    /// Each tab's label and its code, in the order the tabs are drawn. A
    /// tab carries its label as `data-lang`, which a site's tests find it
    /// by. With no tabs, nothing is drawn. When the tabs change, the tab in
    /// the place picked stays shown, or the last tab once fewer remain.
    #[prop(into)]
    tabs: Signal<Vec<(&'static str, Code)>>,
    /// Classes for the tabs, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let picked = RwSignal::new(0_usize);
    let shown = Memo::new(move |_| tab_shown(picked.get(), tabs.with(Vec::len)));
    // Once the tabs end before the one picked, the last is picked, so a tab
    // added later is not shown in its place.
    Effect::new(move || picked.set(shown.get()));
    let labels = Memo::new(move |_| {
        tabs.with(|tabs| tabs.iter().map(|&(label, _)| label).collect::<Vec<_>>())
    });
    let frame = NodeRef::<leptos::html::Div>::new();
    let tablist = NodeRef::<leptos::html::Div>::new();
    let pick = move |index: usize| {
        // Two tabs whose code is of one kind are drawn in the same `<pre>`,
        // which would keep how far the last one was scrolled.
        if let Some(panel) = frame
            .get_untracked()
            .and_then(|frame| frame.last_element_child())
        {
            panel.set_scroll_left(0);
        }
        picked.set(index);
    };
    let row = move || {
        labels.with(|labels| {
            labels
                .iter()
                .copied()
                .enumerate()
                .map(|(index, label)| {
                    view! {
                        <button
                            type="button"
                            role="tab"
                            class="pyle-code-tab"
                            data-lang=label
                            aria-selected=move || (shown.get() == index).to_string()
                            tabindex=move || if shown.get() == index { "0" } else { "-1" }
                            on:click=move |_| pick(index)
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()
        })
    };
    let keydown = move |ev: leptos::ev::KeyboardEvent| {
        let count = tabs.with_untracked(Vec::len);
        let Some(next) = tab_for_key(&ev.key(), shown.get_untracked(), count) else {
            return;
        };
        ev.prevent_default();
        pick(next);
        if let Some(button) = tablist
            .get_untracked()
            .and_then(|tablist| tablist.children().item(next as u32))
            .and_then(|button| button.dyn_into::<leptos::web_sys::HtmlElement>().ok())
        {
            let _ = button.focus();
        }
    };
    let panel = move || {
        tabs.with(|tabs| tabs.get(shown.get()).cloned())
            .map(|(label, code)| code.boxed(Some(label)))
    };
    let class = classes("pyle-code-tabs", &class);
    let any = Memo::new(move |_| tabs.with(|tabs| !tabs.is_empty()));
    move || {
        any.get().then(|| {
            view! {
                <div class=class.clone() node_ref=frame>
                    <div
                        role="tablist"
                        class="pyle-code-tablist"
                        node_ref=tablist
                        on:keydown=keydown
                    >
                        {row}
                    </div>
                    {panel}
                </div>
            }
        })
    }
}

/// The tab shown in a row of `count` tabs with the tab at `picked` picked:
/// that one, or the last tab once the row ends before it.
fn tab_shown(picked: usize, count: usize) -> usize {
    picked.min(count.saturating_sub(1))
}

/// The tab a press of `key` picks in a row of `count` tabs, with the tab
/// at `shown` picked, as the arrow keys, Home, and End move in a row of
/// tabs; `None` for any other key.
fn tab_for_key(key: &str, shown: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match key {
        "ArrowRight" => Some(if shown == last { 0 } else { shown + 1 }),
        "ArrowLeft" => Some(if shown == 0 { last } else { shown - 1 }),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

#[cfg(test)]
#[path = "code_tabs.tests.rs"]
mod tests;
