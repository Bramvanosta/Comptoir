//! For tests only (feature `test-support`): the builders of a forecast, of a sale, of a charge, of
//! a person of the staff, of an investment, of a loan or an aid and of a scenario, valid by default and changed by one call, their store in memory,
//! written through the in-memory write unit of the journal, which it reads inside a unit, the
//! products of the forecast and the fixed charges of the venue in memory, and the contract suite
//! every adapter of its ports passes.

pub mod contract;

use comptoir_journal::testing::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit};
use comptoir_journal::{
    ChangeRecorder, DeletionReading, JournalWrite, LatestWriteReading, OwnedBy, UnitOfADeletion,
    WriteId, WriteToUndo, WriteToUndoReading,
};
use comptoir_kernel::{Amount, CalendarDay, Ratio, Sign};
use uuid::Uuid;

use crate::domain::calendar::{proposed_days, proposed_seasons};
use crate::domain::vat::{VatPeriod, default_purchases_vat_rate, default_vat_rate};
use crate::{
    AssumptionSource, ChangeOfAScenario, ChannelId, Charge, ChargeDescription, ChargeId,
    ChargeKind, ChargeReading, ChargeRepository, ContributionBase, DaysOfTheMonths, Estimate,
    Financing, FinancingDescription, FinancingId, FinancingKind, FinancingReading,
    FinancingRepository, FixedChargesOfTheVenue, Forecast, ForecastAddition, ForecastDescription,
    ForecastId, ForecastReading, ForecastRepository, HoursOfTheMonths, Investment,
    InvestmentDescription, InvestmentId, InvestmentReading, InvestmentRepository, Month,
    NamedAddition, OfTheMonths, ProductForTheForecast, ProductsForTheForecast, ProjectOfTheDossier,
    RecipeCost, RecipeId, Sale, SaleAddition, SaleDescription, SaleId, SaleReading, SaleRepository,
    SaleWay, Scenario, ScenarioDescription, ScenarioId, ScenarioReading, ScenarioRepository,
    SeasonsOfTheMonths, StaffMember, StaffMemberDescription, StaffMemberId, StaffReading,
    StaffRepository, TargetHourlyRateOfTheVenue, VenueFixedCharge, VenueVat,
};

/// The identifier of the example forecast.
pub fn a_forecast_id() -> ForecastId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f01).into()
}

/// An example forecast, valid as it is, as it starts from January 2027: no contribution rate, on
/// the turnover, no pay aimed for, no hours, no change of the sales of years 2 and 3, and the
/// calendar a forecast started proposes, Monday to Friday of each month, winter from October to
/// April and summer from May to September.
/// `a_forecast().from(month).contributing(rate, base).aiming_for(pay).build()`.
pub fn a_forecast() -> ForecastBuilder {
    let first_month = Month::of(2027, 1).unwrap_or_else(|| panic!("January 2027 is a month"));
    ForecastBuilder(ForecastDescription {
        id: a_forecast_id(),
        first_month,
        contribution_rate: None,
        contribution_base: ContributionBase::Turnover,
        net_pay_aimed_for: None,
        hours: None,
        change_of_the_second_year: Ratio::zero(),
        change_of_the_third_year: Ratio::zero(),
        days_open: proposed_days(first_month),
        seasons: proposed_seasons(first_month),
        own_contribution: Amount::zero(),
        purchases_vat_rate: default_purchases_vat_rate(),
        vat_period: VatPeriod::Month,
        project: ProjectOfTheDossier::default(),
    })
}

pub struct ForecastBuilder(ForecastDescription);

impl ForecastBuilder {
    pub fn with_id(mut self, id: ForecastId) -> Self {
        self.0.id = id;
        self
    }

    /// From its first month, with the calendar a forecast started from it proposes.
    pub fn from(mut self, first_month: Month) -> Self {
        self.0.first_month = first_month;
        self.0.days_open = proposed_days(first_month);
        self.0.seasons = proposed_seasons(first_month);
        self
    }

