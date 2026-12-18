//! The line grammar of a `Makefile`, as the wiring reader sees it.
//!
//! Make reads logical lines — backslash continuations joined — and classifies
//! each as a recipe, a rule header, an assignment, or a directive. Keeping that
//! grammar here lets `reader.rs` model rules and variables without also
//! carrying the text parsing.

/// How a Make variable assignment behaves when it appears more than once.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    /// `?=`, which assigns recursively only while the variable is undefined.
    Conditional,
    /// `=`, which replaces an earlier value with a recursive one.
    Recursive,
    /// `:=` or `::=`, which expands and replaces the value immediately.
    Immediate,
    /// `+=`, which appends to the earlier value, or assigns it if undefined.
    Append,
    /// `!=`, whose shell-produced value cannot be read statically.
    Shell,
}

/// One top-level Make variable assignment, after continuations are joined.
pub struct Assignment {
    /// The variable name, trimmed.
    pub name: String,
    /// The operator, which decides how a repeat behaves.
    pub operator: Operator,
    /// The assigned value with any Make comment removed.
    pub value: String,
}

/// One line of Makefile text.
#[derive(Clone, Copy)]
pub struct Text<'a>(pub &'a str);

/// What one Makefile line is, as far as rule structure goes.
pub enum Line {
    /// A blank or comment line, which changes nothing.
    Blank,
    /// A rule header, with its target and prerequisites.
    Rule {
        /// The target name.
        target: String,
        /// The prerequisites.
        prerequisites: Vec<String>,
    },
    /// Anything else: a directive or unparseable text.
    Other,
}

impl<'a> Text<'a> {
    /// Returns the line without its indent.
    fn trimmed(self) -> &'a str { self.0.trim() }

    /// Returns whether the line is blank or a comment, so evidence of nothing.
    pub fn is_inert(self) -> bool {
        let trimmed = self.trimmed();
        trimmed.is_empty() || trimmed.starts_with('#')
    }

    /// Returns the words of the line, stopping at a comment.
    pub fn words(self) -> Vec<String> {
        self.0
            .split_whitespace()
            .take_while(|word| !word.starts_with('#'))
            .map(str::to_owned)
            .collect()
    }

    /// Returns whether the line starts a recipe, a tab-indented line.
    pub fn is_recipe(self) -> bool { self.0.starts_with('\t') }

    /// Classifies a non-recipe line as far as rule structure goes.
    pub fn classify(self) -> Line {
        if self.is_inert() {
            return Line::Blank;
        }
        let Some((head, rest)) = self.0.split_once(':') else {
            return Line::Other;
        };
        // A target name never carries `=` or `$`; directives and odd text do.
        if head.contains('=') || head.contains('$') {
            return Line::Other;
        }
        Line::Rule {
            target: head.trim().to_owned(),
            prerequisites: Self(rest).words(),
        }
    }

    /// Removes leading whitespace and GNU Make's `override` and `export`
    /// directives from the line.
    ///
    /// Both directives still assign the variable, so ignoring one would let a
    /// later `override PROVER_TOOLS = echo ...` slip past the wiring checks.
    fn without_directives(self) -> Self {
        let mut text = self.0.trim_start_matches([' ', '\t']);
        loop {
            let stripped = ["override", "export"].into_iter().find_map(|directive| {
                let after = text.strip_prefix(directive)?;
                after
                    .chars()
                    .next()
                    .is_some_and(char::is_whitespace)
                    .then(|| after.trim_start())
            });
            let Some(rest) = stripped else {
                return Self(text);
            };
            text = rest;
        }
    }

    /// Returns whether the text is a plausible Make variable name.
    fn is_variable_name(self) -> bool {
        !self.0.is_empty()
            && self
                .0
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
    }

