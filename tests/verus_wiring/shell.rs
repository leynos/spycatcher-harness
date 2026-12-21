//! The shell-command half of the workflow reader.
//!
//! A step's `run:` value is a shell command, and what it does depends on how the
//! shell splits and chains it. These types model that: a command only counts as
//! making the target when nothing before `make` is another command, when no
//! option suppresses execution or ignores failures, and when no operator chains
//! a second command whose failure the first line masks.

/// Returns whether `name` is a long option with the given full spelling.
///
/// GNU Make accepts unambiguous abbreviations of long options, so `--dry`,
/// `--dr`, `--just` and `--tou` suppress just as their full spellings do. A
/// prefix that Make would reject as ambiguous also stops the target from
/// running, so every non-empty prefix of an option name is treated as that
/// option: either way the proof does not run as expected.
fn long_option_is(word: &str, full: &str) -> bool {
    let Some(name) = word.strip_prefix("--") else {
        return false;
    };
    let full_name = full.strip_prefix("--").unwrap_or(full);
    !name.is_empty() && full_name.starts_with(name)
}

/// Returns whether a word is a long Make option that suppresses execution.
fn long_option_suppresses(word: &str) -> bool {
    const FULL: [&str; 5] = [
        "--just-print",
        "--dry-run",
        "--recon",
        "--question",
        "--touch",
    ];
    FULL.iter().any(|option| long_option_is(word, option))
}

/// Returns whether a word is a long Make option that ignores recipe failures.
fn long_option_ignores_failures(word: &str) -> bool { long_option_is(word, "--ignore-errors") }

/// Returns whether a word is a long Make option that prints help or version.
fn long_option_asks_for_help(word: &str) -> bool {
    long_option_is(word, "--help") || long_option_is(word, "--version")
}

/// Returns whether a word is a long Make option that preserves execution.
///
/// Only options known to leave the target running are accepted. Anything else,
/// including `--help`, `--version`, `--ignore-errors` and options this reader
/// does not model, fails closed.
fn long_option_preserves_execution(word: &str) -> bool {
    matches!(word, "--silent" | "--quiet" | "--no-print-directory")
        || word
            .strip_prefix("--jobs=")
            .is_some_and(|jobs| !jobs.is_empty() && jobs.chars().all(|ch| ch.is_ascii_digit()))
}

/// One whitespace-delimited word of a shell command.
#[derive(Clone, Copy)]
struct Word<'a>(&'a str);

impl Word<'_> {
    /// Returns whether the word is a shell `NAME=value` assignment.
    fn is_assignment(self) -> bool {
        self.0.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
        })
    }

    /// Returns whether the word may precede a command without being the command.
    ///
    /// A shell `NAME=value` assignment or a leading option may precede `make`;
    /// unsafe options are rejected separately, so this only classifies the
    /// word's position.
    fn is_prefix(self) -> bool { self.0.starts_with('-') || self.is_assignment() }

    /// Returns whether a short-option cluster carries any of `letters`.
    fn short_cluster_has(self, wanted: &[char]) -> bool {
        self.0
            .strip_prefix('-')
            .filter(|flags| !flags.starts_with('-'))
            .is_some_and(|flags| flags.chars().any(|letter| wanted.contains(&letter)))
    }

    /// Returns whether the word is a Make option that only prints the recipe.
    ///
    /// `-n`, `--just-print`, `--dry-run`, `--recon`, `-q`/`--question`, and
    /// `-t`/`--touch` all stop Make from running the target. Make also accepts
    /// these bundled with other single-letter flags, so `-sn`, `-nq`, and `-kn`
    /// suppress just as surely as `-n` alone: every letter of a short-option
    /// cluster counts.
    fn suppresses_execution(self) -> bool {
        long_option_suppresses(self.0) || self.short_cluster_has(&['n', 'q', 't'])
    }

    /// Returns whether the word is a Make option that ignores recipe failures.
    ///
    /// `-i` and `--ignore-errors` let a failed proof leave Make green, so they
    /// remove the evidence the workflow is meant to provide. Bundled short
    /// options such as `-ki` are rejected the same way.
    fn ignores_failures(self) -> bool {
        long_option_ignores_failures(self.0) || self.short_cluster_has(&['i'])
    }

    /// Returns whether the word asks Make for help or its version.
    ///
    /// Make prints usage or version text and exits without running the target,
    /// so neither is proof execution. Bundled `-h` or `-v` is rejected too.
    fn asks_for_help_or_version(self) -> bool {
        long_option_asks_for_help(self.0) || self.short_cluster_has(&['h', 'v'])
    }

    /// Returns whether an option word preserves execution.
    fn preserves_execution(self) -> bool {
        self.0 == "-s"
            || long_option_preserves_execution(self.0)
            || self
                .0
                .strip_prefix("-j")
                .is_some_and(|jobs| jobs.is_empty() || jobs.chars().all(|ch| ch.is_ascii_digit()))
    }

    /// Returns whether the word makes Make unsafe for proof evidence.
    fn is_unsafe_option(self) -> bool {
        self.suppresses_execution() || self.ignores_failures() || self.asks_for_help_or_version()
    }

    /// Returns whether a shell Make-flag assignment contains unsupported flags.
    ///
    /// `MAKEFLAGS=-n make verus` switches Make into dry-run mode before it reads
    /// its arguments, and `MAKEFLAGS=-i` ignores a failed proof just as a
    /// command-line option does. Unmodelled flags such as `--eval` may also
    /// change execution, so only options in the safe allowlist are accepted.
    fn sets_unsafe_flags(self) -> bool {
        let Some((name, value)) = self.0.split_once('=') else {
            return false;
        };
        if !matches!(name, "MAKEFLAGS" | "MFLAGS") {
            return false;
        }
        value
            .trim_matches(['"', '\''])
            .split_whitespace()
            .any(|token| {
                let cleaned = token.trim_matches(['"', '\'']);
                let option = if cleaned.starts_with('-') {
                    cleaned.to_owned()
                } else {
                    format!("-{cleaned}")
                };
                !Word(&option).preserves_execution()
            })
    }

    /// Returns whether the word carries a shell control operator.
    ///
    /// The operator need not stand alone: `make verus ||true` masks a failure
    /// exactly as `make verus || true` does, so the text is inspected rather
    /// than compared against an exact token.
    fn is_separator(self) -> bool { crate::recipe::contains_separator(self.0) }
}

