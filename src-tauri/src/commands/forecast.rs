//! The operations of the forecast (CPT-27.21): read it, or what it needs before it starts; start
//! it and change its settings; list its sales with their words and read one sale's inspector; add,
//! change, switch and delete a sale; read its calendar and change a month of it. Each figure and
//! sentence is written here, amounts of a list to the euro, a price to the cent and a share to the
//! unit, and nothing is said "hors taxes" at a venue not subject to VAT (Q-1103). Each write
//! answers what the screen shows next.

use std::fmt::Display;

use comptoir_forecast::{
    AddSalePorts, AddSaleRequest, AssumptionSource, BasketLine, ChangeForecastOutcome,
    ChangeForecastPorts, ChangeForecastRequest, ChangeMonthRequest, ChangeSalePorts,
    ChangeSaleRequest, ChargeRepository, ContributionBase, DeletedForecastObject,
    FinancingRepository, FixedChargesOfTheVenue, Forecast, ForecastChange, ForecastReading,
    ForecastRepository, Helper, InTheScenario, InvestmentRepository, JOURNALED_FORECAST,
    JOURNALED_SALE, MarketAmount, MarketForecast, MarketPieces, MissingInAUnit, MissingReason,
    Month, Product, ProductsForTheForecast, Sale, SaleChange, SaleId, SaleOutcome, SaleReading,
    SaleRepository, SaleRequest, SaleUnit, SaleUnitPorts, SaleWay, SaleWritePorts, SalesOfTheYear,
    SalesOfTheYearPorts, ScenarioId, ScenarioReading, ScenarioRepository, Season, StaffRepository,
    StartForecastPorts, StartForecastRequest, SwitchMarketPorts, SwitchMarketRequest,
    UndoForecastDeletionRequest, UndoForecastWriteOutcome, UndoForecastWritePorts, VatPeriod,
    VenueVat, WayKind, add_sale, change_forecast, change_month, change_sale, delete_sale,
    in_the_scenario, list_sales, read_forecast, read_sale_unit, read_sales_of_the_year,
    start_forecast, switch_market, take_last_year_spread, undo_forecast_deletion,
};
use comptoir_journal::{
    Actor, DeletionReading, LatestWriteReading, WriteFailure, WriteToUndoReading, WriteUnit,
};
use comptoir_kernel::{
    AT_LEAST, Amount, IdGenerator, Ratio, Refusal, Sign, StationTime, shown_amount,
    shown_amount_in_a_sentence, shown_amount_to_the_euro, shown_amount_value, shown_count,
    shown_number, shown_number_to_the_unit, shown_percentage_to_the_unit, shown_quantity_value,
};
use uuid::Uuid;

use super::deletions::not_undone;
use super::input::{name_refused, typed_euros, typed_number, typed_number_in};
use super::undo::reason_of_the_undo;
use crate::contract::{
    AmountOverTheYearGiven, AmountOverTheYearShown, AssumptionSourceKey, ByMarketGiven,
    ByMarketShown, CalendarMonth, CalendarMonthChange, ContributionBaseKey, ErrorDto,
    ExactForecastSale, ExactForecastSales, ExactListedSale, ExactSaleLine, ExactSaleUnit,
    ForecastChangeGiven, ForecastLine, ForecastMissing, ForecastNeed, ForecastNeedKey,
    ForecastNotStarted, ForecastProductLine, ForecastSaleAddition, ForecastSaleChange,
    ForecastSaleWayShown, ForecastSaleWritten, ForecastStarted, GatheringGiven, GatheringShown,
    HelperShown, ListedForecastSale, MarketAmountGiven, MarketForecastKey, ProductKind,
    ProductLineGiven, Ratio as ExactRatio, RefusedField, SaleTagTone, SaleWayGiven, SaleWayKey,
    SeasonKey, ShownCalendar, ShownForecast, ShownForecastSale, ShownForecastSales, SoldProduct,
    UndoReason, VatPeriodKey, VisitorsAndBasketGiven, VisitorsAndBasketShown, WithExact,
    sentence_of,
};
use crate::forecast::{ForecastNeedsReading, WhatTheForecastNeeds};

/// The months of the year as a sentence names them, from January.
const MONTH_NAMES: [&str; 12] = [
    "janvier",
    "f\u{E9}vrier",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "ao\u{FB}t",
    "septembre",
    "octobre",
    "novembre",
    "d\u{E9}cembre",
];

/// The months of the year as the field of a month labels them, from January, as the mockups of
/// the forecast write them over the fields of each month.
const MONTH_LABELS: [&str; 12] = [
    "janv",
    "f\u{E9}vr",
    "mars",
    "avr",
    "mai",
    "juin",
    "juil",
    "ao\u{FB}t",
    "sept",
    "oct",
    "nov",
    "d\u{E9}c",
];

/// The months a gathering holds dates in from which it is said to hold them each month: every
/// month of a year open, a month closed aside.
const EACH_MONTH: usize = 11;

/// What a write of the forecast is refused when its month is not one, as the wire writes it.
const MONTH_MESSAGE: &str = "a month is written as the wire writes it, such as 2027-01";

/// What a list of the months of the first year holds: one value for each.
const TWELVE_MESSAGE: &str = "one value is given for each month of the first year";

/// The stores the forecast writes through, inside a unit: its objects, and the journal of the unit
/// its undo reads.
pub trait ForecastStores<E>:
    ForecastRepository<Error = E>
    + SaleRepository<Error = E>
    + ChargeRepository<Error = E>
    + StaffRepository<Error = E>
    + InvestmentRepository<Error = E>
    + FinancingRepository<Error = E>
    + ScenarioRepository<Error = E>
    + WriteToUndoReading<Error = E>
    + DeletionReading<Error = E>
    + LatestWriteReading<Error = E>
{
}

impl<E, S> ForecastStores<E> for S where
    S: ForecastRepository<Error = E>
        + SaleRepository<Error = E>
        + ChargeRepository<Error = E>
        + StaffRepository<Error = E>
        + InvestmentRepository<Error = E>
        + FinancingRepository<Error = E>
        + ScenarioRepository<Error = E>
        + WriteToUndoReading<Error = E>
        + DeletionReading<Error = E>
        + LatestWriteReading<Error = E>
{
}

/// What the operations of the forecast go through: its write unit, which reads it too, what gives
/// an identifier, the time at the venue, the actor of every write, the products of its channels,
/// the venue, and what it reads of the other contexts beside (`ForecastNeedsReading`).
pub struct ForecastOperationPorts<'a, U, P, V, N> {
    pub unit: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
    pub actor: &'a Actor,
    pub products: &'a P,
    pub venue: &'a V,
    pub around: &'a N,
}

/// The ports of the forecast as the application composes them on the states of a shell: the
/// Purchasing, Recipes, venue settings and forecast of the station, `$ports` bound to them for
/// `$body`. A macro, as the ports borrow each other.
#[macro_export]
macro_rules! forecast_ports {
    ($purchasing:expr, $recipes:expr, $venue:expr, $forecast:expr, |$ports:ident| $body:expr) => {{
        let (purchasing, recipes) = ($purchasing.ports().await, $recipes.ports());
        let venue_ports = $venue.ports().await;
        let costs = $crate::profitability::FullCostsPorts::of(
            $crate::profitability::CostsPorts::of(&purchasing, &recipes),
            &venue_ports,
        );
        let products = $crate::forecast::ProductsOfProfitability::of(&costs);
        let venue =
            $crate::forecast::VenueOfProfitability::of(venue_ports.unit, venue_ports.station_time);
        let around = $crate::forecast::NeedsOfProfitability::of(&costs);
        let forecast = $forecast.ports().await;
        let $ports = $crate::commands::ForecastOperationPorts {
            unit: forecast.unit,
            ids: forecast.ids,
            station_time: forecast.station_time,
            actor: forecast.actor,
            products: &products,
            venue: &venue,
            around: &around,
        };
        $body
    }};
}

/// A number as a field holds it and a sentence says it: `12`, `0,5`, `3 762`.
pub(super) fn number(value: &Ratio) -> String {
    shown_quantity_value(value)
}

/// A number of percent as a field shows it with its sign: `13 %`, `21,2 %`.
pub(super) fn percent(value: &Ratio) -> String {
    format!("{}\u{A0}%", number(value))
}

