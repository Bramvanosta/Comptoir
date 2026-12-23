//! The operations of the investments and the financing of the forecast (CPT-27.32): list the
//! investments by category as `Previsionnel-investissements` draws them, read one investment's
//! inspector, and add, change and delete an investment; read the financing as
//! `Previsionnel-financement` draws it, the own contribution, the loans and the aids and the start,
//! and one loan's inspector with what it costs; change the own contribution, add, change and
//! delete a loan or an aid. Each figure and sentence is written here, an amount of a list to the
//! euro, and nothing is said "hors taxes" at a venue not subject to VAT (Q-1103). Each write
//! answers what the screen shows next.

use std::fmt::Display;

use comptoir_forecast::{
    AddFinancingRequest, AddInvestmentRequest, AssumptionSource, ChangeFinancingRequest,
    ChangeForecastPorts, ChangeForecastRequest, ChangeInvestmentRequest, Charge, ChargeKind,
    ChargeReading, Estimate, Financing, FinancingChange, FinancingId, FinancingKind,
    FinancingKindKey, FinancingOutcome, FinancingReading, FinancingRequest, Forecast,
    ForecastChange, ForecastReading, InTheScenario, Investment, InvestmentChange, InvestmentId,
    InvestmentOutcome, InvestmentReading, InvestmentRequest, InvestmentWritePorts,
    JOURNALED_FINANCING, JOURNALED_INVESTMENT, Month, ScenarioReading, TheStart, VenueVat,
    add_financing, add_investment, change_financing, change_forecast, change_investment,
    delete_financing, delete_investment, list_charges, list_financing, list_investments,
    read_forecast, read_the_start,
};
use comptoir_journal::{WriteFailure, WriteUnit};
use comptoir_kernel::{
    Amount, Ratio, Refusal, Sign, shown_amount, shown_amount_to_the_euro, shown_amount_value,
};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, database, forecast_refused, in_the_scenario_of,
    month_name, month_said, no_forecast, number, on, percent, source_key, source_of, source_said,
    typed_month, typed_percent,
};
use super::forecast_charges::{
    MONTHS_OF_THE_THREE_YEARS, kept_said, lower_first, month_short, range_of, tone_of,
};
use super::input::{name_refused, typed_euros};
use crate::contract::{
    AidAddition, AidChangeGiven, ChangeMonthShown, ErrorDto, ExactFigureLine, ExactFinancing,
    ExactFinancingRow, ExactInvestment, ExactInvestments, ExactListedInvestment, ExactLoan,
    FinancingRow, FinancingRowOf, ForecastLine, InvestmentAddition, InvestmentChangeGiven,
    InvestmentRow, InvestmentWritten, LoanAddition, LoanChangeGiven, LoanWritten,
    Ratio as ExactRatio, ShownAid, ShownFinancing, ShownInvestment, ShownInvestments, ShownLoan,
    TheStartShown, WhatPaysTheStart, WithExact, sentence_of,
};

