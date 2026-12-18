//! One workflow step and the fields that decide whether it runs.
//!
//! A step is a YAML mapping with direct fields at one indent below its `- `
//! line. These types read only those fields, so a `name:`, a block-scalar body
//! or a nested mapping cannot stand in for a `run:` command or an `if:` guard.

/// One line of workflow text.
#[derive(Clone, Copy)]
pub(super) struct Text<'a>(pub(super) &'a str);

impl<'a> Text<'a> {
    /// Returns the line without its indent or a leading `- `.
    pub(super) fn key_text(self) -> &'a str { self.0.trim().trim_start_matches("- ") }

    /// Returns whether the line begins a workflow step.
    pub(super) fn starts_step(self) -> bool { self.0.trim_start().starts_with("- ") }

    /// Returns the number of leading spaces.
    pub(super) fn indent(self) -> usize { self.0.len() - self.0.trim_start().len() }

    /// Returns whether the line is blank or a comment, so evidence of nothing.
    pub(super) fn is_inert(self) -> bool {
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
    pub(super) fn opens_block_scalar(self) -> bool {
        self.key_text().split_once(':').is_some_and(|(_, value)| {
            let trimmed = value.trim();
            trimmed.starts_with('|') || trimmed.starts_with('>')
        })
    }

    /// Returns the indent of the mapping key on this line.
    ///
    /// On a step's `- ` line the key starts two columns after the hyphen, so a
    /// block scalar's body must be indented past the key, not past the hyphen.
    pub(super) fn key_indent(self) -> usize {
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
pub(super) fn stops_the_job(key: &str) -> bool { blocks(key) || tolerates_failure(key) }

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
pub(super) struct Step<'a> {
    /// The indent of the `- ` line, which ends the step when reached again.
    indent: usize,
    /// The step's own lines, the header first.
    lines: Vec<Text<'a>>,
}

impl<'a> Step<'a> {
    /// Starts a step at its `- ` line.
    pub(super) fn new(first: Text<'a>) -> Self {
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
    pub(super) fn accepts(&self, line: Text<'a>) -> bool {
        line.is_inert() || line.indent() > self.indent
    }

    /// Adds a continuation line.
    fn push(&mut self, line: Text<'a>) { self.lines.push(line); }

    /// Returns whether the step's own condition lets it run.
    ///
    /// A step that ignores failure is no evidence either: the proof could fail
    /// and the run would still be green. Only the step's direct fields are
    /// judged, so an `if: false` inside a block-scalar body or a nested mapping
    /// is data, not a condition.
    pub(super) fn executes(&self) -> bool {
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
    pub(super) fn record_into(&self, commands: &mut Vec<String>, uses: &mut Vec<String>) {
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

/// Returns whether the line lies inside an open block scalar's body.
pub(super) fn is_scalar_body(line: Text<'_>, scalar: Option<usize>) -> bool {
    scalar.is_some_and(|open| line.indent() > open)
}

/// Appends a line to the open step, if there is one.
pub(super) fn hold<'a>(current: &mut Option<Step<'a>>, line: Text<'a>) {
    if let Some(held) = current.as_mut() {
        held.push(line);
    }
}
