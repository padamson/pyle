//! A site's roadmap, as the `roadmap.json` its build copies into every
//! snapshot: Now (the next release, with each item's status), Next (the
//! release after it), and Later (what is under consideration beyond that).
//!
//! Each Now and Next item says what done means as a list of acceptance
//! criteria, and each criterion names the test that proves it, as
//! `<path>::<function>` from the repository root. A criterion is ticked
//! (`"done": true`) once that test is in the tree, so an item in progress
//! shows how far along it is, and an item marked done has every criterion
//! ticked.
//!
//! ```
//! use pyle_core::roadmap::{Horizon, Progress, Roadmap};
//!
//! let roadmap = Roadmap::from_json(r#"{
//!     "milestone": "0.4.0",
//!     "next_milestone": "0.5.0",
//!     "items": [{
//!         "id": "roadmap-now-rules",
//!         "title": "Architecture rules",
//!         "blurb": "Rules a model is checked against.",
//!         "horizon": "now",
//!         "status": "in-progress",
//!         "acceptance": [
//!             {"criterion": "A layer rule", "test": "tests/cli.rs::layers", "done": true},
//!             {"criterion": "A cycle rule", "test": "tests/cli.rs::cycles"}
//!         ]
//!     }]
//! }"#)
//! .expect("a roadmap");
//!
//! let rules = roadmap.column(Horizon::Now).next().expect("an item in Now");
//! assert_eq!(rules.progress(), Progress { done: 1, total: 2 });
//! assert_eq!(roadmap.problems(), []);
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

/// The roadmap's file name, at the root of each snapshot.
pub const ROADMAP_FILE: &str = "roadmap.json";

/// A roadmap: two milestones, a few words on what each is about, and the
/// items in three columns.
///
/// Unknown keys, statuses, and columns are read rather than refused, so an
/// older snapshot can still read a roadmap a newer main publishes.
/// [`check`] holds a site's own file to exactly these fields and values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roadmap {
    /// The release the Now column is building toward.
    pub milestone: String,
    /// The release after it, which the Next column is planned for.
    pub next_milestone: String,
    /// What each release is about, in a few words, by version: Now and
    /// Next show their milestone's. Keyed by version, so a theme cannot
    /// outlive its release when the milestones move.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub themes: BTreeMap<String, String>,
    /// Every item, in the order each column shows them.
    pub items: Vec<Item>,
}

impl Roadmap {
    /// Reads a roadmap from the text of a `roadmap.json`.
    pub fn from_json(text: &str) -> Result<Self, NotARoadmap> {
        serde_json::from_str(text).map_err(|e| NotARoadmap(e.to_string()))
    }

    /// The items in one column, in roadmap order.
    pub fn column(&self, horizon: Horizon) -> impl Iterator<Item = &Item> {
        self.items
            .iter()
            .filter(move |item| item.horizon == horizon)
    }

    /// What the release a column is building toward is about: the theme
    /// of Now's or Next's milestone. `None` for Later, for a milestone
    /// with no theme, and for a blank one.
    pub fn theme(&self, horizon: Horizon) -> Option<&str> {
        let version = match horizon {
            Horizon::Now => &self.milestone,
            Horizon::Next => &self.next_milestone,
            Horizon::Later | Horizon::Unknown => return None,
        };
        self.themes
            .get(version)
            .map(String::as_str)
            .filter(|theme| !theme.trim().is_empty())
    }

    /// How many of the Now column's items are done.
    pub fn progress(&self) -> Progress {
        Progress::of(
            self.column(Horizon::Now)
                .map(|item| item.status == Status::Done),
        )
    }

