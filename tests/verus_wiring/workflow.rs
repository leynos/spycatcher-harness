//! The workflow half of the wiring readers.
//!
//! It models the steps a workflow would execute, so a `name:` or a comment
//! cannot stand in for a `run:` command. The path filters that decide whether a
//! change triggers the workflow live in the path module.

use crate::{paths::Trigger, reader::is_commit_revision, shell::Command};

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
    ///
    /// A block scalar's body is skipped entirely: it is data the shell may
    /// print, not a key the workflow executes, so an embedded `run:` or
    /// `uses:` inside a heredoc or a `|` body is not evidence.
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

    /// Returns whether the line opens a block scalar, so later indented lines
    /// are its body and not workflow keys.
    fn opens_block_scalar(self) -> bool {
        self.key_text().split_once(':').is_some_and(|(_, value)| {
            let trimmed = value.trim();
            trimmed.starts_with('|') || trimmed.starts_with('>')
        })
    }

    /// Returns the indent of the mapping key on this line.
    ///
    /// On a step's `- ` line the key starts two columns after the hyphen, so a
    /// block scalar's body must be indented past the key, not past the hyphen.
    fn key_indent(self) -> usize {
        if self.starts_step() {
            self.indent() + 2
        } else {
            self.indent()
        }
    }
}

/// Records the executable value of one step line, if it holds one.
fn record_line(line: Text<'_>, commands: &mut Vec<String>, uses: &mut Vec<String>) {
    match line.step_value() {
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

/// Returns whether a condition can keep what it guards from running.
///
/// Only an absent condition or exactly `true` lets it run; a compound
/// expression or a context check fails closed.
fn blocks(key: &str) -> bool { key.starts_with("if:") && !is_true(key) }

/// Returns whether a job-level key stops the job from producing evidence.
///
/// A condition that is not exactly true, or a `continue-on-error` that is not
/// exactly false, both mean a failed proof would still read as a passing run.
fn stops_the_job(key: &str) -> bool { blocks(key) || tolerates_failure(key) }

/// Returns whether a field tolerates failure, so a failed proof still passes.
///
/// `continue-on-error: true` keeps the step or job green when the verifier
/// fails, which hides a broken proof exactly as a skipped step does. An absent
/// value, or an explicit `false`, runs normally.
fn tolerates_failure(key: &str) -> bool {
    let Some(setting) = key.strip_prefix("continue-on-error:") else {
        return false;
    };
    let bare = setting.trim().trim_matches(['"', '\'']);
    // Only an explicit false is safe; anything else fails closed.
    !matches!(bare, "false" | "${{ false }}")
}

/// One workflow step: its `- ` line and every deeper line that belongs to it.
///
/// A step's `if:` can follow its `run:` or `uses:` on a later line, so recording
/// a value as the line arrives would credit a command from a disabled step.
/// Holding the block first means its condition is known before anything counts.
struct Step<'a> {
    /// The indent of the `- ` line, which ends the step when reached again.
    indent: usize,
    /// The step's own lines, the header first.
    lines: Vec<Text<'a>>,
}

impl<'a> Step<'a> {
    /// Starts a step at its `- ` line.
    fn new(first: Text<'a>) -> Self {
        Self {
            indent: first.indent(),
            lines: vec![first],
        }
    }

    /// Returns whether a line continues this step rather than ending it.
    ///
    /// A blank or comment-only line is part of no step and ends none either,
    /// so a condition after one still belongs to the step above it. Any line
    /// indented deeper than the `- ` line belongs to this step, even one that
    /// looks like a nested sequence item.
    fn accepts(&self, line: Text<'a>) -> bool { line.is_inert() || line.indent() > self.indent }

    /// Adds a continuation line.
    fn push(&mut self, line: Text<'a>) { self.lines.push(line); }

    /// Returns whether the step's own condition lets it run.
    ///
    /// A step that ignores failure is no evidence either: the proof could fail
    /// and the run would still be green. Only the step's direct fields are
    /// judged, so an `if: false` inside a block-scalar body or a nested mapping
    /// is data, not a condition.
    fn executes(&self) -> bool {
        !self
            .direct_fields()
            .iter()
            .any(|line| stops_the_job(line.key_text()))
    }

    /// Records the step's `run:` and `uses:` values from its direct fields.
    ///
    /// Only a direct field of the step mapping counts. A value nested under a
    /// sibling key such as `env:` is data the step passes to a command, never a
    /// command itself, so `env: { run: make verus }` is not evidence.
    fn record_into(&self, commands: &mut Vec<String>, uses: &mut Vec<String>) {
        for line in self.direct_fields() {
            record_line(line, commands, uses);
        }
    }

    /// Returns the step's own mapping lines, without block bodies or nested keys.
    ///
    /// A block body runs until the indentation returns to its key, so a line
    /// deeper than the open scalar is data, not a field. Inert lines are
    /// skipped, and only the `- ` line's own fields or a key at the step
    /// mapping's indent count.
    fn direct_fields(&self) -> Vec<Text<'a>> {
        let mut scalar: Option<usize> = None;
        let mut fields = Vec::new();
        for line in &self.lines {
            let is_body = scalar.is_some_and(|open| line.indent() > open);
            if line.is_inert() || is_body {
                continue;
            }
            scalar = line.opens_block_scalar().then_some(line.key_indent());
            if self.is_direct_field(*line) {
                fields.push(*line);
            }
        }
        fields
    }

    /// Returns whether the line is a direct field of the step mapping.
    ///
    /// The step's own keys sit at one indent below its `- ` line, or beside it
    /// on the same physical line. Anything deeper is nested under a key.
    fn is_direct_field(&self, line: Text<'_>) -> bool {
        let is_inline_field = line.starts_step() && line.indent() == self.indent;
        is_inline_field || line.indent() == self.indent + 2
    }
}

/// One workflow job: its `if:` and the steps it runs.
///
/// The job is buffered because GitHub accepts a job's `if:` after its `steps:`,
/// where a streaming reader would already have credited every step.
struct Job<'a> {
    /// Every line of the job body, the key line first.
    lines: Vec<Text<'a>>,
}

impl<'a> Job<'a> {
    /// Starts a job at its two-space key line.
    fn new(first: Text<'a>) -> Self { Self { lines: vec![first] } }

    /// Returns whether the line belongs to this job rather than starting one.
    ///
    /// A blank or comment-only line changes nothing, so it must not end the
    /// job: a step's `if:` on the far side of one still conditions that step.
    fn accepts(line: Text<'a>) -> bool {
        line.is_inert() || line.starts_step() || line.indent() > 2
    }

    /// Adds a line of the job body.
    fn push(&mut self, line: Text<'a>) { self.lines.push(line); }

    /// Returns whether the job's own condition lets it run.
    ///
    /// Only lines outside every step are considered: an `if:` inside a step
    /// conditions that step, which its own `executes` judges.
    fn executes(&self) -> bool {
        let mut step_indent: Option<usize> = None;
        for line in &self.lines {
            // A blank or comment line neither ends a step nor conditions a job,
            // so the step scope has to survive it; otherwise a step's own `if:`
            // below a blank line would read as the job's condition.
            if line.is_inert() {
                continue;
            }
            if line.starts_step() {
                step_indent = Some(line.indent());
                continue;
            }
            step_indent = step_indent.filter(|open| line.indent() > *open);
            // Inside a step the line conditions that step, which its own
            // `executes` judges, so only job-level lines are read here.
            let is_job_level = step_indent.is_none();
            if is_job_level && stops_the_job(line.key_text()) {
                return false;
            }
        }
        true
    }

    /// Records the values of every step that executes.
    fn record_into(&self, commands: &mut Vec<String>, uses: &mut Vec<String>) {
        for step in self.steps() {
            if step.executes() {
                step.record_into(commands, uses);
            }
        }
    }

    /// Returns the steps of the job, in order.
    fn steps(&self) -> Vec<Step<'a>> {
        let mut steps = Vec::new();
        let mut current: Option<Step<'a>> = None;
        let mut scalar: Option<usize> = None;
        for raw in &self.lines {
            let line = *raw;
            // A block scalar's body is data even when it looks like a step
            // header, so it stays inside the current step rather than starting
            // one. Inert lines keep their position in a step or scalar.
            if line.is_inert() || is_scalar_body(line, scalar) {
                hold(&mut current, line);
                continue;
            }
            scalar = line.opens_block_scalar().then_some(line.key_indent());
            step_into(&mut steps, &mut current, line);
        }
        steps.extend(current);
        steps
    }
}

/// Returns whether the line lies inside an open block scalar's body.
fn is_scalar_body(line: Text<'_>, scalar: Option<usize>) -> bool {
    scalar.is_some_and(|open| line.indent() > open)
}

/// Appends a line to the open step, if there is one.
fn hold<'a>(current: &mut Option<Step<'a>>, line: Text<'a>) {
    if let Some(held) = current.as_mut() {
        held.push(line);
    }
}

/// Adds a line to the current step, or starts a new step with it.
fn step_into<'a>(steps: &mut Vec<Step<'a>>, current: &mut Option<Step<'a>>, line: Text<'a>) {
    if current.as_ref().is_some_and(|held| held.accepts(line)) {
        hold(current, line);
        return;
    }
    steps.extend(current.take());
    *current = line.starts_step().then(|| Step::new(line));
}

