//! Readers for the `Makefile` text the wiring contract checks.
//!
//! These are the parsing half of `verus_wiring.rs`. They model what Make would
//! run, rather than matching arbitrary text, because a substring is not
//! evidence: `@echo verus run` contains `verus run`, a later rule replaces an
//! earlier recipe, and `lint: verus` makes a gate depend on the proof without
//! naming it in any recipe. Each reader works from parsed structure and fails
//! closed, recognising only forms this repository writes.

use bindings::{Binding, Flavour, apply_assignment};
use expander::{Expander, pinned_revision};

use crate::{
    makefile_text::{Line, Text, logical_lines},
    recipe::{invokes_prover_tools, proof_file_argument},
};

#[path = "bindings.rs"]
mod bindings;

#[path = "expander.rs"]
mod expander;

/// One recipe line after Make variable expansion.
pub enum RecipeLine {
    /// The command text Make would run.
    Known(String),
    /// A Make variable in the line has an unknown shell-derived value.
    Unknown(String),
}

/// A Makefile, read the way Make reads it.
pub struct Makefile {
    /// The rules, in file order.
    rules: Vec<Rule>,
    /// Whether an unmodelled Make conditional appears in the file.
    conditional: bool,
    /// The final variable bindings, in first-definition order.
    variables: Vec<Binding>,
    /// Target-specific variable assignments, as `(target, variable)` pairs.
    target_assignments: Vec<(String, String)>,
}

/// Accumulates Makefile structure while reading logical lines.
#[derive(Default)]
struct MakefileScan {
    /// The rules, in file order.
    rules: Vec<Rule>,
    /// Whether an unmodelled Make conditional appears in the file.
    conditional: bool,
    /// The rule currently receiving recipe lines, if any.
    current: Option<usize>,
    /// The variable bindings in force.
    variables: Vec<Binding>,
    /// Target-specific variable assignments, as `(target, variable)` pairs.
    target_assignments: Vec<(String, String)>,
}

impl MakefileScan {
    /// Feeds one logical Makefile line into the accumulated structure.
    fn feed(&mut self, line: &str) {
        let text_line = Text(line);
        if !text_line.is_recipe() && is_conditional(line) {
            self.conditional = true;
            self.current = None;
            return;
        }
        if self.current.is_some() && text_line.is_recipe() {
            append_recipe(&mut self.rules, self.current, text_line);
            return;
        }
        if let Some(assignment) = text_line.assignment() {
            apply_assignment(&mut self.variables, assignment);
            self.current = None;
            return;
        }
        match text_line.classify() {
            Line::Blank => {}
            Line::Other => self.current = None,
            Line::TargetAssignment { target, name } => {
                self.target_assignments.push((target, name));
                self.current = None;
            }
            Line::Rule {
                target,
                prerequisites,
                inline_recipe,
            } => self.open_rule(RuleHeader {
                target,
                prerequisites,
                inline_recipe,
            }),
        }
    }

    /// Starts or updates the named rule and makes it current.
    fn open_rule(&mut self, header: RuleHeader) {
        self.current = Some(upsert(&mut self.rules, header));
    }

    /// Freezes the accumulated state as a [`Makefile`].
    fn finish(self) -> Makefile {
        Makefile {
            rules: self.rules,
            conditional: self.conditional,
            variables: self.variables,
            target_assignments: self.target_assignments,
        }
    }
}

