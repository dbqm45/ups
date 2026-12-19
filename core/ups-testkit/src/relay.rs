use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use ups_ports::{ChannelId, PortError, PortResult, RelayPort};

/// One operation seen by [`MemoryRelay`], for tests that check relay traffic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayEvent {
    /// A message was posted to a channel and got sequence number `seq`.
    Post {
        /// Channel the message went to.
        channel: ChannelId,
        /// Sequence number assigned by the relay, starting at 1.
        seq: u64,
        /// The opaque message.
        message: Vec<u8>,
    },
    /// A channel was read from `after_seq` on.
    Fetch {
        /// Channel that was read.
        channel: ChannelId,
        /// The `after_seq` argument.
        after_seq: u64,
    },
}

/// Alarm relay kept in memory, with the semantics of the test `alarm-relay` service: each
/// channel numbers its messages from 1 and `fetch(after_seq)` returns those with a greater
/// number. It can be switched offline to simulate a missing network (a heartbeat that cannot
/// leave the device).
#[derive(Debug, Default)]
pub struct MemoryRelay {
    channels: Mutex<BTreeMap<[u8; 16], Vec<Vec<u8>>>>,
    events: Mutex<Vec<RelayEvent>>,
    offline: AtomicBool,
}

impl MemoryRelay {
    /// A relay with no channels.
    pub fn new() -> Self {
        Self::default()
    }

    /// While offline, every call fails with [`PortError::Network`] and changes nothing.
    pub fn set_offline(&self, offline: bool) {
        self.offline.store(offline, Ordering::SeqCst);
    }

    /// Messages stored in a channel, in sequence order.
    pub fn messages(&self, channel: &ChannelId) -> Vec<Vec<u8>> {
        lock(&self.channels)
            .get(&channel.0)
            .cloned()
            .unwrap_or_default()
    }

    /// Every successful operation so far, in order.
    pub fn events(&self) -> Vec<RelayEvent> {
        lock(&self.events).clone()
    }

    fn check_online(&self) -> PortResult<()> {
        if self.offline.load(Ordering::SeqCst) {
            Err(PortError::Network("relay offline".into()))
        } else {
            Ok(())
        }
    }
}

impl RelayPort for MemoryRelay {
    async fn post(&self, channel: &ChannelId, message: Vec<u8>) -> PortResult<()> {
        self.check_online()?;
        let mut channels = lock(&self.channels);
        let stored = channels.entry(channel.0).or_default();
        stored.push(message.clone());
        let seq = stored.len() as u64;
        lock(&self.events).push(RelayEvent::Post {
            channel: channel.clone(),
            seq,
            message,
        });
        Ok(())
    }

    async fn fetch(&self, channel: &ChannelId, after_seq: u64) -> PortResult<Vec<Vec<u8>>> {
        self.check_online()?;
        let skip = usize::try_from(after_seq).unwrap_or(usize::MAX);
        let found = lock(&self.channels)
            .get(&channel.0)
            .map(|m| m.iter().skip(skip).cloned().collect())
            .unwrap_or_default();
        lock(&self.events).push(RelayEvent::Fetch {
            channel: channel.clone(),
            after_seq,
        });
        Ok(found)
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_on;

    const A: ChannelId = ChannelId([1; 16]);
    const B: ChannelId = ChannelId([2; 16]);

    #[test]
    fn fetch_returns_messages_after_seq_per_channel() {
        let relay = MemoryRelay::new();
        for m in [b"m1", b"m2", b"m3"] {
            block_on(relay.post(&A, m.to_vec())).unwrap();
        }
        block_on(relay.post(&B, b"other".to_vec())).unwrap();

        assert_eq!(block_on(relay.fetch(&A, 0)).unwrap().len(), 3);
        assert_eq!(block_on(relay.fetch(&A, 2)).unwrap(), vec![b"m3".to_vec()]);
        assert!(block_on(relay.fetch(&A, 7)).unwrap().is_empty());
        assert_eq!(relay.messages(&B), vec![b"other".to_vec()]);
        assert!(
            block_on(relay.fetch(&ChannelId([9; 16]), 0))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn offline_relay_fails_and_stores_nothing() {
        let relay = MemoryRelay::new();
        relay.set_offline(true);
        assert!(matches!(
            block_on(relay.post(&A, b"hb".to_vec())),
            Err(PortError::Network(_))
        ));
        assert!(block_on(relay.fetch(&A, 0)).is_err());
        relay.set_offline(false);
        assert!(relay.messages(&A).is_empty());
        assert!(relay.events().is_empty());
    }

    #[test]
    fn events_record_sequence_numbers() {
        let relay = MemoryRelay::new();
        block_on(relay.post(&A, b"x".to_vec())).unwrap();
        block_on(relay.post(&A, b"y".to_vec())).unwrap();
        block_on(relay.fetch(&A, 1)).unwrap();
        assert_eq!(
            relay.events(),
            vec![
                RelayEvent::Post {
                    channel: A,
                    seq: 1,
                    message: b"x".to_vec()
                },
                RelayEvent::Post {
                    channel: A,
                    seq: 2,
                    message: b"y".to_vec()
                },
                RelayEvent::Fetch {
                    channel: A,
                    after_seq: 1
                },
            ]
        );
    }
}
