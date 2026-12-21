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
    let mut scan = DefaultsScan::new(owner_indent);
    for raw in lines {
        if let Some(line) = scanner.scan(raw) {
            scan.feed(line);
        }
    }
    scan.found
}

/// Tracks the `defaults: run: shell:` nesting under one owning mapping.
struct DefaultsScan<'a> {
    /// The indent of the mapping that owns the `defaults:` key.
    owner_indent: usize,
    /// Whether the current block is that mapping's `defaults:` mapping.
    in_defaults: bool,
    /// Whether the current block is that mapping's `defaults.run` mapping.
    in_run: bool,
    /// The `shell:` value found, if any.
    found: Option<ShellSetting<'a>>,
}

impl<'a> DefaultsScan<'a> {
    /// Starts a scan for `defaults:` fields at `owner_indent`.
    fn new(owner_indent: usize) -> Self {
        Self {
            owner_indent,
            in_defaults: false,
            in_run: false,
            found: None,
        }
    }

    /// The indent of direct fields inside the owning mapping.
    fn field_indent(&self) -> usize { self.owner_indent + 2 }

    /// Advances by one structural workflow line.
    fn feed(&mut self, line: Scanned<'a>) {
        let Some(field) = line.field else {
            return;
        };
        if self.is_owner_line(line) {
            self.in_defaults = self.is_defaults_field(line) && self.open_mapping(field);
            self.in_run = false;
        } else if self.is_run_line(line) {
            self.in_run = self.open_mapping(field);
        } else if self.is_shell_line(line) {
            self.found = Some(ShellSetting::Explicit(field.value));
        } else if line.indent <= self.field_indent() {
            self.in_run = false;
        }
    }

    /// Returns whether `line` is a direct field of the owning mapping.
    fn is_owner_line(&self, line: Scanned<'_>) -> bool {
        line.indent <= self.owner_indent && !line.starts_step
    }

    /// Enter a block mapping or record that its inline value is opaque.
    /// For example, `run: {shell: bash}` cannot be read as a nested block.
    fn open_mapping(&mut self, field: Field<'_>) -> bool {
        if field.value.is_empty() {
            return true;
        }
        self.found = Some(ShellSetting::Unsupported);
        false
    }

    /// Returns whether `line` is the owner's own `defaults:` key.
    fn is_defaults_field(&self, line: Scanned<'_>) -> bool {
        line.indent == self.owner_indent && is_key(line.field, "defaults")
    }

    /// Returns whether `line` is the `run:` key inside `defaults:`.
    fn is_run_line(&self, line: Scanned<'_>) -> bool {
        self.in_defaults && self.is_named_field_at(line, "run")
    }

    /// Returns whether `line` is a direct field of `defaults.run`.
    fn is_named_field_at(&self, line: Scanned<'_>, key: &str) -> bool {
        line.indent == self.field_indent() && is_key(line.field, key)
    }

    /// Returns whether `line` is the `shell:` key inside `defaults.run`.
    fn is_shell_line(&self, line: Scanned<'_>) -> bool { self.in_run && self.is_shell_field(line) }

    /// Returns whether `line` names `shell` two levels under `defaults.run`.
    fn is_shell_field(&self, line: Scanned<'_>) -> bool {
        line.indent == self.field_indent() + 2 && is_key(line.field, "shell")
    }
}

/// Returns whether a scanned field has the given mapping key.
fn is_key(candidate: Option<Field<'_>>, key: &str) -> bool {
    candidate.is_some_and(|field| field.key == key)
}
