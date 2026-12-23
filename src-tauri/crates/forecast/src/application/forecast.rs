//! The use cases of the forecast: started, read and changed, each write journaled as `forecast`
//! with its fields `firstMonth`, `contributionRate`, `contributionBase`, `netPayAimedFor`,
//! `hours`, `changeOfTheSecondYear`, `changeOfTheThirdYear`, its calendar, `daysOpen` and
//! `seasons`, `ownContribution`, `purchasesVatRate` and `vatPeriod`, `month` or `quarter`, and
//! what the dossier says of the project, `presentation`, `activity`, `place`, `opening` and
//! `status`.

use comptoir_journal::{
    Actor, Entries, Journaled, Outcome, WriteFailure, WriteUnit, journaled_ratio,
};
use comptoir_kernel::{IdGenerator, Ratio, Refusal, StationTime};
use serde_json::{Value, json};

use super::charge_journal::JOURNALED_CHARGE;
use super::ports::{
    ChargeRepository, FixedChargesOfTheVenue, ForecastAddition, ForecastReading,
    ForecastRepository, NamedAddition,
};
use crate::domain::calendar::Season;
use crate::domain::charge::{Charge, ChargeField};
use crate::domain::forecast::{
    Forecast, ForecastChange, ForecastChanging, ForecastField, ForecastId, ForecastOutcome,
};
use crate::domain::month::Month;

/// The kind of object the forecast is in the change journal.
pub const FORECAST_OBJECT_KIND: &str = "forecast";

/// The message of a second start of the forecast.
pub const ALREADY_STARTED_MESSAGE: &str = "the station has started its forecast already";

/// The message of a change of a forecast the station has not started.
pub const NO_FORECAST_MESSAGE: &str = "the station has not started its forecast yet";

fn name_of(field: ForecastField) -> &'static str {
    match field {
        ForecastField::FirstMonth => "firstMonth",
        ForecastField::ContributionRate => "contributionRate",
        ForecastField::ContributionBase => "contributionBase",
        ForecastField::NetPayAimedFor => "netPayAimedFor",
        ForecastField::Hours => "hours",
        ForecastField::ChangeOfTheSecondYear => "changeOfTheSecondYear",
        ForecastField::ChangeOfTheThirdYear => "changeOfTheThirdYear",
        ForecastField::DaysOpen => "daysOpen",
        ForecastField::Seasons => "seasons",
        ForecastField::OwnContribution => "ownContribution",
        ForecastField::PurchasesVatRate => "purchasesVatRate",
        ForecastField::VatPeriod => "vatPeriod",
        ForecastField::Presentation => "presentation",
        ForecastField::Activity => "activity",
        ForecastField::Place => "place",
        ForecastField::Opening => "opening",
        ForecastField::Status => "status",
    }
}

/// The value of a setting as the change journal keeps it: the month as `2027-01`, a rate, an
/// amount in euros and a change in their exact wire form, `null` for none, the key of the base,
/// the hours as the list of the twelve months in their exact wire form, or `null`, the days open as
/// the list of the twelve months in their exact wire form, and the seasons as the list of the keys
/// of the twelve months, `null` for a month without one; the own contribution in euros; the rate
/// of VAT of the purchases in its exact wire form and the key of the period of the VAT; a text of
/// the project as it is kept, `null` for none.
fn value_of(forecast: &Forecast, field: ForecastField) -> Value {
    match field {
        ForecastField::FirstMonth => json!(forecast.first_month().to_string()),
        ForecastField::ContributionRate => journaled_ratio(forecast.contribution_rate()),
        ForecastField::ContributionBase => json!(forecast.contribution_base().key()),
        ForecastField::NetPayAimedFor => {
            journaled_ratio(forecast.net_pay_aimed_for().map(|pay| pay.euros()))
        }
        ForecastField::Hours => forecast.hours().map_or(Value::Null, |hours| {
            Value::Array(hours.iter().map(|h| journaled_ratio(Some(h))).collect())
        }),
        ForecastField::ChangeOfTheSecondYear => {
            journaled_ratio(Some(forecast.change_of_the_second_year()))
        }
        ForecastField::ChangeOfTheThirdYear => {
            journaled_ratio(Some(forecast.change_of_the_third_year()))
        }
        ForecastField::DaysOpen => Value::Array(
            (forecast.days_open().iter())
                .map(|days| journaled_ratio(Some(days)))
                .collect(),
        ),
        ForecastField::Seasons => Value::Array(
            (forecast.seasons().iter())
                .map(|season| season.map_or(Value::Null, |season| json!(season.key())))
                .collect(),
        ),
        ForecastField::OwnContribution => {
            journaled_ratio(Some(forecast.own_contribution().euros()))
        }
        ForecastField::PurchasesVatRate => journaled_ratio(Some(forecast.purchases_vat_rate())),
        ForecastField::VatPeriod => json!(forecast.vat_period().key()),
        ForecastField::Presentation
        | ForecastField::Activity
        | ForecastField::Place
        | ForecastField::Opening
        | ForecastField::Status => json!(forecast.project().text_of(field)),
    }
}

