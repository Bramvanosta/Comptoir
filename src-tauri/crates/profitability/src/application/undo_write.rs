use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, Entries, Outcome, OwnedBy, UndoOutcome, UnitOfADeletion,
    ValuesBefore, WriteFailure, WriteId, WriteToUndoReading, WriteUnit, undo_refused,
    unless_it_wrote_nothing,
};
use comptoir_kernel::{Amount, Refusal};
use uuid::Uuid;

use super::appliance_ports::ApplianceRepository;
use super::appliances::{
    self, APPLIANCE_OBJECT_KIND, ApplianceFieldsGiven, rename_appliance_in_a_unit,
};
use super::channel_ports::{ChannelRemoval, ChannelRepository};
use super::channels::{self, CHANNEL_OBJECT_KIND};
use super::fixed_charge_ports::FixedChargeRepository;
use super::fixed_charges::{
    self, FIXED_CHARGE_AMOUNT_OBJECT_KIND, FIXED_CHARGE_OBJECT_KIND, period_of, restore_amount,
    restore_fixed_charge,
};
use super::kwh_price::KWH_PRICE_OBJECT_KIND;
use super::kwh_price_ports::KwhPriceRepository;
use super::packaging::{self, restore_packaging};
use super::sale_ports::{ProductsToSell, SaleRepository};
use super::sales::{self, SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, restore_sale};
use super::undo_deletion::Undoing;
use super::vat_rates;
use super::venue::{self, ChangeVenueOutcome, VENUE_OBJECT_KIND};
use super::venue_ports::VenueRepository;
use super::work_setting_ports::WorkSettingRepository;
use super::work_settings::{
    JournaledSetting, PRODUCTION_HOURS_OBJECT_KIND, SettingStores, TARGET_HOURLY_RATE_OBJECT_KIND,
    correct_with_its_entry, held_or_now, remove_with_its_entry, restore_dated,
};
use crate::domain::appliance::ApplianceOutcome;
use crate::domain::channel::{ChannelChange, ChannelOutcome};
use crate::domain::fixed_charge::{FixedChargeAmountId, FixedChargeOutcome};
use crate::domain::kwh_price::KwhPrice;
use crate::domain::sale::{PackagingId, Sale, SaleId, SaleOutcome};
use crate::domain::venue::VenueChange;
use crate::domain::work_settings::{
    ProductionHours, TargetHourlyRate, WorkSettingOutcome, WorkSettingValue,
};

/// Why the undo of a write of Profitability is refused: a refusal of the undo, or the refusal of
/// the deletion of what the write created, or of the change back of what it changed, by the rules
/// of Profitability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndoProfitabilityWriteOutcome {
    /// The undo is refused: `changed_since`, `not_undoable`, `nothing_to_undo`, `across_contexts`
    /// and the refusals of the undo of a deletion.
    Undo(UndoOutcome),
    /// The venue the write changed is refused its change back, its name among them: a venue keeps
    /// a name once given.
    VenueNotChanged(ChangeVenueOutcome),
    /// A dated value of the target hourly rate, of the production hours or of the price of the
    /// kWh is refused its removal or its correction back.
    SettingNotWritten(WorkSettingOutcome),
    /// A fixed charge or one of its amounts is refused its deletion, its removal or its change
    /// back: the only amount of a charge among them.
    FixedChargeNotWritten(FixedChargeOutcome),
    /// An appliance the write changed is refused its change back.
    ApplianceNotChanged(ApplianceOutcome),
    /// A channel the write changed is refused its change back.
    ChannelNotChanged(ChannelOutcome),
    /// A sale or a packaging is refused its removal or its change back.
    SaleNotWritten(SaleOutcome),
    /// The channel the write created sells a product: it is kept.
    ChannelSells,
}

/// What undoing a write of Profitability goes through: the write unit, and the products a sale
/// sells and is packed with, read through its stores.
pub struct UndoProfitabilityWritePorts<'a, U, P> {
    pub writes: &'a U,
    pub products: &'a P,
}

/// The write a person undoes, by its identifier, and who undoes it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoProfitabilityWriteRequest {
    pub write: WriteId,
    pub actor: Actor,
}

type Undone = Result<(), Refusal<UndoProfitabilityWriteOutcome>>;

