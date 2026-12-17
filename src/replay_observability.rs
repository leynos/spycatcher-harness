//! Shared metrics labels and emitters for replay-mode observability.
//!
//! The library emits metrics through the `metrics` facade only. Applications
//! remain responsible for installing a recorder and exporting the measurements.

use metrics::{counter, histogram};

/// Stable replay mode label used by spans and metrics.
pub(crate) const MODE_REPLAY: &str = "replay";

/// Bounded labels shared by replay-mode metrics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReplayMetricLabels {
    /// Stable protocol identifier.
    pub(crate) protocol: &'static str,
    /// Stable route path.
    pub(crate) route: &'static str,
}

impl ReplayMetricLabels {
    /// Creates a replay metric label set.
    #[must_use]
    pub(crate) const fn new(protocol: &'static str, route: &'static str) -> Self {
        Self { protocol, route }
    }
}

/// Replay stream body delivery modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StreamDeliveryMode {
    /// Stream content fits inside the eager body buffer.
    Eager,
    /// Stream content exceeds the eager limit and is delivered incrementally.
    Streamed,
    /// Recorded transcript bytes are replayed verbatim in event-aligned frames.
    RawFramed,
}

impl StreamDeliveryMode {
    /// Returns the bounded metric label for this delivery mode.
    #[must_use]
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Eager => "eager",
            Self::Streamed => "streamed",
            Self::RawFramed => "raw_framed",
        }
    }
}

/// Records a replay request outcome.
pub(crate) fn record_replay_request(labels: &ReplayMetricLabels, outcome: &'static str) {
    increment_replay_counter("spycatcher.replay.requests.total", labels, outcome, None);
}

/// Records a replay request mismatch.
pub(crate) fn record_replay_mismatch(labels: &ReplayMetricLabels, reason: &'static str) {
    increment_replay_counter(
        "spycatcher.replay.mismatches.total",
        labels,
        "mismatch",
        Some(reason),
    );
}

/// Records a replay request rejection.
pub(crate) fn record_replay_rejection(labels: &ReplayMetricLabels, outcome: &'static str) {
    increment_replay_counter("spycatcher.replay.rejections.total", labels, outcome, None);
}

/// Records a replay match commit failure.
pub(crate) fn record_replay_commit_failure(labels: &ReplayMetricLabels) {
    increment_replay_counter(
        "spycatcher.replay.commit_failures.total",
        labels,
        "commit_failure",
        None,
    );
}

/// Emits a counter with the optional mismatch reason label.
///
/// For example, `increment_replay_counter(name, labels, "mismatch", Some("body"))`
/// increments the counter with a `reason="body"` label; passing `None` omits the
/// reason label while preserving the protocol, route and outcome labels.
fn increment_replay_counter(
    metric_name: &'static str,
    labels: &ReplayMetricLabels,
    outcome: &'static str,
    reason: Option<&'static str>,
) {
    match reason {
        Some(reason_label) => {
            counter!(
                metric_name,
                "protocol" => labels.protocol,
                "route" => labels.route,
                "outcome" => outcome,
                "reason" => reason_label,
            )
            .increment(1);
        }
        None => {
            counter!(
                metric_name,
                "protocol" => labels.protocol,
                "route" => labels.route,
                "outcome" => outcome,
            )
            .increment(1);
        }
    }
}

/// Records replay stream delivery metrics.
pub(crate) fn record_stream_delivery(
    labels: &ReplayMetricLabels,
    delivery: StreamDeliveryMode,
    event_count: usize,
) {
    let delivery_label = delivery.as_str();
    counter!(
        "spycatcher.replay.stream.responses.total",
        "protocol" => labels.protocol,
        "route" => labels.route,
        "delivery" => delivery_label,
        "outcome" => "replayed",
    )
    .increment(1);
    counter!(
        "spycatcher.replay.stream.delivery.total",
        "protocol" => labels.protocol,
        "route" => labels.route,
        "delivery" => delivery_label,
        "outcome" => "replayed",
    )
    .increment(1);
    histogram!(
        "spycatcher.replay.stream.events",
        "protocol" => labels.protocol,
        "route" => labels.route,
        "delivery" => delivery_label,
        "outcome" => "replayed",
    )
    .record(bounded_event_count(event_count));
}

/// Caps event counts at the histogram's supported `u32` range.
///
/// For example, `bounded_event_count(42)` returns `42`. On 32- and 64-bit targets,
/// `bounded_event_count(usize::MAX)` returns `u32::MAX`: an exactly representable
/// maximum is retained, and a larger count is capped.
fn bounded_event_count(event_count: usize) -> u32 { u32::try_from(event_count).unwrap_or(u32::MAX) }

#[cfg(test)]
mod tests {
    //! Unit tests for replay observability helpers.

    use super::*;

    #[rstest::rstest]
    #[case(StreamDeliveryMode::Eager, "eager")]
    #[case(StreamDeliveryMode::Streamed, "streamed")]
    #[case(StreamDeliveryMode::RawFramed, "raw_framed")]
    fn delivery_mode_labels_are_bounded(
        #[case] delivery: StreamDeliveryMode,
        #[case] expected: &str,
    ) {
        assert_eq!(
            delivery.as_str(),
            expected,
            "each delivery mode must keep its bounded metric label",
        );
    }

    #[rstest::rstest]
    fn event_count_uses_bounded_u32_histogram_value() {
        assert_eq!(
            bounded_event_count(42),
            42,
            "an in-range event count passes through unchanged",
        );
        assert_eq!(
            bounded_event_count(usize::MAX),
            u32::MAX,
            "an oversized event count saturates rather than wrapping",
        );
    }
}