/// An amount below zero, as a line of a cost writes what it takes, with the typographic minus of
/// the forecast: `− 30,00 €`.
fn taken(amount: &Amount) -> String {
    let shown = shown_amount(&Amount::zero().minus(amount));
    match shown.strip_prefix('-') {
        Some(rest) => format!("\u{2212}\u{A0}{rest}"),
        None => shown,
    }
}

/// What the inspector says of the helper of a gathering, or of none: its description, then where
/// it is counted.
fn helper_said(helper: Option<&Helper>) -> String {
    const COUNTED: &str = "Compt\u{E9} dans le personnel.";
    match helper {
        None => format!("Si quelqu'un t'aide \u{E0} chaque date. {COUNTED}"),
        Some(Helper {
            description: Some(description),
            ..
        }) => format!("{description}. {COUNTED}"),
        Some(_) => COUNTED.to_string(),
    }
}

/// The name of a calendar month.
pub(super) fn month_name(month: Month) -> &'static str {
    let at = usize::try_from(month.month()).expect("a month fits a usize");
    MONTH_NAMES[at - 1]
}

/// The label of the field of a calendar month.
fn month_label(month: Month) -> &'static str {
    let at = usize::try_from(month.month()).expect("a month fits a usize");
    MONTH_LABELS[at - 1]
}

/// What the fields of an amount over the year are labelled by, the year of the forecast and the
/// one before it: `2027`, `2026, pour mémoire` and `Reprendre 2026` for a forecast that starts in
/// January; the first year and the year before it otherwise, the first year then spanning two.
fn years_of_an_amount(first_month: Month) -> (String, String, String) {
    if first_month.month() == 1 {
        let before = first_month.year() - 1;
        (
            first_month.year().to_string(),
            format!("{before}, pour m\u{E9}moire"),
            format!("Reprendre {before}"),
        )
    } else {
        (
            "Premi\u{E8}re ann\u{E9}e".to_string(),
            "L'ann\u{E9}e d'avant, pour m\u{E9}moire".to_string(),
            "Reprendre l'ann\u{E9}e d'avant".to_string(),
        )
    }
}

/// A month and its year as a sentence says it: `janvier 2027`.
pub(super) fn month_said(month: Month) -> String {
    format!("{} {}", month_name(month), month.year())
}

pub(super) fn database<T, E: Display>(read: Result<T, E>) -> Result<T, ErrorDto> {
    read.map_err(ErrorDto::database)
}

pub(super) fn on(field: &str) -> RefusedField {
    RefusedField {
        field: field.to_string(),
    }
}

pub(super) fn no_forecast() -> ErrorDto {
    ErrorDto::NoForecast {
        message: sentence_of(comptoir_forecast::NO_FORECAST_MESSAGE),
    }
}

fn unknown_scenario() -> ErrorDto {
    ErrorDto::UnknownScenario {
        message: sentence_of(comptoir_forecast::UNKNOWN_SCENARIO_MESSAGE),
    }
}

/// The forecast as a read takes it (CPT-27.24): the base scenario for none, or as the scenario of
/// the identifier changes it (`InTheScenario`); refused `unknown_scenario` when no scenario has it.
pub(super) async fn in_the_scenario_of<U, E>(
    unit: &U,
    scenario: Option<Uuid>,
) -> Result<InTheScenario<'_, U>, ErrorDto>
where
    U: ScenarioReading<Error = E>,
    E: Display,
{
    database(in_the_scenario(unit, scenario.map(ScenarioId::from)).await)?
        .map_err(|_| unknown_scenario())
}

// ---------- the forecast ----------

/// The forecast of the station, or what it needs before it starts; its settings as the base
/// scenario holds them, or as the scenario given changes them.
pub async fn read_forecast_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownForecast, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let read = in_the_scenario_of(ports.unit, scenario).await?;
    match database(read_forecast(&read).await)? {
        Some(forecast) => {
            let subject_to_vat = database(ports.venue.venue_is_subject_to_vat().await)?;
            Ok(ShownForecast::Started(started(&forecast, subject_to_vat)))
        }
        None => {
            let needs = database(ports.around.what_the_forecast_needs().await)?;
            let first_month = Month::january_after(ports.station_time.today());
            Ok(ShownForecast::NotStarted(not_started(&needs, first_month)))
        }
    }
}

fn need(key: ForecastNeedKey, title: &str, said: String, ready: bool) -> ForecastNeed {
    ForecastNeed {
        key,
        title: title.to_string(),
        said,
        ready,
        ready_shown: ready.then(|| "pr\u{EA}t".to_string()),
        action: None,
        recipe_id: None,
    }
}

/// What the forecast needs before it starts (`Previsionnel-vide`), each need ready or not.
fn not_started(needs: &WhatTheForecastNeeds, first_month: Month) -> ForecastNotStarted {
    let recipes_ready = needs.recipes > 0 && needs.recipes_at_full_cost == needs.recipes;
    let recipes = ForecastNeed {
        action: needs
            .first_incomplete_recipe
            .map(|_| "Voir la recette incompl\u{E8}te".to_string()),
        recipe_id: needs.first_incomplete_recipe.map(|id| id.to_string()),
        ..need(
            ForecastNeedKey::Recipes,
            "Recettes au co\u{FB}t complet",
            format!(
                "{} sur {}",
                shown_number(needs.recipes_at_full_cost),
                shown_number(needs.recipes)
            ),
            recipes_ready,
        )
    };
    let channels_ready = needs.channels > 0 && needs.prices > 0;
    let channels = ForecastNeed {
        action: (!channels_ready).then(|| "Voir les canaux".to_string()),
        ..need(
            ForecastNeedKey::Channels,
            "Canaux et prix de vente",
            format!(
                "{}, {}",
                shown_count(needs.channels, "canal", "canaux"),
                shown_count(needs.prices, "prix", "prix")
            ),
            channels_ready,
        )
    };
    let charges_ready = needs.fixed_charges_per_month.sign() == Sign::Positive;
    let charges = ForecastNeed {
        action: (!charges_ready).then(|| "Voir les charges".to_string()),
        ..need(
            ForecastNeedKey::FixedCharges,
            "Charges fixes",
            format!(
                "{} par mois",
                shown_amount_in_a_sentence(&needs.fixed_charges_per_month)
            ),
            charges_ready,
        )
    };
    let vat = if needs.subject_to_vat {
        need(
            ForecastNeedKey::Vat,
            "Avec TVA",
            "assujetti, dans \u{C9}tablissement".to_string(),
            true,
        )
    } else {
        need(
            ForecastNeedKey::Vat,
            "Sans TVA",
            "franchise en base, dans \u{C9}tablissement".to_string(),
            true,
        )
    };
    let contributions = ForecastNeed {
        action: Some("Les donner".to_string()),
        ..need(
            ForecastNeedKey::Contributions,
            "Tes cotisations et ta r\u{E9}mun\u{E9}ration",
            "un taux et un montant net \u{E0} donner".to_string(),
            false,
        )
    };
    ForecastNotStarted {
        toolbar_subtitle: "Aucun pr\u{E9}visionnel".to_string(),
        title: "Pas encore de pr\u{E9}visionnel".to_string(),
        text: concat!(
            "Il part des co\u{FB}ts de tes recettes, de tes canaux et de tes charges. ",
            "Tu ajoutes ce que tu penses vendre, tes investissements et ce que tu veux te verser."
        )
        .to_string(),
        start_label: format!("Commencer le pr\u{E9}visionnel {}", first_month.year()),
        first_month: first_month.to_string(),
        needs: vec![recipes, channels, charges, vat, contributions],
    }
}

fn base_key(base: ContributionBase) -> ContributionBaseKey {
    match base {
        ContributionBase::Turnover => ContributionBaseKey::Turnover,
        ContributionBase::Result => ContributionBaseKey::Result,
    }
}

fn period_key(period: VatPeriod) -> VatPeriodKey {
    match period {
        VatPeriod::Month => VatPeriodKey::Month,
        VatPeriod::Quarter => VatPeriodKey::Quarter,
    }
}

