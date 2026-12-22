//! The use cases of the charges and the staff of the forecast: a charge added, changed, given or
//! relieved of a dated change, deleted and listed by kind; a person of the staff added, changed,
//! deleted and listed; and the charges and the staff read over the three years. Each write is
//! journaled as `forecast-charge` or `forecast-staff-member` (`charge_journal.rs`), the object the
//! lead of its write.

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, Ratio, Refusal};

use super::charge_journal::{JOURNALED_CHARGE, JOURNALED_STAFF_MEMBER};
use super::forecast::NO_FORECAST_MESSAGE;
use super::ports::{
    ChargeReading, ChargeRepository, ForecastReading, ForecastRepository, NamedAddition,
    ProductsForTheForecast, SaleReading, SaleRepository, StaffReading, StaffRepository, VenueVat,
};
use super::sales::UNKNOWN_SALE_MESSAGE;
use super::sales_of_the_year::{SalesOfTheYearPorts, read_sales_of_the_year};
use crate::domain::assumption::AssumptionSource;
use crate::domain::charge::{
    CHARGE_NAME_TAKEN_MESSAGE, Charge, ChargeChangeId, ChargeDescription, ChargeField, ChargeId,
    ChargeKind, ChargeOutcome, DatedChange, SharedSales,
};
use crate::domain::charges_of_the_years::ChargesOfTheYears;
use crate::domain::forecast::ForecastId;
use crate::domain::sale::{OfTheMonths, Sale};
use crate::domain::staff::{
    STAFF_NAME_TAKEN_MESSAGE, StaffField, StaffMember, StaffMemberDescription, StaffMemberId,
    StaffOutcome,
};
use crate::domain::vat::default_vat_rate;

/// The message of a charge none has.
pub const UNKNOWN_CHARGE_MESSAGE: &str = "no charge of the forecast has this identifier";

/// The message of a person of the staff none is.
pub const UNKNOWN_STAFF_MEMBER_MESSAGE: &str =
    "no person of the staff of the forecast has this identifier";

type Written<T> = Result<T, Refusal<ChargeOutcome>>;
type StaffWritten<T> = Result<T, Refusal<StaffOutcome>>;

fn refusal(outcome: ChargeOutcome, message: &str) -> Refusal<ChargeOutcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

fn unknown_charge() -> Refusal<ChargeOutcome> {
    refusal(ChargeOutcome::UnknownCharge, UNKNOWN_CHARGE_MESSAGE)
}

fn charge_name_taken() -> Refusal<ChargeOutcome> {
    refusal(ChargeOutcome::NameTaken, CHARGE_NAME_TAKEN_MESSAGE)
}

/// What a write of the charges goes through: the write unit.
pub struct ChargeWritePorts<'a, U> {
    pub writes: &'a U,
}

/// Whether another charge than the one of the identifier has the name, whatever the case of its
/// letters.
fn charge_name_taken_by_another(charges: &[Charge], charge: &Charge) -> bool {
    charges
        .iter()
        .any(|other| other.id() != charge.id() && other.name() == charge.name())
}

/// Whether every sale a share of sales names is one of the forecast; refused `unknown_sale`
/// otherwise.
fn names_sales_of_the_forecast(charge: &Charge, sales: &[Sale]) -> Written<()> {
    if let ChargeKind::ShareOfSales {
        sales: SharedSales::Named(named),
        ..
    } = charge.kind()
        && !named.iter().all(|id| sales.iter().any(|s| s.id() == *id))
    {
        return Err(refusal(ChargeOutcome::UnknownSale, UNKNOWN_SALE_MESSAGE));
    }
    Ok(())
}

/// The charge a person adds, under the identifiers the core made for it and its dated changes,
/// and who adds it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddChargeRequest {
    pub id: ChargeId,
    pub name: String,
    pub kind: ChargeKind,
    pub source: AssumptionSource,
    pub note: Option<String>,
    /// In percent; none for the rate of VAT of a charge by default, 20 %.
    pub vat_rate: Option<Ratio>,
    pub actor: Actor,
}

