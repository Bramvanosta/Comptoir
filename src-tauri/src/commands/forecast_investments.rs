//! The operations of the investments of the forecast (CPT-27.32): list the investments by category
//! as `Previsionnel-investissements` draws them, read one investment's inspector, and add, change
//! and delete an investment. Each figure and sentence is written here, an amount of a list to the
//! euro, and nothing is said "hors taxes" at a venue not subject to VAT (Q-1103). Each write
//! answers what the screen shows next.

use std::fmt::Display;

use comptoir_forecast::{
    AddInvestmentRequest, AssumptionSource, ChangeInvestmentRequest, Estimate, ForecastReading,
    Investment, InvestmentChange, InvestmentId, InvestmentOutcome, InvestmentReading,
    InvestmentRequest, InvestmentWritePorts, JOURNALED_INVESTMENT, VenueVat, add_investment,
    change_investment, delete_investment, list_investments, read_forecast,
};
use comptoir_journal::{WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, Ratio, Refusal, shown_amount_to_the_euro, shown_amount_value};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, database, no_forecast, number, on, percent, source_key,
    source_of, source_said, typed_percent,
};
use super::forecast_charges::{kept_said, lower_first, range_of, tone_of};
use super::input::{name_refused, typed_euros};
use crate::contract::{
    ErrorDto, ForecastLine, InvestmentAddition, InvestmentChangeGiven, InvestmentRow,
    InvestmentWritten, ShownInvestment, ShownInvestments, sentence_of,
};

/// The years of a depreciation, said: `5 ans`, `1 an`, `non amorti` for none.
fn depreciation_said(years: Option<u32>) -> String {
    match years {
        None => "non amorti".to_string(),
        Some(1) => "1 an".to_string(),
        Some(years) => format!("{years} ans"),
    }
}

/// A count and its noun, `9 postes`, `1 poste`.
fn items(count: usize) -> String {
    if count == 1 {
        "1 poste".to_string()
    } else {
        format!("{count} postes")
    }
}

/// The investments of the forecast, read together with whether the venue is subject to VAT.
struct InvestmentsRead {
    investments: Vec<Investment>,
    subject_to_vat: bool,
}

async fn investments_read<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<InvestmentsRead, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + InvestmentReading<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    if database(read_forecast(ports.unit).await)?.is_none() {
        return Err(no_forecast());
    }
    Ok(InvestmentsRead {
        investments: database(list_investments(ports.unit).await)?,
        subject_to_vat: database(ports.venue.venue_is_subject_to_vat().await)?,
    })
}

impl InvestmentsRead {
    fn vat_rate_shown(&self, investment: &Investment) -> Option<String> {
        self.subject_to_vat.then(|| percent(investment.vat_rate()))
    }

    fn row(&self, investment: &Investment) -> InvestmentRow {
        let source = investment.source();
        let category = investment.category().value().to_string();
        InvestmentRow {
            id: investment.id().to_string(),
            title: investment.name().value().to_string(),
            subtitle: format!("{category}, {}", lower_first(source_said(source))),
            category,
            range: range_of(investment.estimate()),
            value: kept_said(investment.kept(), source),
            value_tone: tone_of(source),
            depreciation_shown: depreciation_said(investment.depreciation_years()),
            note: investment.note().map(|note| note.value().to_string()),
            vat_rate_shown: self.vat_rate_shown(investment),
        }
    }

    fn listed(&self) -> ShownInvestments {
        let added = |amount: fn(&Estimate) -> &Amount| {
            (self.investments.iter()).fold(Amount::zero(), |sum, investment| {
                sum.plus(amount(investment.estimate()))
            })
        };
        let to_estimate = (self.investments.iter())
            .filter(|investment| investment.source() == AssumptionSource::ToEstimate)
            .count();
        let mut subtitle = items(self.investments.len());
        if to_estimate > 0 {
            subtitle.push_str(&format!(", {to_estimate} \u{E0} estimer"));
        }
        ShownInvestments {
            toolbar_subtitle: format!(
                "{} retenus, entre {} et {}",
                shown_amount_to_the_euro(&added(|estimate| &estimate.kept)),
                shown_amount_to_the_euro(&added(|estimate| &estimate.low)),
                shown_amount_to_the_euro(&added(|estimate| &estimate.high)),
            ),
            title: "Ce que tu ach\u{E8}tes".to_string(),
            subtitle,
            rows: self.investments.iter().map(|one| self.row(one)).collect(),
        }
    }

    /// One investment's inspector.
    fn inspector(&self, id: InvestmentId) -> Result<ShownInvestment, ErrorDto> {
        let Some(investment) = (self.investments.iter()).find(|investment| investment.id() == id)
        else {
            return Err(unknown_investment());
        };
        let estimate = investment.estimate();
        Ok(ShownInvestment {
            id: investment.id().to_string(),
            name: investment.name().value().to_string(),
            category: investment.category().value().to_string(),
            low: shown_amount_value(&estimate.low),
            high: shown_amount_value(&estimate.high),
            kept: shown_amount_value(&estimate.kept),
            source: source_key(investment.source()),
            source_shown: source_said(investment.source()).to_string(),
            depreciation_years: investment.depreciation_years(),
            per_year: investment.depreciation_years().map(|_| ForecastLine {
                label: "Par an".to_string(),
                detail: None,
                value: shown_amount_to_the_euro(&investment.depreciation_of_a_year()),
            }),
            note: investment.note().map(|note| note.value().to_string()),
            vat_rate: self.subject_to_vat.then(|| number(investment.vat_rate())),
            vat_rate_shown: self.vat_rate_shown(investment),
        })
    }
}

