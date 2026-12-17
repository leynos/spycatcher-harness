//! Shared test-only metrics recorder for replay stream bodies.
//!
//! The replay adapter records delivery metrics through the `metrics` facade.
//! Tests install this recorder with `metrics::set_default_local_recorder` and
//! then assert on the counters it captured, so a delivery label or event-count
//! change is observable without an exporter.

use std::sync::{Arc, Mutex};

use metrics::{
    Counter,
    CounterFn,
    Gauge,
    Histogram,
    Key,
    KeyName,
    Metadata,
    Recorder,
    SharedString,
    Unit,
};

/// Records the counters a replay body emits so tests can inspect them.
#[derive(Default)]
pub(crate) struct StreamMetricRecorder {
    /// Every counter increment captured in emission order.
    counters: Arc<Mutex<Vec<(Key, u64)>>>,
    /// Every histogram observation captured in emission order.
    histograms: Arc<Mutex<Vec<(Key, f64)>>>,
}

impl StreamMetricRecorder {
    /// Reports whether any increment carries the supplied label.
    ///
    /// For example, a `delivery="streamed"` increment makes
    /// `has_counter_with_label(name, "delivery", "streamed")` return `true`.
    pub(crate) fn has_counter_with_label(
        &self,
        metric_name: &str,
        label_key: &str,
        label_value: &str,
    ) -> bool {
        self.increment_summary(metric_name, &[(label_key, label_value)])
            .0
            > 0
    }

    /// Counts matching increments and sums their values under all requested labels.
    /// For example, two increments of one return `(2, 2)`; one increment of two
    /// returns `(1, 2)`, so either accounting error fails an expected `(1, 1)`.
    pub(crate) fn increment_summary(
        &self,
        metric_name: &str,
        expected_labels: &[(&str, &str)],
    ) -> (usize, u64) {
        let counters = match self.counters.lock() {
            Ok(counters) => counters,
            Err(poisoned) => poisoned.into_inner(),
        };
        counters
            .iter()
            .filter(|(key, _)| {
                key.name() == metric_name
                    && expected_labels.iter().all(|(name, value)| {
                        key.labels()
                            .any(|label| label.key() == *name && label.value() == *value)
                    })
            })
            .fold((0, 0), |(count, total), (_, value)| {
                (count + 1, total + *value)
            })
    }
}

impl Recorder for StreamMetricRecorder {
    fn describe_counter(&self, _key: KeyName, _unit: Option<Unit>, _description: SharedString) {}

    fn describe_gauge(&self, _key: KeyName, _unit: Option<Unit>, _description: SharedString) {}

    fn describe_histogram(&self, _key: KeyName, _unit: Option<Unit>, _description: SharedString) {}

    fn register_counter(&self, key: &Key, _metadata: &Metadata<'_>) -> Counter {
        Counter::from_arc(Arc::new(StreamMetricCounter {
            key: key.clone(),
            counters: Arc::clone(&self.counters),
        }))
    }

    fn register_gauge(&self, _key: &Key, _metadata: &Metadata<'_>) -> Gauge { Gauge::noop() }

    fn register_histogram(&self, key: &Key, _metadata: &Metadata<'_>) -> Histogram {
        Histogram::from_arc(Arc::new(StreamMetricHistogram {
            key: key.clone(),
            histograms: Arc::clone(&self.histograms),
        }))
    }
}

impl StreamMetricRecorder {
    /// Returns the recorded values for `metric_name`, in observation order.
    ///
    /// For example, one `spycatcher.replay.stream.events` observation of 3
    /// yields `[3.0]`; an empty result means the histogram never fired.
    pub(crate) fn histogram_values(&self, metric_name: &str) -> Vec<f64> {
        let histograms = match self.histograms.lock() {
            Ok(histograms) => histograms,
            Err(poisoned) => poisoned.into_inner(),
        };
        histograms
            .iter()
            .filter(|(key, _)| key.name() == metric_name)
            .map(|(_, value)| *value)
            .collect()
    }
}

/// Histogram handle that appends each observation to the shared record.
struct StreamMetricHistogram {
    /// Key identifying the metric and its labels.
    key: Key,
    /// Shared append-only record of observations.
    histograms: Arc<Mutex<Vec<(Key, f64)>>>,
}

impl metrics::HistogramFn for StreamMetricHistogram {
    fn record(&self, value: f64) {
        match self.histograms.lock() {
            Ok(mut histograms) => histograms.push((self.key.clone(), value)),
            Err(poisoned) => poisoned.into_inner().push((self.key.clone(), value)),
        }
    }
}

/// Counter handle that appends each increment to the shared record.
struct StreamMetricCounter {
    /// Key identifying the metric and its labels.
    key: Key,
    /// Shared append-only record of increments.
    counters: Arc<Mutex<Vec<(Key, u64)>>>,
}

impl CounterFn for StreamMetricCounter {
    fn increment(&self, value: u64) {
        match self.counters.lock() {
            Ok(mut counters) => counters.push((self.key.clone(), value)),
            Err(poisoned) => poisoned.into_inner().push((self.key.clone(), value)),
        }
    }

    fn absolute(&self, _value: u64) {}
}