/// Adds a charge to the forecast, after the others, and records its creation in the change
/// journal with every field of its kind, as the lead of the write, both as one unit. Refused by
/// the rules of a charge first (`Charge::define`: `invalid_range` for a low estimate above the
/// high one, an amount kept outside them being kept), then a station without a forecast, a sale
/// none has named by a share and a name another charge has. Nothing is written on a refusal.
/// Gives the charge.
pub async fn add_charge<U>(
    ports: ChargeWritePorts<'_, U>,
    request: AddChargeRequest,
) -> Result<Written<Charge>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error>
        + SaleRepository<Error = U::Error>
        + ChargeRepository<Error = U::Error>,
{
    let AddChargeRequest {
        id,
        name,
        kind,
        source,
        note,
        vat_rate,
        actor,
    } = request;
    // The forecast is read in the unit: until then, the charge is checked under a forecast of none.
    let checked = match Charge::define(ChargeDescription {
        id,
        forecast_id: ForecastId::from(uuid::Uuid::nil()),
        name,
        kind,
        source,
        note,
        vat_rate: vat_rate.unwrap_or_else(default_vat_rate),
    }) {
        Ok(charge) => charge,
        Err(refused) => return Ok(Err(refused)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(forecast) = stores.find_forecast_for_change().await? else {
            let no_forecast = refusal(ChargeOutcome::NoForecast, NO_FORECAST_MESSAGE);
            return Ok(Outcome::Undo(Err(no_forecast)));
        };
        let charge = checked.clone().in_the_forecast(forecast.id());
        let sales = stores.find_sales_for_change().await?;
        if let Err(refused) = names_sales_of_the_forecast(&charge, &sales) {
            return Ok(Outcome::Undo(Err(refused)));
        }
        let charges = stores.find_charges_for_change().await?;
        if charge_name_taken_by_another(&charges, &charge)
            || stores.add_charge(&charge).await? == NamedAddition::NameTaken
        {
            return Ok(Outcome::Undo(Err(charge_name_taken())));
        }
        let fields = ChargeField::of_the_kind(charge.kind().key());
        entries.record_lead(JOURNALED_CHARGE.created(charge.id().to_string(), &fields, &charge));
        Ok(Outcome::Commit(Ok(charge)))
    };
    ports.writes.run(&actor, work).await
}

/// What a person changes of a charge: only what is given changes. A note given as none is taken
/// away; a kind given replaces the charge's whole kind, its dated changes with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChargeChange {
    pub name: Option<String>,
    pub kind: Option<ChargeKind>,
    pub source: Option<AssumptionSource>,
    pub note: Option<Option<String>>,
    /// In percent.
    pub vat_rate: Option<Ratio>,
}

impl ChargeChange {
    fn applied_to(&self, charge: &Charge) -> Written<Charge> {
        let before = charge.description();
        charge.redefined(ChargeDescription {
            name: self.name.clone().unwrap_or(before.name),
            kind: self.kind.clone().unwrap_or(before.kind),
            source: self.source.unwrap_or(before.source),
            note: self.note.clone().unwrap_or(before.note),
            vat_rate: self.vat_rate.clone().unwrap_or(before.vat_rate),
            ..before
        })
    }
}

/// A charge once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChargeChanging {
    pub charge: Charge,
    pub changed_fields: Vec<ChargeField>,
}

/// What changes of a charge, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeChargeRequest {
    pub id: ChargeId,
    pub change: ChargeChange,
    pub actor: Actor,
}

async fn charge_for_change<S: ChargeRepository>(
    stores: &mut S,
    id: ChargeId,
) -> Result<Option<Charge>, S::Error> {
    let charges = stores.find_charges_for_change().await?;
    Ok(charges.into_iter().find(|charge| charge.id() == id))
}

/// Keeps the charge changed in the place of the one before, and records the fields that differ,
/// the charge the lead of the write; nothing kept nor recorded when none differs.
async fn charge_replaced_with_its_entry<S: ChargeRepository>(
    stores: &mut S,
    entries: &mut Entries,
    before: Charge,
    after: Charge,
) -> Result<Outcome<Written<ChargeChanging>>, S::Error> {
    let changed_fields = before.fields_that_differ(&after);
    if changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(ChargeChanging {
            charge: before,
            changed_fields,
        })));
    }
    if !stores.replace_charge(&after).await? {
        return Ok(Outcome::Undo(Err(unknown_charge())));
    }
    let id = after.id().to_string();
    entries.record_lead(JOURNALED_CHARGE.changed(id, &changed_fields, &before, &after));
    Ok(Outcome::Commit(Ok(ChargeChanging {
        charge: after,
        changed_fields,
    })))
}

