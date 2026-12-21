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
    /// Whether the assignment carried Make's `override` directive, which
    /// outranks later ordinary assignments.
    pub is_override: bool,
}

/// One line of Makefile text.
#[derive(Clone, Copy)]
pub struct Text<'a>(pub &'a str);

/// What one Makefile line is, as far as rule structure goes.
pub enum Line {
    /// A blank or comment line, which changes nothing.
    Blank,
    /// A rule header, with its target, prerequisites, and any inline recipe.
    Rule {
        /// The target name.
        target: String,
        /// The prerequisites.
        prerequisites: Vec<String>,
        /// The inline recipe after `;`, if the header carries one. An empty
        /// string is an explicit empty recipe.
        inline_recipe: Option<String>,
    },
    /// A target-specific variable assignment such as `verus: PROVER_TOOLS = :`.
    TargetAssignment {
        /// The target the assignment applies to.
        target: String,
        /// The variable name, possibly computed.
        name: String,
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
        if head.contains('=') {
            return Line::Other;
        }
        let target = head.trim().to_owned();
        // A rule's trailing comment is not structure: a `;` or `=` inside it
        // must not create an inline recipe or a target-specific assignment.
        let body = Text(rest).without_comment();
        // A target-specific assignment writes `target: NAME op value`; it is
        // not a prerequisite list. It is recognized before splitting an inline
        // recipe, because the value may itself contain `;` or `=`.
        if let Some(name) = Text(&body).target_assignment_name() {
            return Line::TargetAssignment { target, name };
        }
        // Computed targets can still override proof variables. Only their
        // prerequisite lists are outside the literal rule model.
        if head.contains('$') {
            return Line::Other;
        }
        let (prerequisites, inline_recipe) = match body.split_once(';') {
            Some((before, after)) => (before, Some(after.trim().to_owned())),
            None => (body.as_str(), None),
        };
        Line::Rule {
            target,
            prerequisites: words(prerequisites),
            inline_recipe,
        }
    }

    /// Keep computed names such as `$(PROOF_NAME)` for conservative rejection.
    /// An equals sign in an inline recipe belongs to the command instead.
    fn target_assignment_name(self) -> Option<String> {
        if let Some(assignment) = self.assignment() {
            return Some(assignment.name);
        }
        let (name, _) = self.0.split_once('=')?;
        (name.contains('$') && !name.contains(';')).then(|| name.trim().to_owned())
    }

    /// Removes leading whitespace and GNU Make's `override`, `export` and
    /// `private` modifiers from the line, reporting whether `override` was
    /// present.
    ///
    /// Modifiers still assign the variable, so ignoring one would let a later
    /// `override PROVER_TOOLS = echo ...` slip past the wiring checks.
    /// `override` also gives the assignment priority over later ordinary
    /// assignments, which the caller must preserve. A modifier is only removed
    /// when a variable name follows it, so an assignment to a variable named
    /// `private`, `export`, or `override` remains a normal assignment.
    fn without_directives(self) -> (Self, bool) {
        let mut text = self.0.trim_start_matches([' ', '\t']);
        let mut is_override = false;
        loop {
            let Some((directive, rest)) = Self::strip_modifier(text) else {
                return (Self(text), is_override);
            };
            is_override |= directive == "override";
            text = rest;
        }
    }

    /// Returns a leading GNU Make variable modifier and the text after it.
    ///
    /// A modifier only counts when a variable name follows it, so `private = x`
    /// stays an assignment to the variable `private` rather than a modifier with an
    /// empty name.
    fn strip_modifier(text: &str) -> Option<(&'static str, &str)> {
        ["override", "export", "private"]
            .into_iter()
            .find_map(|directive| {
                let after = text.strip_prefix(directive)?;
                if !after.chars().next().is_some_and(char::is_whitespace) {
                    return None;
                }
                let rest = after.trim_start();
                let starts_name = rest
                    .chars()
                    .next()
                    .is_some_and(|ch| !matches!(ch, '=' | ':' | '+' | '!' | '?'));
                starts_name.then_some((directive, rest))
            })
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
        let (trimmed, is_override) = self.without_directives();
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
            is_override,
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

/// Splits text into words, stopping at a Make comment.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .take_while(|word| !word.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Joins backslash-continued physical lines into Make logical lines.
///
/// A backslash at the end of a line joins it to the next, matching how Make
/// reads continued rule headers and variable values. A tab-only recipe line is
/// preserved as a recipe line: trimming it to empty would turn an explicit
/// empty replacement recipe into a blank line Make ignores.
pub fn logical_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut pending: Option<String> = None;
    for raw in text.lines() {
        let trimmed = if raw.starts_with('\t') && raw.trim().is_empty() {
            raw
        } else {
            raw.trim_end()
        };
        let (content, continues) = Text(trimmed).split_continuation();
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
