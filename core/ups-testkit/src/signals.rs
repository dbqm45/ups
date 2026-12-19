use std::sync::Mutex;

use ups_dbar::{Signal, SignalSink, SignalSource};

/// Signal source whose environment the test controls.
///
/// [`set_snapshot`](Self::set_snapshot) defines what a full read returns;
/// [`emit`](Self::emit) delivers a live event to every subscriber, as the platform would on a
/// screen capture or debugger attach.
#[derive(Default)]
pub struct InjectedSignalSource {
    snapshot: Mutex<Vec<Signal>>,
    sinks: Mutex<Vec<SignalSink>>,
}

impl InjectedSignalSource {
    /// A source with an empty (clean) environment and no subscribers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces what [`SignalSource::snapshot`] returns.
    pub fn set_snapshot(&self, signals: Vec<Signal>) {
        *lock(&self.snapshot) = signals;
    }

    /// Delivers a live signal to all subscribers.
    pub fn emit(&self, signal: Signal) {
        for sink in lock(&self.sinks).iter() {
            sink(signal.clone());
        }
    }
}

impl SignalSource for InjectedSignalSource {
    async fn snapshot(&self) -> Vec<Signal> {
        lock(&self.snapshot).clone()
    }

    fn subscribe(&self, sink: SignalSink) {
        lock(&self.sinks).push(sink);
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ups_dbar::SignalId;
    use ups_ports::Timestamp;

    use super::*;
    use crate::block_on;

    fn signal(id: SignalId) -> Signal {
        Signal {
            id,
            observed_at: Timestamp::from_unix_millis(0),
        }
    }

    #[test]
    fn snapshot_returns_the_injected_environment() {
        let source = InjectedSignalSource::new();
        assert!(block_on(source.snapshot()).is_empty());
        source.set_snapshot(vec![signal(SignalId::A04Jailbreak)]);
        assert_eq!(
            block_on(source.snapshot()),
            vec![signal(SignalId::A04Jailbreak)]
        );
    }

    #[test]
    fn emit_reaches_every_subscriber() {
        let source = InjectedSignalSource::new();
        let seen = Arc::new(Mutex::new(Vec::new()));
        for _ in 0..2 {
            let seen = Arc::clone(&seen);
            source.subscribe(Box::new(move |s| lock(&seen).push(s.id)));
        }
        source.emit(signal(SignalId::A06ScreenCapture));
        assert_eq!(
            *lock(&seen),
            vec![SignalId::A06ScreenCapture, SignalId::A06ScreenCapture]
        );
    }
}
