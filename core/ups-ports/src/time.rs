use std::time::Duration;

/// Wall-clock time as milliseconds since the Unix epoch, UTC.
///
/// The core never reads the system clock itself; time comes from [`Clock`] or as an argument,
/// so that policy and DBAR rules stay deterministic (spec §2.4 rule 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp {
    unix_millis: i64,
}

impl Timestamp {
    /// Creates a timestamp from milliseconds since the Unix epoch.
    pub const fn from_unix_millis(unix_millis: i64) -> Self {
        Self { unix_millis }
    }

    /// Milliseconds since the Unix epoch.
    pub const fn unix_millis(self) -> i64 {
        self.unix_millis
    }

    /// This timestamp moved forward by `duration`, saturating at the maximum.
    pub fn saturating_add(self, duration: Duration) -> Self {
        let millis = i64::try_from(duration.as_millis()).unwrap_or(i64::MAX);
        Self::from_unix_millis(self.unix_millis.saturating_add(millis))
    }

    /// Time elapsed from `earlier` to `self`, or `None` if `earlier` is later (clock moved back).
    pub fn duration_since(self, earlier: Self) -> Option<Duration> {
        let diff = self.unix_millis.checked_sub(earlier.unix_millis)?;
        u64::try_from(diff).ok().map(Duration::from_millis)
    }
}

/// Clock port (spec §7.3, `Clock`).
pub trait Clock: Send + Sync {
    /// Current wall-clock time. May jump backwards (SIG-A-09 detects that).
    fn now(&self) -> Timestamp;

    /// Monotonic time since an arbitrary origin (device boot); never decreases.
    fn uptime(&self) -> Duration;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_since_detects_clock_moving_back() {
        let t = Timestamp::from_unix_millis(10_000);
        assert_eq!(
            t.duration_since(Timestamp::from_unix_millis(4_000)),
            Some(Duration::from_secs(6))
        );
        assert_eq!(t.duration_since(Timestamp::from_unix_millis(10_001)), None);
    }

    #[test]
    fn saturating_add_does_not_overflow() {
        let t = Timestamp::from_unix_millis(i64::MAX - 1);
        assert_eq!(
            t.saturating_add(Duration::from_secs(1)).unix_millis(),
            i64::MAX
        );
    }
}
