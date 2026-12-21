//! Path-filter predicates for the workflow wiring contract.
//!
//! A trigger runs when any changed file matches its ordered list of positive
//! and negative GitHub path patterns. These helpers decide whether a list
//! covers a watched path and whether a later `!pattern` removes it, keeping the
//! pattern grammar separate from the workflow structure that reads the list.

/// The repository-relative paths the workflow must watch: the proof files, the
/// release pins, the Makefile that runs them, and the workflow itself.
pub const WATCHED_PATHS: [&str; 4] = [
    "'verus/**'",
    "'tools/verus/**'",
    "'Makefile'",
    "'.github/workflows/proofs.yml'",
];

/// A workflow path pattern with its surrounding YAML quotes removed.
#[derive(Clone, Copy)]
pub struct Pattern<'a>(&'a str);

impl std::fmt::Display for Pattern<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "'{}'", self.0)
    }
}

impl<'a> Pattern<'a> {
    /// Reads a pattern from YAML text, removing single or double quotes.
    ///
    /// YAML accepts both quote styles around a path pattern, so both are
    /// removed before the pattern is compared or interpreted.
    pub fn new(raw: &'a str) -> Self { Self(raw.trim_matches(['\'', '"'])) }

    /// Returns whether this positive pattern covers a watched path.
    ///
    /// A trigger runs when any changed file matches, so a positive pattern must
    /// name the watched path itself. A watched directory ending in `/**` is
    /// covered only by the same directory with its `/**` suffix: GitHub matches
    /// a bare directory name as an exact path, not a directory, so `'verus'`
    /// does not cover `'verus/**'`. A watched path without `/**` must match
    /// exactly.
    pub fn covers(self, wanted: Self) -> bool {
        let target = wanted.0;
        let entry = self.0;
        target.strip_suffix("/**").map_or_else(
            || entry == target,
            |directory| entry.strip_suffix("/**") == Some(directory),
        )
    }

    /// Returns whether this pattern is a negation that excludes some part of a
    /// watched path.
    ///
    /// GitHub evaluates the list in order and a later `!pattern` removes what
    /// an earlier positive matched, so excluding `verus/smoke/**` stops a change
    /// to the proof from re-running it even though `'verus/**'` is still listed.
    ///
    /// The path segments are compared with `**` matching the remainder and any
    /// segment containing `*`, `?`, `[` or `+` treated as a possible match. A
    /// negation through an ancestor such as `!tools/**`, `!.github/**` or `!**`
    /// therefore covers a watched path, while a sibling such as
    /// `!verus-archive/**` names a different first segment and excludes nothing
    /// under `verus/`.
    pub fn excludes(self, wanted: Self) -> bool {
        let target = wanted.0.trim_end_matches("/**");
        self.0
            .strip_prefix('!')
            .is_some_and(|negative| !negative.is_empty() && segments_overlap(negative, target))
    }
}

/// Returns whether a later filter excludes part of a watched path after its
/// last positive cover.
///
/// GitHub evaluates path filters in order and a matching later entry replaces
/// an earlier decision, so a negation before a positive cover is re-included
/// and is harmless. Callers pass the index of the last positive filter that
/// covers the watched path; any overlapping negation after that index removes
/// part of what the watch covers.
pub fn excludes_after(entries: &[Pattern<'_>], after: usize, wanted: Pattern<'_>) -> bool {
    entries
        .iter()
        .skip(after.saturating_add(1))
        .any(|entry| entry.excludes(wanted))
}

/// Returns whether a negative filter can match a watched path or part of it.
///
/// Both paths are split into segments and compared from the start. `**` matches
/// the remainder, a glob segment is treated as possibly matching, and literal
/// segments must be equal. Running out of either path after a matching prefix
/// still counts: the shorter one names an ancestor and the longer one a path
/// inside the watched tree, and either removes some of what the watch covers.
fn segments_overlap(negative: &str, target: &str) -> bool {
    let negative_segments: Vec<Pattern<'_>> = negative
        .split('/')
        .filter(|part| !part.is_empty())
        .map(Pattern::new)
        .collect();
    if negative_segments.is_empty() {
        return false;
    }
    let target_segments: Vec<Pattern<'_>> = target
        .split('/')
        .filter(|part| !part.is_empty())
        .map(Pattern::new)
        .collect();
    overlap(&negative_segments, &target_segments)
}

/// Returns whether two path-segment lists share at least one path.
fn overlap(filter: &[Pattern<'_>], wanted: &[Pattern<'_>]) -> bool {
    let (Some((filter_seg, rest_filter)), Some((wanted_seg, rest_wanted))) =
        (filter.split_first(), wanted.split_first())
    else {
        return true;
    };
    if filter_seg.0 == "**" || wanted_seg.0 == "**" {
        return true;
    }
    segment_matches(*filter_seg, *wanted_seg) && overlap(rest_filter, rest_wanted)
}

/// Returns whether a negative filter segment could match a target segment.
///
/// A segment carrying a glob metacharacter is treated as a possible match;
/// comparing only literal equality would let `!tools*`, `?` or extglob `+`
/// slip past.
fn segment_matches(negative: Pattern<'_>, target: Pattern<'_>) -> bool {
    negative.0 == target.0 || negative.0.contains(['*', '?', '[', '+'])
}