    /// With the days open and the season of each month of its first year.
    pub fn open(mut self, days_open: DaysOfTheMonths, seasons: SeasonsOfTheMonths) -> Self {
        self.0.days_open = days_open;
        self.0.seasons = seasons;
        self
    }

    /// With a contribution rate in percent, on its base.
    pub fn contributing(mut self, rate: Ratio, base: ContributionBase) -> Self {
        self.0.contribution_rate = Some(rate);
        self.0.contribution_base = base;
        self
    }

    pub fn aiming_for(mut self, pay: Amount) -> Self {
        self.0.net_pay_aimed_for = Some(pay);
        self
    }

    pub fn working(mut self, hours: HoursOfTheMonths) -> Self {
        self.0.hours = Some(hours);
        self
    }

    /// With the changes of the sales of years 2 and 3, in percent.
    pub fn changing_the_years_by(mut self, second: Ratio, third: Ratio) -> Self {
        self.0.change_of_the_second_year = second;
        self.0.change_of_the_third_year = third;
        self
    }

    pub fn putting_in(mut self, own_contribution: Amount) -> Self {
        self.0.own_contribution = own_contribution;
        self
    }

    /// With the rate of VAT of the purchases, in percent, and how often the VAT due is paid.
    pub fn paying_the_vat(mut self, purchases_vat_rate: Ratio, period: VatPeriod) -> Self {
        self.0.purchases_vat_rate = purchases_vat_rate;
        self.0.vat_period = period;
        self
    }

    /// With what the dossier says of the project.
    pub fn presenting(mut self, project: ProjectOfTheDossier) -> Self {
        self.0.project = project;
        self
    }

    /// The forecast, or a panic: a builder builds no forecast the domain refuses.
    pub fn build(self) -> Forecast {
        Forecast::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The identifier of the example sale.
pub fn a_sale_id() -> SaleId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d21).into()
}

/// The identifier of the example channel.
pub fn a_channel_id() -> ChannelId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0c01).into()
}

/// The same value each month of the first year.
pub fn each_month(value: Ratio) -> [Ratio; 12] {
    std::array::from_fn(|_| value.clone())
}

/// An example sale, valid as it is, of the example forecast: "Privatisations exemple", an amount
/// over the year of 1 200 € on the example channel, a twelfth of it each month, 1 h for each 100 €, estimated, without a note nor last year's figure.
/// `a_sale().named("…").on(channel).sold(way).build()`.
pub fn a_sale() -> SaleBuilder {
    let shares = each_month(Ratio::of(25, 3));
    SaleBuilder(SaleDescription {
        id: a_sale_id(),
        forecast_id: a_forecast_id(),
        name: "Privatisations exemple".to_string(),
        channel_id: a_channel_id(),
        way: SaleWay::AmountOverTheYear {
            amount: Amount::of_euros(Ratio::from(1_200)),
            shares,
            hours_per_100_euros: Ratio::one(),
            last_year_shares: None,
        },
        source: AssumptionSource::Estimated,
        note: None,
        last_year: None,
    })
}

pub struct SaleBuilder(SaleDescription);

