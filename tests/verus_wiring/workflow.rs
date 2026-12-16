//! The workflow half of the wiring readers.
//!
//! It models the steps a workflow would execute and the paths that trigger it,
//! so a `name:` or a comment cannot stand in for a `run:` command.

/// A step key whose value names something the workflow would execute.
enum StepValue<'a> {
    /// A `run:` command. A block scalar is not a one-line command.
    Run(&'a str),
    /// A `uses:` action reference.
    Uses(&'a str),
}

/// Returns the executable value of a step line, ignoring names and comments.
fn step_value(line: &str) -> Option<StepValue<'_>> {
    // A workflow step is a YAML sequence item, so the key follows "- ".
    let trimmed = line.trim().trim_start_matches("- ");
    if trimmed.starts_with('#') || line.trim().starts_with('#') {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix("run:") {
        let command = rest.trim();
        let is_block = command.starts_with('|') || command.starts_with('>');
        return (!is_block).then_some(StepValue::Run(command));
    }
    trimmed
        .strip_prefix("uses:")
        .map(|action| StepValue::Uses(action.trim()))
}

/// A GitHub Actions workflow, read as steps rather than as text.
pub struct Workflow {
    /// The text, kept for trigger filters.
    text: String,
    /// The `run:` commands of every step, comments and names excluded.
    commands: Vec<String>,
    /// The `uses:` references of every step.
    uses: Vec<String>,
}

impl Workflow {
    /// Parses workflow text.
    ///
    /// Only `run:` and `uses:` values are collected. A step's `name:` or a
    /// comment is never a command, so `name: make verus` proves nothing.
    pub fn new(text: String) -> Self {
        let mut commands = Vec::new();
        let mut uses = Vec::new();
        for line in text.lines() {
            match step_value(line) {
                Some(StepValue::Run(command)) => commands.push(command.to_owned()),
                Some(StepValue::Uses(action)) => uses.push(action.to_owned()),
                None => {}
            }
        }
        Self {
            text,
            commands,
            uses,
        }
    }

    /// Returns whether a step's `run:` command invokes `make` with a target.
    ///
    /// The command is split into shell words, so `echo make verus` does not
    /// count while `make verus` and `make -C . verus` do.
    pub fn runs_make(&self, target: &str) -> bool {
        self.commands
            .iter()
            .any(|command| invokes_make(command, target))
    }

    /// Returns whether a step runs the pinned prover-install action.
    pub fn installs_the_prover(&self) -> bool {
        const ACTION: &str = "leynos/shared-actions/.github/actions/install-prover-tools@";
        self.uses.iter().any(|action| action.starts_with(ACTION))
    }

    /// Returns the `paths:` entries of a trigger.
    ///
    /// The reader is deliberately narrow: it reads the run of `- '...'` items
    /// that follows a `paths:` key inside the named top-level trigger, the only
    /// form this repository uses for a filter.
    pub fn paths(&self, trigger: Trigger) -> Vec<&str> {
        let head = format!("{}:", trigger.name());
        self.text
            .lines()
            .filter(|line| {
                let trimmed = line.trim();
                !trimmed.is_empty() && !trimmed.starts_with('#')
            })
            .scan(Scan::Outside, |scan, line| {
                let (next, entry) = advance(*scan, line, &head);
                *scan = next;
                Some(entry)
            })
            .flatten()
            .collect()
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

/// Advances the scan by one non-blank line, returning any filter entry the line
/// starts.
fn advance<'a>(scan: Scan, line: &'a str, head: &str) -> (Scan, Option<&'a str>) {
    let trimmed = line.trim();
    let is_top_level = line.len() - line.trim_start().len() == 2;
    if is_top_level {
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

/// Returns whether a shell command invokes `make` on `target`.
///
/// The words are compared, so `echo make verus` prints the call without making
/// it and does not count.
pub fn invokes_make(command: &str, target: &str) -> bool {
    let words: Vec<&str> = command
        .split_whitespace()
        .map(|word| word.trim_start_matches('@'))
        .collect();
    let Some(at) = words.iter().position(|word| *word == "make") else {
        return false;
    };
    // A word before `make` must be an option or a `NAME=value` assignment; a
    // command name such as `echo` would make `make` only an argument.
    let prefix_is_shell_free = words
        .iter()
        .take(at)
        .all(|word| word.starts_with('-') || is_assignment(word));
    prefix_is_shell_free && words.get(at + 1).is_some_and(|next| *next == target)
}

/// Returns whether a word is a shell `NAME=value` assignment.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
    })
}