/// How the change journal tells the changes of the forecast.
pub const JOURNALED_FORECAST: Journaled<Forecast, ForecastField> = Journaled {
    object_kind: FORECAST_OBJECT_KIND,
    name_of,
    value_of,
};

/// Why starting the forecast is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StartForecastOutcome {
    /// `forecast_already_started`: the station has a forecast already.
    ForecastAlreadyStarted,
}

/// What starting the forecast goes through: the write unit, the time at the venue, whose today
/// tells the first month proposed, the identifiers of the charges it proposes, and the fixed
/// charges of the venue.
pub struct StartForecastPorts<'a, U, V> {
    pub writes: &'a U,
    pub station_time: &'a dyn StationTime,
    pub ids: &'a dyn IdGenerator,
    pub venue: &'a V,
}

/// The forecast started, under the identifier the core made, from its first month, January after
/// today at the venue for none, and who starts it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartForecastRequest {
    pub id: ForecastId,
    pub first_month: Option<Month>,
    pub actor: Actor,
}

/// Starts the forecast of a station that has none, from the month given or January after today at
/// the venue, without a contribution rate nor a pay aimed for, and records its creation in the
/// change journal as the lead of the write, both as one unit. It proposes one charge of each
/// month for each fixed charge of the venue, at what it counts for a month on the first day of
/// the forecast, estimated (`Charge::proposed`; decisions.md, "The choices of the tickets of M4",
/// 7), each added and recorded in the same write, so that its undo removes them with the
/// forecast; a fixed charge whose name another proposed has is left out. A station keeps one
/// forecast: a second start is refused, nothing written.
pub async fn start_forecast<U, V>(
    ports: StartForecastPorts<'_, U, V>,
    request: StartForecastRequest,
) -> Result<Result<Forecast, Refusal<StartForecastOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + ChargeRepository<Error = U::Error>,
    V: FixedChargesOfTheVenue<Error = U::Error>,
{
    let StartForecastRequest {
        id,
        first_month,
        actor,
    } = request;
    let first_month =
        first_month.unwrap_or_else(|| Month::january_after(ports.station_time.today()));
    let fixed = match first_month.first_day() {
        Some(day) => (ports.venue.fixed_charges_on(day).await).map_err(WriteFailure::Failed)?,
        None => Vec::new(),
    };
    let proposed: Vec<Charge> = (fixed.iter())
        .filter_map(|fixed| Charge::proposed(ports.ids.new_id().into(), id, fixed).ok())
        .collect();
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let forecast = Forecast::started(id, first_month);
        if stores.find_forecast_for_change().await?.is_some()
            || stores.add_forecast(&forecast).await? == ForecastAddition::AlreadyStarted
        {
            return Ok(Outcome::Undo(Err(already_started())));
        }
        let fields = &ForecastField::ALL;
        entries.record_lead(JOURNALED_FORECAST.created(id.to_string(), fields, &forecast));
        for charge in &proposed {
            if stores.add_charge(charge).await? == NamedAddition::Added {
                let fields = ChargeField::of_the_kind(charge.kind().key());
                let charge_id = charge.id().to_string();
                entries.record(JOURNALED_CHARGE.created(charge_id, &fields, charge));
            }
        }
        Ok(Outcome::Commit(Ok(forecast)))
    };
    ports.writes.run(&actor, work).await
}

fn already_started() -> Refusal<StartForecastOutcome> {
    Refusal {
        outcome: StartForecastOutcome::ForecastAlreadyStarted,
        message: ALREADY_STARTED_MESSAGE.to_string(),
    }
}

/// The forecast of the station, read outside any unit: none before it is started. What it misses
/// is `Forecast::missing`.
pub async fn read_forecast<R: ForecastReading>(forecast: &R) -> Result<Option<Forecast>, R::Error> {
    forecast.find_forecast().await
}

/// Why changing the forecast is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeForecastOutcome {
    /// `invalid_rate`: the contribution rate is below zero, or 100 % or more.
    InvalidRate,
    /// `invalid_amount`: the net pay aimed for, the hours of a month or the own contribution is
    /// below zero.
    InvalidAmount(ForecastField),
    /// `invalid_change`: the change of the sales of a year is below -100 %.
    InvalidChange(ForecastField),
    /// `invalid_days`: the days open of a month are not a whole or half number from 0 to the days
    /// of the month.
    InvalidDays,
    /// `invalid_vat_rate`: the rate of VAT of the purchases is below zero, or 100 % or more.
    InvalidVatRate,
    /// `month_not_in_the_year`: the month is not one of the first year of the forecast.
    MonthNotInTheYear,
    /// `no_forecast`: the station has not started its forecast.
    NoForecast,
}

