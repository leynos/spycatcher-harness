//! Make variable bindings and assignment application for the wiring reader.
//!
//! Keeping binding state, flavour, and assignment semantics together lets the
//! Makefile reader focus on rule structure while `expander.rs` reads the
//! resulting bindings. `override` priority is preserved here because GNU Make
//! ignores later ordinary assignments and appends to an override binding.

use super::expander::Expander;
use crate::makefile_text::{Assignment, Operator};

/// How GNU Make stores a variable's value.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Flavour {
    /// `=` or `?=`, expanded each time the variable is used.
    Recursive,
    /// `:=`, `::=` or `!=`, expanded when the assignment is read.
    Simple,
}

/// One variable's current value while reading the Makefile.
pub(super) struct Binding {
    /// The variable name.
    pub(super) name: String,
    /// Whether `value` is raw or already expanded.
    pub(super) flavour: Flavour,
    /// Raw text for a recursive binding, expanded text for a simple one, or
    /// `None` when a `!=` assignment made the value unknown.
    pub(super) value: Option<String>,
    /// Whether an `override` directive set this binding, which outranks later
    /// ordinary assignments and appends.
    pub(super) is_override: bool,
}

/// Applies one parsed assignment to the bindings in file order.
///
/// GNU Make expands `:=` and `::=` when it reads the line, and expands the
/// right-hand side of `+=` immediately when the earlier binding has simple
/// flavour. Keeping that state here models the expansion time that a later
/// override of a referenced variable cannot change. An ordinary assignment
/// leaves an existing `override` binding untouched; a later `override`
/// replaces an earlier one.
pub(super) fn apply_assignment(variables: &mut Vec<Binding>, assignment: Assignment) {
    let is_override = assignment.is_override;
    if !is_override && has_override(variables, &assignment.name) {
        return;
    }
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
                    is_override,
                });
            }
        }
        Operator::Recursive => replace_binding(
            variables,
            Binding {
                name: assignment.name,
                flavour: Flavour::Recursive,
                value: Some(assignment.value),
                is_override,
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
                    is_override,
                },
            );
        }
        Operator::Shell => replace_binding(
            variables,
            Binding {
                name: assignment.name,
                flavour: Flavour::Simple,
                value: None,
                is_override,
            },
        ),
        Operator::Append => append_binding(variables, assignment),
    }
}

/// Returns whether a variable already has an `override` binding.
fn has_override(variables: &[Binding], name: &str) -> bool {
    variables
        .iter()
        .any(|binding| is_override_named(binding, name))
}

/// Returns whether `binding` is an `override` binding for `name`.
fn is_override_named(binding: &Binding, name: &str) -> bool {
    binding.name == name && binding.is_override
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
    let is_override = assignment.is_override;
    let Some(at) = variables
        .iter()
        .position(|binding| binding.name == assignment.name)
    else {
        variables.push(Binding {
            name: assignment.name,
            flavour: Flavour::Recursive,
            value: Some(assignment.value),
            is_override,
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
        binding.is_override |= is_override;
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