/// A shell command line, split into words.
#[derive(Clone, Copy)]
pub struct Command<'a>(&'a str);

impl<'a> Command<'a> {
    /// Wraps a command line.
    pub fn new(text: &'a str) -> Self { Self(text) }

    /// Returns whether the line uses shell syntax this reader does not model.
    ///
    /// Quotes, escapes, substitutions, pathname or brace expansion, and
    /// embedded newlines can change how a shell splits or expands words, so a
    /// line containing them fails closed instead of being read with those
    /// characters kept literally.
    fn has_unmodelled_shell_syntax(self) -> bool {
        self.0.chars().any(|ch| {
            matches!(
                ch,
                '\'' | '"' | '\\' | '$' | '`' | '\n' | '{' | '}' | '*' | '?' | '[' | ']'
            )
        })
    }

    /// Returns the words, without Make's silent `@`.
    fn words(self) -> Vec<Word<'a>> {
        self.0
            .split_whitespace()
            .map(|word| Word(word.trim_start_matches('@')))
            .collect()
    }

    /// Collect possible local goals from a gate command such as `make -s helper`.
    /// Unlike proof evidence, traversal includes goals even if errors are ignored.
    /// Unbalanced quotes leave the goal list unknown and invalidate the gate.
    pub fn local_targets(self) -> Option<Vec<String>> {
        let words = shlex::split(self.0.trim_start_matches(['+', '-', '@']))?;
        let mut command = words
            .into_iter()
            .skip_while(|word| Word(word).is_assignment());
        if command.next().as_deref() != Some("make") {
            return Some(Vec::new());
        }
        Some(command.filter(|word| !Word(word).is_prefix()).collect())
    }

    /// Returns whether the command invokes `make` on `target` as its own act.
    ///
    /// The words are compared, so `echo make verus` prints the call without
    /// making it and does not count: every word before `make` must be an
    /// option or a `NAME=value` assignment. A shell separator makes the call
    /// one command among several, where `make verus || true` masks a failed
    /// proof, so a line carrying one is not evidence either. Only
    /// execution-preserving trailing options are accepted; suppressing,
    /// failure-ignoring, help, version and unmodelled options all stop the
    /// target from suggesting a proof run. Quoted or escaped text is rejected
    /// because a quoted `"--dry-run"` would otherwise be read as a word that
    /// does not look like an option.
    pub fn invokes_make(self, target: &str) -> bool {
        if self.has_unmodelled_shell_syntax() {
            return false;
        }
        let words = self.words();
        if words.iter().any(|word| word.is_separator()) {
            return false;
        }
        let Some(at) = words.iter().position(|word| word.0 == "make") else {
            return false;
        };
        let prefix_is_shell_free = words.iter().take(at).all(|word| word.is_prefix());
        // `make verus -sn`, `make -sn verus`, and `MAKEFLAGS=-i` all remove
        // evidence, so every word is inspected rather than only those after the
        // target.
        let has_unsafe_option = words
            .iter()
            .any(|word| word.is_unsafe_option() || word.sets_unsafe_flags());
        let trailing_are_safe = words
            .get(at.saturating_add(2)..)
            .is_some_and(|trailing| trailing.iter().all(|word| word.preserves_execution()));
        prefix_is_shell_free
            && !has_unsafe_option
            && trailing_are_safe
            && words
                .get(at.saturating_add(1))
                .is_some_and(|next| next.0 == target)
    }
}

#[cfg(test)]
mod tests {
    //! Regressions for shell assignments that control Make's command-line flags.

    use rstest::rstest;

    use super::Command;

    #[rstest]
    #[case::makeflags("MAKEFLAGS=--eval=.IGNORE:")]
    #[case::mflags("MFLAGS=--eval=.IGNORE:")]
    fn rejects_unmodelled_make_flag_assignments(#[case] assignment: &str) {
        let command = format!("{assignment} make verus");
        assert!(
            !Command::new(&command).invokes_make("verus"),
            "expected unsupported Make flag assignment {assignment:?} to be rejected"
        );
    }

    #[rstest]
    #[case::makeflags_silent("MAKEFLAGS=-s make verus")]
    #[case::mflags_silent("MFLAGS=--silent make verus")]
    #[case::plain_make("make verus")]
    fn accepts_supported_make_flag_assignments(#[case] command: &str) {
        assert!(
            Command::new(command).invokes_make("verus"),
            "expected supported Make command {command:?} to be accepted"
        );
    }
}
