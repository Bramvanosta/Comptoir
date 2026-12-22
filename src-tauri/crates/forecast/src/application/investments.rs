//! The use cases of the investments of the forecast: an investment added, changed, deleted and
//! listed by category, and the depreciation of each over the three years. Each write is journaled
//! as `forecast-investment` (`investment_journal.rs`), the investment the lead of its write.

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Ratio, Refusal};

use super::forecast::NO_FORECAST_MESSAGE;
use super::investment_journal::JOURNALED_INVESTMENT;
use super::ports::{
    ForecastReading, ForecastRepository, InvestmentReading, InvestmentRepository, NamedAddition,
};
use crate::domain::assumption::AssumptionSource;
use crate::domain::charge::Estimate;
use crate::domain::forecast::ForecastId;
use crate::domain::investment::{
    DepreciationOfTheYears, INVESTMENT_NAME_TAKEN_MESSAGE, Investment, InvestmentDescription,
    InvestmentField, InvestmentId, InvestmentOutcome, by_category,
};
use crate::domain::vat::default_vat_rate;

/// The message of an investment none has.
pub const UNKNOWN_INVESTMENT_MESSAGE: &str = "no investment of the forecast has this identifier";

type Written<T> = Result<T, Refusal<InvestmentOutcome>>;

fn refusal(outcome: InvestmentOutcome, message: &str) -> Refusal<InvestmentOutcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

fn unknown_investment() -> Refusal<InvestmentOutcome> {
    refusal(
        InvestmentOutcome::UnknownInvestment,
        UNKNOWN_INVESTMENT_MESSAGE,
    )
}

fn name_taken() -> Refusal<InvestmentOutcome> {
    refusal(InvestmentOutcome::NameTaken, INVESTMENT_NAME_TAKEN_MESSAGE)
}

/// What a write of the investments or of the financing goes through: the write unit.
pub struct InvestmentWritePorts<'a, U> {
    pub writes: &'a U,
}

fn name_taken_by_another(investments: &[Investment], investment: &Investment) -> bool {
    (investments.iter())
        .any(|other| other.id() != investment.id() && other.name() == investment.name())
}

/// The investment in the category of another, written as the first of them writes it, whatever
/// the case of its letters: one of the categories used, or a new one.
fn in_a_category_used(investments: &[Investment], investment: Investment) -> Investment {
    let used = (investments.iter())
        .filter(|other| other.id() != investment.id())
        .find(|other| other.category() == investment.category())
        .map(|other| other.category().clone());
    match used {
        Some(category) => investment.in_the_category_of(&category),
        None => investment,
    }
}

/// The investment a person adds, under the identifier the core made for it, and who adds it, as
/// the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddInvestmentRequest {
    pub id: InvestmentId,
    pub name: String,
    pub category: String,
    pub estimate: Estimate,
    pub source: AssumptionSource,
    pub note: Option<String>,
    pub depreciation_years: Option<u32>,
    /// In percent; none for the rate of VAT of an investment by default, 20 %.
    pub vat_rate: Option<Ratio>,
    pub actor: Actor,
}

/// Adds an investment to the forecast, after the others, in a category used, whatever the case of
/// its letters, or a new one, and records its creation in the change journal with every field, as
/// the lead of the write, both as one unit. Refused by the rules of an investment first
/// (`Investment::define`: `invalid_range` for a low estimate above the high one, an amount kept
/// outside them being kept), then a station without a forecast and a name another investment
/// has. Nothing is written on a refusal. Gives the investment.
pub async fn add_investment<U>(
    ports: InvestmentWritePorts<'_, U>,
    request: AddInvestmentRequest,
) -> Result<Written<Investment>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + InvestmentRepository<Error = U::Error>,
{
    let AddInvestmentRequest {
        id,
        name,
        category,
        estimate,
        source,
        note,
        depreciation_years,
        vat_rate,
        actor,
    } = request;
    // The forecast is read in the unit: until then, the investment is checked under none.
    let checked = match Investment::define(InvestmentDescription {
        id,
        forecast_id: ForecastId::from(uuid::Uuid::nil()),
        name,
        category,
        estimate,
        source,
        note,
        depreciation_years,
        vat_rate: vat_rate.unwrap_or_else(default_vat_rate),
    }) {
        Ok(investment) => investment,
        Err(refused) => return Ok(Err(refused)),
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(forecast) = stores.find_forecast_for_change().await? else {
            let no_forecast = refusal(InvestmentOutcome::NoForecast, NO_FORECAST_MESSAGE);
            return Ok(Outcome::Undo(Err(no_forecast)));
        };
        let investments = stores.find_investments_for_change().await?;
        let investment = checked.clone().in_the_forecast(forecast.id());
        let investment = in_a_category_used(&investments, investment);
        if name_taken_by_another(&investments, &investment)
            || stores.add_investment(&investment).await? == NamedAddition::NameTaken
        {
            return Ok(Outcome::Undo(Err(name_taken())));
        }
        let id = investment.id().to_string();
        let fields = &InvestmentField::ALL;
        entries.record_lead(JOURNALED_INVESTMENT.created(id, fields, &investment));
        Ok(Outcome::Commit(Ok(investment)))
    };
    ports.writes.run(&actor, work).await
}