/// The years of a depreciation, said: `5 ans`, `1 an`, `non amorti` for none.
pub(super) fn depreciation_said(years: Option<u32>) -> String {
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

/// The investments read on `read`, the base scenario or a scenario.
async fn investments_read<R, U, P, V, N, E>(
    read: &R,
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<InvestmentsRead, ErrorDto>
where
    R: ForecastReading<Error = E> + InvestmentReading<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    if database(read_forecast(read).await)?.is_none() {
        return Err(no_forecast());
    }
    Ok(InvestmentsRead {
        investments: database(list_investments(read).await)?,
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

    /// The exact amounts of the investments listed: those kept, low and high added, and each
    /// one kept.
    fn exact_listed(&self) -> ExactInvestments {
        let added = |amount: fn(&Estimate) -> &Amount| {
            let sum = (self.investments.iter()).fold(Amount::zero(), |sum, investment| {
                sum.plus(amount(investment.estimate()))
            });
            ExactRatio::of(sum.euros())
        };
        ExactInvestments {
            kept: added(|estimate| &estimate.kept),
            low: added(|estimate| &estimate.low),
            high: added(|estimate| &estimate.high),
            investments: (self.investments.iter())
                .map(|investment| ExactListedInvestment {
                    kept: ExactRatio::of(investment.kept().euros()),
                })
                .collect(),
        }
    }

    /// The exact depreciation a year of one investment, none when it is not depreciated.
    fn exact_investment(&self, id: InvestmentId) -> Result<ExactInvestment, ErrorDto> {
        let Some(investment) = (self.investments.iter()).find(|investment| investment.id() == id)
        else {
            return Err(unknown_investment());
        };
        Ok(ExactInvestment {
            per_year: (investment.depreciation_years())
                .map(|_| ExactRatio::of(investment.depreciation_of_a_year().euros())),
        })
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
    scenario: Option<Uuid>,
) -> Result<ShownInvestments, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    Ok(list_investments_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The investments as `list_investments_inner` lists them, with their exact amounts beside them
/// (CPT-27.17).
pub async fn list_investments_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownInvestments, ExactInvestments>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = in_the_scenario_of(ports.unit, scenario).await?;
    let read = investments_read(&read, ports).await?;
    Ok(WithExact {
        shown: read.listed(),
        exact: read.exact_listed(),
    })
}

/// One investment's inspector: its amounts, its source, its depreciation, its note and its rate of
/// VAT.
pub async fn read_investment_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<ShownInvestment, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    Ok(read_investment_with_exact_inner(ports, id, scenario)
        .await?
        .shown)
}

/// One investment's inspector as `read_investment_inner` reads it, with its exact depreciation a
/// year beside it (CPT-27.17).
pub async fn read_investment_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownInvestment, ExactInvestment>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>,
    U::Stores: ForecastStores<E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = in_the_scenario_of(ports.unit, scenario).await?;
    let read = investments_read(&read, ports).await?;
    Ok(WithExact {
        shown: read.inspector(id.into())?,
        exact: read.exact_investment(id.into())?,
    })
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
    let read = investments_read(&InTheScenario::base(ports.unit), ports).await?;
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
pub(super) fn investment_written<T, E: Display>(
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
    Ok(investments_read(&InTheScenario::base(ports.unit), ports)
        .await?
        .listed())
}

// ---------- the financing ----------

/// A duration of a loan, said: `5 ans`, `1 an`, `18 mois` for months that are no whole years.
fn duration_said(months: u32) -> String {
    match months {
        12 => "1 an".to_string(),
        months if months % 12 == 0 => format!("{} ans", months / 12),
        months => format!("{months} mois"),
    }
}

/// The minus of an amount taken from the account, as the screens of the forecast write it, the
/// amount after a space that never breaks (gap G-27.32-2).
const MINUS: &str = "\u{2212}\u{A0}";

/// The plus of an aid paid in its month, as the mockup writes it: `+ 1 500 €`.
const PLUS: &str = "+\u{A0}";

/// An amount taken from the account, as a line of the start writes it with the typographic minus
/// of the forecast: `− 12 500 €`, `0 €` for nothing.
fn taken(amount: &Amount) -> String {
    if amount.is_zero() {
        return shown_amount_to_the_euro(amount);
    }
    format!("{MINUS}{}", shown_amount_to_the_euro(amount))
}

/// What a loan's row says: its rate, its duration and its payment, and the month of its first
/// payment after a deferral: `sans intérêt sur 4 ans, 83 € par mois dès août 2027`.
pub(super) fn loan_said(forecast: &Forecast, financing: &Financing) -> String {
    let FinancingKind::Loan {
        yearly_rate,
        months,
        deferral,
        ..
    } = financing.kind()
    else {
        return String::new();
    };
    let Some(schedule) = financing.schedule(forecast.first_month()) else {
        return String::new();
    };
    let rate = if yearly_rate.is_zero() {
        "sans int\u{E9}r\u{EA}t".to_string()
    } else {
        percent(yearly_rate)
    };
    let mut said = format!(
        "{rate} sur {}, {} par mois",
        duration_said(*months),
        shown_amount_to_the_euro(&schedule.payment)
    );
    if *deferral > 0
        && let Some(first) = schedule.first_payment()
    {
        said.push_str(&format!(" d\u{E8}s {}", month_said(first.month)));
    }
    said
}

/// The forecast, its loans and aids, its charges and its start, read together.
struct FinancingRead {
    forecast: Forecast,
    financing: Vec<Financing>,
    charges: Vec<Charge>,
    start: TheStart,
}

/// The financing read on `read`, the base scenario or a scenario.
async fn financing_read<R, E>(read: &R) -> Result<FinancingRead, ErrorDto>
where
    R: ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    E: Display,
{
    let Some(forecast) = database(read_forecast(read).await)? else {
        return Err(no_forecast());
    };
    let Some(start) = database(read_the_start(read).await)? else {
        return Err(no_forecast());
    };
    Ok(FinancingRead {
        forecast,
        financing: database(list_financing(read).await)?,
        charges: database(list_charges(read).await)?,
        start,
    })
}

impl FinancingRead {
    /// The month an aid is paid in, said by its name in the first year, with its year past it:
    /// `avril`, `avril 2028`.
    fn aid_month_said(&self, month: Month) -> String {
        if self.forecast.months().contains(&month) {
            month_name(month).to_string()
        } else {
            month_said(month)
        }
    }

    /// What a loan's row says (`loan_said`).
    fn loan_said(&self, financing: &Financing) -> String {
        loan_said(&self.forecast, financing)
    }

    fn rows(&self) -> Vec<FinancingRow> {
        let own = FinancingRow {
            of: FinancingRowOf::OwnContribution,
            id: None,
            title: "Apport".to_string(),
            subtitle: "le tien".to_string(),
            value: shown_amount_to_the_euro(self.forecast.own_contribution()),
            interest_free: false,
        };
        let each = self.financing.iter().map(|financing| {
            let (of, subtitle, interest_free) = match financing.kind() {
                FinancingKind::Loan { yearly_rate, .. } => (
                    FinancingRowOf::Loan,
                    self.loan_said(financing),
                    yearly_rate.is_zero(),
                ),
                FinancingKind::Aid { month, .. } => (
                    FinancingRowOf::Aid,
                    format!(
                        "vers\u{E9}e en {}, rien \u{E0} rembourser",
                        self.aid_month_said(*month)
                    ),
                    false,
                ),
            };
            FinancingRow {
                of,
                id: Some(financing.id().to_string()),
                title: financing.name().value().to_string(),
                subtitle,
                value: shown_amount_to_the_euro(financing.amount()),
                interest_free,
            }
        });
        std::iter::once(own).chain(each).collect()
    }

    fn the_start(&self) -> TheStartShown {
        let start = &self.start;
        let names: Vec<String> = (self.charges.iter())
            .filter(|charge| matches!(charge.kind(), ChargeKind::Start { .. }))
            .map(|charge| lower_first(charge.name().value()))
            .collect();
        let line = |label: &str, detail: Option<String>, value: String| ForecastLine {
            label: label.to_string(),
            detail,
            value,
        };
        let left = start.left();
        TheStartShown {
            title: "Au d\u{E9}part".to_string(),
            lines: vec![
                line(
                    "Apport et pr\u{EA}ts",
                    None,
                    shown_amount_to_the_euro(&start.resources()),
                ),
                line(
                    "Investissements",
                    Some("ceux retenus".to_string()),
                    taken(&start.investments),
                ),
                line(
                    "D\u{E9}marrage",
                    (!names.is_empty()).then(|| names.join(", ")),
                    taken(&start.start),
                ),
            ],
            left: line(
                "Reste sur le compte au d\u{E9}part",
                None,
                shown_amount_to_the_euro(&left),
            ),
            left_below_zero: left.sign() == Sign::Negative,
            aids: (start.aids.iter())
                .filter_map(|(id, month, amount)| {
                    let aid = self.financing.iter().find(|one| one.id() == *id)?;
                    Some(line(
                        aid.name().value(),
                        Some(format!("vers\u{E9}e en {}", self.aid_month_said(*month))),
                        format!("{PLUS}{}", shown_amount_to_the_euro(amount)),
                    ))
                })
                .collect(),
        }
    }

    /// Each aid's inspector, in the order of the rows (gap G-27.32-1).
    fn aids(&self) -> Vec<ShownAid> {
        (self.financing.iter())
            .filter_map(|financing| {
                let FinancingKind::Aid { amount, month } = financing.kind() else {
                    return None;
                };
                Some(ShownAid {
                    id: financing.id().to_string(),
                    name: financing.name().value().to_string(),
                    subtitle: "Aide, rien \u{E0} rembourser".to_string(),
                    amount: shown_amount_value(amount),
                    month: month.to_string(),
                    month_shown: month_short(*month),
                    source: source_key(financing.source()),
                    source_shown: source_said(financing.source()).to_string(),
                    note: financing.note().map(|note| note.value().to_string()),
                })
            })
            .collect()
    }

    /// The months an aid may be paid in: the 36 of the three years from the first month.
    fn month_choices(&self) -> Vec<ChangeMonthShown> {
        let first = self.forecast.first_month();
        (0..MONTHS_OF_THE_THREE_YEARS)
            .filter_map(|at| first.after(at))
            .map(|month| ChangeMonthShown {
                month: month.to_string(),
                shown: month_short(month),
            })
            .collect()
    }

    fn shown(&self) -> ShownFinancing {
        ShownFinancing {
            own_contribution: shown_amount_value(self.forecast.own_contribution()),
            aids: self.aids(),
            month_choices: self.month_choices(),
            toolbar_subtitle: format!(
                "{} de besoins au d\u{E9}part",
                shown_amount_to_the_euro(&self.start.needs())
            ),
            what_pays: WhatPaysTheStart {
                title: "Ce qui le paie".to_string(),
                subtitle: "apport, pr\u{EA}ts et aides".to_string(),
                rows: self.rows(),
            },
            start: self.the_start(),
        }
    }

    /// The exact values of the financing: the needs, the own contribution, each loan and aid with
    /// the payment of a loan, each line of the start with its sign as written, what is left and
    /// each aid in its month.
    fn exact(&self) -> ExactFinancing {
        let exact = |amount: &Amount| ExactRatio::of(amount.euros());
        let start = &self.start;
        let line = |label: &str, amount: &Amount| ExactFigureLine {
            label: label.to_string(),
            value: exact(amount),
        };
        ExactFinancing {
            needs: exact(&start.needs()),
            own_contribution: exact(self.forecast.own_contribution()),
            financing: (self.financing.iter())
                .map(|financing| ExactFinancingRow {
                    id: financing.id().to_string(),
                    amount: exact(financing.amount()),
                    payment: (financing.schedule(self.forecast.first_month()))
                        .map(|schedule| exact(&schedule.payment)),
                })
                .collect(),
            start: vec![
                line("Apport et pr\u{EA}ts", &start.resources()),
                line("Investissements", &Amount::zero().minus(&start.investments)),
                line("D\u{E9}marrage", &Amount::zero().minus(&start.start)),
            ],
            left: exact(&start.left()),
            aids: (start.aids.iter())
                .filter_map(|(id, _, amount)| {
                    let aid = self.financing.iter().find(|one| one.id() == *id)?;
                    Some(line(aid.name().value(), amount))
                })
                .collect(),
        }
    }

    /// The exact payment and interest of one loan.
    fn exact_loan(&self, id: FinancingId) -> Result<ExactLoan, ErrorDto> {
        let schedule = (self.financing.iter())
            .find(|one| one.id() == id)
            .filter(|one| matches!(one.kind(), FinancingKind::Loan { .. }))
            .and_then(|one| one.schedule(self.forecast.first_month()))
            .ok_or_else(unknown_financing)?;
        Ok(ExactLoan {
            payment: ExactRatio::of(schedule.payment.euros()),
            interest: ExactRatio::of(schedule.interest().euros()),
        })
    }

    /// One loan's inspector, with what its schedule says it costs.
    fn loan(&self, id: FinancingId) -> Result<ShownLoan, ErrorDto> {
        let Some(financing) = self.financing.iter().find(|one| one.id() == id) else {
            return Err(unknown_financing());
        };
        let FinancingKind::Loan {
            amount,
            yearly_rate,
            months,
            deferral,
        } = financing.kind()
        else {
            return Err(unknown_financing());
        };
        let Some(schedule) = financing.schedule(self.forecast.first_month()) else {
            return Err(unknown_financing());
        };
        Ok(ShownLoan {
            id: financing.id().to_string(),
            name: financing.name().value().to_string(),
            subtitle: if yearly_rate.is_zero() {
                "Pr\u{EA}t sans int\u{E9}r\u{EA}t"
            } else {
                "Pr\u{EA}t avec int\u{E9}r\u{EA}ts"
            }
            .to_string(),
            amount: shown_amount_value(amount),
            yearly_rate: number(yearly_rate),
            months: *months,
            deferral: *deferral,
            payment: ForecastLine {
                label: "Par mois".to_string(),
                detail: (schedule.first_payment())
                    .map(|first| format!("d\u{E8}s {}", month_said(first.month))),
                value: shown_amount(&schedule.payment),
            },
            interest: ForecastLine {
                label: "Int\u{E9}r\u{EA}ts sur la dur\u{E9}e".to_string(),
                detail: None,
                value: shown_amount_to_the_euro(&schedule.interest()),
            },
            source: source_key(financing.source()),
            source_shown: source_said(financing.source()).to_string(),
            note: financing.note().map(|note| note.value().to_string()),
        })
    }
}

fn unknown_financing() -> ErrorDto {
    ErrorDto::UnknownFinancing {
        message: sentence_of(comptoir_forecast::UNKNOWN_FINANCING_MESSAGE),
    }
}

/// The financing of the forecast: the own contribution, the loans and the aids with their words,
/// the needs at the start and what is left on the account.
pub async fn read_financing_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownFinancing, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    Ok(read_financing_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The financing as `read_financing_inner` reads it, with the exact values of its figures beside
/// it (CPT-27.17).
pub async fn read_financing_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownFinancing, ExactFinancing>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let read = in_the_scenario_of(ports.unit, scenario).await?;
    let read = financing_read(&read).await?;
    Ok(WithExact {
        shown: read.shown(),
        exact: read.exact(),
    })
}

/// One loan's inspector: its amount, its rate, its months and its deferral, its payment and its
/// interest as its schedule gives them.
pub async fn read_loan_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<ShownLoan, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    Ok(read_loan_with_exact_inner(ports, id, scenario).await?.shown)
}

/// One loan's inspector as `read_loan_inner` reads it, with its exact payment and interest beside
/// it (CPT-27.17).
pub async fn read_loan_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownLoan, ExactLoan>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let read = in_the_scenario_of(ports.unit, scenario).await?;
    let read = financing_read(&read).await?;
    Ok(WithExact {
        shown: read.loan(id.into())?,
        exact: read.exact_loan(id.into())?,
    })
}

async fn written_loan<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: FinancingId,
) -> Result<LoanWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    E: Display,
{
    let read = financing_read(&InTheScenario::base(ports.unit)).await?;
    Ok(LoanWritten {
        loan: read.loan(id)?,
        financing: read.shown(),
    })
}