impl SaleBuilder {
    pub fn with_id(mut self, id: SaleId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn on(mut self, channel_id: ChannelId) -> Self {
        self.0.channel_id = channel_id;
        self
    }

    pub fn sold(mut self, way: SaleWay) -> Self {
        self.0.way = way;
        self
    }

    pub fn from(mut self, source: AssumptionSource) -> Self {
        self.0.source = source;
        self
    }

    pub fn noted(mut self, note: &str) -> Self {
        self.0.note = Some(note.to_string());
        self
    }

    pub fn last_year(mut self, amount: Amount) -> Self {
        self.0.last_year = Some(amount);
        self
    }

    /// The sale, or a panic: a builder builds no sale the domain refuses.
    pub fn build(self) -> Sale {
        Sale::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The forecast kept in memory, as the units committed it: none until one is started, and its
/// sales, its charges and its staff, each in the order they were added; and the journal of the unit, read inside a unit by the undo
/// of a write, empty unless the store reads the journal of its unit (`unit`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryForecast {
    forecast: Option<Forecast>,
    sales: Vec<Sale>,
    charges: Vec<Charge>,
    staff: Vec<StaffMember>,
    investments: Vec<Investment>,
    financing: Vec<Financing>,
    scenarios: Vec<Scenario>,
    journal: InMemoryJournal,
}

impl InMemoryForecast {
    /// The store holding a forecast, as if a unit had started it.
    pub fn holding(forecast: Forecast) -> Self {
        Self {
            forecast: Some(forecast),
            ..Self::default()
        }
    }

    /// The store with these sales too, in their order, as if units had added them.
    pub fn with_sales(self, sales: Vec<Sale>) -> Self {
        Self { sales, ..self }
    }

    /// The store with these charges too, in their order, as if units had added them.
    pub fn with_charges(self, charges: Vec<Charge>) -> Self {
        Self { charges, ..self }
    }

    /// The store with this staff too, in their order, as if units had added them.
    pub fn with_staff(self, staff: Vec<StaffMember>) -> Self {
        Self { staff, ..self }
    }

    /// The store with these investments too, in their order, as if units had added them.
    pub fn with_investments(self, investments: Vec<Investment>) -> Self {
        Self {
            investments,
            ..self
        }
    }

    /// The store with these loans and aids too, in their order, as if units had added them.
    pub fn with_financing(self, financing: Vec<Financing>) -> Self {
        Self { financing, ..self }
    }

    /// The store with these scenarios too, in their order, as if units had created them.
    pub fn with_scenarios(self, scenarios: Vec<Scenario>) -> Self {
        Self { scenarios, ..self }
    }

    /// The unit that writes into this store, which reads the journal the unit records into, and
    /// makes its entries with `recorder`.
    pub fn unit(self, recorder: ChangeRecorder) -> InMemoryWriteUnit<Self> {
        let journal = InMemoryJournal::default();
        let stores = Self {
            journal: journal.clone(),
            ..self
        };
        InMemoryWriteUnit::on(journal, stores, recorder)
    }
}

impl ForecastRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_forecast_for_change(&mut self) -> Result<Option<Forecast>, InMemoryFailure> {
        Ok(self.forecast.clone())
    }

    async fn add_forecast(
        &mut self,
        forecast: &Forecast,
    ) -> Result<ForecastAddition, InMemoryFailure> {
        if self.forecast.is_some() {
            return Ok(ForecastAddition::AlreadyStarted);
        }
        self.forecast = Some(forecast.clone());
        Ok(ForecastAddition::Added)
    }

    async fn replace_forecast(&mut self, forecast: &Forecast) -> Result<bool, InMemoryFailure> {
        match &mut self.forecast {
            Some(kept) if kept.id() == forecast.id() => {
                *kept = forecast.clone();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    async fn remove_forecast(&mut self, id: ForecastId) -> Result<bool, InMemoryFailure> {
        if self.forecast.as_ref().is_some_and(|kept| kept.id() == id) {
            self.forecast = None;
            return Ok(true);
        }
        Ok(false)
    }
}

/// The journal of the unit, read inside it.
impl WriteToUndoReading for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> Result<Option<WriteToUndo>, InMemoryFailure> {
        self.journal.write_to_undo(write, owned).await
    }
}

/// The journal of the unit, read inside it.
impl DeletionReading for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn unit_of_the_deletion_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<UnitOfADeletion>, InMemoryFailure> {
        self.journal
            .unit_of_the_deletion_of(object_kind, object_id)
            .await
    }
}

/// The journal of the unit, read inside it.
impl LatestWriteReading for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn latest_write_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<JournalWrite>, InMemoryFailure> {
        self.journal.latest_write_of(object_kind, object_id).await
    }
}

/// The forecast as the units committed it, read outside any unit.
impl ForecastReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn find_forecast(&self) -> Result<Option<Forecast>, InMemoryFailure> {
        Ok(self.stores().forecast)
    }
}