/// The settings of a forecast started.
fn started(forecast: &Forecast, subject_to_vat: bool) -> ForecastStarted {
    let name_of = JOURNALED_FORECAST.name_of;
    ForecastStarted {
        id: forecast.id().to_string(),
        first_month: forecast.first_month().to_string(),
        first_month_shown: month_said(forecast.first_month()),
        contribution_rate: forecast.contribution_rate().map(number),
        contribution_rate_shown: forecast.contribution_rate().map(percent),
        contribution_base: base_key(forecast.contribution_base()),
        net_pay_aimed_for: forecast.net_pay_aimed_for().map(shown_amount_value),
        net_pay_aimed_for_shown: forecast.net_pay_aimed_for().map(shown_amount_in_a_sentence),
        hours: forecast
            .hours()
            .map(|hours| hours.iter().map(number).collect()),
        change_of_the_second_year: number(forecast.change_of_the_second_year()),
        change_of_the_third_year: number(forecast.change_of_the_third_year()),
        own_contribution: shown_amount_value(forecast.own_contribution()),
        purchases_vat_rate: number(forecast.purchases_vat_rate()),
        vat_period: period_key(forecast.vat_period()),
        subject_to_vat,
        missing: (forecast.missing().into_iter())
            .map(|field| name_of(field).to_string())
            .collect(),
    }
}

/// Starts the forecast from the month given as the wire writes it (`2027-01`), or January after
/// today at the venue, and answers it.
pub async fn start_forecast_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    first_month: Option<String>,
) -> Result<ShownForecast, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let first_month = first_month
        .map(|text| typed_month("firstMonth", &text))
        .transpose()?;
    let start_ports = StartForecastPorts {
        writes: ports.unit,
        station_time: ports.station_time,
        ids: ports.ids,
        venue: ports.venue,
    };
    let request = StartForecastRequest {
        id: ports.ids.new_id().into(),
        first_month,
        actor: ports.actor.clone(),
    };
    database(start_forecast(start_ports, request).await)?.map_err(|refusal| {
        ErrorDto::ForecastAlreadyStarted {
            message: sentence_of(&refusal.message),
        }
    })?;
    read_forecast_inner(ports, None).await
}

pub(super) fn typed_month(field: &str, text: &str) -> Result<Month, ErrorDto> {
    Month::parse(text.trim()).ok_or_else(|| ErrorDto::invalid_input(field, MONTH_MESSAGE))
}

/// A refusal of a change of the forecast as the typed error, on its field; the days open of a
/// month on `days_field`.
pub(super) fn forecast_refused(
    refusal: &Refusal<ChangeForecastOutcome>,
    days_field: &str,
) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    let name_of = JOURNALED_FORECAST.name_of;
    match refusal.outcome {
        ChangeForecastOutcome::InvalidRate => ErrorDto::InvalidRate {
            message,
            data: on("contributionRate"),
        },
        ChangeForecastOutcome::InvalidAmount(field) => ErrorDto::InvalidAmount {
            message,
            data: on(name_of(field)),
        },
        ChangeForecastOutcome::InvalidChange(field) => ErrorDto::InvalidChange {
            message,
            data: on(name_of(field)),
        },
        ChangeForecastOutcome::InvalidDays => ErrorDto::InvalidDays {
            message,
            data: on(days_field),
        },
        ChangeForecastOutcome::InvalidVatRate => ErrorDto::InvalidVatRate {
            message,
            data: on("purchasesVatRate"),
        },
        ChangeForecastOutcome::MonthNotInTheYear => ErrorDto::MonthNotInTheYear {
            message,
            data: on("month"),
        },
        ChangeForecastOutcome::NoForecast => ErrorDto::NoForecast { message },
    }
}

pub(super) fn typed_percent(field: &str, text: &str) -> Result<Ratio, ErrorDto> {
    typed_number_in(field, text, "%")
}

/// The twelve values of the months of the first year, each read by `read`.
pub(super) fn twelve(
    field: &str,
    texts: &[String],
    read: impl Fn(&str, &str) -> Result<Ratio, ErrorDto>,
) -> Result<[Ratio; 12], ErrorDto> {
    let read: Vec<Ratio> = (texts.iter())
        .map(|text| read(field, text))
        .collect::<Result<_, _>>()?;
    read.try_into()
        .map_err(|_| ErrorDto::invalid_input(field, TWELVE_MESSAGE))
}

fn forecast_change_of(given: ForecastChangeGiven) -> Result<ForecastChange, ErrorDto> {
    let optional = |field: &str, text: Option<Option<String>>, read: fn(&str, &str) -> _| {
        text.map(|text| text.map(|text| read(field, &text)).transpose())
            .transpose()
    };
    Ok(ForecastChange {
        first_month: (given.first_month)
            .map(|text| typed_month("firstMonth", &text))
            .transpose()?,
        contribution_rate: optional("contributionRate", given.contribution_rate, typed_percent)?,
        contribution_base: given.contribution_base.map(|base| match base {
            ContributionBaseKey::Turnover => ContributionBase::Turnover,
            ContributionBaseKey::Result => ContributionBase::Result,
        }),
        net_pay_aimed_for: (given.net_pay_aimed_for)
            .map(|pay| {
                pay.map(|pay| typed_euros("netPayAimedFor", &pay))
                    .transpose()
            })
            .transpose()?,
        hours: (given.hours)
            .map(|hours| {
                hours
                    .map(|hours| {
                        twelve("hours", &hours, |field, text| {
                            typed_number_in(field, text, "h")
                        })
                    })
                    .transpose()
            })
            .transpose()?,
        change_of_the_second_year: (given.change_of_the_second_year)
            .map(|text| typed_percent("changeOfTheSecondYear", &text))
            .transpose()?,
        change_of_the_third_year: (given.change_of_the_third_year)
            .map(|text| typed_percent("changeOfTheThirdYear", &text))
            .transpose()?,
        days_open: None,
        seasons: None,
        own_contribution: (given.own_contribution)
            .map(|text| typed_euros("ownContribution", &text))
            .transpose()?,
        purchases_vat_rate: (given.purchases_vat_rate)
            .map(|text| typed_percent("purchasesVatRate", &text))
            .transpose()?,
        vat_period: given.vat_period.map(|period| match period {
            VatPeriodKey::Month => VatPeriod::Month,
            VatPeriodKey::Quarter => VatPeriod::Quarter,
        }),
        presentation: given.presentation.map(Some),
        activity: given.activity.map(Some),
        place: given.place.map(Some),
        opening: given.opening.map(Some),
        status: given.status.map(Some),
    })
}

/// Changes the settings given of the forecast, each as typed, and answers it.
pub async fn change_forecast_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    change: ForecastChangeGiven,
) -> Result<ShownForecast, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let change = forecast_change_of(change)?;
    let request = ChangeForecastRequest {
        change,
        actor: ports.actor.clone(),
    };
    let writes = ChangeForecastPorts { writes: ports.unit };
    database(change_forecast(writes, request).await)?
        .map_err(|refusal| forecast_refused(&refusal, "daysOpen"))?;
    read_forecast_inner(ports, None).await
}

// ---------- the sales ----------

pub(super) fn way_key(kind: WayKind) -> SaleWayKey {
    match kind {
        WayKind::VisitorsAndBasket => SaleWayKey::VisitorsAndBasket,
        WayKind::ByMarket => SaleWayKey::ByMarket,
        WayKind::Gathering => SaleWayKey::Gathering,
        WayKind::AmountOverTheYear => SaleWayKey::AmountOverTheYear,
    }
}

/// The way of a sale as the tag of the list says it.
pub(super) fn way_said(kind: WayKind) -> &'static str {
    match kind {
        WayKind::VisitorsAndBasket => "Fr\u{E9}quentation \u{D7} panier",
        WayKind::ByMarket => "Par march\u{E9}",
        WayKind::Gathering => "Rendez-vous",
        WayKind::AmountOverTheYear => "Montant sur l'ann\u{E9}e",
    }
}

pub(super) fn source_key(source: AssumptionSource) -> AssumptionSourceKey {
    match source {
        AssumptionSource::Measured => AssumptionSourceKey::Measured,
        AssumptionSource::Contract => AssumptionSourceKey::Contract,
        AssumptionSource::Quote => AssumptionSourceKey::Quote,
        AssumptionSource::Survey => AssumptionSourceKey::Survey,
        AssumptionSource::Estimated => AssumptionSourceKey::Estimated,
        AssumptionSource::ToEstimate => AssumptionSourceKey::ToEstimate,
    }
}

