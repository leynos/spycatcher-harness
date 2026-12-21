//! The workflow half of the wiring readers.
//!
//! It models the jobs and steps a workflow would execute, so a `name:` or a
//! comment cannot stand in for a `run:` command. The step grammar lives in the
//! step module, the shared YAML field and scalar rules in the YAML module, and
//! the effective-shell rules in the shell module; the path filters that decide
//! whether a change triggers the workflow live in the path module.

use crate::{
    paths::Trigger,
    reader::is_commit_revision,
    shell::Command,
    workflow_shell::{ShellSetting, defaults_shell},
    workflow_step::{Step, Text, hold},
    workflow_yaml::{JOB_FIELD_INDENT, Scanned, Scanner},
};

/// One workflow job: its buffered lines.
///
/// The job is buffered because GitHub accepts a job's `if:` after its `steps:`,
/// where a streaming reader would already have credited every step.
struct Job<'a> {
    /// Every line of the job body, including complete scalar values.
    lines: Vec<&'a str>,
}

impl<'a> Job<'a> {
    /// Starts a job at its two-space key line.
    fn new(first: &'a str) -> Self { Self { lines: vec![first] } }

    /// Adds a line of the job body.
    fn push(&mut self, line: &'a str) { self.lines.push(line); }

    /// Returns whether the job's own condition lets it run.
    ///
    /// Only direct job fields are considered: a nested `env:` mapping or a
    /// block-scalar body is data, even when it contains `if:` or
    /// `continue-on-error:`. Direct fields sit at [`JOB_FIELD_INDENT`] and are
    /// not step lines.
    fn executes(&self) -> bool {
        let mut scanner = Scanner::new();
        for raw in &self.lines {
            let Some(line) = scanner.scan(raw) else {
                continue;
            };
            let Some(field) = line.field else {
                continue;
            };
            let is_direct_field = line.indent == JOB_FIELD_INDENT && !line.starts_step;
            if is_direct_field && field.stops_execution() {
                return false;
            }
        }
        true
    }

    /// Records the values of every step that executes.
    ///
    /// The job's own `defaults.run.shell`, when present, overrides the
    /// workflow default for every step in this job; a step's own `shell:` still
    /// overrides both.
    fn record_into(
        &self,
        workflow_shell: ShellSetting<'a>,
        commands: &mut Vec<String>,
        uses: &mut Vec<String>,
    ) {
        let job_shell = defaults_shell(&self.lines, JOB_FIELD_INDENT).unwrap_or(workflow_shell);
        for step in self.steps() {
            if step.executes() {
                step.record_into(job_shell, commands, uses);
            }
        }
    }

    /// Returns the steps of the job's direct `steps:` sequence, in order.
    ///
    /// A list item elsewhere in the job, such as a matrix entry under
    /// `strategy:`, is data rather than a step, so only items in the direct
    /// `steps:` block count. The scanner skips block-scalar bodies and quoted
    /// multi-line values, so text inside them cannot look like a step.
    fn steps(&self) -> Vec<Step<'a>> {
        let mut scanner = Scanner::new();
        let mut scan = StepScan::default();
        for raw in &self.lines {
            if let Some(line) = scanner.scan(raw) {
                scan.feed(line, raw);
            } else {
                hold(&mut scan.current, Text(raw));
            }
        }
        scan.finish()
    }
}

/// Accumulates the steps of a job's direct `steps:` sequence.
#[derive(Default)]
struct StepScan<'a> {
    /// Completed steps, in order.
    steps: Vec<Step<'a>>,
    /// The step currently accepting continuation lines.
    current: Option<Step<'a>>,
    /// Whether the direct `steps:` block is open.
    in_steps: bool,
    /// The indentation of the current sequence's `- ` markers.
    step_indent: Option<usize>,
}

impl<'a> StepScan<'a> {
    /// Advances by one structural line of the job.
    fn feed(&mut self, line: Scanned<'a>, raw: &'a str) {
        if line.indent <= JOB_FIELD_INDENT && !line.starts_step {
            self.leave_or_open(line);
            return;
        }
        if !self.in_steps {
            return;
        }
        self.accept_step_line(line, raw);
    }

    /// Handles a job-level field that opens or closes the `steps:` block.
    fn leave_or_open(&mut self, line: Scanned<'_>) {
        if is_steps_field(line) {
            self.in_steps = true;
        } else {
            self.in_steps = false;
            self.flush();
        }
        self.step_indent = None;
    }