    /// Returns the line with its Make comment removed.
    ///
    /// An unescaped `#` starts a comment that runs to the end of the logical
    /// line, so a value such as `# --proof-file ...` is empty to Make. A run of
    /// backslashes before `#` is processed in pairs, as Make does: each pair
    /// leaves one literal backslash, and an odd trailing backslash escapes the
    /// hash instead of starting a comment. Comments are removed after
    /// continuation lines are joined.
    fn without_comment(self) -> String {
        let mut value = String::new();
        let mut rest = self.0;
        while let Some(hash) = rest.find('#') {
            let before = rest.get(..hash).unwrap_or_default();
            let prefix = before.trim_end_matches('\\');
            let backslashes = before.len() - prefix.len();
            let pairs = backslashes >> 1;
            value.push_str(prefix);
            value.extend(std::iter::repeat_n('\\', pairs));
            if backslashes & 1 == 0 {
                return value.trim().to_owned();
            }
            value.push('#');
            rest = rest.get(hash + 1..).unwrap_or_default();
        }
        value.push_str(rest);
        value.trim().to_owned()
    }

    /// Returns the Make variable assignment the line holds, if it holds one.
    ///
    /// `?=`, `:=`, `::=`, `+=`, `!=` and `=` are recognised with or without
    /// surrounding whitespace, as GNU Make accepts.
    pub fn assignment(self) -> Option<Assignment> {
        let trimmed = self.without_directives();
        let operators = [
            ("?=", Operator::Conditional),
            ("::=", Operator::Immediate),
            (":=", Operator::Immediate),
            ("+=", Operator::Append),
            ("!=", Operator::Shell),
            ("=", Operator::Recursive),
        ];
        let (at, operator, length) = operators
            .iter()
            .filter_map(|(token, operator)| {
                trimmed.0.find(token).map(|at| (at, *operator, token.len()))
            })
            .min_by_key(|(at, ..)| *at)?;
        let name = trimmed.0.get(..at)?.trim();
        if !Self(name).is_variable_name() {
            return None;
        }
        let value = if operator == Operator::Shell {
            String::new()
        } else {
            Self(trimmed.0.get(at + length..)?).without_comment()
        };
        Some(Assignment {
            name: name.to_owned(),
            operator,
            value,
        })
    }

    /// Returns a `$(NAME)` or `${NAME}` reference at the start of the line.
    pub fn variable_reference(self) -> Option<(String, usize)> {
        let mut chars = self.0.chars();
        if chars.next() != Some('$') {
            return None;
        }
        let close = match chars.next()? {
            '(' => ')',
            '{' => '}',
            _ => return None,
        };
        let body = self.0.get(2..)?;
        let end = body.find(close)?;
        let name = body.get(..end)?;
        if !Self(name.trim()).is_variable_name() {
            return None;
        }
        Some((name.trim().to_owned(), end + 3))
    }

    /// Splits the line into its content and whether a trailing backslash
    /// continues it.
    fn split_continuation(self) -> (Self, bool) {
        let line = self.0;
        let mut end = line.len();
        let bytes = line.as_bytes();
        let mut backslashes = 0;
        while end > 0 && bytes.get(end - 1) == Some(&b'\\') {
            backslashes += 1;
            end -= 1;
        }
        if backslashes & 1 == 1 {
            (Self(line.get(..end).unwrap_or_default()), true)
        } else {
            (self, false)
        }
    }
}

/// Joins backslash-continued physical lines into Make logical lines.
///
/// A backslash at the end of a line joins it to the next, matching how Make
/// reads continued rule headers and variable values.
pub fn logical_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut pending: Option<String> = None;
    for raw in text.lines() {
        let (content, continues) = Text(raw.trim_end()).split_continuation();
        let joined = pending.take().map_or_else(
            || content.0.to_owned(),
            |mut open| {
                open.push(' ');
                open.push_str(content.0.trim_start());
                open
            },
        );
        if continues {
            pending = Some(joined);
        } else {
            lines.push(joined);
        }
    }
    if let Some(last) = pending {
        lines.push(last);
    }
    lines
}
