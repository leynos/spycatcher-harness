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
    let words: Vec<&str> = flags.split_whitespace().collect();
    let at = words.iter().position(|word| *word == "--proof-file")?;
    let value = *words.get(at + 1)?;
    let is_value = !value.starts_with("--") && !value.starts_with('#');
    is_value.then(|| value.to_owned())
}

/// Returns whether a command runs the `prover-tools` CLI rather than printing it.
///
/// The CLI is the final word of a `uv tool run ... prover-tools` command, so a
/// command that merely mentions the name — `echo prover-tools` — is not
/// evidence that the CLI runs. The tool source must come from the pinned
/// `$(PROVER_TOOLS_SOURCE)` variable through `--from`, optionally quoted, so a
/// command that runs an unpinned or unnamed source is rejected too.
pub fn invokes_prover_tools(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some(first) = words.first() else {
        return false;
    };
    // A shell builtin that only prints cannot invoke anything.
    if *first == "echo" || *first == "printf" {
        return false;
    }
    let invokes_cli =
        words.last().is_some_and(|last| *last == "prover-tools") && words.contains(&"run");
    invokes_cli && pinned_source_is_used(&words)
}

/// Returns whether `--from` names the pinned prover-tools source.
fn pinned_source_is_used(words: &[&str]) -> bool {
    words
        .windows(2)
        .any(|pair| matches!(pair, ["--from", source] if is_pinned_source(source)))
}

/// Returns whether a word is `$(PROVER_TOOLS_SOURCE)`, quoted or not.
fn is_pinned_source(word: &str) -> bool {
    word.trim_matches(['"', '\'']) == "$(PROVER_TOOLS_SOURCE)"
}

/// Returns whether a word names the prover CLI or its Make variable.
fn is_prover_cli(word: &str) -> bool {
    ["prover-tools", "$(PROVER_TOOLS)", "${PROVER_TOOLS}"].contains(&word)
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
    let words: Vec<&str> = command.split_whitespace().collect();
    if words.iter().any(|word| contains_separator(word)) {
        return false;
    }
    let Some(cli) = words.first() else {
        return false;
    };
    let is_cli = is_prover_cli(cli);
    is_cli && matches!(words.get(1..3), Some(["verus", "run"]))
}

/// Returns whether a word carries a shell control operator, glued or spaced.
///
/// `make verus ||true` and `make verus || true` mask a failure identically, so
/// the check inspects the text rather than requiring whitespace around it.
pub fn contains_separator(word: &str) -> bool {
    word.contains("||")
        || word.contains("&&")
        || word.contains(';')
        || word.contains('|')
        || word.contains('&')
}
