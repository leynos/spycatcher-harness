//! The path-filter half of the workflow reader.
//!
//! A trigger's `paths:` list is what decides whether a change re-runs the
//! proof, so it is read as a small state machine rather than by searching for
//! quoted strings: the list belongs to one named trigger, and a `paths:` key in
//! another trigger must not borrow it.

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
    /// Before the named trigger.
    Outside,
    /// Inside the named trigger, before its `paths:` key.
    InTrigger,
    /// Inside that trigger's `paths:` sequence.
    InPaths,
}

/// The `paths:` entries of one trigger's filters.
///
/// The reader is deliberately narrow: it reads the run of `- '...'` items that
/// follows a `paths:` key inside the named top-level trigger, the only form this
/// repository uses for a filter.
pub fn entries(text: &str, trigger: Trigger) -> Vec<&str> {
    let head = format!("{}:", trigger.name());
    text.lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with('#')
        })
        .scan(Scan::Outside, |scan, line| {
            let (next, entry) = advance(line, *scan, &head);
            *scan = next;
            Some(entry)
        })
        .flatten()
        .collect()
}

/// Advances the scan by one line, returning any filter entry it starts.
fn advance<'a>(line: &'a str, scan: Scan, head: &str) -> (Scan, Option<&'a str>) {
    let trimmed = line.trim();
    let indent = line.len() - line.trim_start().len();
    if indent == 2 {
        let next = if trimmed == head {
            Scan::InTrigger
        } else {
            Scan::Outside
        };
        return (next, None);
    }
    match (scan, trimmed) {
        (Scan::Outside, _) => (Scan::Outside, None),
        (Scan::InTrigger | Scan::InPaths, "paths:") => (Scan::InPaths, None),
        (Scan::InPaths, entry) => entry
            .strip_prefix("- ")
            .map_or((Scan::InTrigger, None), |name| {
                (Scan::InPaths, Some(name.trim()))
            }),
        (Scan::InTrigger, _) => (Scan::InTrigger, None),
    }
}
