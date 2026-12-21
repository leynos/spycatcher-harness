//! Effective-shell resolution for workflow steps.
//!
//! A `run:` step executes its script through the shell selected by, in
//! precedence order, the step's `shell:`, the job's `defaults.run.shell`, the
//! workflow's `defaults.run.shell`, or GitHub's default shell. A setting such
//! as `echo {0}` receives the script path as an argument and exits without
//! running it, so a command is credited only when its effective shell actually
//! executes the script.

use super::workflow_yaml::{Field, Scanned, Scanner, unquote};

/// Returns whether a shell template runs the script it is passed.
///
/// GitHub supplies the command for a built-in shell. For explicit templates,
/// accept only known script invocations. For example, `bash -o pipefail {0}`
/// executes the file, whereas `bash -o noexec {0}` only reads it.
fn executes_template(template: &str) -> bool {
    let value = unquote(template.trim());
    if matches!(
        value,
        "bash" | "sh" | "pwsh" | "powershell" | "cmd" | "python"
    ) {
        return true;
    }
    let words: Vec<_> = value.split_whitespace().collect();
    let [program, options @ .., "{0}"] = words.as_slice() else {
        return false;
    };
    match *program {
        "bash" | "/bin/bash" | "/usr/bin/bash" => bash_options(options),
        "sh" | "/bin/sh" => matches!(options, [] | ["-e"]),
        "pwsh" | "powershell" => matches!(options, [flag] if flag.eq_ignore_ascii_case("-File")),
        "python" | "python3" => options.is_empty(),
        _ => false,
    }
}

/// Accept GitHub's Bash flags and their execution-preserving subsets.
fn bash_options(options: &[&str]) -> bool {
    let mut remaining = options;
    for flag in ["--noprofile", "--norc", "-e"] {
        remaining = remaining.strip_prefix(&[flag]).unwrap_or(remaining);
    }
    matches!(remaining, [] | ["-o", "pipefail"])
}

/// An effective shell setting for one `run:` step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellSetting<'a> {
    /// No explicit shell, so GitHub's default applies.
    Default,
    /// A mapping the line reader cannot inspect safely.
    Unsupported,
    /// An explicit shell command template.
    Explicit(&'a str),
}

impl ShellSetting<'_> {
    /// Returns whether this setting executes the script it is given.
    pub fn executes(self) -> bool {
        match self {
            Self::Default => true,
            Self::Unsupported => false,
            Self::Explicit(template) => executes_template(template),
        }
    }
}

/// Resolves a step's effective shell setting.
///
/// A step-level `shell:` overrides `inherited`, which the caller resolves from
/// the job and workflow defaults.
pub fn step_shell<'a>(fields: &[Field<'a>], inherited: ShellSetting<'a>) -> ShellSetting<'a> {
    fields
        .iter()
        .rev()
        .find(|field| field.key == "shell")
        .map_or(inherited, |field| ShellSetting::Explicit(field.value))
}

/// Returns the `defaults.run.shell` declared directly in `lines`, if any.
///
/// `owner_indent` is the indent of the mapping that owns the `defaults:` key:
/// zero for workflow-level defaults, four for a job's. Only direct mapping
/// fields are read and scalar bodies are skipped, so a `shell:` nested under
/// another key or printed in a block body is ignored.
pub fn defaults_shell<'a>(lines: &[&'a str], owner_indent: usize) -> Option<ShellSetting<'a>> {
    let mut scanner = Scanner::new();
    let mut fields = lines.iter().filter_map(|raw| scanner.scan(raw));
    let defaults = fields.find(|line| line.indent == owner_indent && named(*line, "defaults"))?;
    let mut parent = defaults;
    for key in ["run", "shell"] {
        if !parent.field?.value.is_empty() {
            return Some(ShellSetting::Unsupported);
        }
        parent = child_field(&mut fields, parent.indent, key)?;
    }
    Some(ShellSetting::Explicit(parent.field?.value))
}

/// Find a direct child using the first structural line to establish indentation.
/// An inline mapping cannot be inspected. A block without the key inherits
/// the enclosing setting.
fn child_field<'a>(
    lines: &mut impl Iterator<Item = Scanned<'a>>,
    parent_indent: usize,
    key: &str,
) -> Option<Scanned<'a>> {
    let mut children = lines
        .take_while(|line| line.indent > parent_indent)
        .peekable();
    let indent = children.peek()?.indent;
    children.find(|line| line.indent == indent && named(*line, key))
}

/// Match only mapping keys, excluding sequence items.
fn named(line: Scanned<'_>, key: &str) -> bool {
    !line.starts_step && line.field.is_some_and(|field| field.key == key)
}
