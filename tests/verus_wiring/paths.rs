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

/// Advances the scan by one line, returning any filter entry it starts.
fn advance<'a>(line: &'a str, scan: Scan, head: &str) -> (Scan, Option<&'a str>) {
    let indent = line.len() - line.trim_start().len();
    let trimmed = line.trim();
    let key = key_of(trimmed);

    // The top-level `on:` block bounds every trigger, so the scan begins and
    // ends with it rather than with the first two-space key it meets.
    if indent == 0 {
        return if key == "on:" {
            (Scan::BetweenEvents, None)
        } else {
            (Scan::Done, None)
        };
    }

    if matches!(scan, Scan::BeforeEvents | Scan::Done) {
        return (scan, None);
    }
    // A two-space key inside `on:` either names the trigger under test or ends
    // it, so it is judged before the per-state rules below.
    if indent == 2 {
        let next = if key.as_str() == head {
            Scan::InTrigger
        } else {
            Scan::BetweenEvents
        };
        return (next, None);
    }
    match (scan, key.as_str()) {
        (Scan::InTrigger | Scan::InPaths, "paths:") => (Scan::InPaths, None),
        // The entry is returned from the original line, so its quotes and any
        // `!` survive for the caller to interpret; `key` is only for matching.
        (Scan::InPaths, _) => trimmed
            .strip_prefix("- ")
            .map_or((Scan::InTrigger, None), |name| {
                (Scan::InPaths, Some(name.trim()))
            }),
        (Scan::InTrigger, _) => (Scan::InTrigger, None),
        (Scan::BetweenEvents, _) => (Scan::BetweenEvents, None),
        (Scan::BeforeEvents | Scan::Done, _) => (scan, None),
    }
}