/// What a person changes of an investment: only what is given changes. A note given as none is
/// taken away, a depreciation period given as none makes it not depreciated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvestmentChange {
    pub name: Option<String>,
    pub category: Option<String>,
    pub estimate: Option<Estimate>,
    pub source: Option<AssumptionSource>,
    pub note: Option<Option<String>>,
    pub depreciation_years: Option<Option<u32>>,
    /// In percent.
    pub vat_rate: Option<Ratio>,
}

/// An investment once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvestmentChanging {
    pub investment: Investment,
    pub changed_fields: Vec<InvestmentField>,
}

/// What changes of an investment, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeInvestmentRequest {
    pub id: InvestmentId,
    pub change: InvestmentChange,
    pub actor: Actor,
}

/// Changes what a change gives of an investment, a category given taken as one used is written,
/// and records in the change journal the fields whose value differs, each before and after, both
/// as one unit. Refused `unknown_investment`, then by the rules of an investment, then a name
/// another investment has. A change that changes nothing records nothing; a refused one writes
/// nothing.
pub async fn change_investment<U>(
    ports: InvestmentWritePorts<'_, U>,
    request: ChangeInvestmentRequest,
) -> Result<Written<InvestmentChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvestmentRepository<Error = U::Error>,
{
    let ChangeInvestmentRequest { id, change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let investments = stores.find_investments_for_change().await?;
        let Some(before) = investments.iter().find(|i| i.id() == id).cloned() else {
            return Ok(Outcome::Undo(Err(unknown_investment())));
        };
        let was = before.description();
        let after = match before.redefined(InvestmentDescription {
            name: change.name.clone().unwrap_or(was.name.clone()),
            category: change.category.clone().unwrap_or(was.category.clone()),
            estimate: change.estimate.clone().unwrap_or(was.estimate.clone()),
            source: change.source.unwrap_or(was.source),
            note: change.note.clone().unwrap_or(was.note.clone()),
            depreciation_years: change.depreciation_years.unwrap_or(was.depreciation_years),
            vat_rate: change.vat_rate.clone().unwrap_or(was.vat_rate),
            ..was
        }) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        let after = match change.category {
            Some(_) => in_a_category_used(&investments, after),
            None => after,
        };
        if name_taken_by_another(&investments, &after) {
            return Ok(Outcome::Undo(Err(name_taken())));
        }
        let changed_fields = before.fields_that_differ(&after);
        if changed_fields.is_empty() {
            return Ok(Outcome::Commit(Ok(InvestmentChanging {
                investment: before,
                changed_fields,
            })));
        }
        if !stores.replace_investment(&after).await? {
            return Ok(Outcome::Undo(Err(unknown_investment())));
        }
        let id = after.id().to_string();
        entries.record_lead(JOURNALED_INVESTMENT.changed(id, &changed_fields, &before, &after));
        Ok(Outcome::Commit(Ok(InvestmentChanging {
            investment: after,
            changed_fields,
        })))
    };
    ports.writes.run(&actor, work).await
}

/// The investment a person names, and who writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvestmentRequest {
    pub id: InvestmentId,
    pub actor: Actor,
}

/// Deletes an investment, and records its deletion in the change journal with every field, both
/// as one unit, so that the undo of the write brings it back under its identifier. Refused
/// `unknown_investment`, nothing written. Gives the investment as it was.
pub async fn delete_investment<U>(
    ports: InvestmentWritePorts<'_, U>,
    request: InvestmentRequest,
) -> Result<Written<Investment>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvestmentRepository<Error = U::Error>,
{
    let InvestmentRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let investments = stores.find_investments_for_change().await?;
        let Some(investment) = investments.into_iter().find(|i| i.id() == id) else {
            return Ok(Outcome::Undo(Err(unknown_investment())));
        };
        if !stores.remove_investment(id).await? {
            return Ok(Outcome::Undo(Err(unknown_investment())));
        }
        let told = JOURNALED_INVESTMENT.deleted(id.to_string(), &InvestmentField::ALL, &investment);
        entries.record_lead(told);
        Ok(Outcome::Commit(Ok(investment)))
    };
    ports.writes.run(&actor, work).await
}

/// The investments of the forecast, read outside any unit, by category: the categories in the
/// order the first investment of each was added, each category's in the order they were added.
pub async fn list_investments<R: InvestmentReading>(
    investments: &R,
) -> Result<Vec<Investment>, R::Error> {
    Ok(by_category(investments.list_investments().await?))
}

/// The depreciation of each investment, by category, each month of the three years from the first
/// month of the forecast (`DepreciationOfTheYears::of`); none before the forecast is started.
pub async fn read_depreciation_of_the_years<R, E>(
    forecast: &R,
) -> Result<Option<Vec<DepreciationOfTheYears>>, E>
where
    R: ForecastReading<Error = E> + InvestmentReading<Error = E>,
{
    let Some(started) = forecast.find_forecast().await? else {
        return Ok(None);
    };
    let investments = list_investments(forecast).await?;
    Ok(Some(DepreciationOfTheYears::of(
        started.first_month(),
        &investments,
    )))
}
