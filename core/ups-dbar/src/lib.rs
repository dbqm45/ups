//! DBAR: signals, per-barrier alarm state machine and resulting actions.

#![forbid(unsafe_code)]

mod signal;

pub use signal::{Barrier, Signal, SignalId, SignalSink, SignalSource};
