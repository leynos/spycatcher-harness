//! Readers for the `Makefile` and `proofs.yml` text the wiring contract checks.
//!
//! These are the parsing half of `verus_wiring.rs`. They model what Make would
//! run and what the workflow would execute, rather than matching arbitrary
//! text, because a substring is not evidence: `@echo verus run` contains
//! `verus run`, `run: echo make verus` contains `make verus`, a later rule
//! replaces an earlier recipe, and `lint: verus` makes a gate depend on the
//! proof without naming it in any recipe. Each reader works from parsed
//! structure and fails closed, recognising only forms this repository writes.

use crate::recipe::{invokes_prover_tools, proof_file_argument};

/// A Makefile, read the way Make reads it.
pub struct Makefile {
    /// The text, kept for variable assignments.
    text: String,
    /// The rules, in file order.
    rules: Vec<Rule>,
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
    /// Prerequisites accumulate across definitions of the same target. A later
    /// definition replaces the earlier recipe only when it supplies one, as GNU
    /// Make warns and then does; a header with prerequisites only keeps it.
    pub fn new(text: String) -> Self {
        let mut rules: Vec<Rule> = Vec::new();
        let mut current: Option<usize> = None;
        for line in text.lines() {
            match Text(line).classify() {
                Line::Recipe => append_recipe(&mut rules, current, line),
                Line::Blank => {}
                Line::Other => current = None,
                Line::Rule {
                    target,
                    prerequisites,
                } => current = Some(upsert(&mut rules, target, prerequisites)),
            }
        }
        Self { text, rules }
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

    /// Returns the value of a variable's assignment, if it has one.
    ///
    /// Backslash continuations are joined, because this repository wraps long
    /// values across lines and the wrapped part is as much evidence as the
    /// first line.
    ///
    /// GNU Make lets a later `=` or `:=` override an earlier assignment, while
    /// `?=` only assigns when the variable is not yet defined. So the last
    /// overriding assignment wins, and the first `?=` counts only when nothing
    /// assigned the variable before it.
    pub fn variable(&self, name: &str) -> Option<String> {
        let mut lines = self.text.lines();
        let mut chosen: Option<String> = None;
        while let Some(line) = lines.next() {
            let Some((operator, assigned)) = assignment(line, name) else {
                continue;
            };
            let value = read_value(assigned, &mut lines);
            if operator == Operator::Override || chosen.is_none() {
                chosen = Some(value);
            }
        }
        chosen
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

    /// Returns the `prover-tools` subcommand the `PROVER_TOOLS` call runs.
    ///
    /// The command is a `uv tool run ... prover-tools`, so the words after the
    /// CLI name are what a target would execute.
    pub fn prover_tools_invoked(&self) -> bool {
        self.variable("PROVER_TOOLS")
            .is_some_and(|command| invokes_prover_tools(&command))
    }
}

/// One line of Makefile text.
#[derive(Clone, Copy)]
struct Text<'a>(&'a str);

impl<'a> Text<'a> {
    /// Returns the line without its indent.
    fn trimmed(self) -> &'a str { self.0.trim() }

    /// Returns whether the line is blank or a comment, so evidence of nothing.
    fn is_inert(self) -> bool {
        let trimmed = self.trimmed();
        trimmed.is_empty() || trimmed.starts_with('#')
    }

    /// Returns the words of the line, stopping at a comment.
    fn words(self) -> Vec<String> {
        self.0
            .split_whitespace()
            .take_while(|word| !word.starts_with('#'))
            .map(str::to_owned)
            .collect()
    }
}

impl Text<'_> {
    /// Returns whether the line starts a recipe, a tab-indented line.
    fn is_recipe(self) -> bool { self.0.starts_with('\t') }
}

/// Returns whether the text is a full 40-character hexadecimal commit revision.
///
/// A branch, tag, or shortened hash can move or is ambiguous, so it is not a
/// pin. Every revision this reader accepts must be exactly 40 hex digits, as
/// GitHub and Git name a commit.
pub fn is_commit_revision(text: &str) -> bool {
    text.len() == 40 && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// How a Make variable assignment behaves when it appears more than once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operator {
    /// `?=`, which assigns only while the variable is still undefined.
    Conditional,
    /// `:=` or `=`, which replaces any earlier value.
    Override,
}

