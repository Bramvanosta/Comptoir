use std::cmp::Ordering;
use std::fmt;

use comptoir_kernel::{compare_texts, in_french_order};
use uuid::Uuid;

/// The identifier of a channel of the venue, as Profitability gives it: Purchasing knows a
/// channel an article is sold on by it, and the app crate converts the one of Profitability into
/// it where it composes the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChannelId(Uuid);

impl From<Uuid> for ChannelId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<ChannelId> for Uuid {
    fn from(id: ChannelId) -> Self {
        id.0
    }
}

impl fmt::Display for ChannelId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The identifier of a packaging of a product on a channel, as Profitability gives it: Purchasing
/// knows a quantity per piece a change of the dose of an article rewrites by it, and the app crate
/// converts the one of Profitability into it where it composes the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PackagingId(Uuid);

impl From<Uuid> for PackagingId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<PackagingId> for Uuid {
    fn from(id: PackagingId) -> Self {
        id.0
    }
}

impl fmt::Display for PackagingId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// A channel an article is sold on, by its identifier, so that a screen names it its own way, and
/// by its name, which a message says. Profitability answers it through the port of the sales.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NamedChannel {
    pub id: ChannelId,
    pub name: String,
}

/// The channels each once, in the order of their names in French, then of their identifiers as
/// they are written, so that a refusal names them as a deletion names what uses an article
/// (Q-804).
pub fn channels_in_the_order_of_their_names(mut channels: Vec<NamedChannel>) -> Vec<NamedChannel> {
    channels.sort_by(|first, second| {
        Ordering::from(in_french_order(&first.name, &second.name))
            .then_with(|| compare_texts(&first.id.to_string(), &second.id.to_string()).into())
    });
    channels.dedup_by(|first, second| first.id == second.id);
    channels
}

/// The channels as a refusal names them: `the channel "Marché"`.
pub(crate) fn said_channels(channels: &[NamedChannel]) -> Vec<String> {
    channels
        .iter()
        .map(|channel| format!("the channel \"{}\"", channel.name))
        .collect()
}