/// Changes the own contribution as typed, and answers the financing read again.
pub async fn change_own_contribution_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    amount: String,
) -> Result<ShownFinancing, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let request = ChangeForecastRequest {
        change: ForecastChange {
            own_contribution: Some(typed_euros("ownContribution", &amount)?),
            ..ForecastChange::default()
        },
        actor: ports.actor.clone(),
    };
    let writes = ChangeForecastPorts { writes: ports.unit };
    database(change_forecast(writes, request).await)?
        .map_err(|refusal| forecast_refused(&refusal, "daysOpen"))?;
    Ok(financing_read(&InTheScenario::base(ports.unit))
        .await?
        .shown())
}

/// A refusal of a loan or an aid as the typed error, on its field, the name typed telling why a
/// name is refused.
fn financing_refused(refusal: &Refusal<FinancingOutcome>, typed_name: &str) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        FinancingOutcome::InvalidName => name_refused("name", typed_name, &refusal.message),
        FinancingOutcome::InvalidNote => ErrorDto::invalid_input("note", &refusal.message),
        FinancingOutcome::InvalidAmount => ErrorDto::InvalidAmount {
            message,
            data: on("amount"),
        },
        FinancingOutcome::InvalidLoan(field) => ErrorDto::InvalidLoan {
            message,
            data: on((JOURNALED_FINANCING.name_of)(field)),
        },
        FinancingOutcome::InvalidMonth => ErrorDto::InvalidMonth {
            message,
            data: on("month"),
        },
        FinancingOutcome::NameTaken => ErrorDto::NameTaken {
            message,
            data: on("name"),
        },
        FinancingOutcome::NoForecast => ErrorDto::NoForecast { message },
        FinancingOutcome::UnknownFinancing => ErrorDto::UnknownFinancing { message },
    }
}

