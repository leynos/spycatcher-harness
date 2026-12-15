//! Readers for the `Makefile` and `proofs.yml` text the wiring contract checks.
//!
//! These are the parsing half of `verus_wiring.rs`: they turn the repository's
//! Make and YAML text into the few facts the contract asserts, and they fail
//! closed by returning only what they actually recognised. They live apart so
//! the test file itself stays a readable list of properties.
//!
//! Each document is a newtype over its own text, so a reader cannot be handed
//! the wrong file and a caller does not pass two loose strings that mean
//! different things.

/// The repository-relative paths the workflow must watch: the proof files, the
/// release pins, the Makefile that runs them, and the workflow itself.
pub const WATCHED_PATHS: [&str; 4] = [
    "'verus/**'",
    "'tools/verus/**'",
    "'Makefile'",
    "'.github/workflows/proofs.yml'",
];

/// The text of a `Makefile`.
pub struct Makefile(String);

impl Makefile {
    /// Wraps Makefile text.
    pub fn new(text: String) -> Self { Self(text) }

    /// Returns the pinned `rust-prover-tools` source, if the file sets it.
    pub fn prover_tools_source(&self) -> Option<String> { self.variable("PROVER_TOOLS_SOURCE") }

    /// Returns the `prover-tools` command line, if the file sets it.
    pub fn prover_tools_command(&self) -> Option<String> { self.variable("PROVER_TOOLS") }

    /// Returns the flags the proof run receives, if the file sets them.
    pub fn verus_flags(&self) -> Option<String> { self.variable("VERUS_FLAGS") }

    /// Returns the value of a variable's assignment, if it has one.
    ///
    /// Both the lazy `?=` and the plain `=` forms are read, because either leaves
    /// the value as written. A `:=` assignment still yields the same text for
    /// these variables, so it is accepted too. Backslash continuations are
    /// joined, because this repository wraps long values across lines and the
    /// wrapped part is as much evidence as the first line.
    pub fn variable(&self, name: &str) -> Option<String> {
        let mut lines = self.0.lines().skip_while(|line| {
            !line
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with([' ', '\t']))
        });
        let first = lines.next()?;
        let assigned = first.strip_prefix(name)?.trim_start();
        let mut value = assigned
            .strip_prefix("?=")
            .or_else(|| assigned.strip_prefix(":="))
            .or_else(|| assigned.strip_prefix('='))?
            .trim()
            .to_owned();
        let mut continues = value.ends_with('\\');
        while continues {
            let next = lines.next()?.trim();
            value.truncate(value.len() - 1);
            value = value.trim_end().to_owned();
            continues = next.ends_with('\\');
            let part = next.strip_suffix('\\').unwrap_or(next).trim_end();
            value.push(' ');
            value.push_str(part);
        }
        Some(value)
    }

    /// Returns the first line that begins with `head`, if the file has one.
    ///
    /// Only a line start counts, so an `all:` mentioned inside another target's
    /// name or a comment is not mistaken for a definition.
    pub fn mentions_header(&self, head: &str) -> Option<&str> {
        self.0.lines().find(|line| line.starts_with(head))
    }

    /// Returns every recipe line of a target, across all of its definitions.
    ///
    /// A target may be defined more than once; Make runs each definition's recipe
    /// in turn, so every definition is evidence and none may be skipped.
    pub fn recipe(&self, target: &str) -> Vec<&str> {
        let head = format!("{target}:");
        let mut recipe = Vec::new();
        let mut lines = self.0.lines().peekable();
        while let Some(line) = lines.next() {
            if line.starts_with(&head) {
                recipe.extend(lines.by_ref().take_while(|next| next.starts_with('\t')));
            }
        }
        recipe
    }
}

/// The text of a GitHub Actions workflow.
pub struct Workflow(String);

impl Workflow {
    /// Wraps workflow text.
    pub fn new(text: String) -> Self { Self(text) }

    /// Returns whether the workflow installs the pinned prover action.
    pub fn installs_the_prover(&self) -> bool { self.mentions("install-prover-tools@") }

    /// Returns whether the workflow runs `make verus`.
    pub fn runs_make_verus(&self) -> bool { self.mentions("make verus") }

    /// Returns the `paths:` entries of the pull-request trigger.
    pub fn pull_request_paths(&self) -> Vec<&str> { self.paths("pull_request") }

    /// Returns the `paths:` entries of the push trigger.
    pub fn push_paths(&self) -> Vec<&str> { self.paths("push") }

    /// Returns whether the text contains `needle` outside a comment.
    pub fn mentions(&self, needle: &str) -> bool {
        self.0
            .lines()
            .any(|line| !line.trim_start().starts_with('#') && line.contains(needle))
    }

    /// Returns the `paths:` entries of one trigger.
    ///
    /// The reader is deliberately narrow: it reads the run of `- '...'` items that
    /// follows a `paths:` key inside the named top-level trigger, which is the
    /// only form this repository uses for a filter.
    pub fn paths(&self, trigger: &str) -> Vec<&str> {
        let head = format!("{trigger}:");
        self.0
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
///
/// Splitting the transition out keeps the state machine in one place, so
/// `paths` stays a plain fold and a new state cannot be forgotten.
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
///
/// The trigger is one of two values, so it is an enum rather than a string key.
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

    /// Returns the trigger's `paths:` entries.
    pub fn paths(self, workflow: &Workflow) -> Vec<&str> {
        match self {
            Self::PullRequest => workflow.pull_request_paths(),
            Self::Push => workflow.push_paths(),
        }
    }
}
