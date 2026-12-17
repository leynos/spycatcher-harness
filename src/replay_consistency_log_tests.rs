//! Unit tests for bounded consistency-warning emission.
//!
//! The events carry the `spycatcher.harness.replay` target, which a
//! scope-filtering test subscriber does not capture, so these tests assert the
//! emission policy through the counts the function returns. That is the
//! decision under test: how many interactions are named, and whether the
//! summary is emitted. One test additionally checks that no transcript content
//! can reach a log line, which the report's shape guarantees.

use rstest::rstest;

use super::*;
use crate::replay_consistency::{Inconsistency, InconsistencyReason};

#[rstest]
fn consistent_report_emits_nothing() {
    let report = ConsistencyReport {
        inconsistencies: Vec::new(),
        checked: 3,
    };

    let logged = log_consistency_report(&report, "sample");

    assert_eq!(
        logged,
        LoggedWarnings::default(),
        "a consistent cassette must not produce a raw-mode warning or summary",
    );
}

#[rstest]
fn one_inconsistency_emits_a_named_warning_and_a_summary() {
    let report = ConsistencyReport {
        inconsistencies: vec![Inconsistency {
            interaction_index: 4,
            reason: InconsistencyReason::EventsDiffer,
        }],
        checked: 5,
    };

    let logged = log_consistency_report(&report, "sample");

    assert_eq!(
        logged.named, 1,
        "the single inconsistent interaction must be named individually",
    );
    assert!(
        logged.summarised,
        "the summary must accompany the named warning",
    );
}

#[rstest]
fn eleven_inconsistencies_emit_ten_warnings_and_one_summary() {
    let report = ConsistencyReport {
        inconsistencies: (0..11)
            .map(|interaction_index| Inconsistency {
                interaction_index,
                reason: InconsistencyReason::EmptyTranscript,
            })
            .collect(),
        checked: 11,
    };

    let logged = log_consistency_report(&report, "sample");

    assert_eq!(
        logged.named, MAX_CONSISTENCY_WARNINGS,
        "the per-interaction warnings must stop at the configured bound",
    );
    assert!(
        logged.summarised,
        "the summary must still report the suppressed interaction",
    );
}

#[rstest]
fn warnings_never_contain_transcript_bytes() {
    // The report carries only indices and fixed reason labels, and the emitter
    // reads nothing else, so there is no field a payload could reach. This pins
    // the shape rather than a log subscriber's behaviour.
    let report = ConsistencyReport {
        inconsistencies: vec![Inconsistency {
            interaction_index: 0,
            reason: InconsistencyReason::InvalidUtf8,
        }],
        checked: 1,
    };

    let logged = log_consistency_report(&report, "sample");

    assert_eq!(
        logged.named, 1,
        "an invalid-UTF-8 transcript still produces one named warning",
    );
    let reason_labels = [
        InconsistencyReason::EmptyTranscript.as_str(),
        InconsistencyReason::InvalidUtf8.as_str(),
        InconsistencyReason::IncompleteTranscript.as_str(),
        InconsistencyReason::EventsDiffer.as_str(),
    ];
    assert!(
        reason_labels
            .iter()
            .all(|label| !label.contains("data:") && !label.contains('\n')),
        "the fixed reason labels must carry no transcript content",
    );
}
