//! Make variable-reference expansion for the wiring reader.
//!
//! Keeping expansion, cycle handling, and pinned-source detection together
//! lets the Makefile reader focus on assignment order while each module stays
//! within the repository's file length limit.

use super::{Binding, Flavour, is_commit_revision};
use crate::makefile_text::Text;

/// Expands Make variable references against the bindings in force.
///
/// An unknown variable or a reference in a cycle is left as written, so the
/// recipe guard keeps failing closed on what it cannot resolve.
/// `$(PROVER_TOOLS_SOURCE)` stays symbolic only while it holds a pinned
/// commit, so the pin check still sees the source reference and an immediate
/// assignment made before a pin is defined fails closed.
pub(super) struct Expander<'a> {
    /// The bindings whose values are expanded.
    variables: &'a [Binding],
    /// Variables currently being expanded, so a cycle terminates.
    seen: Vec<String>,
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
    pub(super) fn expand(&mut self, text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(ch) = rest.chars().next() {
            if let Some((replacement, consumed)) = self.reference_at(rest) {
                out.push_str(&replacement);
                rest = rest.get(consumed..).unwrap_or_default();
                continue;
            }
            out.push(ch);
            rest = rest.get(ch.len_utf8()..).unwrap_or_default();
        }
        out
    }

    /// Returns the value and byte length of a variable reference at `rest`.
    ///
    /// An unresolvable reference is returned unchanged, so the caller keeps
    /// the exact source text for a later guard to judge.
    fn reference_at(&mut self, rest: &str) -> Option<(String, usize)> {
        if !rest.starts_with('$') {
            return None;
        }
        let (name, token_len) = Text(rest).variable_reference()?;
        let replacement = self
            .resolve(&name)
            .or_else(|| rest.get(..token_len).map(str::to_owned))?;
        Some((replacement, token_len))
    }

    /// Returns whether `PROVER_TOOLS_SOURCE` currently holds a pinned commit.
    ///
    /// A recursive source is expanded against the bindings in force, so an
    /// immediate assignment captures the pin status Make saw at that line.
    fn source_is_pinned(&mut self) -> bool {
        let Some((flavour, raw)) = self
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
            expanded
        };
        pinned_revision(&source).is_some()
    }

    /// Returns the expanded value of a referenced variable, if resolvable.
    fn resolve(&mut self, name: &str) -> Option<String> {
        if name == "PROVER_TOOLS_SOURCE" {
            return if self.source_is_pinned() {
                None
            } else {
                Some(String::new())
            };
        }
        if self.seen.iter().any(|known| known == name) {
            return None;
        }
        let binding = self.variables.iter().find(|binding| binding.name == name)?;
        if binding.flavour == Flavour::Simple {
            return Some(binding.value.clone());
        }
        let raw = binding.value.clone();
        self.seen.push(name.to_owned());
        let expanded = self.expand(&raw);
        self.seen.pop();
        Some(expanded)
    }
}

/// Returns the pinned commit revision from a `git+...@revision` source.
///
/// A branch, tag, or shortened hash cannot be checked against a fixed commit,
/// so anything other than a full commit hash is reported as `None`.
pub(super) fn pinned_revision(source: &str) -> Option<&str> {
    let revision = source.split_once('@')?.1.trim();
    is_commit_revision(revision).then_some(revision)
}
