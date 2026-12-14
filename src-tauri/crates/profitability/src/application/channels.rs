//! The use cases of the channels: create a channel by its name, change its name or any of its
//! settings, delete one that sells nothing (CPT-16.20), and read the channels in the order they
//! were created. Its deletion, and the undo of its creation (CPT-16.8), keep its `position`, and
//! the undo of either brings it back there. Each write is journaled as `channel` with its fields
//! `name`, `defaultVatRate`, in percent, `flatAmountPerPiece`, in euros excluding tax, and
//! `targetMarginRate`, in percent, the three numbers in the exact wire form of a ratio, `null`
//! when the setting is not typed.

use comptoir_journal::{
    Actor, Entries, FieldChange, Journaled, Outcome, UndoOutcome, ValuesBefore, WriteFailure,
    WriteUnit, journaled_ratio, undo_refused,
};
use comptoir_kernel::{Amount, IdGenerator, Refusal, said_selling};
use serde_json::{Value, json};

use super::channel_ports::{
    ChannelAddition, ChannelReading, ChannelRemoval, ChannelReplacement, ChannelRepository,
};
use super::sale_ports::{ProductsToSell, SaleRepository};
use super::sales::in_the_order_of_products;
use crate::domain::channel::{
    CHANNEL_NAME_ALREADY_USED_MESSAGE, Channel, ChannelChange, ChannelDescription, ChannelField,
    ChannelId, ChannelOutcome, unknown_channel_message,
};
use crate::domain::sale::ProductToSell;

/// The kind of object a channel is in the change journal.
pub const CHANNEL_OBJECT_KIND: &str = "channel";

fn field_name(field: ChannelField) -> &'static str {
    match field {
        ChannelField::Name => "name",
        ChannelField::DefaultVatRate => "defaultVatRate",
        ChannelField::FlatAmountPerPiece => "flatAmountPerPiece",
        ChannelField::TargetMarginRate => "targetMarginRate",
    }
}

/// The value of a field of a channel as the change journal keeps it: its name as it is written,
/// its rates in percent and its flat amount in euros, each in the exact wire form of a ratio, or
/// `null` when it is not typed.
fn field_value(channel: &Channel, field: ChannelField) -> Value {
    match field {
        ChannelField::Name => json!(channel.name().value()),
        ChannelField::DefaultVatRate => journaled_ratio(channel.default_vat_rate()),
        ChannelField::FlatAmountPerPiece => {
            journaled_ratio(channel.flat_amount_per_piece().map(Amount::euros))
        }
        ChannelField::TargetMarginRate => journaled_ratio(channel.target_margin_rate()),
    }
}

const JOURNALED_CHANNEL: Journaled<Channel, ChannelField> = Journaled {
    object_kind: CHANNEL_OBJECT_KIND,
    name_of: field_name,
    value_of: field_value,
};

type Written<T> = Result<T, Refusal<ChannelOutcome>>;

fn unknown_channel(id: ChannelId) -> Refusal<ChannelOutcome> {
    Refusal {
        outcome: ChannelOutcome::UnknownChannel,
        message: unknown_channel_message(id),
    }
}

fn name_already_used() -> Refusal<ChannelOutcome> {
    Refusal {
        outcome: ChannelOutcome::NameAlreadyUsed,
        message: CHANNEL_NAME_ALREADY_USED_MESSAGE.to_string(),
    }
}

/// What creating a channel goes through: the write unit, and what gives its identifier.
pub struct ChannelWithIdsPorts<'a, U> {
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
}

/// What changing a channel goes through: the write unit.
pub struct ChannelPorts<'a, U> {
    pub writes: &'a U,
}

/// The channel a person creates by its name, and who creates it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateChannelRequest {
    pub name: String,
    pub actor: Actor,
}

/// Creates a channel by its name, its settings typed afterwards, after every channel there is,
/// and records its creation in the change journal with the value of every field, both as one unit.
/// A name of one line, which no other channel has whatever its accents and the case of its
/// letters: anything else is refused on the name, and nothing is written. Gives the channel
/// created.
pub async fn create_channel<U>(
    ports: ChannelWithIdsPorts<'_, U>,
    request: CreateChannelRequest,
) -> Result<Written<Channel>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChannelRepository<Error = U::Error>,
{
    let CreateChannelRequest { name, actor } = request;
    let channel = match Channel::named(ports.ids.new_id().into(), &name) {
        Ok(channel) => channel,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        Ok(match stores.add_channel(&channel).await? {
            ChannelAddition::Added => {
                let id = channel.id().to_string();
                entries.record(JOURNALED_CHANNEL.created(id, &ChannelField::ALL, &channel));
                Outcome::Commit(Ok(channel.clone()))
            }
            ChannelAddition::NameAlreadyUsed => Outcome::Undo(Err(name_already_used())),
        })
    };
    ports.writes.run(&actor, work).await
}