/// The kind of object a step of a recipe is in the change journal, as Recipes journals it, which
/// names its appliance by `applianceId`.
const STEP_OBJECT_KIND: &str = "recipe-step";

/// What the deletion of an object of Profitability deletes with it, or what it may not be deleted
/// with: the amounts of a fixed charge, the packaging of a sale, the sales on a channel, the steps
/// that use an appliance. A later entry of one of them naming an object the write created is about
/// that object (`WriteToUndo::concerns`): an amount added since to a charge the write created, a
/// packaging added since to a sale it made, a product sold since on a channel it created, a step
/// that uses since an appliance it created.
pub const PROFITABILITY_OWNED: [OwnedBy; 4] = [
    OwnedBy {
        object_kind: FIXED_CHARGE_AMOUNT_OBJECT_KIND,
        field: "chargeId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: SALE_PACKAGING_OBJECT_KIND,
        field: "saleId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: SALE_OBJECT_KIND,
        field: "channelId",
        or_changing: None,
    },
    OwnedBy {
        object_kind: STEP_OBJECT_KIND,
        field: "applianceId",
        or_changing: None,
    },
];

/// The kinds of the objects of Profitability. A write that holds an object of another kind is a
/// write across contexts.
pub const PROFITABILITY_KINDS: [&str; 10] = [
    VENUE_OBJECT_KIND,
    TARGET_HOURLY_RATE_OBJECT_KIND,
    PRODUCTION_HOURS_OBJECT_KIND,
    KWH_PRICE_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND,
    FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    APPLIANCE_OBJECT_KIND,
    CHANNEL_OBJECT_KIND,
    SALE_OBJECT_KIND,
    SALE_PACKAGING_OBJECT_KIND,
];

/// Undoes a write of Profitability from the change journal (CPT-16.8, on the rule of CPT-16.1), in
/// one unit journaled as the undo of that write, so that undoing the undo brings it back. The
/// write is read inside the unit: it undoes until a later write still in effect, other than its
/// own undo, changed one of its objects, added an amount to a charge it created, a packaging to a
/// sale it made, sold a product on a channel it created or made a step use an appliance it created
/// (`changed_since`); a write of the system does not undo (`not_undoable`).
///
/// Each entry of the write is undone, the latest first, by the use case of its kind, refused as
/// that use case is. What it created is deleted: a dated value of a setting or an amount of a
/// charge removed, a charge deleted with the amounts it was created with, a product taken off the
/// channel with the packaging it was sold with, a packaging removed, a channel that sells nothing
/// and an appliance no step uses removed. What it changed takes the value each field had before:
/// the venue, a dated value corrected back on its own date, the name of a charge and the amount
/// and the period of an amount, the name, the power, the utilisation and the icon of an appliance, the name
/// and the settings of a channel, the price and the VAT rate of a sale, the quantity of a
/// packaging; a name another has since is refused `name_taken`. What it deleted comes back last,
/// in the order it was deleted, under its identifiers as `undo_profitability_deletion` brings it
/// back: a charge with its amounts, a sale with its packaging, an amount, a dated value or a
/// packaging, each refused as `place_taken` when its day or its article is taken since.
///
/// A write that holds an object of another context, an appliance created with the steps of its
/// name linked to it or a recipe duplicated with its sales, is not undone here (`across_contexts`):
/// its undo goes across the contexts (CPT-16.18).
pub async fn undo_profitability_write<U, P>(
    ports: UndoProfitabilityWritePorts<'_, U, P>,
    request: UndoProfitabilityWriteRequest,
) -> Result<Undone, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: VenueRepository<Error = U::Error>
        + WorkSettingRepository<Error = U::Error>
        + KwhPriceRepository<Error = U::Error>
        + FixedChargeRepository<Error = U::Error>
        + ApplianceRepository<Error = U::Error>
        + ChannelRepository<Error = U::Error>
        + SaleRepository<Error = U::Error>
        + WriteToUndoReading<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let UndoProfitabilityWriteRequest { write, actor } = request;
    let products = ports.products;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let done = undo_with_their_entries(stores, entries, products, write).await?;
        Ok(unless_it_wrote_nothing(entries, done, refused))
    };
    ports.writes.run(&actor, work).await
}

