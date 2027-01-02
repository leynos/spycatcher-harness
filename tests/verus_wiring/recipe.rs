//! What a Make recipe or command actually runs.
//!
//! A recipe is a shell command, and several spellings look like they run the
//! proof while printing it or doing nothing: `@printf verus run`, `echo
//! prover-tools`, `-$(PROVER_TOOLS) ...` (Make ignores the failure), and
//! `make verus || true` (the shell masks it). Each predicate below answers one
//! question about a single command, so the wiring checks can compose them.

/// Returns the value of `--proof-file`, if the flags are a run of options.
///
/// Each `--flag` must be followed by its value, so a line that only mentions a
/// path in a comment supplies no proof file. A shell comment is removed before
/// the flags are read, so `# --proof-file ...` cannot stand in for the flag. A
/// shell control operator makes the flags one command among several, so they
/// are not read as the proof file of a single `verus run`.
pub fn proof_file_argument(flags: &str) -> Option<String> {
    let visible = without_shell_comment(flags);
    let words = words(visible);
    if words.iter().any(|word| word.has_separator()) {
        return None;
    }
    let positions: Vec<usize> = words
        .iter()
        .enumerate()
        .filter(|(_, word)| word.0 == "--proof-file")
        .map(|(at, _)| at)
        .collect();
    let [at] = positions.as_slice() else {
        return None;
    };
    let value = words.get(at + 1)?.0;
    let is_value = !value.starts_with("--") && !value.starts_with('#');
    is_value.then(|| value.to_owned())
}

/// Returns whether a command runs the `prover-tools` CLI rather than printing it.
///
/// The command must start with `uv tool run` (after Make variables are
/// expanded by the reader) and end in `prover-tools`. A command that merely
/// mentions the name — `echo prover-tools` — or no-ops the call — `: run ...` —
/// is not evidence that the CLI runs, and neither is a call asking for
/// `--help`. The tool source must come from the pinned `$(PROVER_TOOLS_SOURCE)`
/// variable through `--from`, optionally quoted, so a command that runs an
/// unpinned or unnamed source is rejected too. A shell comment in this prefix
/// would swallow the proof subcommand that follows it in the recipe, so a
/// command carrying one is rejected rather than trimmed; a quoted literal hash
/// is not a comment and stays accepted.
pub fn invokes_prover_tools(command: &str) -> bool {
    let visible = without_shell_comment(command);
    if visible != command {
        return false;
    }
    let words = words(visible);
    if words.iter().any(|word| word.has_separator()) {
        return false;
    }
    tool_arguments(&words).is_some_and(runs_cli)
}

/// Returns whether a recipe line runs the prover rather than printing it.
///
/// Only the configured prover CLI can run the verifier, so the first word must
/// be exactly `$(PROVER_TOOLS)` or `${PROVER_TOOLS}`, and `verus run` must be
/// the two words immediately after it. A literal `prover-tools` can resolve a
/// different executable from `PATH`, so it is not evidence that the pinned
/// command runs. A recipe that merely contains those two adjacent words —
/// `@printf verus run`, `@true verus run`, or a CLI call that asks for
/// `--help` first — prints or does nothing instead, so it is not evidence.
/// Make's `-` prefix ignores the recipe's exit status, which masks a failed
/// proof, and a shell separator makes the call one command among several, so
/// both are rejected too.
pub fn runs_prover(line: &str) -> bool {
    let command = line.trim_start_matches('@').trim_start();
    // `-` tells Make to ignore this recipe's failure; `@` only silences it.
    if command.starts_with('-') {
        return false;
    }
    let words = words(command);
    if words.iter().any(|word| word.has_separator()) {
        return false;
    }
    let Some(cli) = words.first() else {
        return false;
    };
    cli.is_prover_cli() && words.get(1..3).is_some_and(|pair| is_verus_run(pair))
}

/// Returns whether a word carries a shell control operator, glued or spaced.
///
/// `make verus ||true` and `make verus || true` mask a failure identically, so
/// the check inspects the text rather than requiring whitespace around it.
pub fn contains_separator(word: &str) -> bool { Word(word).has_separator() }