pub(super) fn source_of(key: AssumptionSourceKey) -> AssumptionSource {
    match key {
        AssumptionSourceKey::Measured => AssumptionSource::Measured,
        AssumptionSourceKey::Contract => AssumptionSource::Contract,
        AssumptionSourceKey::Quote => AssumptionSource::Quote,
        AssumptionSourceKey::Survey => AssumptionSource::Survey,
        AssumptionSourceKey::Estimated => AssumptionSource::Estimated,
        AssumptionSourceKey::ToEstimate => AssumptionSource::ToEstimate,
    }
}

/// A source as its pop-up names it.
pub(super) fn source_said(source: AssumptionSource) -> &'static str {
    match source {
        AssumptionSource::Measured => "Mesur\u{E9}",
        AssumptionSource::Contract => "Contrat",
        AssumptionSource::Quote => "Devis",
        AssumptionSource::Survey => "Sondage",
        AssumptionSource::Estimated => "Estim\u{E9}",
        AssumptionSource::ToEstimate => "\u{C0} estimer",
    }
}

/// The largest value of the months, zero for none.
fn most_of(values: &[Ratio]) -> Ratio {
    (values.iter()).fold(Ratio::zero(), |most, value| {
        if value.compare(&most) == Sign::Positive {
            value.clone()
        } else {
            most
        }
    })
}

fn sum_of<'a>(values: impl IntoIterator<Item = &'a Ratio>) -> Ratio {
    (values.into_iter()).fold(Ratio::zero(), |sum, value| sum.plus(value))
}

/// When a gathering holds its dates, as the list says it: each month, or its most dates a month
/// from the first month that holds one to the last (`2 par mois de mars à octobre`).
fn dates_said(dates: &[Ratio; 12], months: &[Month]) -> String {
    let held: Vec<usize> = (0..dates.len())
        .filter(|&at| dates[at].sign() == Sign::Positive)
        .collect();
    match (held.first(), held.last()) {
        _ if held.len() >= EACH_MONTH => "Chaque mois".to_string(),
        (Some(&first), Some(&last)) => format!(
            "{} par mois de {} \u{E0} {}",
            number(&most_of(dates)),
            month_name(months[first]),
            month_name(months[last])
        ),
        _ => "Aucune date".to_string(),
    }
}

/// What the list says of a sale beneath its name, as the mockups write it.
fn subtitle_of(sale: &Sale, unit: Option<&SaleUnit>, forecast: &Forecast) -> String {
    match sale.way() {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            ..
        } => {
            let basket = unit.map_or_else(Amount::zero, |unit| unit.value.clone());
            format!(
                "{} clients par jour l'hiver, {} l'\u{E9}t\u{E9}, panier de {}",
                number(visitors_in_winter),
                number(visitors_in_summer),
                shown_amount(&basket)
            )
        }
        SaleWay::ByMarket {
            pieces,
            one_amount,
            markets,
            ..
        } => {
            let each = match one_amount {
                Some(one) => shown_amount(&one.amount),
                None => format!(
                    "{} pi\u{E8}ces",
                    number(&sum_of(pieces.iter().map(|line| &line.pieces)))
                ),
            };
            format!(
                "{} par mois, {each} par march\u{E9}",
                number(&most_of(markets))
            )
        }
        SaleWay::Gathering {
            price_per_person,
            people_in_winter,
            people_in_summer,
            dates,
            ..
        } => {
            let people = if people_in_winter == people_in_summer {
                shown_with_people(people_in_winter)
            } else {
                format!(
                    "{} l'hiver, {} l'\u{E9}t\u{E9}",
                    number(people_in_winter),
                    number(people_in_summer)
                )
            };
            format!(
                "{}, {people}, \u{E0} {}",
                dates_said(dates, &forecast.months()),
                shown_amount_in_a_sentence(price_per_person)
            )
        }
        SaleWay::AmountOverTheYear { amount, shares, .. } => {
            let most = most_of(shares);
            let months = forecast.months();
            let busiest = (0..shares.len())
                .find(|&at| shares[at] == most)
                .unwrap_or(0);
            format!(
                "{} sur l'ann\u{E9}e, surtout en {}",
                shown_amount_in_a_sentence(amount),
                month_name(months[busiest])
            )
        }
    }
}

fn shown_with_people(people: &Ratio) -> String {
    let noun = if people.compare(&Ratio::from(2)) == Sign::Negative {
        "personne"
    } else {
        "personnes"
    };
    format!("{} {noun}", number(people))
}

/// The forecast, its sales, the unit of each and their first year, read together.
struct SalesRead {
    forecast: Forecast,
    sales: Vec<(Sale, Option<SaleUnit>)>,
    year: Option<SalesOfTheYear>,
}