/// The refusal of an undo, as the outcome of this use case.
fn refused(refusal: Refusal<UndoOutcome>) -> Refusal<UndoProfitabilityWriteOutcome> {
    Refusal {
        outcome: UndoProfitabilityWriteOutcome::Undo(refusal.outcome),
        message: refusal.message,
    }
}

fn undone_with(refusal: Refusal<UndoOutcome>) -> Outcome<Undone> {
    Outcome::Undo(Err(refused(refusal)))
}

fn refused_as(outcome: UndoProfitabilityWriteOutcome, message: String) -> Outcome<Undone> {
    Outcome::Undo(Err(Refusal { outcome, message }))
}

fn name_taken(what: &str) -> Outcome<Undone> {
    let message = format!("another {what} has its name since");
    undone_with(undo_refused(UndoOutcome::NameTaken, message))
}

fn gone(what: &str) -> Outcome<Undone> {
    undone_with(undo_refused(
        UndoOutcome::Gone,
        format!("{what} is gone since"),
    ))
}

/// A refusal of a use case of Profitability, as a refusal of the undo, or its going on.
fn kept<T, O>(
    done: Outcome<Result<T, Refusal<O>>>,
    outcome: impl FnOnce(O) -> UndoProfitabilityWriteOutcome,
) -> Outcome<Undone> {
    match done {
        Outcome::Commit(Ok(_)) => Outcome::Commit(Ok(())),
        Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal)) => {
            refused_as(outcome(refusal.outcome), refusal.message)
        }
        Outcome::Undo(Ok(_)) => Outcome::Undo(Ok(())),
    }
}

/// The restore of what a deletion removed, as the outcome of this use case.
fn restored(done: Undoing) -> Outcome<Undone> {
    match done {
        Ok(()) => Outcome::Commit(Ok(())),
        Err(refusal) => undone_with(refusal),
    }
}

/// What an entry holds, read back, or the refusal that ends the undo.
macro_rules! read_or_refuse {
    ($read:expr) => {
        match $read {
            Ok(value) => value,
            Err(refusal) => return Ok(undone_with(refusal)),
        }
    };
}

/// Whether the entry changed the field, whatever its value before, `null` included.
fn holds(entry: &ChangeEntry, field: &str) -> bool {
    entry.fields().iter().any(|told| told.name() == field)
}

/// The identifier an entry of a creation or a deletion names in a field, after or before.
fn named(entry: &ChangeEntry, field: &str) -> Option<String> {
    let told = entry.fields().iter().find(|told| told.name() == field)?;
    told.after()
        .or(told.before())
        .and_then(|value| value.as_str())
        .map(str::to_string)
}

/// The identifiers of the objects of a kind the write wrote by an action.
fn ids_of(written: &[ChangeEntry], kind: &str, action: ChangeAction) -> Vec<String> {
    written
        .iter()
        .filter(|entry| entry.object_kind() == kind && entry.action() == action)
        .map(|entry| entry.object_id().to_string())
        .collect()
}

/// The identifier of the object of an entry, or the refusal of an entry that holds none.
fn id_of(entry: &ChangeEntry) -> Result<Uuid, Refusal<UndoOutcome>> {
    ValuesBefore::of_the_entry(entry).id()
}

/// The work of the unit: reads the write and whether it undoes, then undoes it, its entries
/// recorded as the undo of it.
pub(super) async fn undo_with_their_entries<S, P, E>(
    stores: &mut S,
    entries: &mut Entries,
    products: &P,
    write: WriteId,
) -> Result<Outcome<Undone>, E>
where
    S: VenueRepository<Error = E>
        + WorkSettingRepository<Error = E>
        + KwhPriceRepository<Error = E>
        + FixedChargeRepository<Error = E>
        + ApplianceRepository<Error = E>
        + ChannelRepository<Error = E>
        + SaleRepository<Error = E>
        + WriteToUndoReading<Error = E>,
    P: ProductsToSell<S, Error = E>,
{
    let Some(to_undo) = stores.write_to_undo(write, &PROFITABILITY_OWNED).await? else {
        let message = format!("no write has the identifier {write}");
        return Ok(undone_with(undo_refused(
            UndoOutcome::NothingToUndo,
            message,
        )));
    };
    let undone = match to_undo.undoable() {
        Ok(undone) => undone,
        Err(refusal) => return Ok(undone_with(refusal)),
    };
    let written: Vec<ChangeEntry> = undone
        .entries()
        .iter()
        .map(|recorded| recorded.entry.clone())
        .collect();
    // What a deletion of the write removed with what it deletes, a charge's amounts, a sale's
    // packaging, is read back from the write as the undo of a deletion reads it.
    let unit = UnitOfADeletion::of(undone);
    if written
        .iter()
        .any(|entry| !PROFITABILITY_KINDS.contains(&entry.object_kind()))
    {
        return Ok(undone_with(undo_refused(
            UndoOutcome::AcrossContexts,
            "the write holds an object of another context: it is undone across the contexts",
        )));
    }
    entries.undoing(write);
    undo_profitability_entries(stores, entries, products, &unit, &written).await
}