    /// What is wrong with the roadmap as a site's own file, in roadmap
    /// order: none when it is right. It reads no file, so it cannot say
    /// whether a ticked criterion's test exists.
    pub fn problems(&self) -> Vec<Problem> {
        let mut seen = BTreeSet::new();
        let mut problems = Vec::new();
        for item in &self.items {
            let id = || item.id.clone();
            if !seen.insert(item.id.as_str()) {
                problems.push(Problem::DuplicateId(id()));
            }
            if !item.id.starts_with(&format!("{}-", item.horizon.id())) {
                problems.push(Problem::OutsideItsColumn(id()));
            }
            let slug = item
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            if !slug || item.id.ends_with("-criteria") {
                problems.push(Problem::NotASlug(id()));
            }
            if item.horizon != Horizon::Now && item.status != Status::Planned {
                problems.push(Problem::StartedOutsideNow(id()));
            }
            if item.horizon != Horizon::Later && item.acceptance.is_empty() {
                problems.push(Problem::NoCriteria(id()));
            }
            for criterion in &item.acceptance {
                if criterion.test_location().is_none() {
                    problems.push(Problem::NotATestLocation {
                        item: id(),
                        test: criterion.test.clone(),
                    });
                }
                if item.status == Status::Done && !criterion.done {
                    problems.push(Problem::OpenOnADoneItem {
                        item: id(),
                        criterion: criterion.criterion.clone(),
                    });
                }
            }
        }
        problems
    }
}

/// [`Roadmap::problems`] for the text of a site's own `roadmap.json`,
/// first among them [`Problem::NotAsWritten`] when the text holds a key or
/// a value the types drop.
pub fn check(text: &str) -> Result<Vec<Problem>, NotARoadmap> {
    read(text).map(|(_, problems)| problems)
}

/// [`check`], with the roadmap it read.
pub fn read(text: &str) -> Result<(Roadmap, Vec<Problem>), NotARoadmap> {
    let not_one = |e: serde_json::Error| NotARoadmap(e.to_string());
    let file: serde_json::Value = serde_json::from_str(text).map_err(not_one)?;
    let roadmap = Roadmap::deserialize(&file).map_err(not_one)?;
    let as_written = serde_json::to_value(&roadmap).ok() == Some(file);
    let problems = (!as_written)
        .then_some(Problem::NotAsWritten)
        .into_iter()
        .chain(roadmap.problems())
        .collect();
    Ok((roadmap, problems))
}

/// Text that is not a roadmap, with the reason the reader gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotARoadmap(pub String);

impl fmt::Display for NotARoadmap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a roadmap: {}", self.0)
    }
}

impl std::error::Error for NotARoadmap {}

/// One thing wrong with a site's roadmap. Each names the item it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The file holds a key or a value the types drop: a misspelling, an
    /// unknown status or column, or a default written out (a planned
    /// status, a null issue, an empty list of criteria, a criterion's
    /// `"done": false`), which is left out instead.
    NotAsWritten,
    /// A second item with the same id.
    DuplicateId(String),
    /// An item whose id does not start with its column's id and a hyphen
    /// (`roadmap-now-`).
    OutsideItsColumn(String),
    /// An item whose id holds more than lowercase letters, digits, and
    /// hyphens, or ends in `-criteria`, which its criteria's id takes.
    NotASlug(String),
    /// An item outside Now that is in progress or done.
    StartedOutsideNow(String),
    /// A Now or Next item with no criteria.
    NoCriteria(String),
    /// A criterion whose test is not `<path>.rs::<function>` with a path
    /// inside the repository.
    NotATestLocation {
        /// The item's id.
        item: String,
        /// The test as the file gives it.
        test: String,
    },
    /// A criterion not ticked on an item marked done.
    OpenOnADoneItem {
        /// The item's id.
        item: String,
        /// The criterion's words.
        criterion: String,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAsWritten => f.write_str(
                "the file holds a key or a value pyle drops: a misspelling, an unknown \
                 status or column, or a default written out (leave those out)",
            ),
            Self::DuplicateId(id) => write!(f, "{id}: a second item has this id"),
            Self::OutsideItsColumn(id) => write!(
                f,
                "{id}: an item's id starts with its column's: roadmap-now-, roadmap-next-, or roadmap-later-"
            ),
            Self::NotASlug(id) => write!(
                f,
                "{id}: an id is lowercase letters, digits, and hyphens, and does not end in -criteria"
            ),
            Self::StartedOutsideNow(id) => {
                write!(f, "{id}: only a Now item is in progress or done")
            }
            Self::NoCriteria(id) => write!(f, "{id}: a Now or Next item needs criteria"),
            Self::NotATestLocation { item, test } => write!(
                f,
                "{item}: {test} is not <path>.rs::<function> inside the repository"
            ),
            Self::OpenOnADoneItem { item, criterion } => {
                write!(f, "{item}: done, but \"{criterion}\" is not ticked")
            }
        }
    }
}

