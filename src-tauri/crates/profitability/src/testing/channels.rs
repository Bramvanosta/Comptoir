//! The builder of a channel and the store of the channels and their sales in memory, written
//! through the in-memory write unit of the journal.

use comptoir_journal::testing::{InMemoryFailure, InMemoryWriteUnit};
use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

use crate::{
    Channel, ChannelAddition, ChannelDescription, ChannelId, ChannelReading, ChannelRemoval,
    ChannelReplacement, ChannelRepository, Sale,
};

/// The identifier of an example channel: `0x…0c00` plus `number`.
pub fn a_channel_id(number: u16) -> ChannelId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c00 + u128::from(number)).into()
}

/// An example channel, valid as it is: `Canal exemple`, without any setting, under the identifier
/// `a_channel_id(1)`. `a_channel().named("Marché").with_vat_rate(Ratio::of(11, 2)).build()` gives
/// it its own fields.
pub fn a_channel() -> ChannelBuilder {
    ChannelBuilder {
        description: ChannelDescription {
            id: a_channel_id(1),
            name: "Canal exemple".to_string(),
            default_vat_rate: None,
            flat_amount_per_piece: None,
            target_margin_rate: None,
        },
    }
}

pub struct ChannelBuilder {
    description: ChannelDescription,
}

impl ChannelBuilder {
    pub fn with_id(mut self, id: ChannelId) -> Self {
        self.description.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.description.name = name.to_string();
        self
    }

    /// The default VAT rate, in percent.
    pub fn with_vat_rate(mut self, rate: Ratio) -> Self {
        self.description.default_vat_rate = Some(rate);
        self
    }

    /// The flat amount per piece, excluding tax.
    pub fn with_flat_amount(mut self, amount: Amount) -> Self {
        self.description.flat_amount_per_piece = Some(amount);
        self
    }

    /// The target margin rate, in percent.
    pub fn aiming_at(mut self, rate: Ratio) -> Self {
        self.description.target_margin_rate = Some(rate);
        self
    }

    /// The channel, or a panic: a builder builds no channel the domain refuses.
    pub fn build(self) -> Channel {
        Channel::define(self.description).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The channels kept in memory, as the units committed them, in the order of their positions, each
/// the one after every channel kept when it is added, as on a database; a name belongs to one
/// channel, whatever its accents and the case of its letters. Beside them, the
/// sales of the products on the channels, each with its VAT rate and its packaging, in the order
/// they were made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryChannels {
    channels: Vec<Channel>,
    /// The position of each channel, in the order of `channels`, increasing.
    positions: Vec<i64>,
    pub(super) sales: Vec<Sale>,
}

impl InMemoryChannels {
    /// The store holding channels, as if units had added them in that order.
    pub fn holding(channels: &[Channel]) -> Self {
        Self {
            channels: channels.to_vec(),
            positions: (1..).take(channels.len()).collect(),
            sales: Vec::new(),
        }
    }

    /// The store with these sales too, after those it holds, as if units had made them in that
    /// order, with their rates and their packaging.
    pub fn selling(mut self, sales: &[Sale]) -> Self {
        self.sales.extend_from_slice(sales);
        self
    }

    fn position_of(&self, id: ChannelId) -> Option<usize> {
        self.channels.iter().position(|channel| channel.id() == id)
    }

    fn name_used_by_another(&self, channel: &Channel) -> bool {
        self.channels
            .iter()
            .any(|kept| kept.id() != channel.id() && kept.has_the_name_of(channel))
    }

    pub(super) fn every_channel(&self) -> Vec<Channel> {
        self.channels.clone()
    }
}

impl ChannelRepository for InMemoryChannels {
    type Error = InMemoryFailure;

    async fn find_channel_for_change(
        &mut self,
        id: ChannelId,
    ) -> Result<Option<Channel>, InMemoryFailure> {
        Ok(self
            .position_of(id)
            .map(|position| self.channels[position].clone()))
    }

    async fn add_channel(&mut self, channel: &Channel) -> Result<ChannelAddition, InMemoryFailure> {
        if self.position_of(channel.id()).is_some() {
            return Err(InMemoryFailure(format!(
                "a channel has the identifier {} already",
                channel.id()
            )));
        }
        if self.name_used_by_another(channel) {
            return Ok(ChannelAddition::NameAlreadyUsed);
        }
        let position = self.positions.last().map_or(1, |last| last + 1);
        self.channels.push(channel.clone());
        self.positions.push(position);
        Ok(ChannelAddition::Added)
    }

    async fn replace_channel(
        &mut self,
        channel: &Channel,
    ) -> Result<ChannelReplacement, InMemoryFailure> {
        let Some(position) = self.position_of(channel.id()) else {
            return Ok(ChannelReplacement::UnknownChannel);
        };
        if self.name_used_by_another(channel) {
            return Ok(ChannelReplacement::NameAlreadyUsed);
        }
        self.channels[position] = channel.clone();
        Ok(ChannelReplacement::Replaced)
    }

    async fn remove_channel(&mut self, id: ChannelId) -> Result<ChannelRemoval, InMemoryFailure> {
        let Some(position) = self.position_of(id) else {
            return Ok(ChannelRemoval::UnknownChannel);
        };
        if self.sales.iter().any(|sale| sale.channel_id() == id) {
            return Ok(ChannelRemoval::SellsAProduct);
        }
        self.channels.remove(position);
        let position = self.positions.remove(position);
        Ok(ChannelRemoval::Removed { position })
    }

    async fn restore_channel(
        &mut self,
        channel: &Channel,
        position: Option<i64>,
    ) -> Result<ChannelAddition, InMemoryFailure> {
        if self.position_of(channel.id()).is_some() {
            return Err(InMemoryFailure(format!(
                "a channel has the identifier {} already",
                channel.id()
            )));
        }
        if self.name_used_by_another(channel) {
            return Ok(ChannelAddition::NameAlreadyUsed);
        }
        let after_every_one = self.positions.last().map_or(1, |last| last + 1);
        let position = position.unwrap_or(after_every_one);
        let place = self.positions.partition_point(|kept| *kept < position);
        if self.positions.get(place) == Some(&position) {
            for kept in &mut self.positions[place..] {
                *kept += 1;
            }
        }
        self.channels.insert(place, channel.clone());
        self.positions.insert(place, position);
        Ok(ChannelAddition::Added)
    }
}

/// The channels as the units committed them, read outside any unit.
impl ChannelReading for InMemoryWriteUnit<InMemoryChannels> {
    type Error = InMemoryFailure;

    async fn list_channels(&self) -> Result<Vec<Channel>, InMemoryFailure> {
        Ok(self.stores().every_channel())
    }
}
