//! The workflow half of the wiring readers.
//!
//! It models the steps a workflow would execute and the paths that trigger it,
//! so a `name:` or a comment cannot stand in for a `run:` command.

/// One line of workflow text.
#[derive(Clone, Copy)]
struct Text<'a>(&'a str);

impl<'a> Text<'a> {
    /// Returns the line without its indent or a leading `- `.
    fn key_text(self) -> &'a str { self.0.trim().trim_start_matches("- ") }

    /// Returns whether the line begins a workflow step.
    fn starts_step(self) -> bool { self.0.trim_start().starts_with("- ") }

    /// Returns the number of leading spaces.
    fn indent(self) -> usize { self.0.len() - self.0.trim_start().len() }

    /// Returns whether the line is blank or a comment, so evidence of nothing.
    fn is_inert(self) -> bool {
        let trimmed = self.0.trim();
        trimmed.is_empty() || trimmed.starts_with('#')
    }

    /// Returns the executable value of a step line, ignoring names and comments.
    fn step_value(self) -> Option<StepValue<'a>> {
        if self.is_inert() {
            return None;
        }
        let key = self.key_text();
        if let Some(rest) = key.strip_prefix("run:") {
            let command = rest.trim();
            let is_block = command.starts_with('|') || command.starts_with('>');
            return (!is_block).then_some(StepValue::Run(command));
        }
        key.strip_prefix("uses:")
            .map(|action| StepValue::Uses(action.trim()))
    }

    /// Advances the scan by one line, returning any filter entry it starts.
    fn advance(self, scan: Scan, head: &str) -> (Scan, Option<&'a str>) {
        let trimmed = self.0.trim();
        if self.indent() == 2 {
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
}

/// Records the executable value of a line, if it holds one.
fn record(commands: &mut Vec<String>, uses: &mut Vec<String>, line: &str) {
    match Text(line).step_value() {
        Some(StepValue::Run(command)) => commands.push(command.to_owned()),
        Some(StepValue::Uses(action)) => uses.push(action.to_owned()),
        None => {}
    }
}

/// Returns whether a condition is exactly true, so the step always runs.
///
/// Everything else — `false`, a compound expression, a context check — can keep
/// the step from running, so a proof step carrying one is not evidence.
fn is_true(condition: &str) -> bool {
    let value = condition
        .trim()
        .strip_prefix("if:")
        .unwrap_or(condition)
        .trim()
        .trim_matches(['"', '\'']);
    matches!(value, "true" | "${{ true }}")
}

/// A step key whose value names something the workflow would execute.
enum StepValue<'a> {
    /// A `run:` command. A block scalar is not a one-line command.
    Run(&'a str),
    /// A `uses:` action reference.
    Uses(&'a str),
}

/// The running condition of the workflow while its steps are read.
///
/// A line at job-key indent (two spaces, not a step) starts a new job and resets
/// the step state. GitHub skips a step whose `if:` is constant-false, and every
/// step under a skipped job is skipped too, so both are tracked.
#[derive(Default)]
struct Walk {
    /// Whether the reader is inside a step's block.
    in_step: bool,
    /// Whether the current step is disabled, or carries any other condition.
    step_blocked: bool,
    /// Whether the enclosing job is disabled, or carries any other condition.
    job_blocked: bool,
}

impl Walk {
    /// Updates the state from one line, before its value is recorded.
    fn observe(&mut self, line: Text<'_>) {
        let key = line.key_text();
        // A two-space key is a job or trigger key: a new job begins here.
        if line.indent() == 2 && !line.starts_step() {
            self.in_step = false;
            self.step_blocked = false;
            self.job_blocked = key.starts_with("if:") && !is_true(key);
            return;
        }
        if line.starts_step() {
            self.in_step = true;
            // A proof or installer step must be unconditional, or exactly
            // `true`; any other condition can keep it from running.
            self.step_blocked = key.starts_with("if:") && !is_true(key);
            return;
        }
        if !key.starts_with("if:") {
            return;
        }
        if self.in_step {
            self.step_blocked |= !is_true(key);
        } else {
            self.job_blocked |= !is_true(key);
        }
    }

    /// Returns whether a value on this line would execute.
    fn executes(&self) -> bool { !(self.step_blocked || self.job_blocked) }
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
        let mut state = Walk::default();
        for line in text.lines() {
            let current = Text(line);
            state.observe(current);
            if state.executes() {
                record(&mut commands, &mut uses, line);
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
    /// The command is split into shell words and the word after `make` must be
    /// the target, so `echo make verus` and `make -C . verus` do not count.
    /// This repository's step is a plain `make verus`.
    pub fn runs_make(&self, target: &str) -> bool {
        self.commands
            .iter()
            .any(|command| Command::new(command).invokes_make(target))
    }

    /// Returns whether a step runs the pinned prover-install action.
    pub fn installs_the_prover(&self) -> bool {
        const ACTION: &str = "leynos/shared-actions/.github/actions/install-prover-tools@";
        self.uses.iter().any(|action| {
            action.strip_prefix(ACTION).is_some_and(|revision| {
                revision.len() >= 7 && revision.chars().all(|c| c.is_ascii_hexdigit())
            })
        })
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
                let (next, entry) = Text(line).advance(*scan, &head);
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

/// One whitespace-delimited word of a shell command.
#[derive(Clone, Copy)]
struct Word<'a>(&'a str);

impl Word<'_> {
    /// Returns whether the word is a shell `NAME=value` assignment.
    fn is_assignment(self) -> bool {
        self.0.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
        })
    }

    /// Returns whether the word may precede a command without being the command.
    fn is_prefix(self) -> bool { self.0.starts_with('-') || self.is_assignment() }

    /// Returns whether the word is a Make option that only prints the recipe.
    ///
    /// `-n`, `--just-print`, `--dry-run`, `--recon`, and `-q`/`--question` all
    /// stop Make from executing the target.
    fn suppresses_execution(self) -> bool {
        matches!(
            self.0,
            "-n" | "--just-print" | "--dry-run" | "--recon" | "-q" | "--question"
        )
    }
}

/// A shell command line, split into words.
#[derive(Clone, Copy)]
pub struct Command<'a>(&'a str);

impl<'a> Command<'a> {
    /// Wraps a command line.
    pub fn new(text: &'a str) -> Self { Self(text) }

    /// Returns the words, without Make's silent `@`.
    fn words(self) -> Vec<Word<'a>> {
        self.0
            .split_whitespace()
            .map(|word| Word(word.trim_start_matches('@')))
            .collect()
    }

    /// Returns whether the command invokes `make` on `target`.
    ///
    /// The words are compared, so `echo make verus` prints the call without
    /// making it and does not count: every word before `make` must be an option
    /// or a `NAME=value` assignment.
    pub fn invokes_make(self, target: &str) -> bool {
        let words = self.words();
        let Some(at) = words.iter().position(|word| word.0 == "make") else {
            return false;
        };
        let prefix_is_shell_free = words.iter().take(at).all(|word| word.is_prefix());
        // `-n`/`--dry-run` and friends only print the recipe, so the proof would
        // not run. They may appear before or after the target.
        let executes = !words.iter().any(|word| word.suppresses_execution());
        prefix_is_shell_free && executes && words.get(at + 1).is_some_and(|next| next.0 == target)
    }
}