/// Undoes entries of Profitability of a write, in the unit that undoes it, whose entries are
/// recorded as the undo of it already (`Entries::undoing`): those of a write of Profitability, or
/// those of Profitability in a write across contexts, which the app crate undoes context by
/// context (CPT-16.18). `unit` is the whole write, as the undo of a deletion reads it, from which
/// what a deletion removed with what it deletes is read back. Each is undone as
/// `undo_profitability_write` says. Whether the write undoes is not read here: the caller read it.
pub async fn undo_profitability_entries<S, P, E>(
    stores: &mut S,
    entries: &mut Entries,
    products: &P,
    unit: &UnitOfADeletion,
    written: &[ChangeEntry],
) -> Result<Outcome<Undone>, E>
where
    S: VenueRepository<Error = E>
        + WorkSettingRepository<Error = E>
        + KwhPriceRepository<Error = E>
        + FixedChargeRepository<Error = E>
        + ApplianceRepository<Error = E>
        + ChannelRepository<Error = E>
        + SaleRepository<Error = E>,
    P: ProductsToSell<S, Error = E>,
{
    let charges_created = ids_of(written, FIXED_CHARGE_OBJECT_KIND, ChangeAction::Created);
    let sales_created = ids_of(written, SALE_OBJECT_KIND, ChangeAction::Created);
    for entry in written.iter().rev() {
        let undone = match entry.action() {
            ChangeAction::Created => {
                // An amount or a packaging created with its charge or its sale is deleted with it.
                let with_its_owner = match entry.object_kind() {
                    FIXED_CHARGE_AMOUNT_OBJECT_KIND => named(entry, "chargeId")
                        .is_some_and(|charge| charges_created.contains(&charge)),
                    SALE_PACKAGING_OBJECT_KIND => {
                        named(entry, "saleId").is_some_and(|sale| sales_created.contains(&sale))
                    }
                    _ => false,
                };
                if with_its_owner {
                    continue;
                }
                delete_what_it_created(stores, entries, entry).await?
            }
            ChangeAction::Changed => change_back(stores, entries, entry).await?,
            ChangeAction::Deleted => continue,
        };
        if let Outcome::Undo(refusal) = undone {
            return Ok(Outcome::Undo(refusal));
        }
    }
    let charges_deleted = ids_of(written, FIXED_CHARGE_OBJECT_KIND, ChangeAction::Deleted);
    let sales_deleted = ids_of(written, SALE_OBJECT_KIND, ChangeAction::Deleted);
    for entry in written
        .iter()
        .filter(|entry| entry.action() == ChangeAction::Deleted)
    {
        // An amount or a packaging deleted with its charge or its sale comes back with it.
        let with_its_owner = match entry.object_kind() {
            FIXED_CHARGE_AMOUNT_OBJECT_KIND => {
                named(entry, "chargeId").is_some_and(|charge| charges_deleted.contains(&charge))
            }
            SALE_PACKAGING_OBJECT_KIND => {
                named(entry, "saleId").is_some_and(|sale| sales_deleted.contains(&sale))
            }
            _ => false,
        };
        if with_its_owner {
            continue;
        }
        let undone = restore_what_it_deleted(stores, entries, products, unit, entry).await?;
        if let Outcome::Undo(refusal) = undone {
            return Ok(Outcome::Undo(refusal));
        }
    }
    Ok(Outcome::Commit(Ok(())))
}

