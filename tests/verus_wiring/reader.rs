//! Readers for the `Makefile` text the wiring contract checks.
//!
//! These are the parsing half of `verus_wiring.rs`. They model what Make would
//! run, rather than matching arbitrary text, because a substring is not
//! evidence: `@echo verus run` contains `verus run`, a later rule replaces an
//! earlier recipe, and `lint: verus` makes a gate depend on the proof without
//! naming it in any recipe. Each reader works from parsed structure and fails
//! closed, recognising only forms this repository writes.

use crate::{
    makefile_text::{Assignment, Line, Operator, Text, logical_lines},
    recipe::{invokes_prover_tools, proof_file_argument},
};

/// A Makefile, read the way Make reads it.
pub struct Makefile {
    /// The rules, in file order.
    rules: Vec<Rule>,
    /// The top-level variable assignments, in file order.
    assignments: Vec<Assignment>,
}

/// A parsed rule header: its target and prerequisites.
struct RuleHeader {
    /// The target name, without its colon.
    target: String,
    /// The prerequisites, as words.
    prerequisites: Vec<String>,
}

/// One make rule: a target, its prerequisites, and the recipe Make would run.
struct Rule {
    /// The target name, without its colon.
    target: String,
    /// The prerequisites, as words.
    prerequisites: Vec<String>,
    /// The recipe lines Make would run.
    recipe: Vec<String>,
    /// Whether the next recipe line starts a later definition, replacing
    /// `recipe`; a repeated header with no recipe lines leaves the earlier
    /// recipe in force.
    replaces_recipe: bool,
}

impl Makefile {
    /// Parses Makefile text.
    ///
    /// Backslash-continued lines are joined before parsing, because Make sees
    /// `lint: \` followed by `helper` as one rule line. Prerequisites accumulate
    /// across definitions of the same target. A later definition replaces the
    /// earlier recipe only when it supplies one, as GNU Make warns and then
    /// does; a header with prerequisites only keeps it.
    pub fn new(text: &str) -> Self {
        let mut rules: Vec<Rule> = Vec::new();
        let mut current: Option<usize> = None;
        let mut assignments = Vec::new();
        for line in logical_lines(text) {
            let in_rule = current.is_some();
            let text_line = Text(&line);
            if in_rule && text_line.is_recipe() {
                append_recipe(&mut rules, current, text_line);
                continue;
            }
            if let Some(assignment) = text_line.assignment() {
                assignments.push(assignment);
                current = None;
                continue;
            }
            match text_line.classify() {
                Line::Blank => {}
                Line::Other => current = None,
                Line::Rule {
                    target,
                    prerequisites,
                } => {
                    let header = RuleHeader {
                        target,
                        prerequisites,
                    };
                    current = Some(upsert(&mut rules, header));
                }
            }
        }
        Self { rules, assignments }
    }