/// Changes what a change gives of a charge, and records in the change journal the fields whose
/// value differs, each before and after, both as one unit. Refused `unknown_charge`; then by the
/// rules of a charge; then a sale none has named by a share and a name another charge has. A
/// change that changes nothing records nothing; a refused one writes nothing.
pub async fn change_charge<U>(
    ports: ChargeWritePorts<'_, U>,
    request: ChangeChargeRequest,
) -> Result<Written<ChargeChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error> + ChargeRepository<Error = U::Error>,
{
    let ChangeChargeRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = charge_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_charge())));
        };
        let after = match change.applied_to(&before) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        if change.kind.is_some() {
            let sales = stores.find_sales_for_change().await?;
            if let Err(refused) = names_sales_of_the_forecast(&after, &sales) {
                return Ok(Outcome::Undo(Err(refused)));
            }
        }
        let charges = stores.find_charges_for_change().await?;
        if charge_name_taken_by_another(&charges, &after) {
            return Ok(Outcome::Undo(Err(charge_name_taken())));
        }
        charge_replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// The dated change a person gives a charge of each month, under the identifier the core made for
/// it, and who gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddChargeChangeRequest {
    pub charge: ChargeId,
    pub change: DatedChange,
    pub actor: Actor,
}

/// Gives a charge of each month another amount from a month on, and records the change of its
/// `changes` as `change_charge` does. Refused `unknown_charge`, `not_a_charge_of_each_month`,
/// `month_already_changed` and an amount below zero.
pub async fn add_charge_change<U>(
    ports: ChargeWritePorts<'_, U>,
    request: AddChargeChangeRequest,
) -> Result<Written<ChargeChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChargeRepository<Error = U::Error>,
{
    let AddChargeChangeRequest {
        charge,
        change,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = charge_for_change(stores, charge).await? else {
            return Ok(Outcome::Undo(Err(unknown_charge())));
        };
        let after = match before.with_change(change.clone()) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        charge_replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// The dated change a person removes from a charge, and who removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveChargeChangeRequest {
    pub charge: ChargeId,
    pub change: ChargeChangeId,
    pub actor: Actor,
}

/// Removes a dated change of a charge of each month, and records the change of its `changes` as
/// `change_charge` does, so that the undo of the write brings it back under its identifier.
/// Refused `unknown_charge`, `not_a_charge_of_each_month` and `unknown_change`.
pub async fn remove_charge_change<U>(
    ports: ChargeWritePorts<'_, U>,
    request: RemoveChargeChangeRequest,
) -> Result<Written<ChargeChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChargeRepository<Error = U::Error>,
{
    let RemoveChargeChangeRequest {
        charge,
        change,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = charge_for_change(stores, charge).await? else {
            return Ok(Outcome::Undo(Err(unknown_charge())));
        };
        let after = match before.without_change(change) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        charge_replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// The charge a person names, and who writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChargeRequest {
    pub id: ChargeId,
    pub actor: Actor,
}

/// Deletes a charge with its dated changes, and records its deletion in the change journal with
/// every field of its kind, both as one unit, so that the undo of the write brings it back with
/// its changes under their identifiers. Refused `unknown_charge`, nothing written. Gives the
/// charge as it was.
pub async fn delete_charge<U>(
    ports: ChargeWritePorts<'_, U>,
    request: ChargeRequest,
) -> Result<Written<Charge>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ChargeRepository<Error = U::Error>,
{
    let ChargeRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(charge) = charge_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_charge())));
        };
        if !stores.remove_charge(id).await? {
            return Ok(Outcome::Undo(Err(unknown_charge())));
        }
        let fields = ChargeField::of_the_kind(charge.kind().key());
        entries.record_lead(JOURNALED_CHARGE.deleted(id.to_string(), &fields, &charge));
        Ok(Outcome::Commit(Ok(charge)))
    };
    ports.writes.run(&actor, work).await
}

/// The charges of the forecast, read outside any unit, by kind: those of each month, of each
/// year, in a share of sales, then of the start, each kind in the order they were added.
pub async fn list_charges<R: ChargeReading>(charges: &R) -> Result<Vec<Charge>, R::Error> {
    let mut listed = charges.list_charges().await?;
    listed.sort_by_key(|charge| charge.kind().key());
    Ok(listed)
}

