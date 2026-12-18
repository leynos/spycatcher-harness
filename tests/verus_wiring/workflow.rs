//! The workflow half of the wiring readers.
//!
//! It models the jobs and steps a workflow would execute, so a `name:` or a
//! comment cannot stand in for a `run:` command. The step grammar lives in the
//! step module; the path filters that decide whether a change triggers the
//! workflow live in the path module.

use crate::{
    paths::Trigger,
    reader::is_commit_revision,
    shell::Command,
    workflow_step::{Step, Text, hold, is_scalar_body, stops_the_job},
};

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
        let mut scalar: Option<usize> = None;
        for line in &self.lines {
            // Inert lines end no step; block-scalar bodies are data, so neither a
            // step-like line nor an `if:` inside them conditions the job.
            if line.is_inert() || is_scalar_body(*line, scalar) {
                continue;
            }
            scalar = line.opens_block_scalar().then_some(line.key_indent());
            if line.starts_step() {
                step_indent = Some(line.indent());
                continue;
            }
            step_indent = step_indent.filter(|open| line.indent() > *open);
            if step_indent.is_none() && stops_the_job(line.key_text()) {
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

    /// Returns the steps of the job's direct `steps:` sequence, in order.
    ///
    /// A list item elsewhere in the job, such as a matrix entry under
    /// `strategy:`, is data rather than a step, so only items in the direct
    /// `steps:` block count.
    fn steps(&self) -> Vec<Step<'a>> {
        let mut scan = StepScan::new();
        for line in &self.lines {
            scan.push(*line);
        }
        scan.finish()
    }
}

/// The scan state while collecting a job's direct `steps:` entries.
///
/// Keeping the state in one value lets each rule — leaving the block, opening
/// it, or starting a step — be a small method rather than one dense loop.
struct StepScan<'a> {
    /// The completed steps, in order.
    steps: Vec<Step<'a>>,
    /// The step currently collecting lines, if any.
    current: Option<Step<'a>>,
    /// The indent of an open block scalar's key, if one is open.
    scalar: Option<usize>,
    /// The indent of the steps sequence once its first item is seen.
    step_indent: Option<usize>,
    /// Whether the scan is inside the direct `steps:` block.
    in_steps: bool,
}

impl<'a> StepScan<'a> {
    /// The indent of a job's direct field keys and the `steps:` key.
    const JOB_FIELD_INDENT: usize = 4;

    /// Starts an empty scan.
    fn new() -> Self {
        Self {
            steps: Vec::new(),
            current: None,
            scalar: None,
            step_indent: None,
            in_steps: false,
        }
    }

    /// Consumes one job-body line.
    fn push(&mut self, line: Text<'a>) {
        // A block scalar's body is data even when it looks like a step header,
        // so it stays inside the current step rather than starting one. Inert
        // lines keep their position in a step or scalar.
        if line.is_inert() || is_scalar_body(line, self.scalar) {
            hold(&mut self.current, line);
            return;
        }
        self.scalar = line.opens_block_scalar().then_some(line.key_indent());
        if self.leaves_steps(line) {
            self.end_steps();
        }
        if !self.in_steps {
            self.enter_steps(line);
            return;
        }
        self.record_step_line(line);
    }

    /// Returns whether the line closes the open `steps:` block.
    fn leaves_steps(&self, line: Text<'_>) -> bool {
        if !self.in_steps || line.starts_step() {
            return false;
        }
        line.indent() <= Self::JOB_FIELD_INDENT
    }

    /// Closes the open `steps:` block and flushes its last step.
    fn end_steps(&mut self) {
        self.steps.extend(self.current.take());
        self.in_steps = false;
        self.step_indent = None;
    }

    /// Opens the `steps:` block when the line is its direct key.
    fn enter_steps(&mut self, line: Text<'_>) {
        if line.indent() != Self::JOB_FIELD_INDENT {
            return;
        }
        self.in_steps = line.key_text().starts_with("steps:");
    }

    /// Adds a line inside the `steps:` block to its step or starts a new one.
    fn record_step_line(&mut self, line: Text<'a>) {
        if self.current.as_ref().is_some_and(|step| step.accepts(line)) {
            hold(&mut self.current, line);
        } else if self.starts_step_at(line) {
            self.step_indent = Some(line.indent());
            self.steps.extend(self.current.take());
            self.current = Some(Step::new(line));
        } else {
            self.steps.extend(self.current.take());
        }
    }

    /// Returns whether the line starts a step at the sequence's indent.
    fn starts_step_at(&self, line: Text<'_>) -> bool {
        if !line.starts_step() {
            return false;
        }
        self.step_indent.is_none_or(|open| open == line.indent())
    }

    /// Returns the collected steps, flushing the last open step.
    fn finish(mut self) -> Vec<Step<'a>> {
        self.steps.extend(self.current.take());
        self.steps
    }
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
    ///
    /// A YAML comment or quotes around the `uses:` value are not part of the
    /// action reference, so both are removed before the pin is checked.
    pub fn installs_the_prover(&self) -> bool {
        const ACTION: &str = "leynos/shared-actions/.github/actions/install-prover-tools@";
        self.uses.iter().any(|action| {
            let bare = action
                .split_once(" #")
                .map_or(action.as_str(), |(head, _)| head)
                .trim()
                .trim_matches(['"', '\'']);
            bare.strip_prefix(ACTION).is_some_and(is_commit_revision)
        })
    }

    /// Returns the `paths:` entries of a trigger.
    ///
    /// The scan lives in the path module, so the filter grammar and the step
    /// grammar stay separate concerns.
    pub fn paths(&self, trigger: Trigger) -> Vec<&str> {
        crate::paths::entries(&self.text, trigger)
    }
}