    /// Returns the rule for a target, if the file has one.
    fn rule(&self, target: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.target == target)
    }

    /// Returns the recipe Make would run for a target.
    pub fn recipe(&self, target: &str) -> Vec<&str> {
        self.rule(target)
            .map(|rule| rule.recipe.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// Returns a target's prerequisites.
    pub fn prerequisites(&self, target: &str) -> Vec<&str> {
        self.rule(target)
            .map(|rule| rule.prerequisites.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// Returns the expanded value of a variable's assignment, if it has one.
    ///
    /// GNU Make lets a later `=` or `:=` override an earlier assignment, `+=`
    /// appends to the value so far, and `?=` only assigns when the variable is
    /// not yet defined. So the last overriding assignment wins, and the first
    /// `?=` counts only when nothing assigned the variable before it. Make
    /// variable references in the value are expanded, so `$(NOOP) uv ...` is
    /// judged by what Make would actually run.
    pub fn variable(&self, name: &str) -> Option<String> {
        let raw = self.raw_variable(name)?;
        Some(Expander::new(self).expand(&raw))
    }

    /// Returns the unexpanded value of a variable's assignment.
    fn raw_variable(&self, name: &str) -> Option<String> {
        self.assignments
            .iter()
            .filter(|assignment| assignment.name == name)
            .fold(None, |chosen, assignment| match assignment.operator {
                Operator::Conditional => chosen.or_else(|| Some(assignment.value.clone())),
                Operator::Override => Some(assignment.value.clone()),
                Operator::Append => Some(chosen.map_or_else(
                    || assignment.value.clone(),
                    |mut earlier| {
                        earlier.push(' ');
                        earlier.push_str(&assignment.value);
                        earlier
                    },
                )),
                Operator::Shell => Some(String::new()),
            })
    }

    /// Returns the pinned `rust-prover-tools` revision, if the source names one.
    ///
    /// A branch, tag, or shortened hash is not a revision: only a full commit
    /// pin can be checked against a fixed commit, so anything else is reported
    /// as `None`.
    pub fn pinned_prover_tools_revision(&self) -> Option<String> {
        let source = self.variable("PROVER_TOOLS_SOURCE")?;
        let revision = source.split_once('@')?.1.trim();
        is_commit_revision(revision).then(|| revision.to_owned())
    }

    /// Returns the `--proof-file` argument, if the flags supply one.
    ///
    /// The argument is read as the value that follows the flag, so a trailing
    /// comment or a path mentioned elsewhere in the line cannot stand in for it.
    pub fn proof_file(&self) -> Option<String> {
        let flags = self.variable("VERUS_FLAGS")?;
        proof_file_argument(&flags)
    }

    /// Returns whether the `PROVER_TOOLS` command runs the prover-tools CLI.
    ///
    /// The value is expanded first so a variable prefix such as `$(NOOP)` or
    /// `$(UV)` is judged by the command Make would run rather than skipped.
    pub fn prover_tools_invoked(&self) -> bool {
        self.variable("PROVER_TOOLS")
            .is_some_and(|command| invokes_prover_tools(&command))
    }
}

/// Expands Make variable references against one Makefile's assignments.
///
/// A reference to an unknown variable, a reference in a cycle, and
/// `$(PROVER_TOOLS_SOURCE)` are left as written, so the recipe guard keeps
/// failing closed on what it cannot resolve and the pin check still sees the
/// source reference it validates.
struct Expander<'a> {
    /// The Makefile whose assignments are expanded.
    makefile: &'a Makefile,
    /// Variables currently being expanded, so a cycle terminates.
    seen: Vec<String>,
}

impl<'a> Expander<'a> {
    /// Starts an expansion for a Makefile.
    fn new(makefile: &'a Makefile) -> Self {
        Self {
            makefile,
            seen: Vec::new(),
        }
    }

    /// Expands `$(NAME)` and `${NAME}` references using the variable values.
    fn expand(&mut self, text: &str) -> String {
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

    /// Returns the expanded value of a referenced variable, if resolvable.
    fn resolve(&mut self, name: &str) -> Option<String> {
        if name == "PROVER_TOOLS_SOURCE" || self.seen.iter().any(|known| known == name) {
            return None;
        }
        let raw = self.makefile.raw_variable(name)?;
        self.seen.push(name.to_owned());
        let expanded = self.expand(&raw);
        self.seen.pop();
        Some(expanded)
    }
}

/// Returns whether the text is a full 40-character hexadecimal commit revision.
///
/// A branch, tag, or shortened hash can move or is ambiguous, so it is not a
/// pin. Every revision this reader accepts must be exactly 40 hex digits, as
/// GitHub and Git name a commit.
pub fn is_commit_revision(text: &str) -> bool {
    text.len() == 40 && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// Appends a recipe line to the rule in scope, if there is one.
///
/// A recipe line makes a later definition of the same target replace the
/// earlier recipe; a header with no recipe lines never does.
fn append_recipe(rules: &mut [Rule], current: Option<usize>, line: Text<'_>) {
    if let Some(rule) = current.and_then(|at| rules.get_mut(at)) {
        if rule.replaces_recipe {
            rule.recipe.clear();
            rule.replaces_recipe = false;
        }
        rule.recipe.push(line.0.trim().to_owned());
    }
}

/// Adds a rule definition and reports the index of the target's rule.
///
/// GNU Make lets prerequisites accumulate across definitions, and a later
/// definition's recipe replaces the earlier one. The replacement is deferred
/// until a recipe line arrives, so a prerequisites-only header keeps the
/// earlier recipe in force, exactly as Make does.
fn upsert(rules: &mut Vec<Rule>, header: RuleHeader) -> usize {
    if let Some(at) = rules.iter().position(|rule| rule.target == header.target) {
        if let Some(existing) = rules.get_mut(at) {
            existing.prerequisites.extend(header.prerequisites);
            existing.replaces_recipe = true;
        }
        return at;
    }
    rules.push(Rule {
        target: header.target,
        prerequisites: header.prerequisites,
        recipe: Vec::new(),
        replaces_recipe: false,
    });
    rules.len().saturating_sub(1)
}
