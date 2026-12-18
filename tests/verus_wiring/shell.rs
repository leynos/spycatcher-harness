//! The shell-command half of the workflow reader.
//!
//! A step's `run:` value is a shell command, and what it does depends on how the
//! shell splits and chains it. These types model that: a command only counts as
//! making the target when nothing before `make` is another command, when no
//! option suppresses execution, and when no operator chains a second command
//! whose failure the first line masks.

/// Returns whether a word is a long Make option that suppresses execution.
///
/// GNU Make accepts unambiguous abbreviations of long options, so `--dry`,
/// `--dr`, `--just` and `--tou` suppress just as their full spellings do. A
/// prefix that Make would reject as ambiguous also stops the target from
/// running, so every non-empty prefix of a suppressing option is treated as
/// suppressing: either way the proof does not run.
fn long_option_suppresses(word: &str) -> bool {
    const FULL: [&str; 5] = [
        "--just-print",
        "--dry-run",
        "--recon",
        "--question",
        "--touch",
    ];
    if FULL.contains(&word) {
        return true;
    }
    let Some(name) = word.strip_prefix("--") else {
        return false;
    };
    !name.is_empty()
        && FULL.iter().any(|option| {
            option
                .strip_prefix("--")
                .is_some_and(|full| full.starts_with(name))
        })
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
    fn is_prefix(self) -> bool { self.0.starts_with('-') || self.is_assignment() }

    /// Returns whether the word is a Make option that only prints the recipe.
    ///
    /// `-n`, `--just-print`, `--dry-run`, `--recon`, `-q`/`--question`, and
    /// `-t`/`--touch` all stop Make from running the target. Make also accepts
    /// these bundled with other single-letter flags, so `-sn`, `-nq`, and `-kn`
    /// suppress just as surely as `-n` alone: every letter of a short-option
    /// cluster counts.
    fn suppresses_execution(self) -> bool {
        if long_option_suppresses(self.0) {
            return true;
        }
        // A short cluster such as `-sn` holds `s` (silent) and `n` (dry run);
        // only `n`, `q` and `t` stop execution, so every letter is inspected.
        self.0
            .strip_prefix('-')
            .filter(|flags| !flags.starts_with('-'))
            .is_some_and(|flags| {
                flags
                    .chars()
                    .any(|letter| matches!(letter, 'n' | 'q' | 't'))
            })
    }

    /// Returns whether a shell `MAKEFLAGS=` assignment suppresses execution.
    ///
    /// `MAKEFLAGS=-n make verus` switches Make into dry-run mode before it
    /// reads its arguments, so the assignment suppresses the proof just as a
    /// command-line `-n` does.
    fn sets_suppressing_flags(self) -> bool {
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
                Word(&option).suppresses_execution()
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

    /// Returns whether the command invokes `make` on `target` as its own act.
    ///
    /// The words are compared, so `echo make verus` prints the call without
    /// making it and does not count: every word before `make` must be an option
    /// or a `NAME=value` assignment. A shell separator makes the call one
    /// command among several, where `make verus || true` masks a failed proof,
    /// so a line carrying one is not evidence either. `-n`, `--dry-run` and
    /// their short-option clusters only print the recipe, so they do not count.
    /// Quoted or escaped text is rejected because a quoted `"--dry-run"` would
    /// otherwise be read as a word that does not look like an option.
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
        // `make verus -sn` and `make -sn verus` both suppress, so every word is
        // inspected rather than only those after the target. A `MAKEFLAGS=-n`
        // assignment before `make` suppresses it just as an option does.
        let executes = !words
            .iter()
            .any(|word| word.suppresses_execution() || word.sets_suppressing_flags());
        prefix_is_shell_free && executes && words.get(at + 1).is_some_and(|next| next.0 == target)
    }
}