/// The sales read on `read`, the base scenario or a scenario.
async fn sales_read<R, U, P, V, N, E>(
    read: &R,
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<SalesRead, ErrorDto>
where
    R: ForecastReading<Error = E> + SaleReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    E: Display,
{
    let Some(forecast) = database(read_forecast(read).await)? else {
        return Err(no_forecast());
    };
    let listed = database(list_sales(read).await)?;
    let mut sales = Vec::with_capacity(listed.len());
    for sale in listed {
        let unit_ports = SaleUnitPorts {
            sales: read,
            products: ports.products,
            venue: ports.venue,
        };
        let unit = database(read_sale_unit(unit_ports, sale.id()).await)?.ok();
        sales.push((sale, unit));
    }
    let year_ports = SalesOfTheYearPorts {
        forecast: read,
        products: ports.products,
        venue: ports.venue,
    };
    let year = database(read_sales_of_the_year(year_ports).await)?;
    Ok(SalesRead {
        forecast,
        sales,
        year,
    })
}

impl SalesRead {
    fn turnover_of(&self, id: SaleId) -> Amount {
        (self.year.as_ref())
            .and_then(|year| year.sale(id))
            .map_or_else(Amount::zero, |sale| sale.year().turnover)
    }

    /// The exact turnover of the first year and of each sale, in the order of the list.
    fn exact_listed(&self) -> ExactForecastSales {
        let total = (self.year.as_ref()).map_or_else(Amount::zero, SalesOfTheYear::turnover);
        ExactForecastSales {
            turnover: ExactRatio::of(total.euros()),
            sales: (self.sales.iter())
                .map(|(sale, _)| ExactListedSale {
                    turnover: ExactRatio::of(self.turnover_of(sale.id()).euros()),
                })
                .collect(),
        }
    }

    /// The exact figures of one sale's inspector: its turnover, its unit and each line of its
    /// basket or its market, a line no longer on the channel worth nothing as its line says.
    fn exact_inspector(&self, id: SaleId) -> Option<ExactForecastSale> {
        let (sale, unit) = self.sales.iter().find(|(sale, _)| sale.id() == id)?;
        let lines: Vec<(Uuid, Product)> = match sale.way() {
            SaleWay::VisitorsAndBasket { basket, .. } => (basket.iter())
                .map(|line| (Uuid::from(line.id), line.product))
                .collect(),
            SaleWay::ByMarket { pieces, .. } => (pieces.iter())
                .map(|line| (Uuid::from(line.id), line.product))
                .collect(),
            SaleWay::Gathering { .. } | SaleWay::AmountOverTheYear { .. } => Vec::new(),
        };
        let exact = |amount: &Amount| ExactRatio::of(amount.euros());
        Some(ExactForecastSale {
            turnover: exact(&self.turnover_of(id)),
            unit: unit.as_ref().map(|unit| ExactSaleUnit {
                value: exact(&unit.value),
                cost: exact(&unit.cost),
                working_time: unit.working_time.as_ref().map(ExactRatio::of),
                cost_rate: unit.cost_rate.as_ref().map(ExactRatio::of),
            }),
            lines: (lines.iter())
                .map(|(line_id, product)| {
                    let found = (unit.as_ref())
                        .and_then(|unit| unit.lines.iter().find(|line| line.product == *product));
                    let (value, cost) = found.map_or_else(
                        || (Amount::zero(), Amount::zero()),
                        |line| (line.value.clone(), line.cost.clone()),
                    );
                    ExactSaleLine {
                        id: line_id.to_string(),
                        value: exact(&value),
                        cost: exact(&cost),
                    }
                })
                .collect(),
        })
    }

    fn listed(&self) -> ShownForecastSales {
        let total = (self.year.as_ref()).map_or_else(Amount::zero, SalesOfTheYear::turnover);
        let first_month = self.forecast.first_month();
        let over = if first_month.month() == 1 {
            first_month.year().to_string()
        } else {
            "la premi\u{E8}re ann\u{E9}e".to_string()
        };
        ShownForecastSales {
            toolbar_subtitle: format!(
                "{} pr\u{E9}vus sur {over}",
                shown_amount_to_the_euro(&total)
            ),
            sales: (self.sales.iter())
                .map(|(sale, unit)| {
                    let kind = sale.way().kind();
                    let complete = unit.as_ref().is_some_and(SaleUnit::cost_is_complete);
                    ListedForecastSale {
                        id: sale.id().to_string(),
                        name: sale.name().value().to_string(),
                        subtitle: subtitle_of(sale, unit.as_ref(), &self.forecast),
                        way: way_key(kind),
                        tag: if complete {
                            way_said(kind).to_string()
                        } else {
                            "Co\u{FB}t incomplet".to_string()
                        },
                        tag_tone: if complete {
                            SaleTagTone::Outline
                        } else {
                            SaleTagTone::Warn
                        },
                        turnover: shown_amount_to_the_euro(&self.turnover_of(sale.id())),
                    }
                })
                .collect(),
        }
    }
}

/// The sales of the forecast with their words, and the toolbar's subtitle, of the base scenario
/// or of the scenario given.
pub async fn list_forecast_sales_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownForecastSales, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    Ok(list_forecast_sales_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The sales as `list_forecast_sales_inner` lists them, with the exact turnover of the first year
/// and of each sale beside them (CPT-27.17).
pub async fn list_forecast_sales_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownForecastSales, ExactForecastSales>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let read = in_the_scenario_of(ports.unit, scenario).await?;
    let read = sales_read(&read, ports).await?;
    Ok(WithExact {
        shown: read.listed(),
        exact: read.exact_listed(),
    })
}

/// The sales of the base scenario, as a write answers them.
async fn base_sales_read<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<SalesRead, ErrorDto>
where
    U: ForecastReading<Error = E> + SaleReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    E: Display,
{
    sales_read(&InTheScenario::base(ports.unit), ports).await
}

fn sold_product(product: Product) -> SoldProduct {
    match product {
        Product::Recipe(id) => SoldProduct {
            kind: ProductKind::Recipe,
            id: id.into(),
        },
        Product::Article(id) => SoldProduct {
            kind: ProductKind::Article,
            id: id.into(),
        },
    }
}

fn product_of(product: SoldProduct) -> Product {
    match product.kind {
        ProductKind::Recipe => Product::Recipe(product.id.into()),
        ProductKind::Article => Product::Article(product.id.into()),
    }
}

/// A cost, at least what it is when it leaves something out.
fn cost_said(cost: &Amount, complete: bool) -> String {
    if complete {
        shown_amount(cost)
    } else {
        format!("{AT_LEAST} {}", shown_amount(cost))
    }
}

/// The lines of a basket or of a market, each with the line it is in the sale and its quantity.
fn product_lines(
    unit: Option<&SaleUnit>,
    lines: &[(Uuid, Product, &Ratio)],
    with_the_quantity: bool,
) -> Vec<ForecastProductLine> {
    (lines.iter())
        .map(|(id, product, quantity)| {
            let found =
                unit.and_then(|unit| unit.lines.iter().find(|line| line.product == *product));
            let line = match found {
                Some(line) => ForecastLine {
                    label: if with_the_quantity {
                        format!("{} {}", number(quantity), line.name)
                    } else {
                        line.name.clone()
                    },
                    detail: Some(format!("co\u{FB}t {}", shown_amount(&line.cost))),
                    // A basket gives what its line brings, a market the price of one piece.
                    value: shown_amount(&if with_the_quantity {
                        line.value.clone()
                    } else {
                        (line.value)
                            .divided_by(&line.quantity)
                            .unwrap_or_else(|_| Amount::zero())
                    }),
                },
                None => ForecastLine {
                    label: number(quantity),
                    detail: Some("plus vendu sur ce canal".to_string()),
                    value: shown_amount(&Amount::zero()),
                },
            };
            ForecastProductLine {
                id: id.to_string(),
                product: sold_product(*product),
                quantity: number(quantity),
                line,
            }
        })
        .collect()
}

/// Why a cost leaves an item out, as a line says it.
pub(super) fn reason_said(reason: MissingReason) -> String {
    match reason {
        MissingReason::NoOffer => "aucune offre, donc aucun prix".to_string(),
        MissingReason::NoPrice => "aucun prix".to_string(),
        MissingReason::DoesNotConvert => "son prix ne se convertit pas".to_string(),
        MissingReason::NameWithoutAnAppliance { step } => {
            format!("appareil inconnu, \u{E9}tape {step}")
        }
        MissingReason::MissingSetting => "r\u{E9}glage sans valeur".to_string(),
    }
}

fn missing_of(unit: Option<&SaleUnit>) -> Vec<ForecastMissing> {
    let Some(unit) = unit else {
        return Vec::new();
    };
    (unit.missing.iter())
        .map(|missing| match missing {
            MissingInAUnit::Item { item, .. } => ForecastMissing {
                label: item.name.clone(),
                detail: match &item.recipe {
                    Some(recipe) => format!("{}, dans {}", reason_said(item.reason), recipe.name),
                    None => reason_said(item.reason),
                },
                article_id: item.article.map(|id| Uuid::from(id).to_string()),
            },
            MissingInAUnit::NoProductOnTheChannel(_) => ForecastMissing {
                label: "Co\u{FB}ts variables".to_string(),
                detail: "aucun produit sur ce canal".to_string(),
                article_id: None,
            },
            MissingInAUnit::ProductNotOnTheChannel(_) => ForecastMissing {
                label: "Un produit".to_string(),
                detail: "plus vendu sur ce canal".to_string(),
                article_id: None,
            },
            MissingInAUnit::Formula(_) => ForecastMissing {
                label: "Formule".to_string(),
                detail: "n'est plus une recette".to_string(),
                article_id: None,
            },
        })
        .collect()
}

/// One sale's inspector, from what was read.
async fn inspector<P: ProductsForTheForecast>(
    read: &SalesRead,
    id: SaleId,
    products: &P,
    channels: &[(Uuid, String)],
) -> Result<ShownForecastSale, ErrorDto>
where
    P::Error: Display,
{
    let Some((sale, unit)) = read.sales.iter().find(|(sale, _)| sale.id() == id) else {
        return Err(ErrorDto::UnknownSale {
            message: sentence_of(comptoir_forecast::UNKNOWN_SALE_MESSAGE),
        });
    };
    let unit = unit.as_ref();
    let complete = unit.is_some_and(SaleUnit::cost_is_complete);
    let channel_id = Uuid::from(sale.channel_id());
    let channel_name = (channels.iter())
        .find(|(id, _)| *id == channel_id)
        .map(|(_, name)| name.clone());
    let on_the_channel = format!("canal {}", channel_name.as_deref().unwrap_or(""));
    let figures = (read.year.as_ref())
        .and_then(|year| year.sale(id))
        .map(|sale| sale.year());
    let (subtitle, way) = match sale.way() {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => {
            let visitors = figures
                .as_ref()
                .and_then(|figures| figures.units.clone())
                .unwrap_or_else(Ratio::zero);
            let lines: Vec<(Uuid, Product, &Ratio)> = (basket.iter())
                .map(|line| (Uuid::from(line.id), line.product, &line.quantity))
                .collect();
            let (value, cost, minutes) = unit.map_or_else(
                || (Amount::zero(), Amount::zero(), Ratio::zero()),
                |unit| {
                    (
                        unit.value.clone(),
                        unit.cost.clone(),
                        unit.working_time.clone().unwrap_or_else(Ratio::zero),
                    )
                },
            );
            (
                "Fr\u{E9}quentation \u{D7} panier moyen".to_string(),
                ForecastSaleWayShown::VisitorsAndBasket(VisitorsAndBasketShown {
                    visitors_in_winter: number(visitors_in_winter),
                    visitors_in_summer: number(visitors_in_summer),
                    visitors_said: format!(
                        "{} clients sur les {} jours ouverts de l'ann\u{E9}e.",
                        number(&visitors),
                        number(&read.forecast.days_open_in_the_year())
                    ),
                    basket: product_lines(unit, &lines, true),
                    total: ForecastLine {
                        label: "Panier moyen".to_string(),
                        detail: Some(format!(
                            "co\u{FB}t {}, {} min de travail",
                            cost_said(&cost, complete),
                            number(&minutes)
                        )),
                        value: shown_amount(&value),
                    },
                }),
            )
        }
        SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            markets,
        } => {
            let lines: Vec<(Uuid, Product, &Ratio)> = (pieces.iter())
                .map(|line| (Uuid::from(line.id), line.product, &line.pieces))
                .collect();
            let placement_line = ForecastLine {
                label: "Emplacement".to_string(),
                detail: Some(format!("frais du {on_the_channel}")),
                value: taken(placement),
            };
            let totals = match one_amount {
                Some(one) => vec![
                    ForecastLine {
                        label: "Ventes".to_string(),
                        detail: None,
                        value: shown_amount(&one.amount),
                    },
                    ForecastLine {
                        label: "Co\u{FB}ts variables".to_string(),
                        detail: Some(shown_percentage_to_the_unit(&one.cost_rate)),
                        value: taken(
                            &(one.amount).times(
                                &one.cost_rate
                                    .divided_by(&Ratio::from(100))
                                    .unwrap_or_else(|_| Ratio::zero()),
                            ),
                        ),
                    },
                    placement_line,
                ],
                None => vec![
                    ForecastLine {
                        label: "Ventes".to_string(),
                        detail: Some(format!(
                            "{} pi\u{E8}ces",
                            number(&sum_of(pieces.iter().map(|line| &line.pieces)))
                        )),
                        value: shown_amount(
                            &unit.map_or_else(Amount::zero, |unit| unit.value.clone()),
                        ),
                    },
                    ForecastLine {
                        label: "Co\u{FB}t des recettes".to_string(),
                        detail: None,
                        value: taken(&unit.map_or_else(Amount::zero, |unit| unit.cost.clone())),
                    },
                    placement_line,
                ],
            };
            (
                format!("Par march\u{E9}, {on_the_channel}"),
                ForecastSaleWayShown::ByMarket(ByMarketShown {
                    as_one_amount: one_amount.is_some(),
                    pieces: product_lines(unit, &lines, false),
                    one_amount: one_amount
                        .as_ref()
                        .map(|one| shown_amount_value(&one.amount)),
                    cost_rate: (one_amount.as_ref())
                        .map(|one| shown_number_to_the_unit(&one.cost_rate)),
                    placement: shown_amount_value(placement),
                    markets: markets.iter().map(number).collect(),
                    lines: totals,
                }),
            )
        }
        SaleWay::Gathering {
            price_per_person,
            people_in_winter,
            people_in_summer,
            formula,
            dates,
            hours_per_date,
            helper,
        } => {
            let formula_name =
                database(products.cost_of_a_recipe(*formula).await)?.map(|cost| cost.name);
            let cost = unit.map_or_else(Amount::zero, |unit| unit.cost.clone());
            (
                format!("Rendez-vous, {on_the_channel}"),
                ForecastSaleWayShown::Gathering(GatheringShown {
                    price_per_person: shown_amount_value(price_per_person),
                    people_in_winter: number(people_in_winter),
                    people_in_summer: number(people_in_summer),
                    formula_id: Uuid::from(*formula).to_string(),
                    formula_name,
                    formula_said: format!(
                        "{} par personne, {} h de travail par date",
                        cost_said(&cost, complete),
                        number(hours_per_date)
                    ),
                    dates: dates.iter().map(number).collect(),
                    hours_per_date: number(hours_per_date),
                    helper: helper.as_deref().map(|helper| HelperShown {
                        name: helper.name.clone(),
                        description: helper.description.clone(),
                        cost_per_date: shown_amount_value(&helper.cost_per_date),
                    }),
                    helper_said: helper_said(helper.as_deref()),
                }),
            )
        }
        SaleWay::AmountOverTheYear {
            amount,
            shares,
            hours_per_100_euros,
            last_year_shares,
        } => {
            let rate = unit.and_then(|unit| unit.cost_rate.clone());
            let rate_said = rate.as_ref().map_or_else(
                || "\u{2013}".to_string(),
                |rate| {
                    let shown = shown_percentage_to_the_unit(rate);
                    if complete {
                        shown
                    } else {
                        format!("{AT_LEAST} {shown}")
                    }
                },
            );
            let (year_shown, last_year_shown, take_last_year) =
                years_of_an_amount(read.forecast.first_month());
            (
                format!("Montant sur l'ann\u{E9}e, {on_the_channel}"),
                ForecastSaleWayShown::AmountOverTheYear(AmountOverTheYearShown {
                    amount: shown_amount_value(amount),
                    year_shown,
                    last_year_shown,
                    take_last_year,
                    shares: shares.iter().map(number).collect(),
                    shares_total: format!(
                        "total {}",
                        shown_percentage_to_the_unit(&sum_of(shares.iter()))
                    ),
                    last_year_shares: last_year_shares
                        .as_deref()
                        .map(|shares| shares.iter().map(number).collect()),
                    hours_per_100_euros: number(hours_per_100_euros),
                    lines: vec![
                        ForecastLine {
                            label: "Co\u{FB}ts variables".to_string(),
                            detail: Some(format!("d'apr\u{E8}s les produits du {on_the_channel}")),
                            value: rate_said,
                        },
                        ForecastLine {
                            label: "Travail".to_string(),
                            detail: Some("pour 100 \u{20AC} vendus".to_string()),
                            value: format!("{} h", number(hours_per_100_euros)),
                        },
                    ],
                }),
            )
        }
    };
    Ok(ShownForecastSale {
        id: sale.id().to_string(),
        name: sale.name().value().to_string(),
        channel_id: channel_id.to_string(),
        channel_name,
        subtitle,
        way,
        turnover: shown_amount(&read.turnover_of(id)),
        source: source_key(sale.source()),
        source_shown: source_said(sale.source()).to_string(),
        note: sale.note().map(|note| note.value().to_string()),
        last_year: sale.last_year().map(shown_amount_value),
        missing: missing_of(unit),
    })
}

