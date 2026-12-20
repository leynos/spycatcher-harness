//! Bounded warning emission for inconsistent stream transcripts.
//!
//! The check itself is pure and lives in [`crate::replay_consistency`]. This
//! module turns its report into log events, because the emission policy is an
//! operational decision rather than a cassette question: a cassette with a
//! thousand stale interactions must not produce a thousand warnings, and the
//! summary must still say how many were suppressed.
//!
//! Each warning carries the interaction index and one fixed reason label, and
//! never any transcript bytes: raw transcripts can hold prompts and completions.

use tracing::warn;

use crate::replay_consistency::{ConsistencyReport, Inconsistency};

/// Maximum number of per-interaction warnings emitted at start-up.
pub(crate) const MAX_CONSISTENCY_WARNINGS: usize = 10;

/// Emits one bounded warning per inconsistent interaction plus a summary.
///
/// Nothing is emitted when every transcript agrees with its events. Otherwise
/// the first [`MAX_CONSISTENCY_WARNINGS`] inconsistencies are named
/// individually, and a final warning reports the total and how many were
/// suppressed.
///
/// # Examples
///
/// ```text
/// log_consistency_report(&consistent, "sample")   -> no events
/// log_consistency_report(&edited, "sample")       -> one warning, then summary
/// log_consistency_report(&many, "sample")         -> ten warnings, then summary
/// ```
pub(crate) fn log_consistency_report(report: &ConsistencyReport, cassette: &str) -> LoggedWarnings {
    if report.inconsistent_count() == 0 {
        return LoggedWarnings::default();
    }
    for entry in report.inconsistencies.iter().take(MAX_CONSISTENCY_WARNINGS) {
        log_named_inconsistency(entry, cassette);
    }
    log_consistency_summary(report, cassette);
    LoggedWarnings {
        named: report.inconsistencies.len().min(MAX_CONSISTENCY_WARNINGS),
        summarised: true,
    }
}

/// Emits one warning naming a single inconsistent interaction.
///
/// The identifiers are interpolated into the message as well as carried as
/// structured fields: a log-only reader sees them in the text, and a structured
/// consumer can filter on them.
fn log_named_inconsistency(entry: &Inconsistency, cassette: &str) {
    warn!(
        target: "spycatcher.harness.replay",
        interaction_index = entry.interaction_index,
        reason = entry.reason.as_str(),
        cassette = cassette,
        "raw_transcript stream replay ignores recorded events \
         cassette={cassette} interaction_index={} reason={}",
        entry.interaction_index,
        entry.reason.as_str(),
    );
}

/// Emits the closing summary of how many interactions disagreed.
fn log_consistency_summary(report: &ConsistencyReport, cassette: &str) {
    let inconsistent = report.inconsistent_count();
    let suppressed = inconsistent.saturating_sub(MAX_CONSISTENCY_WARNINGS);
    warn!(
        target: "spycatcher.harness.replay",
        cassette = cassette,
        stream_interactions = report.checked,
        inconsistent = inconsistent,
        suppressed = suppressed,
        "raw_transcript stream replay found inconsistent interactions \
         cassette={cassette} stream_interactions={} inconsistent={inconsistent} \
         suppressed={suppressed}",
        report.checked,
    );
}

/// How many per-interaction warnings were emitted, and whether a summary was.
///
/// Returned so a caller can assert the emission policy without depending on a
/// particular log subscriber. The events themselves carry a replay target, which
/// a scope-filtering test subscriber does not capture.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct LoggedWarnings {
    /// Number of individually named inconsistencies.
    pub(crate) named: usize,
    /// Whether the closing summary event was emitted.
    pub(crate) summarised: bool,
}

#[cfg(test)]
#[path = "replay_consistency_log_tests.rs"]
mod tests;