/// What a write of a loan or an aid did, or its refusal as the typed error.
pub(super) fn financing_written<T, E: Display>(
    done: Result<Result<T, Refusal<FinancingOutcome>>, WriteFailure<E>>,
    typed_name: &str,
) -> Result<T, ErrorDto> {
    database(done)?.map_err(|refusal| financing_refused(&refusal, typed_name))
}

/// The loan or the aid of an identifier, of the kind asked, refused `unknown_financing` when the
/// forecast holds none of that kind under it.
async fn financing_of_the_kind<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: FinancingId,
    kind: FinancingKindKey,
) -> Result<Financing, ErrorDto>
where
    U: FinancingReading<Error = E>,
    E: Display,
{
    let financing = database(list_financing(ports.unit).await)?;
    (financing.into_iter())
        .find(|one| one.id() == id && one.kind().key() == kind)
        .ok_or_else(unknown_financing)
}

/// Refuses `unknown_financing` unless the forecast holds a loan, or an aid, of the identifier, as
/// the deletion of a loan or of an aid refuses the other: what the assistant checks before it asks
/// to delete one (CPT-27.34).
pub async fn financing_of_the_kind_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    kind: FinancingKindKey,
) -> Result<(), ErrorDto>
where
    U: FinancingReading<Error = E>,
    E: Display,
{
    financing_of_the_kind(ports, id.into(), kind)
        .await
        .map(|_| ())
}