/// Returns whether a line assigns `name`, with its operator and value text.
///
/// GNU Make accepts both `NAME = value` and `NAME=value`, so the operator may
/// follow the name directly or after whitespace.
fn assignment<'a>(line: &'a str, name: &str) -> Option<(Operator, &'a str)> {
    let after_name = line.strip_prefix(name)?;
    let text = if after_name.starts_with([' ', '\t']) {
        after_name.trim_start()
    } else {
        after_name
    };
    if let Some(value) = text.strip_prefix("?=") {
        return Some((Operator::Conditional, value));
    }
    text.strip_prefix(":=")
        .or_else(|| text.strip_prefix('='))
        .map(|value| (Operator::Override, value))
}

/// Joins a value's backslash continuations into one string.
///
/// A continuation marker must survive into the next iteration, or a three-line
/// value stops after the second line. GNU Make joins every continued physical
/// line, so the iterator advances past each one.
fn read_value<'a>(first: &str, lines: &mut impl Iterator<Item = &'a str>) -> String {
    let mut joined = first.trim().to_owned();
    while joined.trim_end().ends_with('\\') {
        let trimmed = joined.trim_end();
        let without_marker = trimmed.strip_suffix('\\').unwrap_or(trimmed).trim_end();
        let Some(next) = lines.next() else {
            break;
        };
        joined = format!("{without_marker} {}", next.trim());
    }
    joined.trim().to_owned()
}

/// What one Makefile line is, as far as rule structure goes.
enum Line {
    /// A tab-indented recipe line.
    Recipe,
    /// A blank or comment line, which changes nothing.
    Blank,
    /// A rule header, with its target and prerequisites.
    Rule {
        /// The target name.
        target: String,
        /// The prerequisites.
        prerequisites: Vec<String>,
    },
    /// Anything else: an assignment, a directive, or unparseable text.
    Other,
}

/// Appends a recipe line to the rule in scope, if there is one.
///
/// A recipe line makes a later definition of the same target replace the
/// earlier recipe; a header with no recipe lines never does.
fn append_recipe(rules: &mut [Rule], current: Option<usize>, line: &str) {
    if let Some(rule) = current.and_then(|at| rules.get_mut(at)) {
        if rule.replaces_recipe {
            rule.recipe.clear();
            rule.replaces_recipe = false;
        }
        rule.recipe.push(line.trim().to_owned());
    }
}

impl Text<'_> {
    /// Classifies the line as far as rule structure goes.
    fn classify(self) -> Line {
        if self.is_recipe() {
            return Line::Recipe;
        }
        if self.is_inert() {
            return Line::Blank;
        }
        let Some((head, rest)) = self.0.split_once(':') else {
            return Line::Other;
        };
        // Assignments and directives carry `=` or `$`; they define no rule.
        if head.contains('=') || head.contains('$') {
            return Line::Other;
        }
        Line::Rule {
            target: head.trim().to_owned(),
            prerequisites: Text(rest).words(),
        }
    }
}

/// Adds a rule definition and reports the index of the target's rule.
///
/// GNU Make lets prerequisites accumulate across definitions, and a later
/// definition's recipe replaces the earlier one. The replacement is deferred
/// until a recipe line arrives, so a prerequisites-only header keeps the
/// earlier recipe in force, exactly as Make does.
fn upsert(rules: &mut Vec<Rule>, target: String, prerequisites: Vec<String>) -> usize {
    if let Some(at) = rules.iter().position(|rule| rule.target == target) {
        if let Some(existing) = rules.get_mut(at) {
            existing.prerequisites.extend(prerequisites);
            existing.replaces_recipe = true;
        }
        return at;
    }
    rules.push(Rule {
        target,
        prerequisites,
        recipe: Vec::new(),
        replaces_recipe: false,
    });
    rules.len().saturating_sub(1)
}
