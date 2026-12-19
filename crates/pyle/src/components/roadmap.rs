//! The roadmap: what a project is building now, next, and later, from its
//! `roadmap.json`, with each item's acceptance criteria behind a button.

use leptos::prelude::*;
use leptos::task::spawn_local;
use pyle_core::roadmap::{self, Criterion, Horizon, Item, Status};
use pyle_core::{Prefix, Snapshot};

use super::icon::{Icon, icons};
use super::landing_page::current_snapshot;
use super::{CardGrid, Columns, Prose, Section, fetch_json};

/// The roadmap's rules, which [`crate::stylesheet`] puts in `@layer pyle`.
pub(crate) const CSS: &str = include_str!("roadmap.css");

/// Later's note under its heading, where Now and Next show their theme.
pub(crate) const LATER: &str = "Under consideration, not yet planned";

/// A roadmap drawn from data the caller holds: a section with a line on
/// what each column is, then three columns side by side (one above the
/// other on a narrow screen). Now heads its items with a bar counting the
/// done ones, and shows each item's status in the palette's `planned`,
/// `in_progress`, or `done`. Next and Later show only their items.
///
/// An item with acceptance criteria has a button that opens them in a
/// popover: a box drawn over the page, which Escape, a click outside it,
/// or its close button closes. On an item in progress the button says how many are met. A met
/// criterion is ticked and names its test, linked to its file in the
/// repository; an open one shows an empty box.
///
/// [`Roadmap`] is this board with main's roadmap fetched for it, and is
/// what a site mounts. Use `RoadmapBoard` where the roadmap comes from
/// somewhere else: a story, a test, or a site that reads it itself.
#[component]
pub fn RoadmapBoard(
    /// The roadmap, or `None` until it is read.
    #[prop(into)]
    roadmap: Signal<Option<roadmap::Roadmap>>,
    /// Whether the roadmap is main's, read by a release build. The board
    /// then says so first, so its Now column is not read as what this
    /// release shipped.
    #[prop(optional, into)]
    from_main: Signal<bool>,
    /// The project's repository, `https://github.com/<owner>/<repo>`.
    #[prop(into)]
    repository: String,
    /// The section's id.
    #[prop(into, default = "roadmap".to_string())]
    id: String,
    /// The section's heading.
    #[prop(into, default = "Roadmap".to_string())]
    title: String,
    /// Classes for the section, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let board = move || {
        roadmap.with(|roadmap| {
            roadmap
                .as_ref()
                .map(|roadmap| board(roadmap, from_main.get(), &repository))
        })
    };
    view! {
        <Section id title class>
            {board}
        </Section>
    }
}

/// The roadmap for a site: [`RoadmapBoard`], showing main's roadmap on
/// every build.
///
/// The site's build copies its `roadmap.json` into every snapshot, so
/// main's is published at `dev/roadmap.json`. Main's build shows the copy
/// it was built with at once. A release build fetches main's once the page
/// is in the browser and says it is showing main's, so whichever version a
/// visitor views, the roadmap is the current one. It shows its own copy
/// only when that fetch fails. A roadmap outside a [`crate::LandingPage`]
/// shows its own copy.
///
/// The section keeps the ids a site's tests find it by: `roadmap` (or
/// `id`), `roadmap-now`, `roadmap-next`, and `roadmap-later` for the
/// columns, each item's own id, `roadmap-progress` for Now's bar, and
/// `roadmap-current` for the words saying it is main's. A status carries
/// `data-status`, a criterion `data-criterion`, a criteria button
/// `data-criteria-button`, and a column's note `data-roadmap-theme`. Only
/// the section's id moves with `id`, so a page holds one roadmap.
///
/// ```
/// use leptos::prelude::*;
/// use pyle::roadmap::Roadmap as Data;
/// use pyle::{LandingPage, Prefix, Roadmap, Snapshot};
///
/// // In a site, `include_str!("../public/roadmap.json")`.
/// const ROADMAP: &str = r#"{"milestone": "0.4.0", "next_milestone": "0.5.0", "items": []}"#;
///
/// # let _ = || {
/// let current: Snapshot = "0.3.0".parse().expect("the build's SITE_VERSION");
/// view! {
///     <LandingPage current>
///         <Roadmap
///             built=Data::from_json(ROADMAP).expect("pyle::roadmap::check holds it")
///             prefix=Prefix::new("/asbuilt")
///             repository="https://github.com/padamson/asbuilt"
///         />
///     </LandingPage>
/// }
/// # };
/// ```
#[component]
pub fn Roadmap(
    /// The roadmap compiled into this build, from the site's own
    /// `roadmap.json`.
    built: roadmap::Roadmap,
    /// The path the site is served under.
    prefix: Prefix,
    /// The project's repository, `https://github.com/<owner>/<repo>`.
    #[prop(into)]
    repository: String,
    /// The section's id.
    #[prop(into, default = "roadmap".to_string())]
    id: String,
    /// The section's heading.
    #[prop(into, default = "Roadmap".to_string())]
    title: String,
    /// Classes for the section, after pyle's own.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let shown = RwSignal::new(None);
    let from_main = RwSignal::new(false);
    if fetches_main(current_snapshot()) {
        let url = main_s_roadmap_url(&prefix);
        let mut built = Some(built);
        // An effect, so the fetch runs in the browser and never while a
        // server or a test renders the roadmap. It tracks nothing, so it
        // runs once.
        Effect::new(move |_| {
            let url = url.clone();
            let built = built.take();
            spawn_local(async move {
                match fetch_json(&url).await {
                    Some(main) => {
                        shown.set(Some(main));
                        from_main.set(true);
                    }
                    None => shown.set(built),
                }
            });
        });
    } else {
        shown.set(Some(built));
    }
    view! { <RoadmapBoard roadmap=shown from_main repository id title class /> }
}