/// What an entry created is deleted, by the rules of its deletion.
async fn delete_what_it_created<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: WorkSettingRepository<Error = E>
        + KwhPriceRepository<Error = E>
        + FixedChargeRepository<Error = E>
        + ApplianceRepository<Error = E>
        + ChannelRepository<Error = E>
        + SaleRepository<Error = E>,
{
    let id = read_or_refuse!(id_of(entry));
    match entry.object_kind() {
        TARGET_HOURLY_RATE_OBJECT_KIND => {
            remove_dated::<S, TargetHourlyRate>(stores, entries, id).await
        }
        PRODUCTION_HOURS_OBJECT_KIND => {
            remove_dated::<S, ProductionHours>(stores, entries, id).await
        }
        KWH_PRICE_OBJECT_KIND => remove_dated::<S, KwhPrice>(stores, entries, id).await,
        FIXED_CHARGE_OBJECT_KIND => Ok(kept(
            fixed_charges::delete_with_its_entries(stores, entries, id.into()).await?,
            UndoProfitabilityWriteOutcome::FixedChargeNotWritten,
        )),
        FIXED_CHARGE_AMOUNT_OBJECT_KIND => {
            let amount_id = FixedChargeAmountId::from(id);
            let Some(charge_id) = stores.charge_of_amount_for_change(amount_id).await? else {
                return Ok(gone("the amount"));
            };
            let removing =
                fixed_charges::remove_amount_with_its_entry(stores, entries, charge_id, amount_id);
            Ok(kept(
                removing.await?,
                UndoProfitabilityWriteOutcome::FixedChargeNotWritten,
            ))
        }
        // A step that uses the appliance since is a later change of the write (`applianceId`),
        // refused before.
        APPLIANCE_OBJECT_KIND => Ok(
            if appliances::remove_with_its_entry(stores, entries, id.into()).await? {
                Outcome::Commit(Ok(()))
            } else {
                gone("the appliance")
            },
        ),
        CHANNEL_OBJECT_KIND => Ok(
            match channels::remove_with_its_entry(stores, entries, id.into()).await? {
                ChannelRemoval::Removed { .. } => Outcome::Commit(Ok(())),
                ChannelRemoval::SellsAProduct => refused_as(
                    UndoProfitabilityWriteOutcome::ChannelSells,
                    "a product is sold on the channel".to_string(),
                ),
                ChannelRemoval::UnknownChannel => gone("the channel"),
            },
        ),
        SALE_OBJECT_KIND => {
            let Some(sale) = stores.find_sale_by_id_for_change(id.into()).await? else {
                return Ok(gone("the sale"));
            };
            let (channel_id, product) = (sale.channel_id(), sale.product());
            let stopping = sales::stop_with_its_entries(stores, entries, channel_id, product);
            Ok(kept(
                stopping.await?,
                UndoProfitabilityWriteOutcome::SaleNotWritten,
            ))
        }
        SALE_PACKAGING_OBJECT_KIND => {
            let Some((sale, article_id)) = sale_packed_with(stores, id.into()).await? else {
                return Ok(gone("the packaging"));
            };
            let (channel_id, product) = (sale.channel_id(), sale.product());
            let removing =
                packaging::remove_with_its_entry(stores, entries, channel_id, product, article_id);
            Ok(kept(
                removing.await?,
                UndoProfitabilityWriteOutcome::SaleNotWritten,
            ))
        }
        // The venue is made by the core, a write of the system, refused before.
        _ => Ok(undone_with(undo_refused(
            UndoOutcome::NotUndoable,
            "the venue is made by the core: its making does not undo",
        ))),
    }
}

/// A dated value created is removed from its history.
async fn remove_dated<S, V>(
    stores: &mut S,
    entries: &mut Entries,
    id: Uuid,
) -> Result<Outcome<Undone>, S::Error>
where
    S: SettingStores<V>,
    V: JournaledSetting,
{
    let removing = remove_with_its_entry::<S, V>(stores, entries, id.into());
    Ok(kept(
        removing.await?,
        UndoProfitabilityWriteOutcome::SettingNotWritten,
    ))
}