/// What a person changes of a channel, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeChannelRequest {
    pub id: ChannelId,
    pub change: ChannelChange,
    pub actor: Actor,
}

/// Changes the name or any setting of a channel, and records in the change journal the fields
/// whose value differs, each with its value before and after, both as one unit. A field not given
/// keeps the value it had; a setting given as none is emptied. A change that changes nothing keeps
/// nothing and records nothing; a change of the case of the letters of the name alone is a change.
/// A name that is not one, or that another channel has whatever its accents and the case of its
/// letters, a default VAT rate or a target margin rate below 0 % or of 100 % or more, and a flat
/// amount per piece below zero are refused on their field, and nothing is written. The default VAT
/// rate is neither required nor refused for a venue not subject to VAT (Q-1103): it is kept, and
/// not used (`Channel::default_vat_rate_at`). Gives the channel after.
pub async fn change_channel<U>(
    ports: ChannelPorts<'_, U>,
    request: ChangeChannelRequest,
) -> Result<Written<Channel>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChannelRepository<Error = U::Error>,
{
    let ChangeChannelRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, id, change.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Changes the name or any setting of a channel and records the fields that differ, as
/// `change_channel` does, through the stores of a unit.
pub(super) async fn change_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    id: ChannelId,
    change: ChannelChange,
) -> Result<Outcome<Written<Channel>>, S::Error>
where
    S: ChannelRepository,
{
    let Some(before) = stores.find_channel_for_change(id).await? else {
        return Ok(Outcome::Undo(Err(unknown_channel(id))));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if changing.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(changing.channel)));
    }
    match stores.replace_channel(&changing.channel).await? {
        ChannelReplacement::Replaced => {}
        ChannelReplacement::NameAlreadyUsed => {
            return Ok(Outcome::Undo(Err(name_already_used())));
        }
        ChannelReplacement::UnknownChannel => {
            return Ok(Outcome::Undo(Err(unknown_channel(id))));
        }
    }
    let (fields, after) = (&changing.changed_fields, &changing.channel);
    entries.record(JOURNALED_CHANNEL.changed(id.to_string(), fields, &before, after));
    Ok(Outcome::Commit(Ok(changing.channel)))
}

/// Removes a channel and records its deletion with the value every field had and its position,
/// through the stores of a unit: its deletion (CPT-16.20) and the undo of its creation (CPT-16.8).
/// Gives what the stores answered, the entry recorded only once removed.
pub(super) async fn remove_with_its_entry<S: ChannelRepository>(
    stores: &mut S,
    entries: &mut Entries,
    id: ChannelId,
) -> Result<ChannelRemoval, S::Error> {
    let Some(before) = stores.find_channel_for_change(id).await? else {
        return Ok(ChannelRemoval::UnknownChannel);
    };
    let removal = stores.remove_channel(id).await?;
    if let ChannelRemoval::Removed { position } = removal {
        let mut deleted = JOURNALED_CHANNEL.deleted(id.to_string(), &ChannelField::ALL, &before);
        deleted
            .fields
            .push(FieldChange::deleted(POSITION_FIELD, json!(position)));
        entries.record(deleted);
    }
    Ok(removal)
}

/// Why deleting a channel is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteChannelOutcome {
    /// `channel_sells`: these products have a price on the channel, named each once, in the order
    /// of their names in French.
    ChannelSells { products: Vec<ProductToSell> },
    /// `unknown_channel`: no channel has the identifier.
    UnknownChannel,
}

/// What deleting a channel goes through: the write unit, and the products it sells, read through
/// its stores to name them.
pub struct DeleteChannelPorts<'a, U, P> {
    pub writes: &'a U,
    pub products: &'a P,
}

/// The channel a person deletes, and who deletes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteChannelRequest {
    pub id: ChannelId,
    pub actor: Actor,
}

type Deletion = Result<(), Refusal<DeleteChannelOutcome>>;