/// Returns whether the two words are exactly `verus run`.
fn is_verus_run(pair: &[Word<'_>]) -> bool {
    matches!(pair, [verus, run] if verus.0 == "verus" && run.0 == "run")
}

/// Returns the command text before any shell comment.
///
/// A `#` starts a shell comment only at the start of an unquoted word; Make
/// turns an escaped hash into literal text the shell would comment out, so
/// trimming here keeps the command checks from counting words that never
/// reach the prover. Quoted or backslash-escaped hashes stay in the command.
fn without_shell_comment(text: &str) -> &str {
    let start = text
        .char_indices()
        .find(|&(at, ch)| starts_shell_comment(text, at, ch))
        .map(|(at, _)| at);
    start.map_or(text, |at| text.get(..at).unwrap_or(text))
}

/// Returns whether `ch` at byte `at` starts a shell comment.
fn starts_shell_comment(text: &str, at: usize, ch: char) -> bool {
    if ch != '#' {
        return false;
    }
    let before = text.get(..at).unwrap_or_default();
    let word_start = before.chars().next_back().is_none_or(is_shell_boundary);
    word_start && shell_quote_after(before).is_none()
}

/// Returns whether `ch` can precede the start of a shell word.
fn is_shell_boundary(ch: char) -> bool { ch.is_whitespace() || ";|&()<>".contains(ch) }

/// Returns the shell quote still open after reading `text`.
fn shell_quote_after(text: &str) -> Option<char> {
    text.chars()
        .fold(ShellState::Unquoted, ShellState::after)
        .quote()
}

/// The shell quoting state while scanning a command.
#[derive(Clone, Copy)]
enum ShellState {
    /// Outside any quote.
    Unquoted,
    /// After a backslash outside a quote.
    Escaped,
    /// Inside single quotes.
    SingleQuoted,
    /// Inside double quotes.
    DoubleQuoted,
    /// After a backslash inside double quotes.
    DoubleEscaped,
}

impl ShellState {
    /// Returns the state after reading `ch`.
    fn after(self, ch: char) -> Self {
        match self {
            Self::Escaped => Self::Unquoted,
            Self::DoubleEscaped => Self::DoubleQuoted,
            Self::SingleQuoted => Self::after_single(ch),
            Self::DoubleQuoted => Self::after_double(ch),
            Self::Unquoted => Self::after_unquoted(ch),
        }
    }

    /// Returns the quote still open in this state.
    fn quote(self) -> Option<char> {
        match self {
            Self::SingleQuoted => Some('\''),
            Self::DoubleQuoted | Self::DoubleEscaped => Some('"'),
            Self::Unquoted | Self::Escaped => None,
        }
    }

    /// Returns the state after an unquoted character.
    fn after_unquoted(ch: char) -> Self {
        match ch {
            '\\' => Self::Escaped,
            '\'' => Self::SingleQuoted,
            '"' => Self::DoubleQuoted,
            _ => Self::Unquoted,
        }
    }

    /// Returns the state after a single-quoted character.
    fn after_single(ch: char) -> Self {
        if ch == '\'' {
            Self::Unquoted
        } else {
            Self::SingleQuoted
        }
    }

    /// Returns the state after a double-quoted character.
    fn after_double(ch: char) -> Self {
        match ch {
            '\\' => Self::DoubleEscaped,
            '"' => Self::Unquoted,
            _ => Self::DoubleQuoted,
        }
    }
}

/// Splits a command into whitespace-delimited words.
fn words(text: &str) -> Vec<Word<'_>> { text.split_whitespace().map(Word).collect() }

/// Returns the arguments after `uv tool run`, or after the vendored uv gate's
/// `tool` command, if the command starts with either.
fn tool_arguments<'a>(words: &'a [Word<'a>]) -> Option<&'a [Word<'a>]> {
    if let [
        Word("python3"),
        Word("scripts/uv_gate.py"),
        Word("tool"),
        rest @ ..,
    ] = strip_prefixes(words)
    {
        return Some(rest);
    }
    let [uv, tool, run, rest @ ..] = strip_prefixes(words) else {
        return None;
    };
    let starts_the_cli = uv.is_uv() && tool.0 == "tool" && run.0 == "run";
    starts_the_cli.then_some(rest)
}

/// Match the supported uv options before the executable. An extra positional
/// word selects a different tool even when the last word is `prover-tools`.
fn runs_cli(args: &[Word<'_>]) -> bool {
    let options = match args {
        [Word("--python"), version, rest @ ..] if !version.0.starts_with('-') => rest,
        _ => args,
    };
    matches!(
        options,
        [Word("--from"), source, Word("prover-tools")]
            | [Word("--from"), source, Word("--"), Word("prover-tools")]
            if source.is_pinned_source()
    )
}

/// Returns the words after leading assignments and Make variable prefixes.
///
/// The real recipe sets cache directories with `$(UV_ENV)` and names `uv`
/// through `$(UV)`. The reader expands both, leaving `NAME=value` assignments
/// before `uv`; those are prefixes to the command, not the command itself.
fn strip_prefixes<'a>(words: &'a [Word<'a>]) -> &'a [Word<'a>] {
    let count = words.iter().take_while(|word| word.is_prefix()).count();
    words.get(count..).unwrap_or_default()
}

/// One whitespace-delimited word of a command.
#[derive(Clone, Copy)]
struct Word<'a>(&'a str);

impl Word<'_> {
    /// Returns whether the word names `uv` literally.
    ///
    /// A Make variable such as `$(UV)` or `$(ECHO)` is expanded by the
    /// Makefile reader before this check, so an unresolved variable is not a
    /// command and is rejected rather than skipped.
    fn is_uv(self) -> bool { self.0 == "uv" }

    /// Returns whether the word may precede the command without being it.
    ///
    /// Only a shell `NAME=value` assignment may; an unresolved Make variable
    /// could expand to a command or a no-op, so it is not skipped.
    fn is_prefix(self) -> bool { self.is_assignment() }

    /// Returns whether the word is a shell `NAME=value` assignment.
    fn is_assignment(self) -> bool {
        self.0.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
        })
    }

    /// Returns whether the word is `$(PROVER_TOOLS_SOURCE)`, quoted or not.
    fn is_pinned_source(self) -> bool {
        self.0.trim_matches(['"', '\'']) == "$(PROVER_TOOLS_SOURCE)"
    }

    /// Returns whether the word invokes the configured prover CLI.
    ///
    /// The command must come through `PROVER_TOOLS`, whose pinned source is
    /// checked separately; a literal `prover-tools` could run a different
    /// executable from `PATH`.
    fn is_prover_cli(self) -> bool { matches!(self.0, "$(PROVER_TOOLS)" | "${PROVER_TOOLS}") }

    /// Returns whether the word carries a shell control operator.
    fn has_separator(self) -> bool {
        self.0.contains("||")
            || self.0.contains("&&")
            || self.0.contains(';')
            || self.0.contains('|')
            || self.0.contains('&')
    }
}