/// Returns the workflow's jobs, in order.
///
/// A two-space key that is not a step opens a job; anything else is
/// workflow-level text, which runs nothing.
fn jobs(text: &str) -> Vec<Job<'_>> {
    let mut jobs = Vec::new();
    let mut current: Option<Job<'_>> = None;
    for raw in text.lines() {
        let line = Text(raw);
        match &mut current {
            Some(held) if Job::accepts(line) => held.push(line),
            held => {
                jobs.extend(held.take());
                current = (line.indent() == 2 && !line.starts_step()).then(|| Job::new(line));
            }
        }
    }
    jobs.extend(current);
    jobs
}

/// A GitHub Actions workflow, read as steps rather than as text.
pub struct Workflow {
    /// The text, kept for trigger filters.
    text: String,
    /// The `run:` commands of every step that executes, names excluded.
    commands: Vec<String>,
    /// The `uses:` references of every step that executes.
    uses: Vec<String>,
}

impl Workflow {
    /// Parses workflow text.
    ///
    /// Only `run:` and `uses:` values of a step that executes are collected. A
    /// step's `name:`, a comment, or a `run:` embedded in a block-scalar body is
    /// never a command, so none of them proves the proof runs.
    pub fn new(text: String) -> Self {
        let mut commands = Vec::new();
        let mut uses = Vec::new();
        for job in jobs(&text) {
            if job.executes() {
                job.record_into(&mut commands, &mut uses);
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
        self.uses
            .iter()
            .any(|action| action.strip_prefix(ACTION).is_some_and(is_commit_revision))
    }

    /// Returns the `paths:` entries of a trigger.
    ///
    /// The scan lives in the path module, so the filter grammar and the step
    /// grammar stay separate concerns.
    pub fn paths(&self, trigger: Trigger) -> Vec<&str> {
        crate::paths::entries(&self.text, trigger)
    }
}