/// Adds a loan as typed, and answers the financing read again with its inspector.
pub async fn add_loan_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    addition: LoanAddition,
) -> Result<LoanWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let request = AddFinancingRequest {
        id: ports.ids.new_id().into(),
        name: addition.name.clone(),
        kind: FinancingKind::Loan {
            amount: typed_euros("amount", &addition.amount)?,
            yearly_rate: typed_percent("yearlyRate", &addition.yearly_rate)?,
            months: addition.months,
            deferral: addition.deferral,
        },
        source: source_of(addition.source),
        note: addition.note,
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    let loan = financing_written(add_financing(writes, request).await, &addition.name)?;
    written_loan(ports, loan.id()).await
}

/// Changes the fields given of a loan, each as typed, the others of its kind kept, and answers
/// the financing read again with its inspector.
pub async fn change_loan_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    change: LoanChangeGiven,
) -> Result<LoanWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let id = FinancingId::from(id);
    let before = financing_of_the_kind(ports, id, FinancingKindKey::Loan).await?;
    let FinancingKind::Loan {
        amount,
        yearly_rate,
        months,
        deferral,
    } = before.kind().clone()
    else {
        return Err(unknown_financing());
    };
    let of_its_kind = change.amount.is_some()
        || change.yearly_rate.is_some()
        || change.months.is_some()
        || change.deferral.is_some();
    let kind = if of_its_kind {
        Some(FinancingKind::Loan {
            amount: (change.amount.as_deref())
                .map(|text| typed_euros("amount", text))
                .transpose()?
                .unwrap_or(amount),
            yearly_rate: (change.yearly_rate.as_deref())
                .map(|text| typed_percent("yearlyRate", text))
                .transpose()?
                .unwrap_or(yearly_rate),
            months: change.months.unwrap_or(months),
            deferral: change.deferral.unwrap_or(deferral),
        })
    } else {
        None
    };
    let typed_name = change.name.clone().unwrap_or_default();
    let request = ChangeFinancingRequest {
        id,
        change: FinancingChange {
            name: change.name,
            kind,
            source: change.source.map(source_of),
            note: change.note,
        },
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    financing_written(change_financing(writes, request).await, &typed_name)?;
    written_loan(ports, id).await
}