/// The sale that has the packaging, and the article of the packaging, as they are now.
async fn sale_packed_with<S: SaleRepository>(
    stores: &mut S,
    id: PackagingId,
) -> Result<Option<(Sale, crate::domain::ArticleId)>, S::Error> {
    let Some(sale_id) = stores.sale_of_packaging_for_change(id).await? else {
        return Ok(None);
    };
    let Some(sale) = stores.find_sale_by_id_for_change(sale_id).await? else {
        return Ok(None);
    };
    let article_id = sale
        .packaging()
        .iter()
        .find(|packaging| packaging.id == id)
        .map(|packaging| packaging.article_id);
    Ok(article_id.map(|article_id| (sale, article_id)))
}

/// What an entry changed takes the value each field had before, through the use case of its
/// change.
async fn change_back<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: VenueRepository<Error = E>
        + WorkSettingRepository<Error = E>
        + KwhPriceRepository<Error = E>
        + FixedChargeRepository<Error = E>
        + ApplianceRepository<Error = E>
        + ChannelRepository<Error = E>
        + SaleRepository<Error = E>,
{
    let id = read_or_refuse!(id_of(entry));
    let before = ValuesBefore::of_the_entry(entry);
    match entry.object_kind() {
        VENUE_OBJECT_KIND => change_the_venue_back(stores, entries, entry).await,
        TARGET_HOURLY_RATE_OBJECT_KIND => {
            correct_back::<S, TargetHourlyRate>(stores, entries, id, before).await
        }
        PRODUCTION_HOURS_OBJECT_KIND => {
            correct_back::<S, ProductionHours>(stores, entries, id, before).await
        }
        KWH_PRICE_OBJECT_KIND => correct_back::<S, KwhPrice>(stores, entries, id, before).await,
        FIXED_CHARGE_OBJECT_KIND => {
            let name = read_or_refuse!(before.text("name"));
            let renaming = fixed_charges::rename_with_its_entry(stores, entries, id.into(), name);
            Ok(match renaming.await? {
                Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal))
                    if refusal.outcome == FixedChargeOutcome::NameAlreadyUsed =>
                {
                    name_taken("fixed charge")
                }
                renamed => kept(
                    renamed,
                    UndoProfitabilityWriteOutcome::FixedChargeNotWritten,
                ),
            })
        }
        FIXED_CHARGE_AMOUNT_OBJECT_KIND => {
            let amount_id = FixedChargeAmountId::from(id);
            let Some(charge_id) = stores.charge_of_amount_for_change(amount_id).await? else {
                return Ok(gone("the amount"));
            };
            let Some(charge) = stores.find_fixed_charge_for_change(charge_id).await? else {
                return Ok(gone("its charge"));
            };
            let Some(now) = charge.amounts().iter().find(|kept| kept.id() == amount_id) else {
                return Ok(gone("the amount"));
            };
            let now_amount = Some(now.amount().euros().clone());
            let euros = read_or_refuse!(held_or_now(
                &before,
                "amount",
                |b| b.ratio("amount"),
                now_amount
            ));
            let period = if before.holds("period") {
                read_or_refuse!(period_of(read_or_refuse!(before.text("period"))))
            } else {
                now.period()
            };
            let correcting = fixed_charges::correct_amount_with_its_entry(
                stores,
                entries,
                charge_id,
                amount_id,
                Amount::of_euros(euros),
                period,
            );
            Ok(kept(
                correcting.await?,
                UndoProfitabilityWriteOutcome::FixedChargeNotWritten,
            ))
        }
        APPLIANCE_OBJECT_KIND => {
            if holds(entry, "name") {
                let name = read_or_refuse!(before.text("name"));
                match rename_appliance_in_a_unit(stores, entries, id.into(), name).await? {
                    Ok(_) => {}
                    Err(refusal) if refusal.outcome == ApplianceOutcome::NameAlreadyUsed => {
                        return Ok(name_taken("appliance"));
                    }
                    Err(refusal) => {
                        return Ok(refused_as(
                            UndoProfitabilityWriteOutcome::ApplianceNotChanged(refusal.outcome),
                            refusal.message,
                        ));
                    }
                }
            }
            if !["power", "utilisation", "icon"]
                .iter()
                .any(|field| holds(entry, field))
            {
                return Ok(Outcome::Commit(Ok(())));
            }
            let given = ApplianceFieldsGiven {
                power: if holds(entry, "power") {
                    Some(read_or_refuse!(before.ratio("power")))
                } else {
                    None
                },
                utilisation: if holds(entry, "utilisation") {
                    Some(read_or_refuse!(before.ratio("utilisation")))
                } else {
                    None
                },
                icon: if holds(entry, "icon") {
                    Some(read_or_refuse!(before.text("icon")).to_string())
                } else {
                    None
                },
            };
            let changing = appliances::change_with_its_entry(stores, entries, id.into(), given);
            Ok(kept(
                changing.await?,
                UndoProfitabilityWriteOutcome::ApplianceNotChanged,
            ))
        }
        CHANNEL_OBJECT_KIND => {
            let ratio_of = |field: &str| -> Result<Option<Option<_>>, Refusal<UndoOutcome>> {
                if holds(entry, field) {
                    before.optional_ratio(field).map(Some)
                } else {
                    Ok(None)
                }
            };
            let change = ChannelChange {
                name: if holds(entry, "name") {
                    Some(read_or_refuse!(before.text("name")).to_string())
                } else {
                    None
                },
                default_vat_rate: read_or_refuse!(ratio_of("defaultVatRate")),
                flat_amount_per_piece: read_or_refuse!(ratio_of("flatAmountPerPiece"))
                    .map(|amount| amount.map(Amount::of_euros)),
                target_margin_rate: read_or_refuse!(ratio_of("targetMarginRate")),
            };
            let changing = channels::change_with_its_entry(stores, entries, id.into(), change);
            Ok(match changing.await? {
                Outcome::Commit(Err(refusal)) | Outcome::Undo(Err(refusal))
                    if refusal.outcome == ChannelOutcome::NameAlreadyUsed =>
                {
                    name_taken("channel")
                }
                changed => kept(changed, UndoProfitabilityWriteOutcome::ChannelNotChanged),
            })
        }
        SALE_OBJECT_KIND => {
            let Some(sale) = stores.find_sale_by_id_for_change(SaleId::from(id)).await? else {
                return Ok(gone("the sale"));
            };
            let (channel_id, product) = (sale.channel_id(), sale.product());
            if holds(entry, "price") {
                let price = Amount::of_euros(read_or_refuse!(before.ratio("price")));
                let pricing =
                    sales::price_with_its_entry(stores, entries, channel_id, product, price);
                let priced = kept(
                    pricing.await?,
                    UndoProfitabilityWriteOutcome::SaleNotWritten,
                );
                if let Outcome::Undo(_) = priced {
                    return Ok(priced);
                }
            }
            if !holds(entry, "vatRate") {
                return Ok(Outcome::Commit(Ok(())));
            }
            let rate = read_or_refuse!(before.optional_ratio("vatRate"));
            let rating =
                vat_rates::vat_rate_with_its_entry(stores, entries, channel_id, product, rate);
            Ok(kept(
                rating.await?,
                UndoProfitabilityWriteOutcome::SaleNotWritten,
            ))
        }
        SALE_PACKAGING_OBJECT_KIND => {
            let Some((sale, article_id)) = sale_packed_with(stores, id.into()).await? else {
                return Ok(gone("the packaging"));
            };
            let quantity = read_or_refuse!(before.ratio("quantityPerPiece"));
            let (channel_id, product) = (sale.channel_id(), sale.product());
            let changing = packaging::quantity_with_its_entry(
                stores, entries, channel_id, product, article_id, quantity,
            );
            Ok(kept(
                changing.await?,
                UndoProfitabilityWriteOutcome::SaleNotWritten,
            ))
        }
        _ => Ok(undone_with(undo_refused(
            UndoOutcome::Unreadable,
            "no write of Profitability changes an object of that kind",
        ))),
    }
}

