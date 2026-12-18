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
/// path in a comment supplies no proof file.
pub fn proof_file_argument(flags: &str) -> Option<String> {
    let words = words(flags);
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
/// unpinned or unnamed source is rejected too.
pub fn invokes_prover_tools(command: &str) -> bool {
    let words = words(command);
    if words.iter().any(|word| word.has_separator()) {
        return false;
    }
    tool_arguments(&words).is_some_and(|rest| runs_cli(rest) && pinned_source_is_used(rest))
}

/// Returns whether a recipe line runs the prover rather than printing it.
///
/// Only the prover CLI can run the verifier, so the first word must be exactly
/// `$(PROVER_TOOLS)`, `${PROVER_TOOLS}` or `prover-tools`, and `verus run` must
/// be the two words immediately after it. A recipe that merely contains those
/// two adjacent words — `@printf verus run`, `@true verus run`, or a CLI call
/// that asks for `--help` first — prints or does nothing instead, so it is not
/// evidence. Make's `-` prefix ignores the recipe's exit status, which masks a
/// failed proof, and a shell separator makes the call one command among
/// several, so both are rejected too.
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

/// Splits a command into whitespace-delimited words.
fn words(text: &str) -> Vec<Word<'_>> { text.split_whitespace().map(Word).collect() }

/// Returns the arguments after `uv tool run`, if the command starts with it.
fn tool_arguments<'a>(words: &'a [Word<'a>]) -> Option<&'a [Word<'a>]> {
    let [uv, tool, run, rest @ ..] = strip_prefixes(words) else {
        return None;
    };
    let starts_the_cli = uv.is_uv() && tool.0 == "tool" && run.0 == "run";
    starts_the_cli.then_some(rest)
}

/// Returns whether the arguments end in `prover-tools` without asking for help.
fn runs_cli(args: &[Word<'_>]) -> bool {
    let is_cli = args.last().is_some_and(|last| last.0 == "prover-tools");
    let asks_for_help = args.iter().any(|word| word.0 == "--help" || word.0 == "-h");
    is_cli && !asks_for_help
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

/// Returns whether `--from` names the pinned prover-tools source.
fn pinned_source_is_used(words: &[Word<'_>]) -> bool {
    words.windows(2).any(
        |pair| matches!(pair, [flag, source] if flag.0 == "--from" && source.is_pinned_source()),
    )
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

    /// Returns whether the word names the prover CLI or its Make variable.
    fn is_prover_cli(self) -> bool {
        ["prover-tools", "$(PROVER_TOOLS)", "${PROVER_TOOLS}"].contains(&self.0)
    }

    /// Returns whether the word carries a shell control operator.
    fn has_separator(self) -> bool {
        self.0.contains("||")
            || self.0.contains("&&")
            || self.0.contains(';')
            || self.0.contains('|')
            || self.0.contains('&')
    }
}