/// Deletes a loan or an aid of the kind asked at once, undone from its banner or from Activité,
/// and answers the financing read again.
async fn delete_of_the_kind<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    kind: FinancingKindKey,
) -> Result<ShownFinancing, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let id = FinancingId::from(id);
    financing_of_the_kind(ports, id, kind).await?;
    let request = FinancingRequest {
        id,
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    financing_written(delete_financing(writes, request).await, "")?;
    Ok(financing_read(&InTheScenario::base(ports.unit))
        .await?
        .shown())
}

/// Deletes a loan at once, undone from its banner or from Activité, and answers the financing read
/// again.
pub async fn delete_loan_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownFinancing, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    delete_of_the_kind(ports, id, FinancingKindKey::Loan).await
}

/// Adds an aid as typed, and answers the financing read again.
pub async fn add_aid_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    addition: AidAddition,
) -> Result<ShownFinancing, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let request = AddFinancingRequest {
        id: ports.ids.new_id().into(),
        name: addition.name.clone(),
        kind: FinancingKind::Aid {
            amount: typed_euros("amount", &addition.amount)?,
            month: typed_month("month", &addition.month)?,
        },
        source: source_of(addition.source),
        note: addition.note,
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    financing_written(add_financing(writes, request).await, &addition.name)?;
    Ok(financing_read(&InTheScenario::base(ports.unit))
        .await?
        .shown())
}

