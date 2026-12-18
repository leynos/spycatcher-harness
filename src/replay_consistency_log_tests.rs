//! Unit tests for bounded consistency-warning emission.
//!
//! The tests drive the real emitter under a scoped recording subscriber, so
//! they assert the records an operator's sink would receive as well as the
//! policy counts the function returns. Both are part of the contract: the
//! counts describe the decision, and the captured records prove the decision
//! reaches the log.
//!
//! A scoped subscriber is used rather than `tracing_test::traced_test` because
//! these events carry the explicit target `spycatcher.harness.replay`, and
//! `traced_test` installs a per-crate environment filter that such a target
//! does not match. The emitter is synchronous, so a thread-local default is
//! enough.
//!
//! The warning text names only the interaction index and a fixed reason label.
//! One test pins that shape, because a raw transcript can hold prompts and
//! completions, and none of them may reach a log line.

use std::{
    fmt::Write as _,
    sync::{Arc, Mutex},
};

use rstest::rstest;
use tracing::{
    Event,
    Level,
    Metadata,
    Subscriber,
    field::{Field, Visit},
    span::{Attributes, Id, Record},
    subscriber::with_default,
};

use super::*;
use crate::replay_consistency::{Inconsistency, InconsistencyReason};

/// The text shared by every per-interaction warning.
const NAMED_WARNING: &str = "raw_transcript stream replay ignores recorded events";

/// The text shared by every closing summary.
const SUMMARY_WARNING: &str = "raw_transcript stream replay found inconsistent interactions";

/// The target the emitter must use for every record.
const REPLAY_TARGET: &str = "spycatcher.harness.replay";

/// Collects the warning records emitted on the current thread.
#[derive(Clone, Default)]
struct RecordedEvents(Arc<Mutex<Vec<String>>>);

impl RecordedEvents {
    /// Returns the captured lines, or an empty list if the lock was poisoned.
    fn lines(&self) -> Vec<String> { self.0.lock().map(|lines| lines.clone()).unwrap_or_default() }

    /// Reports whether any captured line contains `needle`.
    fn contains(&self, needle: &str) -> bool {
        self.lines().iter().any(|line| line.contains(needle))
    }

    /// Runs `emit` with this recorder installed as the thread's subscriber.
    fn capture<T>(&self, emit: impl FnOnce() -> T) -> T { with_default(self.clone(), emit) }
}

impl Subscriber for RecordedEvents {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool { *metadata.level() <= Level::WARN }

    fn new_span(&self, _span: &Attributes<'_>) -> Id { Id::from_u64(1) }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut visitor = LineVisitor {
            line: format!("target={}", event.metadata().target()),
        };
        event.record(&mut visitor);
        if let Ok(mut lines) = self.0.lock() {
            lines.push(visitor.line);
        }
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

/// Renders one event's fields as `key=value` pairs.
struct LineVisitor {
    /// The line being built.
    line: String,
}

impl Visit for LineVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        write!(self.line, " {}={value}", field.name()).expect("writing to a String cannot fail");
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        write!(self.line, " {}={value:?}", field.name()).expect("writing to a String cannot fail");
    }
}

#[rstest]
fn consistent_report_emits_nothing() {
    let recorder = RecordedEvents::default();
    let report = ConsistencyReport {
        inconsistencies: Vec::new(),
        checked: 3,
    };

    let logged = recorder.capture(|| log_consistency_report(&report, "sample"));

    assert_eq!(
        logged,
        LoggedWarnings::default(),
        "a consistent cassette must not produce a raw-mode warning or summary",
    );
    assert!(
        recorder.lines().is_empty(),
        "a consistent cassette must leave the replay log target silent, saw {:?}",
        recorder.lines(),
    );
}

#[rstest]
fn one_inconsistency_emits_a_named_warning_and_a_summary() {
    let recorder = RecordedEvents::default();
    let report = ConsistencyReport {
        inconsistencies: vec![Inconsistency {
            interaction_index: 4,
            reason: InconsistencyReason::EventsDiffer,
        }],
        checked: 5,
    };

    let logged = recorder.capture(|| log_consistency_report(&report, "sample"));

    assert_eq!(
        logged.named, 1,
        "the single inconsistent interaction must be named individually",
    );
    assert!(
        logged.summarised,
        "the summary must accompany the named warning",
    );
    assert!(
        recorder.contains(NAMED_WARNING),
        "the named warning must actually reach the log, saw {:?}",
        recorder.lines(),
    );
    assert!(
        recorder.contains(&format!("target={REPLAY_TARGET}")),
        "the warning must carry the replay target, saw {:?}",
        recorder.lines(),
    );
    assert!(
        recorder.contains("interaction_index=4 reason=events_differ"),
        "the warning must carry the interaction index and the reason label, saw {:?}",
        recorder.lines(),
    );
    assert!(
        recorder.contains(SUMMARY_WARNING),
        "the closing summary must actually reach the log, saw {:?}",
        recorder.lines(),
    );
    assert!(
        recorder.contains("suppressed=0"),
        "a single inconsistency suppresses nothing, saw {:?}",
        recorder.lines(),
    );
}

#[rstest]
fn eleven_inconsistencies_emit_ten_warnings_and_one_summary() {
    let recorder = RecordedEvents::default();
    let report = ConsistencyReport {
        inconsistencies: (0..11)
            .map(|interaction_index| Inconsistency {
                interaction_index,
                reason: InconsistencyReason::EmptyTranscript,
            })
            .collect(),
        checked: 11,
    };

    let logged = recorder.capture(|| log_consistency_report(&report, "sample"));

    assert_eq!(
        logged.named, MAX_CONSISTENCY_WARNINGS,
        "the per-interaction warnings must stop at the configured bound",
    );
    assert!(
        logged.summarised,
        "the summary must still report the suppressed interaction",
    );
    let lines = recorder.lines();
    let named = lines
        .iter()
        .filter(|line| line.contains(NAMED_WARNING))
        .count();
    assert_eq!(
        named, MAX_CONSISTENCY_WARNINGS,
        "exactly ten per-interaction warnings must reach the log, saw {lines:?}",
    );
    assert!(
        recorder.contains("interaction_index=9 reason=empty_transcript"),
        "the tenth interaction is the last one named",
    );
    assert!(
        !recorder.contains("interaction_index=10 reason=empty_transcript"),
        "the eleventh interaction must be suppressed, not named",
    );
    assert!(
        recorder.contains("inconsistent=11"),
        "the summary must report every inconsistency, including suppressed ones",
    );
    assert!(
        recorder.contains("suppressed=1"),
        "the summary must say how many warnings were suppressed",
    );
}

#[rstest]
fn warnings_never_contain_transcript_bytes() {
    // The report carries only indices and fixed reason labels, and the emitter
    // reads nothing else, so there is no field a payload could reach. This pins
    // the shape of the emitted records as well as the labels themselves.
    let recorder = RecordedEvents::default();
    let report = ConsistencyReport {
        inconsistencies: vec![Inconsistency {
            interaction_index: 0,
            reason: InconsistencyReason::InvalidUtf8,
        }],
        checked: 1,
    };

    let logged = recorder.capture(|| log_consistency_report(&report, "sample"));

    assert_eq!(
        logged.named, 1,
        "an invalid-UTF-8 transcript still produces one named warning",
    );
    assert!(
        recorder.contains("reason=invalid_utf8"),
        "the warning must name the invalid-UTF-8 reason",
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
