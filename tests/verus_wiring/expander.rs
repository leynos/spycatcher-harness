//! Make variable-reference expansion for the wiring reader.
//!
//! Keeping expansion, cycle handling, unknown shell results, and pinned-source
//! detection together lets the Makefile reader focus on assignment order while
//! each module stays within the repository's file length limit.

use super::{Binding, Flavour, is_commit_revision};
use crate::makefile_text::Text;

/// Expands Make variable references against the bindings in force.
///
/// An undefined variable expands to empty text, as Make does. A reference in a
/// cycle is left as written, so the recipe guard keeps failing closed on what
/// it cannot resolve. A variable set by a shell `!=` assignment has an unknown
/// value, so any expansion that uses it is unknown rather than guessed.
/// `$(PROVER_TOOLS_SOURCE)` stays symbolic only while it holds a pinned
/// commit, so the pin check still sees the source reference and an immediate
/// assignment made before a pin is defined fails closed.
pub(super) struct Expander<'a> {
    /// The bindings whose values are expanded.
    variables: &'a [Binding],
    /// Variables currently being expanded, so a cycle terminates.
    seen: Vec<String>,
}

/// The outcome of looking up one variable reference.
enum Resolution {
    /// The variable has a known expanded value.
    Known(String),
    /// The variable came from a shell command, so its value is unknown.
    Unknown,
    /// No value can be resolved because of a cycle, so the reference stays as
    /// written.
    Unresolved,
}

/// The result of checking for a variable reference at the start of text.
enum Reference {
    /// The text starts with no reference, or one that stays as written.
    Literal,
    /// Replace the reference with its value, consuming this many bytes.
    Value(String, usize),
    /// The referenced value is unknown, so the whole expansion is unknown.
    Unknown,
}

impl<'a> Expander<'a> {
    /// Starts an expansion for a set of bindings.
    pub(super) fn new(variables: &'a [Binding]) -> Self {
        Self {
            variables,
            seen: Vec::new(),
        }
    }

    /// Expands `$(NAME)` and `${NAME}` references using the variable values.
    ///
    /// Returns `None` when a referenced value is unknown, so callers fail
    /// closed instead of treating a shell result as empty text.
    pub(super) fn expand(&mut self, text: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = text;
        while let Some(ch) = rest.chars().next() {
            match self.reference_at(rest) {
                Reference::Value(replacement, consumed) => {
                    out.push_str(&replacement);
                    rest = rest.get(consumed..).unwrap_or_default();
                    continue;
                }
                Reference::Unknown => return None,
                Reference::Literal => {}
            }
            out.push(ch);
            rest = rest.get(ch.len_utf8()..).unwrap_or_default();
        }
        Some(out)
    }

    /// Returns every variable name referenced in `text`, without expanding it.
    ///
    /// The target-specific override check uses this to learn which variables a
    /// proof command reads, so a target assignment to any of them is caught.
    pub(super) fn referenced_names(text: &str) -> Vec<String> {
        let mut names = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find('$') {
            let from = rest.get(at..).unwrap_or_default();
            if let Some((name, consumed)) = Text(from).variable_reference() {
                names.push(name);
                rest = from.get(consumed..).unwrap_or_default();
            } else {
                rest = from.get(1..).unwrap_or_default();
            }
        }
        names
    }

    /// Returns the replacement for a variable reference at the start of `rest`.
    fn reference_at(&mut self, rest: &str) -> Reference {
        if !rest.starts_with('$') {
            return Reference::Literal;
        }
        let Some((name, token_len)) = Text(rest).variable_reference() else {
            return Reference::Literal;
        };
        match self.resolve(&name) {
            Resolution::Known(value) => Reference::Value(value, token_len),
            Resolution::Unknown => Reference::Unknown,
            Resolution::Unresolved => Reference::Literal,
        }
    }

    /// Returns whether `PROVER_TOOLS_SOURCE` currently holds a pinned commit.
    ///
    /// A recursive source is expanded against the bindings in force, so an
    /// immediate assignment captures the pin status Make saw at that line. An
    /// unknown shell result cannot pin a commit.
    fn source_is_pinned(&mut self) -> bool {
        let Some((flavour, Some(raw))) = self
            .variables
            .iter()
            .find(|binding| binding.name == "PROVER_TOOLS_SOURCE")
            .map(|binding| (binding.flavour, binding.value.clone()))
        else {
            return false;
        };
        let source = if flavour == Flavour::Simple {
            raw
        } else {
            if self.seen.iter().any(|known| known == "PROVER_TOOLS_SOURCE") {
                return false;
            }
            self.seen.push("PROVER_TOOLS_SOURCE".to_owned());
            let expanded = self.expand(&raw);
            self.seen.pop();
            let Some(value) = expanded else {
                return false;
            };
            value
        };
        pinned_revision(&source).is_some()
    }

    /// Returns the resolution of a referenced variable.
    fn resolve(&mut self, name: &str) -> Resolution {
        if name == "PROVER_TOOLS_SOURCE" {
            return if self.source_is_pinned() {
                Resolution::Unresolved
            } else {
                Resolution::Known(String::new())
            };
        }
        if self.seen.iter().any(|known| known == name) {
            return Resolution::Unresolved;
        }
        let Some(binding) = self.variables.iter().find(|binding| binding.name == name) else {
            // GNU Make supplies MAKE even without an explicit assignment.
            let default = if name == "MAKE" { "make" } else { "" };
            return Resolution::Known(default.to_owned());
        };
        if binding.flavour == Flavour::Simple {
            return binding
                .value
                .clone()
                .map_or(Resolution::Unknown, Resolution::Known);
        }
        let Some(raw) = binding.value.clone() else {
            return Resolution::Unknown;
        };
        self.seen.push(name.to_owned());
        let expanded = self.expand(&raw);
        self.seen.pop();
        expanded.map_or(Resolution::Unknown, Resolution::Known)
    }
}

/// The repository a pinned prover-tools source must name.
const PROVER_TOOLS_REPOSITORY: &str = "git+https://github.com/leynos/rust-prover-tools@";

/// Returns the pinned commit revision from the canonical prover-tools source.
///
/// The source must name `leynos/rust-prover-tools`; a full commit hash from
/// another repository is not a pin of this tool. A branch, tag, or shortened
/// hash cannot be checked against a fixed commit either, so anything other than
/// a full commit hash is reported as `None`.
pub(super) fn pinned_revision(source: &str) -> Option<&str> {
    let revision = source.strip_prefix(PROVER_TOOLS_REPOSITORY)?.trim();
    is_commit_revision(revision).then_some(revision)
}
