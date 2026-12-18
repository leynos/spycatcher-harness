//! Shared YAML field and scalar-state parsing for the workflow readers.
//!
//! Workflow text is YAML, not a line grammar of raw prefixes: `if : false` is
//! the same key as `if: false`, and a block scalar or quoted multi-line value
//! is data even when it contains text shaped like a job or a step. Keeping the
//! mapping-key parser and the scalar state in one place lets both readers agree
//! on what is structure and what is payload.

/// The indent of a job's direct mapping fields and its `steps:` key.
pub const JOB_FIELD_INDENT: usize = 4;

/// One direct YAML mapping field, with its key and value separated.
#[derive(Clone, Copy)]
pub struct Field<'a> {
    /// The mapping key, trimmed and unquoted.
    pub key: &'a str,
    /// The value after the key, without a trailing YAML comment.
    pub value: &'a str,
}

impl<'a> Field<'a> {
    /// Parses a mapping field from one workflow line.
    ///
    /// A leading sequence marker (`- `) is removed because a step's fields sit
    /// beside its hyphen. A line without a mapping colon, or a blank or
    /// comment line, yields no field.
    pub fn parse(raw: &'a str) -> Option<Self> {
        let trimmed = raw.trim();
        let content = trimmed.strip_prefix("- ").map_or(trimmed, str::trim_start);
        if content.is_empty() || content.starts_with('#') {
            return None;
        }
        let (raw_key, raw_value) = split_mapping(content)?;
        let key = unquote(raw_key.trim());
        if key.is_empty() {
            return None;
        }
        Some(Self {
            key,
            value: strip_comment(raw_value).trim(),
        })
    }

    /// Returns whether this field stops the job or step it belongs to.
    ///
    /// A condition that is not exactly true, or a `continue-on-error` that is
    /// not exactly false, means the proof may not run or its failure is hidden.
    pub fn stops_execution(self) -> bool {
        match self.key {
            "if" => !is_true(self.value),
            "continue-on-error" => !is_false(self.value),
            _ => false,
        }
    }

    /// Returns whether the value opens a YAML block scalar.
    pub fn opens_block_scalar(self) -> bool { matches!(self.value.chars().next(), Some('|' | '>')) }
}

/// One structural line returned by [`Scanner`].
#[derive(Clone, Copy)]
pub struct Scanned<'a> {
    /// The number of leading spaces.
    pub indent: usize,
    /// Whether the line is a sequence item.
    pub starts_step: bool,
    /// The mapping field on the line, if it carries one.
    pub field: Option<Field<'a>>,
}

/// Tracks block scalars and quoted multi-line scalars across lines.
///
/// Lines inside either kind of scalar are data and are skipped, so embedded
/// `steps:` or `if:` text cannot be mistaken for workflow structure.
#[derive(Default)]
pub struct Scanner {
    /// The key indent of an open block scalar, if any.
    scalar: Option<usize>,
    /// The quote character of an open multi-line quoted scalar, if any.
    quote: Option<char>,
}

impl Scanner {
    /// Starts a scanner with no open scalar.
    pub fn new() -> Self { Self::default() }

    /// Advances the scanner by one line and returns it when structural.
    pub fn scan<'a>(&mut self, raw: &'a str) -> Option<Scanned<'a>> {
        if self.consume_quoted(raw) {
            return None;
        }
        let indent = raw.len() - raw.trim_start().len();
        if self.consume_block_scalar(raw, indent) {
            return None;
        }
        let trimmed = raw.trim();
        if is_inert(trimmed) {
            return None;
        }
        let starts_step = is_sequence_item(trimmed);
        let parsed = Field::parse(raw);
        self.open_scalar(parsed, indent, starts_step);
        Some(Scanned {
            indent,
            starts_step,
            field: parsed,
        })
    }

    /// Advances through a line inside an open quoted scalar.
    fn consume_quoted(&mut self, raw: &str) -> bool {
        let Some(quote) = self.quote else {
            return false;
        };
        if quote_closes(raw, quote) {
            self.quote = None;
        }
        true
    }

    /// Advances through a line inside an open block scalar.
    fn consume_block_scalar(&mut self, raw: &str, indent: usize) -> bool {
        let Some(open) = self.scalar else {
            return false;
        };
        if raw.trim().is_empty() {
            return true;
        }
        if indent > open {
            return true;
        }
        self.scalar = None;
        false
    }

    /// Opens a block or quoted scalar for the next lines when `parsed` starts one.
    fn open_scalar(&mut self, parsed: Option<Field<'_>>, indent: usize, starts_step: bool) {
        let Some(field) = parsed else {
            return;
        };
        if field.opens_block_scalar() {
            self.scalar = Some(block_scalar_indent(indent, starts_step));
        } else if let Some(quote) = quote_stays_open(field.value) {
            self.quote = Some(quote);
        }
    }
}

/// Returns whether a trimmed line carries no structural content.
fn is_inert(trimmed: &str) -> bool { trimmed.is_empty() || trimmed.starts_with('#') }