/// A parsed rule header: its target, prerequisites, and inline recipe.
struct RuleHeader {
    /// The target name, without its colon.
    target: String,
    /// The prerequisites, as words.
    prerequisites: Vec<String>,
    /// The inline recipe after `;`, if the header carries one.
    inline_recipe: Option<String>,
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
        let mut scan = MakefileScan::default();
        for line in logical_lines(text) {
            scan.feed(&line);
        }
        scan.finish()
    }

    /// Reports conditional syntax whose active branch this reader cannot prove.
    pub fn has_conditionals(&self) -> bool { self.conditional }

    /// Returns local targets invoked by supported recursive Make commands.
    /// For example, `make helper` follows the recipe of the local helper rule.
    pub fn recursive_targets(&self, target: &str) -> Vec<String> {
        let mut targets = Vec::new();
        for line in self.expanded_recipe(target) {
            if let RecipeLine::Known(text) = line {
                targets.extend(crate::shell::Command::new(&text).local_targets());
            }
        }
        targets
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

    /// Returns the recipe with Make variable references expanded.
    ///
    /// A gate may hide the proof target behind a variable such as
    /// `PROOF_TARGET = verus`, so the gate check reads the command Make would
    /// run rather than the raw recipe text. A shell-derived value cannot be
    /// expanded, so the line is reported as unknown and callers fail closed
    /// rather than treating the raw text as safe.
    pub fn expanded_recipe(&self, target: &str) -> Vec<RecipeLine> {
        self.recipe(target)
            .into_iter()
            .map(|line| {
                Expander::new(&self.variables)
                    .expand(line)
                    .map_or_else(|| RecipeLine::Unknown(line.to_owned()), RecipeLine::Known)
            })
            .collect()
    }

    /// Returns the first target-specific assignment that overrides a variable
    /// the proof wiring depends on, if any.
    ///
    /// Target-specific bindings are not modelled by this reader, so a
    /// `verus: PROVER_TOOLS = :` override could otherwise hide a disabled
    /// proof. Proof-independent target variables such as `yamllint: SHELL`
    /// remain allowed.
    pub fn proof_target_override(&self) -> Option<String> {
        let proof_variables = self.proof_variable_names();
        self.target_assignments
            .iter()
            .find_map(|(target, variable)| {
                (variable.contains('$') || proof_variables.contains(variable))
                    .then(|| format!("`{target}` assigns `{variable}`"))
            })
    }

    /// Returns a target's prerequisites.
    pub fn prerequisites(&self, target: &str) -> Vec<&str> {
        self.rule(target)
            .map(|rule| rule.prerequisites.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// Returns the expanded value of a variable, if it has one.
    ///
    /// A recursive binding (`=`, `?=`) is expanded with the final values of
    /// the variables it references. A simple binding (`:=`, `::=`, `!=`, or a
    /// `+=` on a simple variable) was expanded as Make read the assignment, so
    /// its stored value is used directly. A value a shell `!=` command
    /// supplied is unknown, so this reports `None` rather than guessing.
    pub fn variable(&self, name: &str) -> Option<String> {
        let binding = self.variables.iter().find(|binding| binding.name == name)?;
        match binding.flavour {
            Flavour::Simple => binding.value.clone(),
            Flavour::Recursive => {
                let raw = binding.value.as_ref()?;
                Expander::new(&self.variables).expand(raw)
            }
        }
    }

    /// Returns the pinned `rust-prover-tools` revision, if the source names one.
    ///
    /// A branch, tag, or shortened hash is not a revision: only a full commit
    /// pin can be checked against a fixed commit, so anything else is reported
    /// as `None`.
    pub fn pinned_prover_tools_revision(&self) -> Option<String> {
        let source = self.variable("PROVER_TOOLS_SOURCE")?;
        pinned_revision(&source).map(str::to_owned)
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

    /// Returns the variables whose target-specific overrides would change how
    /// the proof runs or is selected.
    fn proof_variable_names(&self) -> Vec<String> {
        const NAMED: [&str; 4] = [
            "PROVER_TOOLS",
            "PROVER_TOOLS_SOURCE",
            "VERUS_FLAGS",
            "VERUS_INSTALL_FLAGS",
        ];
        let mut names = Vec::new();
        let mut pending: Vec<String> = NAMED.into_iter().map(str::to_owned).collect();
        while let Some(name) = pending.pop() {
            if names.contains(&name) {
                continue;
            }
            if let Some(raw) = self.raw_value(&name) {
                pending.extend(Expander::referenced_names(&raw));
            }
            names.push(name);
        }
        names
    }

    /// Returns a binding's stored text without expanding it.
    fn raw_value(&self, name: &str) -> Option<String> {
        self.variables
            .iter()
            .find(|binding| binding.name == name)
            .and_then(|binding| binding.value.clone())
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
/// earlier recipe; a header with no recipe lines never does. A tab-only line
/// is an explicit empty recipe, which still replaces the earlier one.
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
/// definition's recipe replaces the earlier one. A header with an inline
/// recipe after `;` replaces the recipe immediately, even when that recipe is
/// empty: `verus: ;` clears an earlier recipe. A prerequisites-only header
/// defers replacement until a recipe line arrives, so it keeps the earlier
/// recipe in force, exactly as Make does.
fn upsert(rules: &mut Vec<Rule>, header: RuleHeader) -> usize {
    if let Some(at) = rules.iter().position(|rule| rule.target == header.target) {
        if let Some(rule) = rules.get_mut(at) {
            rule.prerequisites.extend(header.prerequisites);
            replace_recipe(rule, header.inline_recipe.as_deref());
        }
        return at;
    }
    let recipe = match header.inline_recipe {
        Some(inline) if !inline.is_empty() => vec![inline],
        _ => Vec::new(),
    };
    rules.push(Rule {
        target: header.target,
        prerequisites: header.prerequisites,
        recipe,
        replaces_recipe: false,
    });
    rules.len().saturating_sub(1)
}

/// Applies a later definition's inline recipe, if its header carries one.
///
/// An inline recipe replaces the earlier one immediately, even when empty; a
/// prerequisites-only header defers replacement until a recipe line arrives.
fn replace_recipe(rule: &mut Rule, inline_recipe: Option<&str>) {
    match inline_recipe {
        Some(inline) => {
            rule.recipe = (!inline.is_empty())
                .then(|| inline.to_owned())
                .into_iter()
                .collect();
            rule.replaces_recipe = false;
        }
        None => rule.replaces_recipe = true,
    }
}

/// Conditional directives are outside this reader's static execution model.
fn is_conditional(line: &str) -> bool {
    line.split_whitespace().next().is_some_and(|word| {
        matches!(
            word,
            "ifeq" | "ifneq" | "ifdef" | "ifndef" | "else" | "endif"
        )
    })
}
