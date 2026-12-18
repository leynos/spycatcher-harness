//! One workflow step and the fields that decide whether it runs.
//!
//! A step is a YAML mapping with direct fields at one indent below its `- `
//! line. These types read only those fields, so a `name:`, a block-scalar body
//! or a nested mapping cannot stand in for a `run:` command or an `if:` guard.

use super::{
    workflow_shell::{ShellSetting, step_shell},
    workflow_yaml::{Field, unquote},
};

/// One line of workflow text.
#[derive(Clone, Copy)]
pub(super) struct Text<'a>(pub(super) &'a str);

impl Text<'_> {
    /// Returns whether the line begins a workflow step.
    pub(super) fn starts_step(self) -> bool {
        let trimmed = self.0.trim_start();
        trimmed.starts_with("- ") || trimmed == "-"
    }

    /// Returns the number of leading spaces.
    pub(super) fn indent(self) -> usize { self.0.len() - self.0.trim_start().len() }

    /// Returns whether the line is blank or a comment, so evidence of nothing.
    pub(super) fn is_inert(self) -> bool {
        let trimmed = self.0.trim();
        trimmed.is_empty() || trimmed.starts_with('#')
    }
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
    /// judged, so an `if: false` inside a block body or nested mapping is data,
    /// not a condition.
    pub(super) fn executes(&self) -> bool {
        !self
            .direct_fields()
            .iter()
            .any(|field| field.stops_execution())
    }

    /// Records the step's `run:` and `uses:` values from its direct fields.
    ///
    /// Only a direct field of the step mapping counts. A value nested under a
    /// sibling key such as `env:` is data the step passes to a command, never a
    /// command itself, so `env: { run: make verus }` is not evidence. A `run:`
    /// is recorded only when the step's effective shell executes its script;
    /// `uses:` steps are unaffected by `defaults.run.shell`.
    pub(super) fn record_into(
        &self,
        inherited: ShellSetting<'a>,
        commands: &mut Vec<String>,
        uses: &mut Vec<String>,
    ) {
        let fields = self.direct_fields();
        let shell_executes = step_shell(&fields, inherited).executes();
        for field in fields {
            if field.key == "run" {
                record_run(field, shell_executes, commands);
            } else if field.key == "uses" {
                record_uses(field, uses);
            }
        }
    }

    /// Returns the step's own mapping fields, without block bodies or nested keys.
    ///
    /// A block body runs until the indentation returns to its key, so a line
    /// deeper than the open scalar is data, not a field. Inert lines are
    /// skipped, and only the `- ` line's own fields or a key at the step
    /// mapping's indent count.
    fn direct_fields(&self) -> Vec<Field<'a>> {
        let mut yaml = crate::workflow_yaml::Scanner::new();
        let mut fields = Vec::new();
        for line in &self.lines {
            let Some(parsed) = yaml.scan(line.0) else {
                continue;
            };
            if self.is_direct_field(*line)
                && let Some(field) = parsed.field
            {
                fields.push(field);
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

/// Records a step's `run:` command when its shell executes a non-empty scalar.
fn record_run(field: Field<'_>, shell_executes: bool, commands: &mut Vec<String>) {
    if shell_executes && is_inline_scalar(field) {
        commands.push(unquote(field.value).to_owned());
    }
}

/// Records a step's `uses:` reference unless its value is a block scalar.
fn record_uses(field: Field<'_>, uses: &mut Vec<String>) {
    if !field.opens_block_scalar() {
        uses.push(unquote(field.value).to_owned());
    }
}

/// Returns whether a field carries a non-empty inline scalar value.
fn is_inline_scalar(field: Field<'_>) -> bool {
    !field.opens_block_scalar() && !field.value.is_empty()
}

/// Appends a line to the open step, if there is one.
pub(super) fn hold<'a>(current: &mut Option<Step<'a>>, line: Text<'a>) {
    if let Some(held) = current.as_mut() {
        held.push(line);
    }
}