/// Returns whether a trimmed line opens a YAML sequence item.
fn is_sequence_item(trimmed: &str) -> bool { trimmed.starts_with("- ") || trimmed == "-" }

/// Returns the indent at which a block scalar's body must sit.
fn block_scalar_indent(indent: usize, starts_step: bool) -> usize {
    let step_offset = if starts_step { 2 } else { 0 };
    indent + step_offset
}

/// Tracks quoting and backslash escapes while scanning one YAML scalar.
#[derive(Default)]
struct QuoteState {
    /// The open quote character, if any.
    quote: Option<char>,
    /// Whether a backslash inside a double-quoted scalar escapes the next char.
    escaped: bool,
}

impl QuoteState {
    /// Returns whether the scanner is currently inside a quoted scalar.
    fn is_quoted(&self) -> bool { self.quote.is_some() }

    /// Advances by one character, maintaining the quoting state.
    fn advance(&mut self, ch: char) {
        if let Some(quote) = self.quote {
            match quote {
                '"' => self.advance_double(ch),
                '\'' if ch == '\'' => self.quote = None,
                _ => {}
            }
            return;
        }
        if matches!(ch, '\'' | '"') {
            self.quote = Some(ch);
        }
    }

    /// Advances inside a double-quoted scalar, honouring escapes.
    fn advance_double(&mut self, ch: char) {
        if self.escaped {
            self.escaped = false;
        } else if ch == '\\' {
            self.escaped = true;
        } else if ch == '"' {
            self.quote = None;
        }
    }
}

/// Splits a mapping line at the first colon that separates key from value.
///
/// A colon inside a quoted key, or one not followed by whitespace or the end
/// of the line, is not a mapping separator.
fn split_mapping(text: &str) -> Option<(&str, &str)> {
    let mut state = QuoteState::default();
    for (at, ch) in text.char_indices() {
        if state.is_quoted() {
            state.advance(ch);
            continue;
        }
        if matches!(ch, '\'' | '"') {
            state.advance(ch);
            continue;
        }
        let is_separator = ch == ':'
            && text
                .get(at + 1..)
                .unwrap_or_default()
                .chars()
                .next()
                .is_none_or(char::is_whitespace);
        if is_separator {
            return Some((text.get(..at)?, text.get(at + 1..)?));
        }
    }
    None
}

/// Removes a trailing YAML comment from a value.
///
/// A `#` starts a comment only outside quotes and at the start of a value or
/// after whitespace, matching YAML's plain-scalar rule.
fn strip_comment(value: &str) -> &str {
    let mut state = QuoteState::default();
    let mut previous_whitespace = true;
    for (at, ch) in value.char_indices() {
        let was_quoted = state.is_quoted();
        state.advance(ch);
        if starts_comment(was_quoted, ch, previous_whitespace) {
            return value.get(..at).unwrap_or(value);
        }
        previous_whitespace = ch.is_whitespace();
    }
    value
}

/// Returns whether `ch` begins a YAML comment outside quotes.
fn starts_comment(was_quoted: bool, ch: char, previous_whitespace: bool) -> bool {
    if was_quoted {
        return false;
    }
    if ch != '#' {
        return false;
    }
    previous_whitespace
}

/// Removes matching single or double quotes around a scalar.
pub fn unquote(text: &str) -> &str {
    let trimmed = text.trim();
    if let Some(inner) = trimmed
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
    {
        return inner;
    }
    if let Some(inner) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return inner;
    }
    trimmed
}

/// Returns whether a condition value is exactly true.
fn is_true(value: &str) -> bool { matches!(unquote(value), "true" | "${{ true }}") }

/// Returns whether a `continue-on-error` value is exactly false.
fn is_false(value: &str) -> bool { matches!(unquote(value), "false" | "${{ false }}") }

/// Returns the quote still open if `value` starts a quoted multi-line scalar.
fn quote_stays_open(raw: &str) -> Option<char> {
    let value = raw.trim_start();
    let quote = value.chars().next().filter(|ch| matches!(ch, '\'' | '"'))?;
    let rest = value.get(1..)?;
    if quote_closes(rest, quote) {
        None
    } else {
        Some(quote)
    }
}

/// Returns whether `text` closes a scalar opened with `quote`.
///
/// A double-quoted scalar honours backslash escapes; a single-quoted scalar
/// treats a doubled quote as an escaped quote.
pub fn quote_closes(text: &str, quote: char) -> bool {
    if quote == '"' {
        double_quote_closes(text)
    } else {
        single_quote_closes(text)
    }
}

/// Returns whether a double-quoted scalar closes in `text`.
fn double_quote_closes(text: &str) -> bool {
    let mut escaped = false;
    for ch in text.chars() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return true;
        }
    }
    false
}

/// Returns whether a single-quoted scalar closes in `text`.
fn single_quote_closes(text: &str) -> bool {
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\'' {
            continue;
        }
        if chars.peek() == Some(&'\'') {
            chars.next();
        } else {
            return true;
        }
    }
    false
}