/// Deletes a channel that sells nothing, and records its deletion in the change journal with the
/// value every field had and its position, both as one unit (CPT-16.20). A channel a product has a
/// price on is refused as `channel_sells`, the refusal naming the products, read inside the unit,
/// and nothing is written: its sales are taken off it first. Its undo
/// (`undo_profitability_deletion`) brings it back under its identifier at its position.
pub async fn delete_channel<U, P>(
    ports: DeleteChannelPorts<'_, U, P>,
    request: DeleteChannelRequest,
) -> Result<Deletion, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChannelRepository<Error = U::Error> + SaleRepository<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let DeleteChannelRequest { id, actor } = request;
    let products = ports.products;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let unknown = || Refusal {
            outcome: DeleteChannelOutcome::UnknownChannel,
            message: unknown_channel_message(id),
        };
        Ok(match remove_with_its_entry(stores, entries, id).await? {
            ChannelRemoval::Removed { .. } => Outcome::Commit(Ok(())),
            ChannelRemoval::UnknownChannel => Outcome::Undo(Err(unknown())),
            ChannelRemoval::SellsAProduct => {
                let Some(channel) = stores.find_channel_for_change(id).await? else {
                    return Ok(Outcome::Undo(Err(unknown())));
                };
                let mut sold = Vec::new();
                for product in stores.products_sold_on_for_change(id).await? {
                    // A product sold is never deleted: only a store kept corrupted lacks one.
                    if let Some(found) = products.find_product_to_sell(stores, product).await? {
                        sold.push(found);
                    }
                }
                Outcome::Undo(Err(channel_sells(&channel, sold)))
            }
        })
    };
    ports.writes.run(&actor, work).await
}

/// The refusal of a channel that sells: the products in the order its products are listed in, each
/// said by its kind and its name.
fn channel_sells(
    channel: &Channel,
    mut products: Vec<ProductToSell>,
) -> Refusal<DeleteChannelOutcome> {
    products.sort_by(in_the_order_of_products);
    let said: Vec<String> = products
        .iter()
        .map(|product| {
            format!(
                "the {} \"{}\"",
                product.product().kind_word(),
                product.name()
            )
        })
        .collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let refused = format!(
        "the channel \"{}\" cannot be deleted",
        channel.name().value()
    );
    Refusal {
        message: said_selling(&refused, &said),
        outcome: DeleteChannelOutcome::ChannelSells { products },
    }
}

/// The field of the deletion of a channel that keeps its position, the number that orders the
/// channels, so that its undo brings it back before every channel whose position is greater.
const POSITION_FIELD: &str = "position";

/// Brings back a channel removed, under its identifier, with the value every field had and at its
/// place, and records its creation, through the stores of a unit: the undo of the undo of its
/// creation (CPT-16.8). Refused as `name_taken` when another channel has its name since; a
/// deletion that does not hold what a channel is, as `unreadable`.
pub(super) async fn restore_with_its_entry<S: ChannelRepository>(
    stores: &mut S,
    entries: &mut Entries,
    before: ValuesBefore<'_>,
) -> Result<Result<(), Refusal<UndoOutcome>>, S::Error> {
    let read = || -> Result<(Channel, Option<i64>), Refusal<UndoOutcome>> {
        let description = ChannelDescription {
            id: before.id()?.into(),
            name: before.text("name")?.to_string(),
            default_vat_rate: before.optional_ratio("defaultVatRate")?,
            flat_amount_per_piece: before
                .optional_ratio("flatAmountPerPiece")?
                .map(Amount::of_euros),
            target_margin_rate: before.optional_ratio("targetMarginRate")?,
        };
        let channel = Channel::define(description)
            .map_err(|refusal| undo_refused(UndoOutcome::Unreadable, refusal.message))?;
        // A deletion journaled without it comes back after every channel.
        let position = if before.holds(POSITION_FIELD) {
            Some(before.integer(POSITION_FIELD)?)
        } else {
            None
        };
        Ok((channel, position))
    };
    let (channel, position) = match read() {
        Ok(read) => read,
        Err(refusal) => return Ok(Err(refusal)),
    };
    Ok(match stores.restore_channel(&channel, position).await? {
        ChannelAddition::Added => {
            let id = channel.id().to_string();
            entries.record(JOURNALED_CHANNEL.created(id, &ChannelField::ALL, &channel));
            Ok(())
        }
        ChannelAddition::NameAlreadyUsed => Err(undo_refused(
            UndoOutcome::NameTaken,
            "another channel has its name since",
        )),
    })
}

/// Every channel, in the order they were created, whatever their names.
pub async fn read_channels<R: ChannelReading>(channels: &R) -> Result<Vec<Channel>, R::Error> {
    channels.list_channels().await
}
