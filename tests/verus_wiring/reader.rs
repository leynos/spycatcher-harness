//! Readers for the `Makefile` text the wiring contract checks.
//!
//! These are the parsing half of `verus_wiring.rs`. They model what Make would
//! run, rather than matching arbitrary text, because a substring is not
//! evidence: `@echo verus run` contains `verus run`, a later rule replaces an
//! earlier recipe, and `lint: verus` makes a gate depend on the proof without
//! naming it in any recipe. Each reader works from parsed structure and fails
//! closed, recognising only forms this repository writes.

use expander::{Expander, pinned_revision};

use crate::{
    makefile_text::{Assignment, Line, Operator, Text, logical_lines},
    recipe::{invokes_prover_tools, proof_file_argument},
};

#[path = "expander.rs"]
mod expander;

/// A Makefile, read the way Make reads it.
pub struct Makefile {
    /// The rules, in file order.
    rules: Vec<Rule>,
    /// The final variable bindings, in first-definition order.
    variables: Vec<Binding>,
}

/// How GNU Make stores a variable's value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flavour {
    /// `=` or `?=`, expanded each time the variable is used.
    Recursive,
    /// `:=`, `::=` or `!=`, expanded when the assignment is read.
    Simple,
}

/// One variable's current value while reading the Makefile.
struct Binding {
    /// The variable name.
    name: String,
    /// Whether `value` is raw or already expanded.
    flavour: Flavour,
    /// Raw text for a recursive binding, expanded text for a simple one, or
    /// `None` when a `!=` assignment made the value unknown.
    value: Option<String>,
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
        let mut variables = Vec::new();
        for line in logical_lines(text) {
            let in_rule = current.is_some();
            let text_line = Text(&line);
            if in_rule && text_line.is_recipe() {
                append_recipe(&mut rules, current, text_line);
                continue;
            }
            if let Some(assignment) = text_line.assignment() {
                apply_assignment(&mut variables, assignment);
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
        Self { rules, variables }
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
}

/// Applies one parsed assignment to the bindings in file order.
///
/// GNU Make expands `:=` and `::=` when it reads the line, and expands the
/// right-hand side of `+=` immediately when the earlier binding has simple
/// flavour. Keeping that state here models the expansion time that a later
/// override of a referenced variable cannot change.
fn apply_assignment(variables: &mut Vec<Binding>, assignment: Assignment) {
    match assignment.operator {
        Operator::Conditional => {
            if !variables
                .iter()
                .any(|binding| binding.name == assignment.name)
            {
                variables.push(Binding {
                    name: assignment.name,
                    flavour: Flavour::Recursive,
                    value: Some(assignment.value),
                });
            }
        }
        Operator::Recursive => replace_binding(
            variables,
            Binding {
                name: assignment.name,
                flavour: Flavour::Recursive,
                value: Some(assignment.value),
            },
        ),
        Operator::Immediate => {
            let value = Expander::new(variables).expand(&assignment.value);
            replace_binding(
                variables,
                Binding {
                    name: assignment.name,
                    flavour: Flavour::Simple,
                    value,
                },
            );
        }
        Operator::Shell => replace_binding(
            variables,
            Binding {
                name: assignment.name,
                flavour: Flavour::Simple,
                value: None,
            },
        ),
        Operator::Append => append_binding(variables, assignment),
    }
}

/// Replaces a variable's binding, or adds it if it is new.
fn replace_binding(variables: &mut Vec<Binding>, binding: Binding) {
    if let Some(existing) = variables
        .iter_mut()
        .find(|existing| existing.name == binding.name)
    {
        *existing = binding;
    } else {
        variables.push(binding);
    }
}

/// Appends a `+=` assignment, preserving recursive or simple flavour.
fn append_binding(variables: &mut Vec<Binding>, assignment: Assignment) {
    let Some(at) = variables
        .iter()
        .position(|binding| binding.name == assignment.name)
    else {
        variables.push(Binding {
            name: assignment.name,
            flavour: Flavour::Recursive,
            value: Some(assignment.value),
        });
        return;
    };
    let Some(flavour) = variables.get(at).map(|binding| binding.flavour) else {
        return;
    };
    let addition = match flavour {
        Flavour::Recursive => Some(assignment.value),
        Flavour::Simple => Expander::new(variables).expand(&assignment.value),
    };
    if let Some(binding) = variables.get_mut(at) {
        binding.value = binding
            .value
            .as_ref()
            .zip(addition)
            .map(|(current, appended)| {
                let mut combined = current.clone();
                combined.push(' ');
                combined.push_str(&appended);
                combined
            });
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