    /// Folds one line inside the `steps:` block into the current step.
    fn accept_step_line(&mut self, line: Scanned<'a>, raw: &'a str) {
        let text = Text(raw);
        let starts_at_level =
            line.starts_step && self.step_indent.is_none_or(|open| open == line.indent);
        if starts_at_level {
            self.step_indent = Some(line.indent);
            self.flush();
            self.current = Some(Step::new(text));
        } else if self.current.as_ref().is_some_and(|step| step.accepts(text)) {
            hold(&mut self.current, text);
        } else {
            self.flush();
        }
    }

    /// Completes the current step, if any.
    fn flush(&mut self) { self.steps.extend(self.current.take()); }

    /// Returns the collected steps.
    fn finish(mut self) -> Vec<Step<'a>> {
        self.flush();
        self.steps
    }
}

/// Returns the workflow's jobs, in order, from the top-level `jobs:` mapping.
///
/// A two-space key opens a job only while the top-level `jobs:` mapping is
/// open. Another top-level key closes it, and the scanner skips block-scalar
/// bodies and quoted multi-line values, so environment text or comments cannot
/// start a fake job or contribute a step.
fn jobs(text: &str) -> Vec<Job<'_>> {
    let mut scanner = Scanner::new();
    let mut scan = JobsScan::default();
    for raw in text.lines() {
        if let Some(line) = scanner.scan(raw) {
            scan.feed(line, raw);
        } else {
            scan.push_line(raw);
        }
    }
    scan.finish()
}

/// Accumulates jobs while the top-level `jobs:` mapping is open.
#[derive(Default)]
struct JobsScan<'a> {
    /// Completed jobs, in order.
    jobs: Vec<Job<'a>>,
    /// The job currently accepting body lines.
    current: Option<Job<'a>>,
    /// Whether the top-level `jobs:` mapping is open.
    in_jobs: bool,
}

impl<'a> JobsScan<'a> {
    /// Advances by one structural workflow line.
    fn feed(&mut self, line: Scanned<'a>, raw: &'a str) {
        if is_top_level_field(line) {
            self.leave_jobs(line);
        } else if self.in_jobs {
            self.accept_job_line(line, raw);
        }
    }

    /// Closes the open job and decides whether the new top-level key opens jobs.
    fn leave_jobs(&mut self, line: Scanned<'_>) {
        self.close_job();
        self.in_jobs = line.field.is_some_and(|field| field.key == "jobs");
    }

    /// Opens a job at a two-space key or extends the current job body.
    fn accept_job_line(&mut self, line: Scanned<'a>, raw: &'a str) {
        if opens_job(line) {
            self.close_job();
            self.current = Some(Job::new(raw));
        } else if line.indent > 2 {
            self.push_line(raw);
        }
    }

    /// Adds a line to the open job, if any.
    fn push_line(&mut self, raw: &'a str) {
        if let Some(job) = self.current.as_mut() {
            job.push(raw);
        }
    }

    /// Moves the open job, if any, into the completed list.
    fn close_job(&mut self) { self.jobs.extend(self.current.take()); }

    /// Returns the collected jobs.
    fn finish(mut self) -> Vec<Job<'a>> {
        self.close_job();
        self.jobs
    }
}

/// Returns whether `line` is a top-level mapping field rather than a sequence item.
fn is_top_level_field(line: Scanned<'_>) -> bool { line.indent == 0 && !line.starts_step }

/// Returns whether `line` opens a job under the top-level `jobs:` mapping.
fn opens_job(line: Scanned<'_>) -> bool { line.indent == 2 && is_job_key(line) }

/// Returns whether `line` is a non-sequence line carrying a mapping field.
fn is_job_key(line: Scanned<'_>) -> bool { !line.starts_step && line.field.is_some() }

/// Returns whether a scanned line at job-field indent opens a direct `steps:`.
fn is_steps_field(line: Scanned<'_>) -> bool {
    line.indent == JOB_FIELD_INDENT && line.field.is_some_and(|field| field.key == "steps")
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
    /// never a command, so none of them proves the proof runs. A `run:` is
    /// collected only when its effective shell actually executes the script.
    pub fn new(text: String) -> Self {
        let all_lines: Vec<&str> = text.lines().collect();
        let workflow_shell = defaults_shell(&all_lines, 0).unwrap_or(ShellSetting::Default);
        let mut commands = Vec::new();
        let mut uses = Vec::new();
        for job in jobs(&text) {
            if job.executes() {
                job.record_into(workflow_shell, &mut commands, &mut uses);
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
