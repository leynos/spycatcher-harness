//! The shell-command half of the workflow reader.
//!
//! A step's `run:` value is a shell command, and what it does depends on how the
//! shell splits and chains it. These types model that: a command only counts as
//! making the target when nothing before `make` is another command, when no
//! option suppresses execution, and when no operator chains a second command
//! whose failure the first line masks.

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
    /// `-n`, `--just-print`, `--dry-run`, `--recon`, and `-q`/`--question` all
    /// stop Make from executing the target. Make also accepts these bundled with
    /// other single-letter flags, so `-sn`, `-nq`, and `-kn` suppress just as
    /// surely as `-n` alone: every letter of a short-option cluster counts.
    fn suppresses_execution(self) -> bool {
        if matches!(
            self.0,
            "--just-print" | "--dry-run" | "--recon" | "--question"
        ) {
            return true;
        }
        // A short cluster such as `-sn` holds `s` (silent) and `n` (dry run);
        // only `n` and `q` stop execution, so every letter is inspected.
        self.0
            .strip_prefix('-')
            .filter(|flags| !flags.starts_with('-'))
            .is_some_and(|flags| flags.chars().any(|letter| matches!(letter, 'n' | 'q')))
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
    pub fn invokes_make(self, target: &str) -> bool {
        let words = self.words();
        if words.iter().any(|word| word.is_separator()) {
            return false;
        }
        let Some(at) = words.iter().position(|word| word.0 == "make") else {
            return false;
        };
        let prefix_is_shell_free = words.iter().take(at).all(|word| word.is_prefix());
        // `make verus -sn` and `make -sn verus` both suppress, so every word is
        // inspected rather than only those after the target.
        let executes = !words.iter().any(|word| word.suppresses_execution());
        prefix_is_shell_free && executes && words.get(at + 1).is_some_and(|next| next.0 == target)
    }
}