impl ChangeForecastOutcome {
    /// The setting the refusal is about, when it is about one.
    pub fn field(self) -> Option<ForecastField> {
        match self {
            Self::InvalidRate => Some(ForecastField::ContributionRate),
            Self::InvalidAmount(field) | Self::InvalidChange(field) => Some(field),
            Self::InvalidDays => Some(ForecastField::DaysOpen),
            Self::InvalidVatRate => Some(ForecastField::PurchasesVatRate),
            Self::MonthNotInTheYear | Self::NoForecast => None,
        }
    }
}

impl From<ForecastOutcome> for ChangeForecastOutcome {
    fn from(outcome: ForecastOutcome) -> Self {
        match outcome {
            ForecastOutcome::InvalidRate => Self::InvalidRate,
            ForecastOutcome::InvalidAmount(field) => Self::InvalidAmount(field),
            ForecastOutcome::InvalidChange(field) => Self::InvalidChange(field),
            ForecastOutcome::InvalidDays => Self::InvalidDays,
            ForecastOutcome::InvalidVatRate => Self::InvalidVatRate,
        }
    }
}

/// What changing the forecast goes through: the write unit.
pub struct ChangeForecastPorts<'a, U> {
    pub writes: &'a U,
}

/// What changes of the forecast's settings, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeForecastRequest {
    /// Only the settings given change.
    pub change: ForecastChange,
    pub actor: Actor,
}

/// Changes the settings of the forecast that a change gives, and records in the change journal
/// the settings whose value differs, each with its value before and after, both as one unit. The
/// value before is read inside the unit, the forecast kept from any other change until it ends. A
/// change that gives every setting the value it had keeps nothing and records nothing; a refused
/// one writes nothing.
pub async fn change_forecast<U>(
    ports: ChangeForecastPorts<'_, U>,
    request: ChangeForecastRequest,
) -> Result<Result<ForecastChanging, Refusal<ChangeForecastOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error>,
{
    let ChangeForecastRequest { change, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        change_with_its_entry(stores, entries, change.clone()).await
    };
    ports.writes.run(&actor, work).await
}

/// Changes the settings of the forecast a change gives and records those that differ, as
/// `change_forecast` does, through the stores of a unit.
pub(super) async fn change_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    change: ForecastChange,
) -> Result<Outcome<Result<ForecastChanging, Refusal<ChangeForecastOutcome>>>, S::Error>
where
    S: ForecastRepository,
{
    let Some(before) = stores.find_forecast_for_change().await? else {
        return Ok(Outcome::Undo(Err(no_forecast())));
    };
    let changing = match before.changed_by(change) {
        Ok(changing) => changing,
        Err(refusal) => {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: refusal.outcome.into(),
                message: refusal.message,
            })));
        }
    };
    if changing.changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(ForecastChanging {
            forecast: before,
            changed_fields: Vec::new(),
        })));
    }
    if !stores.replace_forecast(&changing.forecast).await? {
        return Ok(Outcome::Undo(Err(no_forecast())));
    }
    let id = before.id().to_string();
    let fields = &changing.changed_fields;
    entries.record_lead(JOURNALED_FORECAST.changed(id, fields, &before, &changing.forecast));
    Ok(Outcome::Commit(Ok(changing)))
}

/// The message of a month outside the first year of the forecast.
pub const MONTH_NOT_IN_THE_YEAR_MESSAGE: &str =
    "the month is not one of the first year of the forecast";

/// A month of the calendar changed, by its month, to its days open, half days counted, and its
/// season, none for a month closed, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeMonthRequest {
    pub month: Month,
    pub days_open: Ratio,
    pub season: Option<Season>,
    pub actor: Actor,
}

/// Changes the days open and the season of a month of the first year, as `change_forecast` does
/// with the calendar: journaled as the change of the forecast's `daysOpen` and `seasons` that
/// differ, undone as it is. Refused `invalid_days` for days that are not a whole or half number
/// from 0 to the days of the month, `month_not_in_the_year` for a month outside the first year,
/// and `no_forecast`; a refused change writes nothing.
pub async fn change_month<U>(
    ports: ChangeForecastPorts<'_, U>,
    request: ChangeMonthRequest,
) -> Result<Result<ForecastChanging, Refusal<ChangeForecastOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error>,
{
    let ChangeMonthRequest {
        month,
        days_open,
        season,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = stores.find_forecast_for_change().await? else {
            return Ok(Outcome::Undo(Err(no_forecast())));
        };
        let Some(place) = before.place_of(month) else {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: ChangeForecastOutcome::MonthNotInTheYear,
                message: MONTH_NOT_IN_THE_YEAR_MESSAGE.to_string(),
            })));
        };
        let mut days = before.days_open().clone();
        let mut seasons = *before.seasons();
        days[place] = days_open.clone();
        seasons[place] = season;
        let change = ForecastChange {
            days_open: Some(days),
            seasons: Some(seasons),
            ..ForecastChange::default()
        };
        change_with_its_entry(stores, entries, change).await
    };
    ports.writes.run(&actor, work).await
}

pub(super) fn no_forecast() -> Refusal<ChangeForecastOutcome> {
    Refusal {
        outcome: ChangeForecastOutcome::NoForecast,
        message: NO_FORECAST_MESSAGE.to_string(),
    }
}