/// Changes the fields given of an aid, each as typed, the others of its kind kept, and answers the
/// financing read again.
pub async fn change_aid_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    change: AidChangeGiven,
) -> Result<ShownFinancing, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let id = FinancingId::from(id);
    let before = financing_of_the_kind(ports, id, FinancingKindKey::Aid).await?;
    let FinancingKind::Aid { amount, month } = before.kind().clone() else {
        return Err(unknown_financing());
    };
    let kind = if change.amount.is_some() || change.month.is_some() {
        Some(FinancingKind::Aid {
            amount: (change.amount.as_deref())
                .map(|text| typed_euros("amount", text))
                .transpose()?
                .unwrap_or(amount),
            month: (change.month.as_deref())
                .map(|text| typed_month("month", text))
                .transpose()?
                .unwrap_or(month),
        })
    } else {
        None
    };
    let typed_name = change.name.clone().unwrap_or_default();
    let request = ChangeFinancingRequest {
        id,
        change: FinancingChange {
            name: change.name,
            kind,
            source: change.source.map(source_of),
            note: change.note,
        },
        actor: ports.actor.clone(),
    };
    let writes = InvestmentWritePorts { writes: ports.unit };
    financing_written(change_financing(writes, request).await, &typed_name)?;
    Ok(financing_read(&InTheScenario::base(ports.unit))
        .await?
        .shown())
}

/// Deletes an aid at once, undone from its banner or from Activité, and answers the financing read
/// again.
pub async fn delete_aid_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownFinancing, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + InvestmentReading<Error = E>
        + ChargeReading<Error = E>
        + FinancingReading<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    delete_of_the_kind(ports, id, FinancingKindKey::Aid).await
}

/// The Tauri commands of the investments and the financing of the forecast, each its operation on
/// the forecast of the application read with Purchasing, Recipes and the venue.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        AidAddition, AidChangeGiven, ErrorDto, InvestmentAddition, InvestmentChangeGiven,
        InvestmentWritten, LoanAddition, LoanChangeGiven, LoanWritten, ShownFinancing,
        ShownInvestment, ShownInvestments, ShownLoan,
    };
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The investments by category.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_investments(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownInvestments, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::list_investments_inner(&ports, scenario).await
        })
    }

    /// One investment's inspector.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_investment(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        scenario: Option<Uuid>,
    ) -> Result<ShownInvestment, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_investment_inner(&ports, id, scenario).await
        })
    }

    /// Adds an investment.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_investment(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        addition: InvestmentAddition,
    ) -> Result<InvestmentWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_investment_inner(&ports, addition).await
        })
    }

    /// Changes an investment.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_investment(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        change: InvestmentChangeGiven,
    ) -> Result<InvestmentWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_investment_inner(&ports, id, change).await
        })
    }

    /// Deletes an investment.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_investment(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownInvestments, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::delete_investment_inner(&ports, id).await
        })
    }

    /// The own contribution, the loans and the aids, and the start.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_financing(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownFinancing, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_financing_inner(&ports, scenario).await
        })
    }

    /// One loan's inspector.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_loan(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        scenario: Option<Uuid>,
    ) -> Result<ShownLoan, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_loan_inner(&ports, id, scenario).await
        })
    }

    /// Changes the own contribution.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_own_contribution(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        amount: String,
    ) -> Result<ShownFinancing, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_own_contribution_inner(&ports, amount).await
        })
    }

    /// Adds a loan.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_loan(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        addition: LoanAddition,
    ) -> Result<LoanWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_loan_inner(&ports, addition).await
        })
    }

    /// Changes a loan.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_loan(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        change: LoanChangeGiven,
    ) -> Result<LoanWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_loan_inner(&ports, id, change).await
        })
    }

    /// Deletes a loan.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_loan(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownFinancing, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::delete_loan_inner(&ports, id).await
        })
    }

    /// Adds an aid.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_aid(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        addition: AidAddition,
    ) -> Result<ShownFinancing, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_aid_inner(&ports, addition).await
        })
    }

    /// Changes an aid.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_aid(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        change: AidChangeGiven,
    ) -> Result<ShownFinancing, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_aid_inner(&ports, id, change).await
        })
    }

    /// Deletes an aid.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_aid(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownFinancing, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::delete_aid_inner(&ports, id).await
        })
    }
}
