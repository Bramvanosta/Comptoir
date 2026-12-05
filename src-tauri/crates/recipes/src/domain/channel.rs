use std::cmp::Ordering;

use comptoir_kernel::{compare_texts, in_french_order};

identifier!(
    /// The identifier of a channel of the venue, as Profitability gives it: Recipes knows a
    /// channel a recipe is sold on by it.
    ChannelId
);

/// A channel a recipe is sold on, by its identifier, so that a screen names it its own way, and
/// by its name, which a message says. Profitability answers it through the port of the sales.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NamedChannel {
    pub id: ChannelId,
    pub name: String,
}

/// The channels each once, in the order of their names in French, then of their identifiers as
/// they are written, so that a refusal names them as a deletion names what uses an object (Q-804).
pub fn in_the_order_of_their_names(mut channels: Vec<NamedChannel>) -> Vec<NamedChannel> {
    channels.sort_by(|first, second| {
        Ordering::from(in_french_order(&first.name, &second.name))
            .then_with(|| compare_texts(&first.id.to_string(), &second.id.to_string()).into())
    });
    channels.dedup_by(|first, second| first.id == second.id);
    channels
}

/// The channels as a refusal names them: `the channel "Marché"`.
pub fn said_channels(channels: &[NamedChannel]) -> Vec<String> {
    channels
        .iter()
        .map(|channel| format!("the channel \"{}\"", channel.name))
        .collect()
}
