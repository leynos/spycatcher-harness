//! The path-filter half of the workflow reader.
//!
//! A trigger's `paths:` list is what decides whether a change re-runs the
//! proof, so it is read as a small state machine rather than by searching for
//! quoted strings. The list belongs to one trigger inside the top-level `on:`
//! block: a `paths:` key under a different parent, or in another trigger, must
//! not lend its entries to the trigger under test.

/// A trigger whose path filters the wiring contract checks.
#[derive(Clone, Copy)]
pub enum Trigger {
    /// The `pull_request` trigger.
    PullRequest,
    /// The `push` trigger.
    Push,
}

impl Trigger {
    /// Returns the trigger's name as the workflow spells it.
    pub fn name(self) -> &'static str {
        match self {
            Self::PullRequest => "pull_request",
            Self::Push => "push",
        }
    }
}

/// The scan position while reading one trigger's `paths:` list.
#[derive(Clone, Copy, PartialEq)]
enum Scan {
    /// Outside the top-level `on:` block.
    BeforeEvents,
    /// Inside `on:`, before the named trigger.
    BetweenEvents,
    /// Inside the named trigger, before its `paths:` key.
    InTrigger,
    /// Inside that trigger's `paths:` sequence.
    InPaths,
    /// Past the `on:` block, so nothing further belongs to the trigger.
    Done,
}

/// The `paths:` entries of one trigger's filters.
///
/// The reader is deliberately narrow: it reads the run of `- '...'` items that
/// follows a `paths:` key inside the named trigger of the top-level `on:` block,
/// the only form this repository uses for a filter. Anchoring to `on:` keeps a
/// `paths:` key elsewhere in the file — under `jobs:`, say — from being read as
/// a trigger filter.
pub fn entries(text: &str, trigger: Trigger) -> Vec<&str> {
    let head = format!("{}:", trigger.name());
    text.lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with('#')
        })
        .scan(Scan::BeforeEvents, |scan, line| {
            let (next, entry) = advance(line, *scan, &head);
            *scan = next;
            Some(entry)
        })
        .flatten()
        .collect()
}

/// Returns a YAML key without its trailing comment or quoting.
///
/// A key may carry a comment — `pull_request: # the PR gate` — or quotes, and
/// this repository writes the event key as `'on':` because a bare `on` reads as
/// a boolean under YAML 1.1. Both are noise to the comparison, so the quoted or
/// bare name is returned with its colon intact: `on:`, `pull_request:`.
fn key_of(line: &str) -> String {
    let head = line
        .split_once(" #")
        .map_or(line, |(head, _)| head)
        .trim_end();
    // Only a mapping key carries the colon; a sequence entry keeps its quotes,
    // which the caller strips together with the `!` it may carry.
    let Some(quoted) = head.strip_suffix(':') else {
        return head.to_owned();
    };
    let bare = quoted.trim().trim_matches(['\'', '"']);
    format!("{bare}:")
}

/// One line of workflow text, with its indent and key already read.
///
/// Grouping these removes the run of loose `&str` parameters the scan would
/// otherwise thread through, and lets each structural rule be a method.
struct Line<'a> {
    /// The line with its indent removed.
    trimmed: &'a str,
    /// The number of leading spaces.
    indent: usize,
    /// The mapping key, or the whole text when the line has none.
    key: String,
}

impl<'a> Line<'a> {
    /// Reads a line's indent and key.
    fn new(raw: &'a str) -> Self {
        let trimmed = raw.trim();
        Self {
            trimmed,
            indent: raw.len() - raw.trim_start().len(),
            key: key_of(trimmed),
        }
    }

    /// Returns whether the line opens the top-level `on:` block.
    fn opens_events(&self) -> bool { self.key == "on:" }

    /// Returns whether the line is a sequence entry, and its value if so.
    ///
    /// A trailing comment — `- 'verus/**' # the proof` — is YAML noise, not
    /// part of the value, so it is removed before the value is trimmed. Quoted
    /// values keep their quotes for the caller to unquote.
    fn entry(&self) -> Option<&'a str> {
        self.trimmed.strip_prefix("- ").map(|entry| {
            let value = entry
                .split_once(" #")
                .map_or(entry, |(before_comment, _)| before_comment);
            value.trim()
        })
    }
}

/// Advances the scan by one line, returning any filter entry it starts.
fn advance<'a>(raw: &'a str, scan: Scan, head: &str) -> (Scan, Option<&'a str>) {
    let line = Line::new(raw);
    // Only the `on:` block and the trigger inside it move the scan; every other
    // shape either holds position or ends it.
    let structural = match scan {
        Scan::BeforeEvents if line.indent == 0 && line.opens_events() => Some(Scan::BetweenEvents),
        Scan::BeforeEvents | Scan::Done => None,
        // A two-space key inside `on:` either names the trigger under test or
        // ends it, so it is judged before the `paths:` rules below.
        _ if line.indent == 2 => Some(if line.key == head {
            Scan::InTrigger
        } else {
            Scan::BetweenEvents
        }),
        _ => None,
    };
    if let Some(next) = structural {
        return (next, None);
    }
    // A top-level key closes a block the scan had entered. Before `on:` is
    // reached, header keys such as `name:` are simply not it, so the scan stays
    // open rather than closing on the first one it meets.
    if line.indent == 0 && scan != Scan::BeforeEvents {
        return (Scan::Done, None);
    }
    match (scan, line.key.as_str()) {
        (Scan::InTrigger | Scan::InPaths, "paths:") => (Scan::InPaths, None),
        // The entry is returned from the original line, so its quotes and any
        // `!` survive for the caller to interpret; the key is only for matching.
        (Scan::InPaths, _) => line
            .entry()
            .map_or((Scan::InTrigger, None), |name| (Scan::InPaths, Some(name))),
        (Scan::InTrigger, _) => (Scan::InTrigger, None),
        (Scan::BetweenEvents, _) => (Scan::BetweenEvents, None),
        (Scan::BeforeEvents | Scan::Done, _) => (scan, None),
    }
}
