//! Reduces a Fluent catalogue to the shape the catalogue contract compares.
//!
//! The contract is deliberately narrower than Fluent: shipped catalogues hold
//! plain messages only, because every argument reaches Fluent as a string and
//! a numeric selector could never choose a plural variant. Parsing here uses
//! `fluent-syntax` directly so the checks do not depend on the loaders under
//! test.

use std::collections::BTreeSet;

use fluent_syntax::{
    ast::{Entry, Expression, InlineExpression, Message, Pattern, PatternElement},
    parser,
};

/// Marks a variable placeable in [`MessageShape::text_with_boundaries`].
///
/// The Unicode object replacement character does not appear in shipped
/// catalogue text, so a literal token cannot match across a placeable.
pub(crate) const PLACEABLE_BOUNDARY: char = '\u{FFFC}';

/// One message reduced to what a translation must preserve or change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MessageShape {
    /// Message identifier, which a translation must keep.
    pub(crate) id: String,
    /// Names of the variables the message interpolates.
    pub(crate) variables: BTreeSet<String>,
    /// Literal text and string literals in order, without placeables.
    pub(crate) text: String,
    /// Literal text with a boundary marker at each variable placeable.
    pub(crate) text_with_boundaries: String,
}

/// Parses `source` into message shapes, in catalogue order.
///
/// # Errors
///
/// Returns a description of the first construct the contract forbids: a
/// syntax error, a term, an attribute, a message without a value, a select
/// expression, or a reference to a function, message, or term.
pub(crate) fn message_shapes(source: &str) -> Result<Vec<MessageShape>, String> {
    let resource =
        parser::parse(source).map_err(|(_, errors)| format!("syntax errors: {errors:?}"))?;
    resource
        .body
        .iter()
        .filter_map(|entry| entry_shape(entry).transpose())
        .collect()
}

/// Reduces one entry, skipping comments, which translators may add freely.
fn entry_shape(entry: &Entry<&str>) -> Result<Option<MessageShape>, String> {
    match entry {
        Entry::Message(message) => plain_message_shape(message).map(Some),
        Entry::Term(term) => Err(format!("term -{} is not permitted", term.id.name)),
        Entry::Junk { content } => Err(format!("unparsable content: {content:?}")),
        Entry::Comment(_) | Entry::GroupComment(_) | Entry::ResourceComment(_) => Ok(None),
    }
}

/// Reduces a message that has a value and no attributes.
fn plain_message_shape(message: &Message<&str>) -> Result<MessageShape, String> {
    let id = message.id.name;
    if !message.attributes.is_empty() {
        return Err(format!("{id} declares attributes"));
    }
    let pattern = message
        .value
        .as_ref()
        .ok_or_else(|| format!("{id} has no value"))?;
    let mut shape = MessageShape {
        id: id.to_owned(),
        variables: BTreeSet::new(),
        text: String::new(),
        text_with_boundaries: String::new(),
    };
    collect_pattern(pattern, &mut shape).map_err(|reason| format!("{id} {reason}"))?;
    Ok(shape)
}

/// Appends each element of `pattern` to `shape`.
fn collect_pattern(pattern: &Pattern<&str>, shape: &mut MessageShape) -> Result<(), String> {
    pattern
        .elements
        .iter()
        .try_for_each(|element| collect_element(element, shape))
}

/// Appends literal text, or the contents of a placeable, to `shape`.
fn collect_element(element: &PatternElement<&str>, shape: &mut MessageShape) -> Result<(), String> {
    match element {
        PatternElement::TextElement { value } => {
            shape.text.push_str(value);
            shape.text_with_boundaries.push_str(value);
            Ok(())
        }
        PatternElement::Placeable { expression } => collect_expression(expression, shape),
    }
}

/// Records an inline expression and rejects select expressions.
fn collect_expression(
    expression: &Expression<&str>,
    shape: &mut MessageShape,
) -> Result<(), String> {
    match expression {
        Expression::Inline(inline) => collect_inline(inline, shape),
        Expression::Select { .. } => Err("uses a select expression".to_owned()),
    }
}

/// Records a variable or literal and rejects every kind of reference.
fn collect_inline(inline: &InlineExpression<&str>, shape: &mut MessageShape) -> Result<(), String> {
    match inline {
        InlineExpression::VariableReference { id } => {
            shape.variables.insert(id.name.to_owned());
            shape.text_with_boundaries.push(PLACEABLE_BOUNDARY);
            Ok(())
        }
        InlineExpression::StringLiteral { value } => {
            shape.text.push_str(value);
            shape.text_with_boundaries.push_str(value);
            Ok(())
        }
        InlineExpression::Placeable { expression } => collect_expression(expression, shape),
        other => Err(format!("uses an unsupported expression: {other:?}")),
    }
}