impl SaleRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_sales_for_change(&mut self) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self.sales.clone())
    }

    async fn add_sale(&mut self, sale: &Sale) -> Result<SaleAddition, InMemoryFailure> {
        if self.sales.iter().any(|kept| kept.name() == sale.name()) {
            return Ok(SaleAddition::NameTaken);
        }
        self.sales.push(sale.clone());
        Ok(SaleAddition::Added)
    }

    async fn replace_sale(&mut self, sale: &Sale) -> Result<bool, InMemoryFailure> {
        match self.sales.iter_mut().find(|kept| kept.id() == sale.id()) {
            Some(kept) => {
                *kept = sale.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn remove_sale(&mut self, id: SaleId) -> Result<bool, InMemoryFailure> {
        let before = self.sales.len();
        self.sales.retain(|kept| kept.id() != id);
        Ok(self.sales.len() < before)
    }
}

/// The sales as the units committed them, read outside any unit.
impl SaleReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn list_sales(&self) -> Result<Vec<Sale>, InMemoryFailure> {
        Ok(self.stores().sales)
    }
}

impl ChargeRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_charges_for_change(&mut self) -> Result<Vec<Charge>, InMemoryFailure> {
        Ok(self.charges.clone())
    }

    async fn add_charge(&mut self, charge: &Charge) -> Result<NamedAddition, InMemoryFailure> {
        if self.charges.iter().any(|kept| kept.name() == charge.name()) {
            return Ok(NamedAddition::NameTaken);
        }
        self.charges.push(charge.clone());
        Ok(NamedAddition::Added)
    }

    async fn replace_charge(&mut self, charge: &Charge) -> Result<bool, InMemoryFailure> {
        match self
            .charges
            .iter_mut()
            .find(|kept| kept.id() == charge.id())
        {
            Some(kept) => {
                *kept = charge.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn remove_charge(&mut self, id: ChargeId) -> Result<bool, InMemoryFailure> {
        let before = self.charges.len();
        self.charges.retain(|kept| kept.id() != id);
        Ok(self.charges.len() < before)
    }
}

/// The charges as the units committed them, read outside any unit.
impl ChargeReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn list_charges(&self) -> Result<Vec<Charge>, InMemoryFailure> {
        Ok(self.stores().charges)
    }
}

impl StaffRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_staff_for_change(&mut self) -> Result<Vec<StaffMember>, InMemoryFailure> {
        Ok(self.staff.clone())
    }

    async fn add_staff_member(
        &mut self,
        member: &StaffMember,
    ) -> Result<NamedAddition, InMemoryFailure> {
        if self.staff.iter().any(|kept| kept.name() == member.name()) {
            return Ok(NamedAddition::NameTaken);
        }
        self.staff.push(member.clone());
        Ok(NamedAddition::Added)
    }

    async fn replace_staff_member(
        &mut self,
        member: &StaffMember,
    ) -> Result<bool, InMemoryFailure> {
        match self.staff.iter_mut().find(|kept| kept.id() == member.id()) {
            Some(kept) => {
                *kept = member.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn remove_staff_member(&mut self, id: StaffMemberId) -> Result<bool, InMemoryFailure> {
        let before = self.staff.len();
        self.staff.retain(|kept| kept.id() != id);
        Ok(self.staff.len() < before)
    }
}

/// The staff as the units committed it, read outside any unit.
impl StaffReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn list_staff(&self) -> Result<Vec<StaffMember>, InMemoryFailure> {
        Ok(self.stores().staff)
    }
}

impl InvestmentRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_investments_for_change(&mut self) -> Result<Vec<Investment>, InMemoryFailure> {
        Ok(self.investments.clone())
    }

    async fn add_investment(
        &mut self,
        investment: &Investment,
    ) -> Result<NamedAddition, InMemoryFailure> {
        if (self.investments.iter()).any(|kept| kept.name() == investment.name()) {
            return Ok(NamedAddition::NameTaken);
        }
        self.investments.push(investment.clone());
        Ok(NamedAddition::Added)
    }

    async fn replace_investment(
        &mut self,
        investment: &Investment,
    ) -> Result<bool, InMemoryFailure> {
        let found = (self.investments.iter_mut()).find(|kept| kept.id() == investment.id());
        match found {
            Some(kept) => {
                *kept = investment.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn remove_investment(&mut self, id: InvestmentId) -> Result<bool, InMemoryFailure> {
        let before = self.investments.len();
        self.investments.retain(|kept| kept.id() != id);
        Ok(self.investments.len() < before)
    }
}

/// The investments as the units committed them, read outside any unit.
impl InvestmentReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn list_investments(&self) -> Result<Vec<Investment>, InMemoryFailure> {
        Ok(self.stores().investments)
    }
}

impl FinancingRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_financing_for_change(&mut self) -> Result<Vec<Financing>, InMemoryFailure> {
        Ok(self.financing.clone())
    }

    async fn add_financing(
        &mut self,
        financing: &Financing,
    ) -> Result<NamedAddition, InMemoryFailure> {
        if (self.financing.iter()).any(|kept| kept.name() == financing.name()) {
            return Ok(NamedAddition::NameTaken);
        }
        self.financing.push(financing.clone());
        Ok(NamedAddition::Added)
    }

    async fn replace_financing(&mut self, financing: &Financing) -> Result<bool, InMemoryFailure> {
        let found = (self.financing.iter_mut()).find(|kept| kept.id() == financing.id());
        match found {
            Some(kept) => {
                *kept = financing.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn remove_financing(&mut self, id: FinancingId) -> Result<bool, InMemoryFailure> {
        let before = self.financing.len();
        self.financing.retain(|kept| kept.id() != id);
        Ok(self.financing.len() < before)
    }
}

/// The loans and the aids as the units committed them, read outside any unit.
impl FinancingReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn list_financing(&self) -> Result<Vec<Financing>, InMemoryFailure> {
        Ok(self.stores().financing)
    }
}

impl ScenarioRepository for InMemoryForecast {
    type Error = InMemoryFailure;

    async fn find_scenarios_for_change(&mut self) -> Result<Vec<Scenario>, InMemoryFailure> {
        Ok(self.scenarios.clone())
    }

    async fn add_scenario(
        &mut self,
        scenario: &Scenario,
    ) -> Result<NamedAddition, InMemoryFailure> {
        if (self.scenarios.iter()).any(|kept| kept.name() == scenario.name()) {
            return Ok(NamedAddition::NameTaken);
        }
        self.scenarios.push(scenario.clone());
        Ok(NamedAddition::Added)
    }

    async fn replace_scenario(&mut self, scenario: &Scenario) -> Result<bool, InMemoryFailure> {
        let found = (self.scenarios.iter_mut()).find(|kept| kept.id() == scenario.id());
        match found {
            Some(kept) => {
                *kept = scenario.clone();
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn remove_scenario(&mut self, id: ScenarioId) -> Result<bool, InMemoryFailure> {
        let before = self.scenarios.len();
        self.scenarios.retain(|kept| kept.id() != id);
        Ok(self.scenarios.len() < before)
    }
}

/// The scenarios as the units committed them, read outside any unit.
impl ScenarioReading for InMemoryWriteUnit<InMemoryForecast> {
    type Error = InMemoryFailure;

    async fn list_scenarios(&self) -> Result<Vec<Scenario>, InMemoryFailure> {
        Ok(self.stores().scenarios)
    }
}

/// The fixed charges of the venue in memory: each its name and what it counts for a month from
/// each day it is given, in the order given; its target hourly rate from each day it is given; and
/// whether it is subject to VAT.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryVenue {
    fixed_charges: Vec<(String, Vec<(CalendarDay, Amount)>)>,
    target_hourly_rates: Vec<(CalendarDay, Amount)>,
    subject_to_vat: bool,
}

impl InMemoryVenue {
    /// This fixed charge too, after the others: its name, and what it counts for a month from
    /// each day, in the order of their days.
    pub fn charging(mut self, name: &str, per_month_from: Vec<(CalendarDay, Amount)>) -> Self {
        self.fixed_charges.push((name.to_string(), per_month_from));
        self
    }

    /// This target hourly rate from the day, after those given, in the order of their days.
    pub fn valuing_an_hour(mut self, from: CalendarDay, rate: Amount) -> Self {
        self.target_hourly_rates.push((from, rate));
        self
    }

    /// Subject to VAT, as a venue made by the core is; a venue in memory is not until then.
    pub fn subject_to_vat(mut self) -> Self {
        self.subject_to_vat = true;
        self
    }
}

impl VenueVat for InMemoryVenue {
    type Error = InMemoryFailure;

    async fn venue_is_subject_to_vat(&self) -> Result<bool, InMemoryFailure> {
        Ok(self.subject_to_vat)
    }
}

/// What a value given from each day, in the order of their days, is on a day: the latest from
/// that day or before.
fn on_the_day(amounts: &[(CalendarDay, Amount)], day: CalendarDay) -> Option<Amount> {
    (amounts.iter().rev())
        .find(|(from, _)| from.compare(&day) != Sign::Positive)
        .map(|(_, amount)| amount.clone())
}

impl TargetHourlyRateOfTheVenue for InMemoryVenue {
    type Error = InMemoryFailure;

    async fn target_hourly_rate_on(
        &self,
        day: CalendarDay,
    ) -> Result<Option<Amount>, InMemoryFailure> {
        Ok(on_the_day(&self.target_hourly_rates, day))
    }
}

impl FixedChargesOfTheVenue for InMemoryVenue {
    type Error = InMemoryFailure;

    async fn fixed_charges_on(
        &self,
        day: CalendarDay,
    ) -> Result<Vec<VenueFixedCharge>, InMemoryFailure> {
        Ok((self.fixed_charges.iter())
            .filter_map(|(name, amounts)| {
                Some(VenueFixedCharge {
                    name: name.clone(),
                    per_month: on_the_day(amounts, day)?,
                })
            })
            .collect())
    }
}

/// The identifier of the example charge.
pub fn a_charge_id() -> ChargeId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d51).into()
}

/// An example charge, valid as it is, of the example forecast: "Loyer exemple", a charge of each
/// month of 400 €, low and high, without a change, by contract, without a note.
/// `a_charge().named("…").of_kind(kind).build()`.
pub fn a_charge() -> ChargeBuilder {
    ChargeBuilder(ChargeDescription {
        id: a_charge_id(),
        forecast_id: a_forecast_id(),
        name: "Loyer exemple".to_string(),
        kind: ChargeKind::EachMonth {
            estimate: Estimate::exactly(Amount::of_euros(Ratio::from(400))),
            changes: Vec::new(),
        },
        source: AssumptionSource::Contract,
        note: None,
        vat_rate: default_vat_rate(),
    })
}

pub struct ChargeBuilder(ChargeDescription);

impl ChargeBuilder {
    pub fn with_id(mut self, id: ChargeId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn of_kind(mut self, kind: ChargeKind) -> Self {
        self.0.kind = kind;
        self
    }

    pub fn from(mut self, source: AssumptionSource) -> Self {
        self.0.source = source;
        self
    }

    pub fn noted(mut self, note: &str) -> Self {
        self.0.note = Some(note.to_string());
        self
    }

    /// At this rate of VAT, in percent.
    pub fn taxed_at(mut self, vat_rate: Ratio) -> Self {
        self.0.vat_rate = vat_rate;
        self
    }

    /// The charge, or a panic: a builder builds no charge the domain refuses.
    pub fn build(self) -> Charge {
        Charge::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The identifier of the example person of the staff.
pub fn a_staff_member_id() -> StaffMemberId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d71).into()
}

/// An example person of the staff, valid as it is, of the example forecast: "Renfort exemple",
/// 15,00 € an hour, 10 h each month, estimated, without a description nor a note.
/// `a_staff_member().named("…").paid(cost).working(hours).build()`.
pub fn a_staff_member() -> StaffMemberBuilder {
    StaffMemberBuilder(StaffMemberDescription {
        id: a_staff_member_id(),
        forecast_id: a_forecast_id(),
        name: "Renfort exemple".to_string(),
        description: None,
        hourly_cost: Amount::of_euros(Ratio::from(15)),
        hours: each_month(Ratio::from(10)),
        source: AssumptionSource::Estimated,
        note: None,
    })
}

pub struct StaffMemberBuilder(StaffMemberDescription);

impl StaffMemberBuilder {
    pub fn with_id(mut self, id: StaffMemberId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn described(mut self, description: &str) -> Self {
        self.0.description = Some(description.to_string());
        self
    }

    pub fn paid(mut self, hourly_cost: Amount) -> Self {
        self.0.hourly_cost = hourly_cost;
        self
    }

    pub fn working(mut self, hours: OfTheMonths) -> Self {
        self.0.hours = hours;
        self
    }

    /// The person, or a panic: a builder builds no person the domain refuses.
    pub fn build(self) -> StaffMember {
        StaffMember::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The identifier of the example investment.
pub fn an_investment_id() -> InvestmentId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d81).into()
}

/// An example investment, valid as it is, of the example forecast: "Four exemple", in "Matériel",
/// 1 200 € low, kept and high, by quote, without a note, depreciated over 5 years.
/// `an_investment().named("…").in_category("…").estimated(estimate).over(years).build()`.
pub fn an_investment() -> InvestmentBuilder {
    InvestmentBuilder(InvestmentDescription {
        id: an_investment_id(),
        forecast_id: a_forecast_id(),
        name: "Four exemple".to_string(),
        category: "Matériel".to_string(),
        estimate: Estimate::exactly(Amount::of_euros(Ratio::from(1_200))),
        source: AssumptionSource::Quote,
        note: None,
        depreciation_years: Some(5),
        vat_rate: default_vat_rate(),
    })
}

pub struct InvestmentBuilder(InvestmentDescription);

impl InvestmentBuilder {
    pub fn with_id(mut self, id: InvestmentId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn in_category(mut self, category: &str) -> Self {
        self.0.category = category.to_string();
        self
    }

    pub fn estimated(mut self, estimate: Estimate) -> Self {
        self.0.estimate = estimate;
        self
    }

    /// Depreciated over these years, or not at all for none.
    pub fn over(mut self, years: Option<u32>) -> Self {
        self.0.depreciation_years = years;
        self
    }

    pub fn noted(mut self, note: &str) -> Self {
        self.0.note = Some(note.to_string());
        self
    }

    /// At this rate of VAT, in percent.
    pub fn taxed_at(mut self, vat_rate: Ratio) -> Self {
        self.0.vat_rate = vat_rate;
        self
    }

    /// The investment, or a panic: a builder builds no investment the domain refuses.
    pub fn build(self) -> Investment {
        Investment::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The identifier of the example loan.
pub fn a_loan_id() -> FinancingId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0d91).into()
}

/// An example loan, valid as it is, of the example forecast: "Prêt exemple", 6 000 € at 3 % a year
/// over 36 months without a deferral, by quote, without a note. An aid is a loan of another kind:
/// `a_loan().named("…").of_kind(FinancingKind::Aid { … }).build()`.
pub fn a_loan() -> FinancingBuilder {
    FinancingBuilder(FinancingDescription {
        id: a_loan_id(),
        forecast_id: a_forecast_id(),
        name: "Prêt exemple".to_string(),
        kind: FinancingKind::Loan {
            amount: Amount::of_euros(Ratio::from(6_000)),
            yearly_rate: Ratio::from(3),
            months: 36,
            deferral: 0,
        },
        source: AssumptionSource::Quote,
        note: None,
    })
}

pub struct FinancingBuilder(FinancingDescription);

impl FinancingBuilder {
    pub fn with_id(mut self, id: FinancingId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn of_kind(mut self, kind: FinancingKind) -> Self {
        self.0.kind = kind;
        self
    }

    pub fn noted(mut self, note: &str) -> Self {
        self.0.note = Some(note.to_string());
        self
    }

    /// The loan or the aid, or a panic: a builder builds none the domain refuses.
    pub fn build(self) -> Financing {
        Financing::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The identifier of the example scenario.
pub fn a_scenario_id() -> ScenarioId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0db1).into()
}

/// An example scenario, valid as it is, of the example forecast: "Prudent exemple", without a
/// change. `a_scenario().named("…").changing(changes).build()`.
pub fn a_scenario() -> ScenarioBuilder {
    ScenarioBuilder(ScenarioDescription {
        id: a_scenario_id(),
        forecast_id: a_forecast_id(),
        name: "Prudent exemple".to_string(),
        changes: Vec::new(),
    })
}

pub struct ScenarioBuilder(ScenarioDescription);

impl ScenarioBuilder {
    pub fn with_id(mut self, id: ScenarioId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    /// With these changes, in their order.
    pub fn changing(mut self, changes: Vec<ChangeOfAScenario>) -> Self {
        self.0.changes = changes;
        self
    }

    /// The scenario, or a panic: a builder builds no scenario the domain refuses.
    pub fn build(self) -> Scenario {
        Scenario::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The products of the forecast in memory: the products of each channel given, and the cost of
/// each recipe given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryProducts {
    channels: Vec<(ChannelId, Vec<ProductForTheForecast>)>,
    recipes: Vec<RecipeCost>,
    default_vat_rates: Vec<(ChannelId, Ratio)>,
}

impl InMemoryProducts {
    /// These products too, on the channel, after those it sells already.
    pub fn selling(mut self, channel_id: ChannelId, products: Vec<ProductForTheForecast>) -> Self {
        match self.channels.iter_mut().find(|(id, _)| *id == channel_id) {
            Some((_, sold)) => sold.extend(products),
            None => self.channels.push((channel_id, products)),
        }
        self
    }

    /// The cost of a piece of a recipe too.
    pub fn costing(mut self, recipe: RecipeCost) -> Self {
        self.recipes.push(recipe);
        self
    }

    /// The default rate of VAT of the channel, in percent, in the place of the one it had.
    pub fn taxing(mut self, channel_id: ChannelId, rate: Ratio) -> Self {
        self.default_vat_rates.retain(|(id, _)| *id != channel_id);
        self.default_vat_rates.push((channel_id, rate));
        self
    }
}

impl ProductsForTheForecast for InMemoryProducts {
    type Error = InMemoryFailure;

    async fn products_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<Option<Vec<ProductForTheForecast>>, InMemoryFailure> {
        let found = self.channels.iter().find(|(id, _)| *id == channel_id);
        Ok(found.map(|(_, products)| products.clone()))
    }

    async fn cost_of_a_recipe(
        &self,
        recipe_id: RecipeId,
    ) -> Result<Option<RecipeCost>, InMemoryFailure> {
        let found = self.recipes.iter().find(|cost| cost.recipe == recipe_id);
        Ok(found.cloned())
    }

    async fn default_vat_rate_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<Option<Ratio>, InMemoryFailure> {
        let found = (self.default_vat_rates.iter()).find(|(id, _)| *id == channel_id);
        Ok(found.map(|(_, rate)| rate.clone()))
    }
}