/// How many of a set are done: the Now column's items, or an item's
/// criteria.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
}

impl Progress {
    /// The done share as a whole percentage, rounded down; 0 of none.
    pub fn percent(self) -> usize {
        (self.done * 100).checked_div(self.total).unwrap_or(0)
    }

    /// How many of `done` are true, of all of them.
    fn of(done: impl Iterator<Item = bool>) -> Self {
        done.fold(Self::default(), |progress, done| Self {
            done: progress.done + usize::from(done),
            total: progress.total + 1,
        })
    }
}

/// A roadmap's column: one of its three lists. Now is what the next
/// release holds, Next the one after, and Later what is under
/// consideration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Horizon {
    Now,
    Next,
    Later,
    /// A column a newer main added; its items are in no column this build
    /// shows.
    #[serde(other)]
    Unknown,
}

impl Horizon {
    /// The columns, in the order a page shows them.
    pub const ALL: [Horizon; 3] = [Horizon::Now, Horizon::Next, Horizon::Later];

    /// The column's heading.
    pub fn label(self) -> &'static str {
        match self {
            Horizon::Now => "Now",
            Horizon::Next => "Next",
            Horizon::Later => "Later",
            Horizon::Unknown => "",
        }
    }

    /// The column's id, and the start of its items' ids.
    pub fn id(self) -> &'static str {
        match self {
            Horizon::Now => "roadmap-now",
            Horizon::Next => "roadmap-next",
            Horizon::Later => "roadmap-later",
            Horizon::Unknown => "roadmap-unknown",
        }
    }
}

/// Where an item stands. Only a Now item is anything but planned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    #[default]
    Planned,
    InProgress,
    Done,
    /// A status a newer main added; the item shows without one.
    #[serde(other)]
    Unknown,
}

impl Status {
    /// The status's words, or `None` for a status this build does not
    /// know.
    pub fn label(self) -> Option<&'static str> {
        match self {
            Status::Planned => Some("Planned"),
            Status::InProgress => Some("In progress"),
            Status::Done => Some("Done"),
            Status::Unknown => None,
        }
    }

    fn is_planned(&self) -> bool {
        *self == Status::Planned
    }
}

/// One item on the roadmap.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// Stable, so a test or a link can find the item: `<column id>-<slug>`.
    pub id: String,
    pub title: String,
    /// What the item is, in a sentence or two.
    pub blurb: String,
    pub horizon: Horizon,
    /// Planned unless the file says otherwise.
    #[serde(default, skip_serializing_if = "Status::is_planned")]
    pub status: Status,
    /// The number of the issue that tracks it, once there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<u32>,
    /// What done means. Required for Now and Next; Later may leave it out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<Criterion>,
}

impl Item {
    /// How many of the item's criteria are ticked.
    pub fn progress(&self) -> Progress {
        Progress::of(self.acceptance.iter().map(|criterion| criterion.done))
    }
}

/// One acceptance criterion, the test that proves it, and whether it is
/// met.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Criterion {
    /// What must be true, in a sentence.
    pub criterion: String,
    /// The proving test as `<path>::<function>`, the path from the
    /// repository root.
    pub test: String,
    /// Ticked: the test is in the tree. Left out of the file when false.
    #[serde(default, skip_serializing_if = "is_false")]
    pub done: bool,
}

fn is_false(done: &bool) -> bool {
    !done
}

impl Criterion {
    /// The test's file and function, or `None` when `test` is not of the
    /// form `<path>.rs::<function>` with a plain path inside the repository.
    pub fn test_location(&self) -> Option<(&str, &str)> {
        let (path, function) = self.test.rsplit_once("::")?;
        let is_ident = function
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && function
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_');
        let file = path.rsplit('/').next()?.strip_suffix(".rs")?;
        let in_repo = !path.contains([':', '\\'])
            && path
                .split('/')
                .all(|part| !part.is_empty() && part != ".." && part != ".");
        (!file.is_empty() && is_ident && in_repo).then_some((path, function))
    }
}

#[cfg(test)]
#[path = "roadmap.tests.rs"]
mod tests;