/// One sale's inspector: its fields, its unit with its lines and its total, its source and its
/// note, of the base scenario or of the scenario given.
pub async fn read_forecast_sale_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<ShownForecastSale, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    Ok(read_forecast_sale_with_exact_inner(ports, id, scenario)
        .await?
        .shown)
}

/// One sale's inspector as `read_forecast_sale_inner` reads it, with the exact values of its
/// turnover, its unit and its lines beside it (CPT-27.17).
pub async fn read_forecast_sale_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownForecastSale, ExactForecastSale>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let in_the_scenario = in_the_scenario_of(ports.unit, scenario).await?;
    let read = sales_read(&in_the_scenario, ports).await?;
    let channels = database(ports.around.channel_names().await)?;
    let shown = inspector(&read, id.into(), ports.products, &channels).await?;
    let exact = read
        .exact_inspector(id.into())
        .ok_or_else(|| ErrorDto::UnknownSale {
            message: sentence_of(comptoir_forecast::UNKNOWN_SALE_MESSAGE),
        })?;
    Ok(WithExact { shown, exact })
}

async fn written_sale<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: SaleId,
) -> Result<ForecastSaleWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + SaleReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let read = base_sales_read(ports).await?;
    let channels = database(ports.around.channel_names().await)?;
    let sale = inspector(&read, id, ports.products, &channels).await?;
    Ok(ForecastSaleWritten {
        sales: read.listed(),
        sale,
    })
}

/// The field the products of a way are on.
fn products_field(way: Option<&SaleWayGiven>) -> &'static str {
    match way {
        Some(SaleWayGiven::ByMarket(_)) => "pieces",
        _ => "basket",
    }
}

