use std::sync::Mutex;
use std::time::Duration;

use ups_ports::{Clock, Timestamp};

/// Clock driven by the test (spec §2.4 rule 3): time moves only when the test says so.
///
/// Wall-clock time can be set backwards to simulate SIG-A-09; uptime only moves forward.
/// Used to fast-forward through DBAR expiry rules (TA-24) and the 7-day heartbeat silence (TA-42).
#[derive(Debug)]
pub struct ManualClock {
    state: Mutex<(Timestamp, Duration)>,
}

impl ManualClock {
    /// A clock showing `now`, with uptime zero.
    pub fn new(now: Timestamp) -> Self {
        Self {
            state: Mutex::new((now, Duration::ZERO)),
        }
    }

    /// Moves both wall-clock time and uptime forward.
    pub fn advance(&self, by: Duration) {
        let mut state = self.lock();
        state.0 = state.0.saturating_add(by);
        state.1 = state.1.saturating_add(by);
    }

    /// Sets wall-clock time to any value, also an earlier one; uptime is unchanged.
    pub fn set_wall_clock(&self, now: Timestamp) {
        self.lock().0 = now;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, (Timestamp, Duration)> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Timestamp {
        self.lock().0
    }

    fn uptime(&self) -> Duration {
        self.lock().1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_and_jumps_back_without_touching_uptime() {
        let clock = ManualClock::new(Timestamp::from_unix_millis(1_000_000));
        clock.advance(Duration::from_secs(24 * 3600));
        assert_eq!(clock.now().unix_millis(), 1_000_000 + 86_400_000);
        assert_eq!(clock.uptime(), Duration::from_secs(86_400));

        clock.set_wall_clock(Timestamp::from_unix_millis(0));
        assert_eq!(clock.now().unix_millis(), 0);
        assert_eq!(clock.uptime(), Duration::from_secs(86_400));
    }
}