// The staff.

fn staff_refusal(outcome: StaffOutcome, message: &str) -> Refusal<StaffOutcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

fn unknown_staff_member() -> Refusal<StaffOutcome> {
    staff_refusal(
        StaffOutcome::UnknownStaffMember,
        UNKNOWN_STAFF_MEMBER_MESSAGE,
    )
}

fn staff_name_taken() -> Refusal<StaffOutcome> {
    staff_refusal(StaffOutcome::NameTaken, STAFF_NAME_TAKEN_MESSAGE)
}

fn staff_name_taken_by_another(staff: &[StaffMember], member: &StaffMember) -> bool {
    staff
        .iter()
        .any(|other| other.id() != member.id() && other.name() == member.name())
}

async fn staff_member_for_change<S: StaffRepository>(
    stores: &mut S,
    id: StaffMemberId,
) -> Result<Option<StaffMember>, S::Error> {
    let staff = stores.find_staff_for_change().await?;
    Ok(staff.into_iter().find(|member| member.id() == id))
}

/// The person of the staff a person adds, under the identifier the core made, and who adds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddStaffMemberRequest {
    pub id: StaffMemberId,
    pub name: String,
    pub description: Option<String>,
    pub hourly_cost: Amount,
    pub hours: OfTheMonths,
    pub source: AssumptionSource,
    pub note: Option<String>,
    pub actor: Actor,
}

/// Adds a person paid by the hour to the staff, after the others, and records their creation in
/// the change journal with every field, as the lead of the write, both as one unit. Refused by the
/// rules of a person of the staff, then a station without a forecast and a name another person of
/// the staff has. Nothing is written on a refusal. Gives the person.
pub async fn add_staff_member<U>(
    ports: ChargeWritePorts<'_, U>,
    request: AddStaffMemberRequest,
) -> Result<StaffWritten<StaffMember>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + StaffRepository<Error = U::Error>,
{
    let AddStaffMemberRequest {
        id,
        name,
        description,
        hourly_cost,
        hours,
        source,
        note,
        actor,
    } = request;
    let checked = match StaffMember::define(StaffMemberDescription {
        id,
        forecast_id: ForecastId::from(uuid::Uuid::nil()),
        name,
        description,
        hourly_cost,
        hours,
        source,
        note,
    }) {
        Ok(member) => member,
        Err(refused) => return Ok(Err(refused)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(forecast) = stores.find_forecast_for_change().await? else {
            let no_forecast = staff_refusal(StaffOutcome::NoForecast, NO_FORECAST_MESSAGE);
            return Ok(Outcome::Undo(Err(no_forecast)));
        };
        let member = checked.clone().in_the_forecast(forecast.id());
        let staff = stores.find_staff_for_change().await?;
        if staff_name_taken_by_another(&staff, &member)
            || stores.add_staff_member(&member).await? == NamedAddition::NameTaken
        {
            return Ok(Outcome::Undo(Err(staff_name_taken())));
        }
        let id = member.id().to_string();
        entries.record_lead(JOURNALED_STAFF_MEMBER.created(id, &StaffField::ALL, &member));
        Ok(Outcome::Commit(Ok(member)))
    };
    ports.writes.run(&actor, work).await
}

/// What a person changes of a person of the staff: only what is given changes. A description or
/// a note given as none is taken away.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StaffMemberChange {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    pub hourly_cost: Option<Amount>,
    pub hours: Option<OfTheMonths>,
    pub source: Option<AssumptionSource>,
    pub note: Option<Option<String>>,
}

/// A person of the staff once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffMemberChanging {
    pub member: StaffMember,
    pub changed_fields: Vec<StaffField>,
}

/// What changes of a person of the staff, and who changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeStaffMemberRequest {
    pub id: StaffMemberId,
    pub change: StaffMemberChange,
    pub actor: Actor,
}

