//! Path-filter predicates for the workflow wiring contract.
//!
//! A trigger runs when any changed file matches its ordered list of positive
//! and negative GitHub path patterns. These helpers decide whether a list
//! covers a watched path and whether a later `!pattern` removes it, keeping the
//! pattern grammar separate from the workflow structure that reads the list.

/// Returns a workflow path pattern without its surrounding quotes.
///
/// YAML accepts both single and double quotes around a pattern, so both are
/// removed before the pattern is compared or interpreted.
fn unquote(pattern: &str) -> &str { pattern.trim_matches(['\'', '"']) }

/// Returns whether a filter pattern covers a watched path.
///
/// A trigger runs when any changed file matches, so a positive pattern must
/// name the watched path itself. A watched directory ending in `/**` is covered
/// only by the same directory with its `/**` suffix: GitHub matches a bare
/// directory name as an exact path, not a directory, so `'verus'` does not
/// cover `'verus/**'`. A watched path without `/**` must match exactly.
pub fn covers(filter: &str, wanted: &str) -> bool {
    let target = unquote(wanted);
    let entry = unquote(filter);
    target.strip_suffix("/**").map_or_else(
        || entry == target,
        |directory| entry.strip_suffix("/**") == Some(directory),
    )
}

/// Returns whether a filter pattern excludes some part of a watched path.
///
/// GitHub evaluates the list in order and a later `!pattern` removes what an
/// earlier positive matched, so excluding `verus/smoke/**` stops a change to
/// the proof from re-running it even though `'verus/**'` is still listed.
///
/// The path segments are compared with `**` matching the remainder and any
/// segment containing `*`, `?` or `[` treated as a possible match. A negation
/// through an ancestor such as `!tools/**`, `!.github/**` or `!**` therefore
/// covers a watched path, while a sibling such as `!verus-archive/**` names a
/// different first segment and excludes nothing under `verus/`.
pub fn excludes(filter: &str, wanted: &str) -> bool {
    let target = unquote(wanted).trim_end_matches("/**");
    unquote(filter)
        .strip_prefix('!')
        .is_some_and(|negative| !negative.is_empty() && segments_overlap(negative, target))
}

/// Returns whether a negative filter can match a watched path or part of it.
///
/// Both paths are split into segments and compared from the start. `**` matches
/// the remainder, a glob segment is treated as possibly matching, and literal
/// segments must be equal. Running out of either path after a matching prefix
/// still counts: the shorter one names an ancestor and the longer one a path
/// inside the watched tree, and either removes some of what the watch covers.
fn segments_overlap(negative: &str, target: &str) -> bool {
    let negative_segments: Vec<&str> = negative
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let target_segments: Vec<&str> = target.split('/').filter(|part| !part.is_empty()).collect();
    if negative_segments.is_empty() {
        return false;
    }
    overlap(&negative_segments, &target_segments)
}

/// Returns whether two path-segment lists share at least one path.
fn overlap(filter: &[&str], wanted: &[&str]) -> bool {
    let (Some((filter_seg, rest_filter)), Some((wanted_seg, rest_wanted))) =
        (filter.split_first(), wanted.split_first())
    else {
        return true;
    };
    if *filter_seg == "**" || *wanted_seg == "**" {
        return true;
    }
    segment_matches(filter_seg, wanted_seg) && overlap(rest_filter, rest_wanted)
}

/// Returns whether a negative filter segment could match a target segment.
///
/// A segment carrying a glob metacharacter is treated as a possible match;
/// comparing only literal equality would let `!tools*` slip past.
fn segment_matches(negative: &str, target: &str) -> bool {
    negative == target || negative.contains(['*', '?', '['])
}