/// The venue takes back the name, the time zone, whether it is subject to VAT, the logo and the
/// colour it had, by the rules of its change: a name once given is never removed, so the first
/// name given does not undo; a first logo or colour is taken away.
async fn change_the_venue_back<S: VenueRepository>(
    stores: &mut S,
    entries: &mut Entries,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, S::Error> {
    let before = ValuesBefore::of_the_entry(entry);
    let name = if holds(entry, "name") {
        match read_or_refuse!(before.optional_text("name")) {
            Some(name) => Some(name.to_string()),
            None => {
                return Ok(refused_as(
                    UndoProfitabilityWriteOutcome::VenueNotChanged(ChangeVenueOutcome::InvalidName),
                    "the venue keeps a name once given: its first name is not undone".to_string(),
                ));
            }
        }
    } else {
        None
    };
    let change = VenueChange {
        name,
        time_zone: if holds(entry, "timeZone") {
            Some(read_or_refuse!(before.text("timeZone")).to_string())
        } else {
            None
        },
        subject_to_vat: if holds(entry, "subjectToVat") {
            Some(read_or_refuse!(before.flag("subjectToVat")))
        } else {
            None
        },
        logo: if holds(entry, "logo") {
            Some(read_or_refuse!(before.optional_text("logo")).map(str::to_string))
        } else {
            None
        },
        colour: if holds(entry, "colour") {
            Some(read_or_refuse!(before.optional_text("colour")).map(str::to_string))
        } else {
            None
        },
    };
    Ok(kept(
        venue::change_with_its_entry(stores, entries, change).await?,
        UndoProfitabilityWriteOutcome::VenueNotChanged,
    ))
}

/// A dated value takes back the value it had, its date kept, through the correction of its
/// setting.
async fn correct_back<S, V>(
    stores: &mut S,
    entries: &mut Entries,
    id: Uuid,
    before: ValuesBefore<'_>,
) -> Result<Outcome<Undone>, S::Error>
where
    S: SettingStores<V>,
    V: JournaledSetting,
{
    let id: <V as WorkSettingValue>::Id = id.into();
    let history = SettingStores::<V>::history_for_change(stores).await?;
    let Some(now) = history.values().iter().find(|value| value.id() == id) else {
        return Ok(gone("the dated value"));
    };
    let value = read_or_refuse!(V::read_back(&before, Some(now.value())));
    let correcting = correct_with_its_entry::<S, V>(stores, entries, id, value);
    Ok(kept(
        correcting.await?,
        UndoProfitabilityWriteOutcome::SettingNotWritten,
    ))
}

/// What an entry deleted comes back, under its identifiers, as the undo of its deletion brings it
/// back.
async fn restore_what_it_deleted<S, P, E>(
    stores: &mut S,
    entries: &mut Entries,
    products: &P,
    unit: &UnitOfADeletion,
    entry: &ChangeEntry,
) -> Result<Outcome<Undone>, E>
where
    S: WorkSettingRepository<Error = E>
        + KwhPriceRepository<Error = E>
        + FixedChargeRepository<Error = E>
        + ApplianceRepository<Error = E>
        + ChannelRepository<Error = E>
        + SaleRepository<Error = E>,
    P: ProductsToSell<S, Error = E>,
{
    let before = ValuesBefore::of_the_entry(entry);
    let done = match entry.object_kind() {
        TARGET_HOURLY_RATE_OBJECT_KIND => {
            restore_dated::<S, TargetHourlyRate>(stores, entries, before).await?
        }
        PRODUCTION_HOURS_OBJECT_KIND => {
            restore_dated::<S, ProductionHours>(stores, entries, before).await?
        }
        KWH_PRICE_OBJECT_KIND => restore_dated::<S, KwhPrice>(stores, entries, before).await?,
        FIXED_CHARGE_OBJECT_KIND => restore_fixed_charge(stores, entries, unit, before).await?,
        FIXED_CHARGE_AMOUNT_OBJECT_KIND => restore_amount(stores, entries, before).await?,
        SALE_OBJECT_KIND => restore_sale(stores, entries, products, unit, before).await?,
        SALE_PACKAGING_OBJECT_KIND => restore_packaging(stores, entries, products, before).await?,
        CHANNEL_OBJECT_KIND => channels::restore_with_its_entry(stores, entries, before).await?,
        APPLIANCE_OBJECT_KIND => {
            appliances::restore_with_its_entry(stores, entries, before).await?
        }
        _ => Err(undo_refused(
            UndoOutcome::Unreadable,
            "no write of Profitability deletes an object of that kind",
        )),
    };
    Ok(restored(done))
}