fn unknown_investment() -> ErrorDto {
    ErrorDto::UnknownInvestment {
        message: sentence_of(comptoir_forecast::UNKNOWN_INVESTMENT_MESSAGE),
    }
}

/// The investments of the forecast by category, with their words and the toolbar's subtitle.
pub async fn list_investments_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ShownInvestments, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    Ok(investments_read(ports).await?.listed())
}

/// One investment's inspector: its amounts, its source, its depreciation, its note and its rate of
/// VAT.
pub async fn read_investment_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownInvestment, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    investments_read(ports).await?.inspector(id.into())
}

async fn written_investment<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: InvestmentId,
) -> Result<InvestmentWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + InvestmentReading<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = investments_read(ports).await?;
    Ok(InvestmentWritten {
        investment: read.inspector(id)?,
        investments: read.listed(),
    })
}

/// A refusal of an investment as the typed error, on its field, the name and the category typed
/// telling why each is refused.
fn investment_refused(
    refusal: &Refusal<InvestmentOutcome>,
    typed_name: &str,
    typed_category: &str,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        InvestmentOutcome::InvalidName => name_refused("name", typed_name, &refusal.message),
        InvestmentOutcome::InvalidCategory => {
            name_refused("category", typed_category, &refusal.message)
        }
        InvestmentOutcome::InvalidNote => ErrorDto::invalid_input("note", &refusal.message),
        InvestmentOutcome::InvalidAmount(field) => ErrorDto::InvalidAmount {
            message,
            data: on((JOURNALED_INVESTMENT.name_of)(field)),
        },
        InvestmentOutcome::InvalidRange => ErrorDto::InvalidRange {
            message,
            data: on("low"),
        },
        InvestmentOutcome::InvalidDepreciation => ErrorDto::InvalidDepreciation {
            message,
            data: on("depreciationYears"),
        },
        InvestmentOutcome::InvalidVatRate => ErrorDto::InvalidVatRate {
            message,
            data: on("vatRate"),
        },
        InvestmentOutcome::NameTaken => ErrorDto::NameTaken {
            message,
            data: on("name"),
        },
        InvestmentOutcome::NoForecast => ErrorDto::NoForecast { message },
        InvestmentOutcome::UnknownInvestment => ErrorDto::UnknownInvestment { message },
    }
}

/// What a write of an investment did, or its refusal as the typed error.
fn investment_written<T, E: Display>(
    done: Result<Result<T, Refusal<InvestmentOutcome>>, WriteFailure<E>>,
    typed_name: &str,
    typed_category: &str,
) -> Result<T, ErrorDto> {
    database(done)?.map_err(|refusal| investment_refused(&refusal, typed_name, typed_category))
}

fn vat_rate_of(text: &str) -> Result<Ratio, ErrorDto> {
    typed_percent("vatRate", text)
}

/// Adds an investment as typed, and answers the investments listed again with its inspector.
pub async fn add_investment_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    addition: InvestmentAddition,
) -> Result<InvestmentWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = AddInvestmentRequest {
        id: ports.ids.new_id().into(),
        name: addition.name.clone(),
        category: addition.category.clone(),
        estimate: Estimate {
            low: typed_euros("low", &addition.low)?,
            kept: typed_euros("kept", &addition.kept)?,
            high: typed_euros("high", &addition.high)?,
        },
        source: source_of(addition.source),
        note: addition.note,
        depreciation_years: addition.depreciation_years,
        vat_rate: addition.vat_rate.as_deref().map(vat_rate_of).transpose()?,
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    let done = add_investment(writes, request).await;
    let investment = investment_written(done, &addition.name, &addition.category)?;
    written_investment(ports, investment.id()).await
}

/// Changes the fields given of an investment, each as typed, an amount given keeping the others
/// of its estimate, and answers the investments listed again with its inspector.
pub async fn change_investment_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    change: InvestmentChangeGiven,
) -> Result<InvestmentWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let id = InvestmentId::from(id);
    let typed =
        |field: &str, text: Option<&String>| text.map(|text| typed_euros(field, text)).transpose();
    let (low, kept, high) = (
        typed("low", change.low.as_ref())?,
        typed("kept", change.kept.as_ref())?,
        typed("high", change.high.as_ref())?,
    );
    let estimate = if low.is_none() && kept.is_none() && high.is_none() {
        None
    } else {
        let investments = database(list_investments(ports.unit).await)?;
        let Some(before) = investments.iter().find(|investment| investment.id() == id) else {
            return Err(unknown_investment());
        };
        let was = before.estimate().clone();
        Some(Estimate {
            low: low.unwrap_or(was.low),
            kept: kept.unwrap_or(was.kept),
            high: high.unwrap_or(was.high),
        })
    };
    let (typed_name, typed_category) = (
        change.name.clone().unwrap_or_default(),
        change.category.clone().unwrap_or_default(),
    );
    let request = ChangeInvestmentRequest {
        id,
        change: InvestmentChange {
            name: change.name,
            category: change.category,
            estimate,
            source: change.source.map(source_of),
            note: change.note,
            depreciation_years: change.depreciation_years,
            vat_rate: change.vat_rate.as_deref().map(vat_rate_of).transpose()?,
        },
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    let done = change_investment(writes, request).await;
    investment_written(done, &typed_name, &typed_category)?;
    written_investment(ports, id).await
}

/// Deletes an investment at once, undone from its banner or from Activité, and answers the
/// investments listed again.
pub async fn delete_investment_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownInvestments, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = InvestmentRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    investment_written(delete_investment(writes, request).await, "", "")?;
    list_investments_inner(ports).await
}
