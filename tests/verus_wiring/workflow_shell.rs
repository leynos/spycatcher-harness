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
/// A bare built-in shell name (`bash`, `sh`, `pwsh`, `powershell`, `cmd`) is
/// accepted because GitHub supplies its invocation template. An explicit
/// command template is accepted only when it invokes a known shell with options
/// that execute a script file and names the script through `{0}` or `{1}`.
/// Options that only check syntax (`-n`) or evaluate inline text (`-c`) do not
/// execute the script file, so templates using them are rejected.
fn executes_template(template: &str) -> bool {
    let value = unquote(template.trim());
    if is_builtin_shell(value) {
        return true;
    }
    let mut words = value.split_whitespace();
    let Some(program) = words.next() else {
        return false;
    };
    let Some(interpreter) = interpreter(program) else {
        return false;
    };
    let args: Vec<&str> = words.collect();
    options_execute_script(interpreter, &args)
}

/// The shell or interpreter families whose option syntax the guard understands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Interpreter {
    /// A POSIX shell such as `bash`, `sh`, or `zsh`.
    Shell,
    /// PowerShell on any platform.
    PowerShell,
    /// Windows `cmd.exe`.
    Cmd,
    /// Python 3.
    Python,
}

/// Parses a shell or interpreter program name, including a directory prefix.
fn interpreter(program: &str) -> Option<Interpreter> {
    match program.rsplit('/').next().unwrap_or(program) {
        "bash" | "sh" | "zsh" => Some(Interpreter::Shell),
        "pwsh" | "powershell" => Some(Interpreter::PowerShell),
        "cmd" => Some(Interpreter::Cmd),
        "python" | "python3" => Some(Interpreter::Python),
        _ => None,
    }
}

/// Returns whether `value` is a bare shell or interpreter name GitHub accepts.
fn is_builtin_shell(value: &str) -> bool {
    matches!(
        value,
        "bash" | "sh" | "pwsh" | "powershell" | "cmd" | "python" | "python3"
    )
}

/// Returns whether `word` forwards the script via a `{0}` or `{1}` placeholder.
fn contains_placeholder(word: &str) -> bool { word.contains("{0}") || word.contains("{1}") }

/// Returns whether `args` run a script file through the placeholder.
///
/// The placeholder must be the positional script argument and must not be
/// consumed as an option value. `bash -n {0}`, `bash -c true {0}`, `bash -xc
/// {0}` and `bash -o {0}` are rejected; `bash -e {0}` and `bash -o pipefail
/// {0}` remain valid because they still execute the script.
fn options_execute_script(interpreter: Interpreter, args: &[&str]) -> bool {
    if interpreter == Interpreter::PowerShell {
        return pwsh_executes_script(args);
    }
    script_argument(interpreter, args).is_some_and(contains_placeholder)
}

/// Returns whether PowerShell options pass the placeholder to `-File`.
fn pwsh_executes_script(args: &[&str]) -> bool {
    let [flag, script] = args else {
        return false;
    };
    flag.eq_ignore_ascii_case("-File") && contains_placeholder(script)
}

/// Returns the first positional script argument, or `None` when execution is
/// disabled or no script argument remains.
fn script_argument<'a>(interpreter: Interpreter, args: &[&'a str]) -> Option<&'a str> {
    let mut pending_value = false;
    let mut options_end = false;
    for arg in args {
        if pending_value {
            pending_value = false;
            continue;
        }
        if options_end || !is_option(interpreter, arg) {
            return Some(*arg);
        }
        if *arg == "--" {
            options_end = true;
            continue;
        }
        if is_non_executing_option(interpreter, arg) {
            return None;
        }
        pending_value = option_takes_value(interpreter, arg);
    }
    None
}

/// Returns whether `arg` is an option word rather than a script argument.
fn is_option(interpreter: Interpreter, arg: &str) -> bool {
    if interpreter == Interpreter::Cmd {
        arg.starts_with('/')
    } else {
        arg.starts_with('-') && arg != "-"
    }
}

/// Returns whether an argument is an option that prevents script execution.
fn is_non_executing_option(interpreter: Interpreter, arg: &str) -> bool {
    match interpreter {
        Interpreter::Cmd => matches!(arg, "/c" | "/C" | "/k" | "/K"),
        Interpreter::Python => python_option(arg),
        Interpreter::Shell => shell_option(arg),
        Interpreter::PowerShell => false,
    }
}

/// Returns whether a shell option disables execution or evaluates inline text.
fn shell_option(arg: &str) -> bool {
    if arg.starts_with("--") {
        return matches!(arg, "--command" | "--syntax-only");
    }
    short_option_has(arg, &['n', 'c'])
}

/// Returns whether a Python option evaluates inline code or a module.
fn python_option(arg: &str) -> bool {
    if arg.starts_with("--") {
        return matches!(arg, "--command" | "--syntax-only" | "--module");
    }
    short_option_has(arg, &['c', 'm'])
}

/// Returns whether a short option cluster contains any letter in `letters`.
fn short_option_has(arg: &str, letters: &[char]) -> bool {
    arg.starts_with('-')
        && !arg.starts_with("--")
        && arg.chars().skip(1).any(|ch| letters.contains(&ch))
}

/// Returns whether `arg` consumes the following word as its value.
fn option_takes_value(interpreter: Interpreter, arg: &str) -> bool {
    match interpreter {
        Interpreter::Python => matches!(arg, "-W" | "-X"),
        Interpreter::Shell => matches!(arg, "-o" | "-O" | "--rcfile" | "--init-file"),
        Interpreter::Cmd | Interpreter::PowerShell => false,
    }
}

/// An effective shell setting for one `run:` step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellSetting<'a> {
    /// No explicit shell, so GitHub's default applies.
    Default,
    /// An explicit shell command template.
    Explicit(&'a str),
}

impl ShellSetting<'_> {
    /// Returns whether this setting executes the script it is given.
    pub fn executes(self) -> bool {
        match self {
            Self::Default => true,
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
pub fn defaults_shell<'a>(lines: &[&'a str], owner_indent: usize) -> Option<&'a str> {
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
    found: Option<&'a str>,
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
            self.close_owner(line);
        } else if self.is_run_line(line) {
            self.in_run = true;
        } else if self.is_shell_line(line) {
            self.found = Some(field.value);
        } else if line.indent <= self.field_indent() {
            self.in_run = false;
        }
    }

    /// Returns whether `line` is a direct field of the owning mapping.
    fn is_owner_line(&self, line: Scanned<'_>) -> bool {
        line.indent <= self.owner_indent && !line.starts_step
    }

    /// Opens or closes the `defaults:` mapping at an owner-level field.
    fn close_owner(&mut self, line: Scanned<'_>) {
        self.in_defaults = self.is_defaults_field(line);
        self.in_run = false;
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
