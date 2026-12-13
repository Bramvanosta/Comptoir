use std::future::Future;

use crate::domain::channel::{Channel, ChannelId};

/// What adding a channel gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelAddition {
    Added,
    /// `name_already_used`: a channel has its name already, whatever its accents and the case of
    /// its letters.
    NameAlreadyUsed,
}

/// What replacing a channel gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelReplacement {
    Replaced,
    /// `name_already_used`: another channel has the name already, whatever its accents and the
    /// case of its letters.
    NameAlreadyUsed,
    /// No channel has the identifier.
    UnknownChannel,
}

/// What removing a channel gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelRemoval {
    /// Removed from its position, the number that orders the channels, kept by the stores.
    Removed { position: i64 },
    /// A product has a price on the channel: the channel is kept.
    SellsAProduct,
    /// No channel has the identifier.
    UnknownChannel,
}

/// The channels as a use case reads them outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_profitability::{Channel, ChannelReading};
/// async fn adds(channels: &impl ChannelReading, channel: &Channel) {
///     let _ = channels.add_channel(channel).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_profitability::{Channel, ChannelReading};
/// async fn replaces(channels: &impl ChannelReading, channel: &Channel) {
///     let _ = channels.replace_channel(channel).await;
/// }
/// ```
pub trait ChannelReading {
    type Error;

    /// Every channel, in the order they were created: the first created first, whatever their
    /// names and their identifiers.
    fn list_channels(&self) -> impl Future<Output = Result<Vec<Channel>, Self::Error>>;
}

/// The channels as a use case writes them, a port of the stores of a write unit, where a write is
/// kept with its entry in the change journal. Its methods name the channel, so that one type of
/// stores implements the ports of every object. No person deletes a channel yet (Q-1105,
/// CPT-16.20): a channel is removed only by the undo of its creation (CPT-16.8).
pub trait ChannelRepository {
    type Error;

    /// The channel as it is now, kept from any other change until the unit ends. Every write of a
    /// channel reads the value before through it, so that it journals the true value before.
    fn find_channel_for_change(
        &mut self,
        id: ChannelId,
    ) -> impl Future<Output = Result<Option<Channel>, Self::Error>>;

    /// Keeps the channel after every one kept, unless one has its name already, whatever its
    /// accents and the case of its letters (`Channel::folded_name`): the stores hold that a name
    /// belongs to one channel, and answer it as a value. An identifier another channel has already
    /// is a fault, an error of the stores.
    fn add_channel(
        &mut self,
        channel: &Channel,
    ) -> impl Future<Output = Result<ChannelAddition, Self::Error>>;

    /// Keeps the name and the settings of the channel in the place of those of the one that has
    /// its identifier, in its place among the channels, unless another has the name already, and
    /// says so when none has the identifier, so that nothing is journaled for a change that did
    /// not happen.
    fn replace_channel(
        &mut self,
        channel: &Channel,
    ) -> impl Future<Output = Result<ChannelReplacement, Self::Error>>;

    /// Removes the channel, unless a product has a price on it, and says so when none has the
    /// identifier; the others keep their positions. Gives the position it had.
    fn remove_channel(
        &mut self,
        id: ChannelId,
    ) -> impl Future<Output = Result<ChannelRemoval, Self::Error>>;

    /// Keeps a channel removed back at the position it had, before every channel whose position
    /// is greater, one that has its position since and those after it moving one position on;
    /// after every channel when its position is not known. Unless one has its name already,
    /// whatever its accents and the case of its letters, answered as a value. An identifier
    /// another channel has already is a fault, an error of the stores.
    fn restore_channel(
        &mut self,
        channel: &Channel,
        position: Option<i64>,
    ) -> impl Future<Output = Result<ChannelAddition, Self::Error>>;
}