/// A refusal of a sale as the typed error, on its field, the name typed telling why a name is
/// refused.
fn sale_refused(refusal: &Refusal<SaleOutcome>, typed_name: &str, products: &str) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    let name_of = JOURNALED_SALE.name_of;
    match refusal.outcome {
        SaleOutcome::InvalidName => name_refused("name", typed_name, &refusal.message),
        SaleOutcome::InvalidNote => ErrorDto::invalid_input("note", &refusal.message),
        SaleOutcome::InvalidHelper => ErrorDto::InvalidHelper {
            message,
            data: on("helper"),
        },
        SaleOutcome::InvalidAmount(field) => ErrorDto::InvalidAmount {
            message,
            data: on(name_of(field)),
        },
        SaleOutcome::SharesNotWhole(field) => ErrorDto::SharesNotWhole {
            message,
            data: on(name_of(field)),
        },
        SaleOutcome::ProductListedTwice => ErrorDto::ProductListedTwice {
            message,
            data: on(products),
        },
        SaleOutcome::NameTaken => ErrorDto::NameTaken {
            message,
            data: on("name"),
        },
        SaleOutcome::ProductNotOnTheChannel => ErrorDto::ProductNotOnTheChannel {
            message,
            data: on(products),
        },
        SaleOutcome::UnknownChannel => ErrorDto::UnknownChannel {
            message,
            data: on("channelId"),
        },
        SaleOutcome::UnknownFormula => ErrorDto::UnknownFormula {
            message,
            data: on("formulaId"),
        },
        SaleOutcome::NoForecast => ErrorDto::NoForecast { message },
        SaleOutcome::UnknownSale => ErrorDto::UnknownSale { message },
        SaleOutcome::NotAMarket => ErrorDto::NotAMarket { message },
        SaleOutcome::NoLastYearSpread => ErrorDto::NoLastYearSpread { message },
    }
}

fn line_id(id: Option<Uuid>, ids: &dyn IdGenerator) -> Uuid {
    id.unwrap_or_else(|| ids.new_id())
}

fn basket_of(
    field: &str,
    given: Vec<ProductLineGiven>,
    ids: &dyn IdGenerator,
) -> Result<Vec<(Uuid, Product, Ratio)>, ErrorDto> {
    (given.into_iter())
        .map(|line| {
            let quantity = typed_number(field, &line.quantity)?;
            Ok((line_id(line.id, ids), product_of(line.product), quantity))
        })
        .collect()
}

fn hours(field: &str, text: &str) -> Result<Ratio, ErrorDto> {
    typed_number_in(field, text, "h")
}

/// The way of a sale as typed, its lines new given an identifier.
fn way_of(
    given: SaleWayGiven,
    ids: &dyn IdGenerator,
    kept_rate: Option<&Ratio>,
) -> Result<SaleWay, ErrorDto> {
    Ok(match given {
        SaleWayGiven::VisitorsAndBasket(VisitorsAndBasketGiven {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        }) => SaleWay::VisitorsAndBasket {
            visitors_in_winter: typed_number("visitorsInWinter", &visitors_in_winter)?,
            visitors_in_summer: typed_number("visitorsInSummer", &visitors_in_summer)?,
            basket: (basket_of("basket", basket, ids)?.into_iter())
                .map(|(id, product, quantity)| BasketLine {
                    id: id.into(),
                    product,
                    quantity,
                })
                .collect(),
        },
        SaleWayGiven::ByMarket(ByMarketGiven {
            pieces,
            one_amount,
            placement,
            markets,
        }) => SaleWay::ByMarket {
            pieces: (basket_of("pieces", pieces, ids)?.into_iter())
                .map(|(id, product, pieces)| MarketPieces {
                    id: id.into(),
                    product,
                    pieces,
                })
                .collect(),
            placement: typed_euros("placement", &placement)?,
            one_amount: one_amount
                .map(|one| -> Result<MarketAmount, ErrorDto> {
                    Ok(MarketAmount {
                        amount: typed_euros("oneAmount", &one.amount)?,
                        cost_rate: match (one.cost_rate, kept_rate) {
                            (None, Some(kept)) => kept.clone(),
                            // No rate typed and none kept is the rate left empty.
                            (typed, _) => {
                                typed_percent("oneAmount", typed.as_deref().unwrap_or_default())?
                            }
                        },
                    })
                })
                .transpose()?,
            markets: twelve("markets", &markets, typed_number)?,
        },
        SaleWayGiven::Gathering(GatheringGiven {
            price_per_person,
            people_in_winter,
            people_in_summer,
            formula_id,
            dates,
            hours_per_date,
            helper,
        }) => SaleWay::Gathering {
            price_per_person: typed_euros("pricePerPerson", &price_per_person)?,
            people_in_winter: typed_number("peopleInWinter", &people_in_winter)?,
            people_in_summer: typed_number("peopleInSummer", &people_in_summer)?,
            formula: formula_id.into(),
            dates: twelve("dates", &dates, typed_number)?,
            hours_per_date: hours("hoursPerDate", &hours_per_date)?,
            helper: helper
                .map(|helper| -> Result<Box<Helper>, ErrorDto> {
                    Ok(Box::new(Helper {
                        name: helper.name,
                        description: helper.description,
                        cost_per_date: typed_euros("helper", &helper.cost_per_date)?,
                    }))
                })
                .transpose()?,
        },
        SaleWayGiven::AmountOverTheYear(AmountOverTheYearGiven {
            amount,
            shares,
            hours_per_100_euros,
            last_year_shares,
        }) => SaleWay::AmountOverTheYear {
            amount: typed_euros("amount", &amount)?,
            shares: twelve("shares", &shares, typed_percent)?,
            hours_per_100_euros: hours("hoursPer100Euros", &hours_per_100_euros)?,
            last_year_shares: last_year_shares
                .map(|shares| twelve("lastYearShares", &shares, typed_percent).map(Box::new))
                .transpose()?,
        },
    })
}

/// What a write of a sale did, or its refusal as the typed error.
pub(super) fn sale_written<T, E: Display>(
    done: Result<Result<T, Refusal<SaleOutcome>>, WriteFailure<E>>,
    typed_name: &str,
    products: &str,
) -> Result<T, ErrorDto> {
    database(done)?.map_err(|refusal| sale_refused(&refusal, typed_name, products))
}

/// Adds a sale as typed, and answers the sales listed again with its inspector.
pub async fn add_forecast_sale_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    addition: ForecastSaleAddition,
) -> Result<ForecastSaleWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + SaleReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let products = products_field(Some(&addition.way));
    let request = AddSaleRequest {
        id: ports.ids.new_id().into(),
        name: addition.name.clone(),
        channel_id: addition.channel_id.into(),
        way: way_of(addition.way, ports.ids, None)?,
        source: source_of(addition.source),
        note: addition.note,
        last_year: (addition.last_year)
            .map(|text| typed_euros("lastYear", &text))
            .transpose()?,
        actor: ports.actor.clone(),
    };
    let add_ports = AddSalePorts {
        writes: ports.unit,
        products: ports.products,
    };
    let sale = sale_written(add_sale(add_ports, request).await, &addition.name, products)?;
    written_sale(ports, sale.id()).await
}

/// Changes the fields given of a sale, each as typed, and answers the sales listed again with its
/// inspector.
pub async fn change_forecast_sale_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    change: ForecastSaleChange,
) -> Result<ForecastSaleWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + SaleReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let products = products_field(change.way.as_ref());
    let typed_name = change.name.clone().unwrap_or_default();
    let kept_rate = kept_cost_rate(ports, id, change.way.as_ref()).await?;
    let request = ChangeSaleRequest {
        id: id.into(),
        change: SaleChange {
            name: change.name,
            channel_id: change.channel_id.map(Into::into),
            way: (change.way)
                .map(|way| way_of(way, ports.ids, kept_rate.as_ref()))
                .transpose()?,
            source: change.source.map(source_of),
            note: change.note,
            last_year: (change.last_year)
                .map(|last| last.map(|text| typed_euros("lastYear", &text)).transpose())
                .transpose()?,
        },
        actor: ports.actor.clone(),
    };
    let change_ports = ChangeSalePorts {
        writes: ports.unit,
        sales: ports.unit,
        products: ports.products,
    };
    sale_written(
        change_sale(change_ports, request).await,
        &typed_name,
        products,
    )?;
    written_sale(ports, id.into()).await
}

/// The cost rate the sale keeps as one amount a market, read only when the way given has one amount
/// with no rate typed: its rate is then kept exact, its field showing it to the unit.
async fn kept_cost_rate<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    way: Option<&SaleWayGiven>,
) -> Result<Option<Ratio>, ErrorDto>
where
    U: SaleReading<Error = E>,
    E: Display,
{
    let Some(SaleWayGiven::ByMarket(ByMarketGiven {
        one_amount: Some(MarketAmountGiven {
            cost_rate: None, ..
        }),
        ..
    })) = way
    else {
        return Ok(None);
    };
    let sales = database(ports.unit.list_sales().await)?;
    let id = SaleId::from(id);
    Ok(sales
        .iter()
        .find(|sale| sale.id() == id)
        .and_then(|sale| match sale.way() {
            SaleWay::ByMarket {
                one_amount: Some(one),
                ..
            } => Some(one.cost_rate.clone()),
            _ => None,
        }))
}