/// The board's intro and its three columns, in a grid of three as cards
/// are.
///
/// This and the views under it return [`AnyView`]: their types nest one
/// inside the next, and left unerased they overrun rustc's query depth
/// in a crate that draws the whole board, such as a doctest.
fn board(roadmap: &roadmap::Roadmap, from_main: bool, repository: &str) -> AnyView {
    let note = from_main.then(|| {
        view! { <span id="roadmap-current">"This is the current roadmap, from main. "</span> }
    });
    let intro = format!(
        "Now is {}, Next is {}, and Later is under consideration beyond that. \
         Each item's criteria say what done means, and a criterion that is met \
         links to the test that proves it. What already shipped is in the ",
        roadmap.milestone, roadmap.next_milestone,
    );
    let changelog = format!("{}/blob/main/CHANGELOG.md", repo(repository));
    let columns = Horizon::ALL
        .map(|horizon| column(roadmap, horizon, repository))
        .collect_view();
    view! {
        <Prose class="pyle-roadmap-intro">
            {note}
            {intro}
            <a href=changelog>"changelog"</a>
            "."
        </Prose>
        <CardGrid columns=Columns::Three>{columns}</CardGrid>
    }
    .into_any()
}

/// One column: its heading, its note, Now's progress when Now holds
/// items, and its items.
fn column(roadmap: &roadmap::Roadmap, horizon: Horizon, repository: &str) -> AnyView {
    let note = column_note(roadmap, horizon).map(|note| {
        view! { <p data-roadmap-theme class="pyle-roadmap-note">{note.to_string()}</p> }
    });
    let progress = (horizon == Horizon::Now)
        .then(|| roadmap.progress())
        .filter(|progress| progress.total > 0)
        .map(|progress| {
            view! {
                <div class="pyle-roadmap-progress">
                    <div
                        id="roadmap-progress"
                        role="progressbar"
                        aria-label=format!("{} progress", roadmap.milestone)
                        aria-valuemin="0"
                        aria-valuemax=progress.total
                        aria-valuenow=progress.done
                        class="pyle-roadmap-meter"
                    >
                        <div
                            class="pyle-roadmap-meter-fill"
                            style=format!("width: {}%", progress.percent())
                        ></div>
                    </div>
                    <p class="pyle-roadmap-count">
                        {format!("{} of {} done", progress.done, progress.total)}
                    </p>
                </div>
            }
        });
    let items = roadmap
        .column(horizon)
        .map(|item| item_view(item, repository))
        .collect_view();
    view! {
        <div id=horizon.id() class="pyle-roadmap-column">
            <h3 class="pyle-roadmap-heading">{column_heading(roadmap, horizon)}</h3>
            {note}
            {progress}
            <ul class="pyle-roadmap-items">{items}</ul>
        </div>
    }
    .into_any()
}

/// One item: its title and status, its blurb and issue, and its criteria.
fn item_view(item: &Item, repository: &str) -> AnyView {
    let status = status_shown(item).and_then(|status| {
        let label = status.label()?;
        Some(view! {
            <span data-status=label class=format!("pyle-roadmap-status {}", tone(status))>
                {label}
            </span>
        })
    });
    let issue = item.issue.map(|number| {
        view! { <a href=issue_href(repository, number)>{format!("#{number}")}</a> }
    });
    let criteria = (!item.acceptance.is_empty()).then(|| criteria(item, repository));
    view! {
        <li id=item.id.clone() class="pyle-roadmap-item">
            <div class="pyle-roadmap-item-head">
                <h4 class="pyle-roadmap-item-title">{item.title.clone()}</h4>
                {status}
            </div>
            <p class="pyle-roadmap-blurb">{item.blurb.clone()} " " {issue}</p>
            {criteria}
        </li>
    }
    .into_any()
}

/// A status's class, which colors it from the palette.
fn tone(status: Status) -> &'static str {
    match status {
        Status::Done => "pyle-roadmap-done",
        Status::InProgress => "pyle-roadmap-in-progress",
        Status::Planned | Status::Unknown => "pyle-roadmap-planned",
    }
}

