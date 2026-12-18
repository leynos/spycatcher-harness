//! Scoped tracing capture shared by unit tests.
//!
//! Some tests drive production entry points that emit warnings rather than
//! returning them. This recorder installs a thread-local subscriber that keeps
//! the emitted warning records as `target=... field=value` lines, so a test
//! can assert both the returned policy and that the policy reaches the log.
//!
//! A scoped subscriber is used rather than `tracing_test::traced_test`
//! because the consistency warnings carry the explicit target
//! `spycatcher.harness.replay`, and `traced_test` installs a per-crate
//! environment filter that such a target does not match. The emitters under
//! test are synchronous, so a thread-local default is enough.

use std::{
    fmt::Write as _,
    sync::{Arc, Mutex},
};

use tracing::{
    Event,
    Level,
    Metadata,
    Subscriber,
    field::{Field, Visit},
    span::{Attributes, Id, Record},
    subscriber::with_default,
};

/// Collects the warning records emitted on the current thread.
#[derive(Clone, Default)]
pub(crate) struct RecordedEvents(Arc<Mutex<Vec<String>>>);

impl RecordedEvents {
    /// Returns the captured lines, or an empty list if the lock was poisoned.
    pub(crate) fn lines(&self) -> Vec<String> {
        self.0.lock().map(|lines| lines.clone()).unwrap_or_default()
    }

    /// Reports whether any captured line contains `needle`.
    pub(crate) fn contains(&self, needle: &str) -> bool {
        self.lines().iter().any(|line| line.contains(needle))
    }

    /// Runs `emit` with this recorder installed as the thread's subscriber.
    pub(crate) fn capture<T>(&self, emit: impl FnOnce() -> T) -> T {
        with_default(self.clone(), emit)
    }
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