/// Switches a sale by market between its pieces and one amount a market, and answers the sales
/// listed again with its inspector.
pub async fn switch_forecast_market_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    to: MarketForecastKey,
) -> Result<ForecastSaleWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + SaleReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let request = SwitchMarketRequest {
        id: id.into(),
        to: match to {
            MarketForecastKey::ProductByProduct => MarketForecast::ProductByProduct,
            MarketForecastKey::OneAmount => MarketForecast::OneAmount,
        },
        actor: ports.actor.clone(),
    };
    let switch_ports = SwitchMarketPorts {
        writes: ports.unit,
        sales: ports.unit,
        products: ports.products,
        venue: ports.venue,
    };
    sale_written(switch_market(switch_ports, request).await, "", "pieces")?;
    written_sale(ports, id.into()).await
}

/// Deletes a sale at once, undone from its banner or from Activité, and answers the sales listed
/// again.
pub async fn delete_forecast_sale_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownForecastSales, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let request = SaleRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let writes = SaleWritePorts { writes: ports.unit };
    sale_written(delete_sale(writes, request).await, "", "basket")?;
    list_forecast_sales_inner(ports, None).await
}

/// Gives an amount over the year the shares of last year's spread ("Reprendre 2026"), and answers
/// the sales listed again with its inspector.
pub async fn take_last_year_spread_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ForecastSaleWritten, ErrorDto>
where
    U: WriteUnit<Error = E> + ForecastReading<Error = E> + SaleReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let request = SaleRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let writes = SaleWritePorts { writes: ports.unit };
    sale_written(take_last_year_spread(writes, request).await, "", "shares")?;
    written_sale(ports, id.into()).await
}

/// Undoes the deletion of a sale, a charge or a person of the staff of the forecast from its
/// banner.
pub async fn undo_forecast_deletion_inner<U, E>(
    unit: &U,
    actor: &Actor,
    object: DeletedForecastObject,
) -> Result<(), ErrorDto>
where
    U: WriteUnit<Error = E>,
    U::Stores: ForecastStores<E>,
    E: Display,
{
    let request = UndoForecastDeletionRequest {
        object,
        actor: actor.clone(),
    };
    let undone =
        database(undo_forecast_deletion(UndoForecastWritePorts { writes: unit }, request).await)?;
    undone.map_err(|refusal| {
        let reason = match &refusal.outcome {
            UndoForecastWriteOutcome::Undo(undo) => reason_of_the_undo(undo),
            _ => UndoReason::RefusedSince,
        };
        not_undone(&refusal.message, reason)
    })
}

// ---------- the calendar ----------

fn season_key(season: Season) -> SeasonKey {
    match season {
        Season::Winter => SeasonKey::Winter,
        Season::Summer => SeasonKey::Summer,
    }
}

/// The calendar of the first year, of the base scenario or of the scenario given, which changes no
/// month of it.
pub async fn read_calendar_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownCalendar, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let read = in_the_scenario_of(ports.unit, scenario).await?;
    let Some(forecast) = database(read_forecast(&read).await)? else {
        return Err(no_forecast());
    };
    Ok(calendar_of(&forecast))
}

/// The months a calendar says closed: `janvier fermé`, or `ouvert toute l'année`.
pub(super) fn closed_said(forecast: &Forecast) -> String {
    let months = forecast.months();
    let days = forecast.days_open();
    let closed: Vec<&str> = (0..months.len())
        .filter(|&at| days[at].is_zero())
        .map(|at| month_name(months[at]))
        .collect();
    if closed.is_empty() {
        "ouvert toute l'ann\u{E9}e".to_string()
    } else {
        format!("{} ferm\u{E9}", closed.join(", "))
    }
}

/// The calendar of the first year of a forecast.
pub(super) fn calendar_of(forecast: &Forecast) -> ShownCalendar {
    let months = forecast.months();
    let (days, seasons) = (forecast.days_open(), forecast.seasons());
    ShownCalendar {
        months: (0..months.len())
            .map(|at| CalendarMonth {
                month: months[at].to_string(),
                name: month_name(months[at]).to_string(),
                label: month_label(months[at]).to_string(),
                days_open: number(&days[at]),
                season: seasons[at].map(season_key),
                season_shown: match seasons[at] {
                    Some(Season::Winter) => "Hiver".to_string(),
                    Some(Season::Summer) => "\u{C9}t\u{E9}".to_string(),
                    None => "\u{2013}".to_string(),
                },
            })
            .collect(),
        days_said: format!("{} jours", number(&forecast.days_open_in_the_year())),
        closed_said: closed_said(forecast),
    }
}

/// Changes the days open and the season of a month of the first year, given as the wire writes
/// it (`2027-08`), and answers the calendar.
pub async fn change_calendar_month_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    month: String,
    change: CalendarMonthChange,
) -> Result<ShownCalendar, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ScenarioReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E> + FixedChargesOfTheVenue<Error = E>,
    N: ForecastNeedsReading<Error = E>,
    E: Display,
{
    let request = ChangeMonthRequest {
        month: typed_month("month", &month)?,
        days_open: typed_number("days", &change.days)?,
        season: change.season.map(|season| match season {
            SeasonKey::Winter => Season::Winter,
            SeasonKey::Summer => Season::Summer,
        }),
        actor: ports.actor.clone(),
    };
    let writes = ChangeForecastPorts { writes: ports.unit };
    database(change_month(writes, request).await)?
        .map_err(|refusal| forecast_refused(&refusal, "days"))?;
    read_calendar_inner(ports, None).await
}

/// The Tauri commands of the forecast, each its operation on the forecast of the application read
/// with Purchasing, Recipes and the venue, the actor of each write the one they are composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        CalendarMonthChange, ErrorDto, ForecastChangeGiven, ForecastSaleAddition,
        ForecastSaleChange, ForecastSaleWritten, MarketForecastKey, ShownCalendar, ShownForecast,
        ShownForecastSale, ShownForecastSales,
    };
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The forecast, or what it needs before it starts.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecast, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_inner(&ports, scenario).await
        })
    }

    /// Starts the forecast from the month given, January after today by default.
    #[tauri::command]
    #[specta::specta]
    pub async fn start_forecast(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        first_month: Option<String>,
    ) -> Result<ShownForecast, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::start_forecast_inner(&ports, first_month).await
        })
    }

    /// Changes the settings given of the forecast.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_forecast(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        change: ForecastChangeGiven,
    ) -> Result<ShownForecast, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_forecast_inner(&ports, change).await
        })
    }

    /// The sales of the forecast with their words.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_forecast_sales(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastSales, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::list_forecast_sales_inner(&ports, scenario).await
        })
    }

    /// One sale's inspector.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast_sale(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastSale, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_sale_inner(&ports, id, scenario).await
        })
    }

    /// Adds a sale.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_forecast_sale(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        addition: ForecastSaleAddition,
    ) -> Result<ForecastSaleWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_forecast_sale_inner(&ports, addition).await
        })
    }

    /// Changes a sale.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_forecast_sale(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        change: ForecastSaleChange,
    ) -> Result<ForecastSaleWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_forecast_sale_inner(&ports, id, change).await
        })
    }

    /// Switches a market between its pieces and one amount.
    #[tauri::command]
    #[specta::specta]
    pub async fn switch_forecast_market(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        to: MarketForecastKey,
    ) -> Result<ForecastSaleWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::switch_forecast_market_inner(&ports, id, to).await
        })
    }

    /// Gives an amount over the year last year's spread.
    #[tauri::command]
    #[specta::specta]
    pub async fn take_last_year_spread(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ForecastSaleWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::take_last_year_spread_inner(&ports, id).await
        })
    }

    /// Deletes a sale.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_forecast_sale(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownForecastSales, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::delete_forecast_sale_inner(&ports, id).await
        })
    }

    /// The calendar of the first year.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_calendar(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownCalendar, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_calendar_inner(&ports, scenario).await
        })
    }

    /// Changes a month of the calendar.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_calendar_month(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        month: String,
        change: CalendarMonthChange,
    ) -> Result<ShownCalendar, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_calendar_month_inner(&ports, month, change).await
        })
    }
}