/// An item's criteria behind a button, as a native popover: the browser
/// handles the top layer, Escape, and a click outside. A met criterion
/// names the test that proves it, linked to its file; an open one names
/// none, since its test may still be renamed or split.
fn criteria(item: &Item, repository: &str) -> AnyView {
    let id = format!("{}-criteria", item.id);
    let (opens, closes) = (id.clone(), id.clone());
    let label = criteria_label(item);
    let button_label = format!("{label} for {}", item.title);
    let dialog_label = format!("Criteria for {}", item.title);
    let list = item
        .acceptance
        .iter()
        .map(|criterion| {
            let (path, met, class) = if criterion.done {
                (
                    icons::TICK,
                    "Met",
                    "pyle-roadmap-criterion pyle-roadmap-met",
                )
            } else {
                (icons::BOX, "Not met yet", "pyle-roadmap-criterion")
            };
            let test = criterion.done.then(|| {
                let test = criterion.test.clone();
                let shown = match test_href(repository, criterion) {
                    Some(href) => view! { <a href=href>{test}</a> }.into_any(),
                    None => test.into_any(),
                };
                view! { <code class="pyle-roadmap-test">{shown}</code> }
            });
            view! {
                <li data-criterion class=class>
                    <Icon path label=met />
                    <div>
                        <p>{criterion.criterion.clone()}</p>
                        {test}
                    </div>
                </li>
            }
        })
        .collect_view();
    view! {
        <button
            type="button"
            popovertarget=opens
            aria-label=button_label
            data-criteria-button
            class="pyle-roadmap-criteria-button"
        >
            <Icon path=mark(item) />
            {label}
        </button>
        <div
            id=id
            popover="auto"
            role="dialog"
            aria-label=dialog_label
            class="pyle-roadmap-criteria"
        >
            <div class="pyle-roadmap-criteria-head">
                <div>
                    <p class="pyle-roadmap-criteria-kicker">"Done when"</p>
                    <h5 class="pyle-roadmap-criteria-title">{item.title.clone()}</h5>
                </div>
                <button
                    type="button"
                    popovertarget=closes
                    popovertargetaction="hide"
                    aria-label="Close criteria"
                    class="pyle-roadmap-close"
                >
                    <Icon path=icons::CLOSE />
                </button>
            </div>
            <ol class="pyle-roadmap-criteria-list">{list}</ol>
        </div>
    }
    .into_any()
}

/// Whether a build fetches main's roadmap: a release does, so a visitor
/// to an older release sees what is planned now. Main's own build, and a
/// roadmap outside a [`crate::LandingPage`], show the copy they hold.
pub(crate) fn fetches_main(current: Option<Snapshot>) -> bool {
    matches!(current, Some(Snapshot::Release(_)))
}

/// Where main's roadmap is published, `/cqa-grader/dev/roadmap.json`,
/// which every release build reads.
pub(crate) fn main_s_roadmap_url(prefix: &Prefix) -> String {
    format!(
        "{}{}",
        prefix.snapshot_url(&Snapshot::Dev),
        roadmap::ROADMAP_FILE
    )
}

/// A column's heading: Now and Next with their milestone.
pub(crate) fn column_heading(roadmap: &roadmap::Roadmap, horizon: Horizon) -> String {
    let label = horizon.label();
    match horizon {
        Horizon::Now => format!("{label} · {}", roadmap.milestone),
        Horizon::Next => format!("{label} · {}", roadmap.next_milestone),
        _ => label.to_string(),
    }
}

/// The line under a column's heading: the theme of Now's or Next's
/// milestone, or, under Later, that nothing there is planned.
pub(crate) fn column_note(roadmap: &roadmap::Roadmap, horizon: Horizon) -> Option<&str> {
    match horizon {
        Horizon::Later => Some(LATER),
        _ => roadmap.theme(horizon),
    }
}

/// The status an item shows: a Now item's, when this build knows it.
pub(crate) fn status_shown(item: &Item) -> Option<Status> {
    (item.horizon == Horizon::Now && item.status.label().is_some()).then_some(item.status)
}

/// The criteria button's words: how many there are, or, on an item in
/// progress, how many of them are met.
pub(crate) fn criteria_label(item: &Item) -> String {
    let progress = item.progress();
    let noun = if progress.total == 1 {
        "criterion"
    } else {
        "criteria"
    };
    match item.status {
        Status::InProgress => format!("{} of {} {noun} met", progress.done, progress.total),
        _ => format!("{} {noun}", progress.total),
    }
}

/// The criteria button's icon: a tick once every criterion is met.
pub(crate) fn mark(item: &Item) -> &'static str {
    let progress = item.progress();
    if progress.total > 0 && progress.done == progress.total {
        icons::TICK
    } else {
        icons::BOX
    }
}

/// Where a met criterion's test is linked: its file on main, or `None`
/// when the test names no file.
pub(crate) fn test_href(repository: &str, criterion: &Criterion) -> Option<String> {
    let (path, _) = criterion.test_location()?;
    Some(format!("{}/blob/main/{path}", repo(repository)))
}

/// Where an item's issue is.
pub(crate) fn issue_href(repository: &str, number: u32) -> String {
    format!("{}/issues/{number}", repo(repository))
}

/// The repository's address, without a trailing slash.
fn repo(repository: &str) -> &str {
    repository.trim_end_matches('/')
}

#[cfg(test)]
#[path = "roadmap.tests.rs"]
mod tests;
