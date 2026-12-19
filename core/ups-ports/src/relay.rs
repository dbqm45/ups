use std::future::Future;

use crate::PortResult;

/// Pseudonymous channel identifier in the alarm relay (spec §2.5, §8.5).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChannelId(pub [u8; 16]);

/// Alarm relay port (spec §7.3, `RelayPort`).
///
/// Messages are opaque to the platform: the core seals them (`SealedBox`, context `alarm`) and
/// signs them before posting.
pub trait RelayPort: Send + Sync {
    /// Posts one sealed message to a channel.
    fn post(
        &self,
        channel: &ChannelId,
        message: Vec<u8>,
    ) -> impl Future<Output = PortResult<()>> + Send;

    /// Fetches the messages of a channel with sequence number greater than `after_seq`.
    fn fetch(
        &self,
        channel: &ChannelId,
        after_seq: u64,
    ) -> impl Future<Output = PortResult<Vec<Vec<u8>>>> + Send;
}