/// Changes what a change gives of a person of the staff, and records in the change journal the
/// fields whose value differs, each before and after, both as one unit. Refused
/// `unknown_staff_member`, then by the rules of a person of the staff, then a name another has. A
/// change that changes nothing records nothing; a refused one writes nothing.
pub async fn change_staff_member<U>(
    ports: ChargeWritePorts<'_, U>,
    request: ChangeStaffMemberRequest,
) -> Result<StaffWritten<StaffMemberChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: StaffRepository<Error = U::Error>,
{
    let ChangeStaffMemberRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = staff_member_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_staff_member())));
        };
        let was = before.description();
        let after = match before.redefined(StaffMemberDescription {
            name: change.name.clone().unwrap_or(was.name.clone()),
            description: change
                .description
                .clone()
                .unwrap_or(was.description.clone()),
            hourly_cost: change
                .hourly_cost
                .clone()
                .unwrap_or(was.hourly_cost.clone()),
            hours: change.hours.clone().unwrap_or(was.hours.clone()),
            source: change.source.unwrap_or(was.source),
            note: change.note.clone().unwrap_or(was.note.clone()),
            ..was
        }) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        let staff = stores.find_staff_for_change().await?;
        if staff_name_taken_by_another(&staff, &after) {
            return Ok(Outcome::Undo(Err(staff_name_taken())));
        }
        let changed_fields = before.fields_that_differ(&after);
        if changed_fields.is_empty() {
            return Ok(Outcome::Commit(Ok(StaffMemberChanging {
                member: before,
                changed_fields,
            })));
        }
        if !stores.replace_staff_member(&after).await? {
            return Ok(Outcome::Undo(Err(unknown_staff_member())));
        }
        let id = after.id().to_string();
        entries.record_lead(JOURNALED_STAFF_MEMBER.changed(id, &changed_fields, &before, &after));
        Ok(Outcome::Commit(Ok(StaffMemberChanging {
            member: after,
            changed_fields,
        })))
    };
    ports.writes.run(&actor, work).await
}

/// The person of the staff a person names, and who writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaffMemberRequest {
    pub id: StaffMemberId,
    pub actor: Actor,
}

/// Deletes a person of the staff, and records their deletion in the change journal with every
/// field, both as one unit, so that the undo of the write brings them back under their
/// identifier. Refused `unknown_staff_member`, nothing written. Gives the person as they were.
pub async fn delete_staff_member<U>(
    ports: ChargeWritePorts<'_, U>,
    request: StaffMemberRequest,
) -> Result<StaffWritten<StaffMember>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: StaffRepository<Error = U::Error>,
{
    let StaffMemberRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(member) = staff_member_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_staff_member())));
        };
        if !stores.remove_staff_member(id).await? {
            return Ok(Outcome::Undo(Err(unknown_staff_member())));
        }
        let told = JOURNALED_STAFF_MEMBER.deleted(id.to_string(), &StaffField::ALL, &member);
        entries.record_lead(told);
        Ok(Outcome::Commit(Ok(member)))
    };
    ports.writes.run(&actor, work).await
}

/// The staff of the forecast, read outside any unit, in the order they were added.
pub async fn list_staff<R: StaffReading>(staff: &R) -> Result<Vec<StaffMember>, R::Error> {
    staff.list_staff().await
}

/// What the charges and the staff over the three years are read through: the forecast, its sales,
/// its charges and its staff, the products of the forecast and the venue, whose VAT tells what
/// the sales bring.
pub struct ChargesOfTheYearsPorts<'a, R, P, V> {
    pub forecast: &'a R,
    pub products: &'a P,
    pub venue: &'a V,
}

/// Each charge and each person of the staff over the three years (`ChargesOfTheYears::of`), the
/// shares of sales from the sales of each month of the first year as they are now; none before
/// the forecast is started.
pub async fn read_charges_of_the_years<R, P, V, E>(
    ports: ChargesOfTheYearsPorts<'_, R, P, V>,
) -> Result<Option<ChargesOfTheYears>, E>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
{
    let Some(forecast) = ports.forecast.find_forecast().await? else {
        return Ok(None);
    };
    let sales_ports = SalesOfTheYearPorts {
        forecast: ports.forecast,
        products: ports.products,
        venue: ports.venue,
    };
    let Some(sales) = read_sales_of_the_year(sales_ports).await? else {
        return Ok(None);
    };
    let charges = list_charges(ports.forecast).await?;
    let staff = ports.forecast.list_staff().await?;
    Ok(Some(ChargesOfTheYears::of(
        &forecast, &charges, &staff, &sales,
    )))
}
