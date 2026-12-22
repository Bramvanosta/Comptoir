use comptoir_kernel::{Amount, Name, Ratio, Refusal, Sign};

use super::charge::{Charge, ChargeDescription, ChargeId, ChargeKind};
use super::financing::{Financing, FinancingDescription, FinancingId, FinancingKind};
use super::forecast::{Forecast, ForecastChange, ForecastId};
use super::investment::{Investment, InvestmentId};
use super::sale::{
    BasketLineId, MarketAmount, MarketPiecesId, OfTheMonths, Sale, SaleDescription, SaleId, SaleWay,
};

identifier!(
    /// The identifier of a scenario of the forecast, made by the core when it is created (UUID
    /// v7).
    ScenarioId
);

identifier!(
    /// The identifier of a change of a scenario, made by the core when it is added (UUID v7).
    ScenarioChangeId
);

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

/// The message of a name another scenario has.
pub const SCENARIO_NAME_TAKEN_MESSAGE: &str = "another scenario of the forecast has this name";

/// The message of a percentage or a value below zero.
pub const INVALID_CHANGE_MESSAGE: &str =
    "a change of a scenario sets a percentage or a value of 0 or more, such as 80 %";

/// The message of a change that names what the forecast does not hold.
pub const NOTHING_TO_CHANGE_MESSAGE: &str = "the change names a sale, a line, a charge, an investment or a loan the forecast does not hold, or a value it does not have";

/// The message of a change of what another change of the scenario changes already.
pub const ALREADY_CHANGED_MESSAGE: &str =
    "the scenario changes this value already: remove that change first";

/// The message of a change none has.
pub const UNKNOWN_SCENARIO_CHANGE_MESSAGE: &str = "no change of the scenario has this identifier";

/// A value of a sale a change of a scenario sets, each as the way of the sale holds it: the
/// visitors a day of a season, the quantity of a line of the basket, the pieces of a product a
/// market sells, the markets of each month, the participants of a season, the dates of each month,
/// or the amount, over the year or of a market as one amount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaleValue {
    VisitorsInWinter(Ratio),
    VisitorsInSummer(Ratio),
    BasketLine { line: BasketLineId, quantity: Ratio },
    MarketPieces { line: MarketPiecesId, pieces: Ratio },
    Markets(Box<OfTheMonths>),
    PeopleInWinter(Ratio),
    PeopleInSummer(Ratio),
    Dates(Box<OfTheMonths>),
    Amount(Amount),
}

/// What a change of a scenario changes (glossary, "Change of a scenario"): every sale's units at a
/// percentage, a value of one sale, the amount kept of a charge or of an investment, the amount of
/// a loan, or the net pay aimed for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScenarioChange {
    /// Every sale's units at a percentage, 80 for 80 %: the visitors, the markets, the
    /// participants and the amounts over the year.
    EverySale {
        percentage: Ratio,
    },
    OfASale {
        sale: SaleId,
        value: SaleValue,
    },
    /// The amount kept of a charge of each month or of each year, its dated changes counting from
    /// their months all the same, or the amount of a charge of the start.
    ChargeKept {
        charge: ChargeId,
        kept: Amount,
    },
    InvestmentKept {
        investment: InvestmentId,
        kept: Amount,
    },
    LoanAmount {
        loan: FinancingId,
        amount: Amount,
    },
    NetPayAimedFor {
        pay: Amount,
    },
}

/// A change of a scenario, under its identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeOfAScenario {
    pub id: ScenarioChangeId,
    pub change: ScenarioChange,
}

/// What a change of a scenario finds in the base scenario, or sets: a percentage of every sale, a
/// number (visitors, a quantity, pieces, participants), the twelve months of a sale, an amount, or
/// no amount, the net pay aimed for when the forecast gives none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScenarioValue {
    Percentage(Ratio),
    Number(Ratio),
    Months(Box<OfTheMonths>),
    Amount(Amount),
    NoAmount,
}

/// What a change is about, so that a scenario changes each value once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    EverySale,
    VisitorsInWinter(SaleId),
    VisitorsInSummer(SaleId),
    BasketLine(SaleId, BasketLineId),
    MarketPieces(SaleId, MarketPiecesId),
    Markets(SaleId),
    PeopleInWinter(SaleId),
    PeopleInSummer(SaleId),
    Dates(SaleId),
    Amount(SaleId),
    Charge(ChargeId),
    Investment(InvestmentId),
    Loan(FinancingId),
    NetPay,
}

impl ScenarioChange {
    fn target(&self) -> Target {
        match self {
            Self::EverySale { .. } => Target::EverySale,
            Self::OfASale { sale, value } => match value {
                SaleValue::VisitorsInWinter(_) => Target::VisitorsInWinter(*sale),
                SaleValue::VisitorsInSummer(_) => Target::VisitorsInSummer(*sale),
                SaleValue::BasketLine { line, .. } => Target::BasketLine(*sale, *line),
                SaleValue::MarketPieces { line, .. } => Target::MarketPieces(*sale, *line),
                SaleValue::Markets(_) => Target::Markets(*sale),
                SaleValue::PeopleInWinter(_) => Target::PeopleInWinter(*sale),
                SaleValue::PeopleInSummer(_) => Target::PeopleInSummer(*sale),
                SaleValue::Dates(_) => Target::Dates(*sale),
                SaleValue::Amount(_) => Target::Amount(*sale),
            },
            Self::ChargeKept { charge, .. } => Target::Charge(*charge),
            Self::InvestmentKept { investment, .. } => Target::Investment(*investment),
            Self::LoanAmount { loan, .. } => Target::Loan(*loan),
            Self::NetPayAimedFor { .. } => Target::NetPay,
        }
    }

    /// The value the change sets.
    pub fn value(&self) -> ScenarioValue {
        match self {
            Self::EverySale { percentage } => ScenarioValue::Percentage(percentage.clone()),
            Self::OfASale { value, .. } => match value {
                SaleValue::VisitorsInWinter(number)
                | SaleValue::VisitorsInSummer(number)
                | SaleValue::BasketLine {
                    quantity: number, ..
                }
                | SaleValue::MarketPieces { pieces: number, .. }
                | SaleValue::PeopleInWinter(number)
                | SaleValue::PeopleInSummer(number) => ScenarioValue::Number(number.clone()),
                SaleValue::Markets(months) | SaleValue::Dates(months) => {
                    ScenarioValue::Months(months.clone())
                }
                SaleValue::Amount(amount) => ScenarioValue::Amount(amount.clone()),
            },
            Self::ChargeKept { kept: amount, .. }
            | Self::InvestmentKept { kept: amount, .. }
            | Self::LoanAmount { amount, .. }
            | Self::NetPayAimedFor { pay: amount } => ScenarioValue::Amount(amount.clone()),
        }
    }

    /// Whether every percentage and every value the change sets is 0 or more.
    fn is_counted(&self) -> bool {
        match self.value() {
            ScenarioValue::Percentage(ratio) | ScenarioValue::Number(ratio) => counts(&ratio),
            ScenarioValue::Months(months) => months.iter().all(counts),
            ScenarioValue::Amount(amount) => counts(amount.euros()),
            ScenarioValue::NoAmount => true,
        }
    }

    /// The value the base scenario holds where the change sets one: 100 % for every sale, the
    /// value of the sale, of the charge, of the investment or of the loan as the forecast holds
    /// it, or its pay aimed for; none when it holds nothing the change can change, a sale, a line,
    /// a charge, an investment or a loan it no longer has, or a value of another way or kind.
    pub fn in_the_base(&self, base: &BaseScenario<'_>) -> Option<ScenarioValue> {
        match self {
            Self::EverySale { .. } => Some(ScenarioValue::Percentage(Ratio::from(WHOLE_PERCENT))),
            Self::OfASale { sale, value } => {
                let sale = base.sales.iter().find(|kept| kept.id() == *sale)?;
                sale_value_of(sale.way(), value)
            }
            Self::ChargeKept { charge, .. } => {
                let charge = base.charges.iter().find(|kept| kept.id() == *charge)?;
                charge_amount_of(charge.kind()).map(ScenarioValue::Amount)
            }
            Self::InvestmentKept { investment, .. } => {
                let found = base.investments.iter().find(|i| i.id() == *investment)?;
                Some(ScenarioValue::Amount(found.estimate().kept.clone()))
            }
            Self::LoanAmount { loan, .. } => {
                let found = base.financing.iter().find(|one| one.id() == *loan)?;
                match found.kind() {
                    FinancingKind::Loan { amount, .. } => {
                        Some(ScenarioValue::Amount(amount.clone()))
                    }
                    FinancingKind::Aid { .. } => None,
                }
            }
            Self::NetPayAimedFor { .. } => Some(
                base.forecast
                    .net_pay_aimed_for()
                    .map_or(ScenarioValue::NoAmount, |pay| {
                        ScenarioValue::Amount(pay.clone())
                    }),
            ),
        }
    }
}

fn counts(value: &Ratio) -> bool {
    value.sign() != Sign::Negative
}

fn sale_value_of(way: &SaleWay, value: &SaleValue) -> Option<ScenarioValue> {
    let number = |ratio: &Ratio| Some(ScenarioValue::Number(ratio.clone()));
    let months = |months: &OfTheMonths| Some(ScenarioValue::Months(Box::new(months.clone())));
    match (way, value) {
        (
            SaleWay::VisitorsAndBasket {
                visitors_in_winter, ..
            },
            SaleValue::VisitorsInWinter(_),
        ) => number(visitors_in_winter),
        (
            SaleWay::VisitorsAndBasket {
                visitors_in_summer, ..
            },
            SaleValue::VisitorsInSummer(_),
        ) => number(visitors_in_summer),
        (SaleWay::VisitorsAndBasket { basket, .. }, SaleValue::BasketLine { line, .. }) => {
            number(&basket.iter().find(|kept| kept.id == *line)?.quantity)
        }
        (SaleWay::ByMarket { pieces, .. }, SaleValue::MarketPieces { line, .. }) => {
            number(&pieces.iter().find(|kept| kept.id == *line)?.pieces)
        }
        (SaleWay::ByMarket { markets, .. }, SaleValue::Markets(_)) => months(markets),
        (SaleWay::ByMarket { one_amount, .. }, SaleValue::Amount(_)) => one_amount
            .as_ref()
            .map(|one| ScenarioValue::Amount(one.amount.clone())),
        (
            SaleWay::Gathering {
                people_in_winter, ..
            },
            SaleValue::PeopleInWinter(_),
        ) => number(people_in_winter),
        (
            SaleWay::Gathering {
                people_in_summer, ..
            },
            SaleValue::PeopleInSummer(_),
        ) => number(people_in_summer),
        (SaleWay::Gathering { dates, .. }, SaleValue::Dates(_)) => months(dates),
        (SaleWay::AmountOverTheYear { amount, .. }, SaleValue::Amount(_)) => {
            Some(ScenarioValue::Amount(amount.clone()))
        }
        _ => None,
    }
}

fn charge_amount_of(kind: &ChargeKind) -> Option<Amount> {
    match kind {
        ChargeKind::EachMonth { estimate, .. } | ChargeKind::EachYear { estimate, .. } => {
            Some(estimate.kept.clone())
        }
        ChargeKind::Start { amount, .. } => Some(amount.clone()),
        ChargeKind::ShareOfSales { .. } => None,
    }
}

/// The base scenario as a scenario reads it (glossary, "Base scenario"): the forecast as it is,
/// its sales, its charges, its investments and its loans and aids.
#[derive(Debug, Clone, Copy)]
pub struct BaseScenario<'a> {
    pub forecast: &'a Forecast,
    pub sales: &'a [Sale],
    pub charges: &'a [Charge],
    pub investments: &'a [Investment],
    pub financing: &'a [Financing],
}

/// A change of a scenario beside what the base scenario holds where it sets its value; none in
/// the base when the change has nothing left to change, a sale or what it named deleted since,
/// so that it does nothing and says so, and counts again if that deletion is undone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeBesideTheBase {
    pub change: ChangeOfAScenario,
    pub in_the_base: Option<ScenarioValue>,
}

/// The fields of a scenario, as the journal names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScenarioField {
    ForecastId,
    Name,
    Changes,
}

impl ScenarioField {
    /// Every field of a scenario, in their order.
    pub const ALL: [Self; 3] = [Self::ForecastId, Self::Name, Self::Changes];
}

/// Why a scenario or a change of it is refused, by its rules or by those of its use cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScenarioOutcome {
    /// `invalid_name`: the name of the scenario is not a name.
    InvalidName,
    /// `name_taken`: another scenario of the forecast has the name, whatever the case of its
    /// letters.
    NameTaken,
    /// `invalid_change`: a percentage or a value below zero.
    InvalidChange,
    /// `nothing_to_change`: the change names a sale, a line, a charge, an investment or a loan
    /// the forecast does not hold, or a value its way or its kind does not have.
    NothingToChange,
    /// `already_changed`: another change of the scenario changes the same value.
    AlreadyChanged,
    /// `no_forecast`: the station has not started its forecast.
    NoForecast,
    /// `unknown_scenario`: no scenario of the forecast has the identifier.
    UnknownScenario,
    /// `unknown_change`: no change of the scenario has the identifier.
    UnknownChange,
}

/// What a scenario is defined with, its name as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioDescription {
    pub id: ScenarioId,
    pub forecast_id: ForecastId,
    pub name: String,
    /// In the order they were made.
    pub changes: Vec<ChangeOfAScenario>,
}

/// A scenario of the forecast (glossary, "Scenario"): its name, unique among the scenarios
/// whatever the case of its letters, and its changes, in the order they were made. A copy of the
/// base scenario with what it changes, computed beside it: it never changes the base. Never
/// changed: a change gives another scenario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    id: ScenarioId,
    forecast_id: ForecastId,
    name: Name,
    changes: Vec<ChangeOfAScenario>,
}

fn refusal(outcome: ScenarioOutcome, message: impl Into<String>) -> Refusal<ScenarioOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

impl Scenario {
    /// The scenario a description defines, its name made what it keeps, or the refusal of its
    /// name, then of a change that sets a value below zero, then of a change of what another
    /// changes already. Whether its name is free and what its changes name is held by the
    /// forecast, its use cases read.
    pub fn define(description: ScenarioDescription) -> Result<Self, Refusal<ScenarioOutcome>> {
        let name = Name::parse(&description.name, "the name of a scenario")
            .map_err(|refused| refusal(ScenarioOutcome::InvalidName, refused.message))?;
        for (at, one) in description.changes.iter().enumerate() {
            if !one.change.is_counted() {
                return Err(refusal(
                    ScenarioOutcome::InvalidChange,
                    INVALID_CHANGE_MESSAGE,
                ));
            }
            let target = one.change.target();
            if description.changes[..at]
                .iter()
                .any(|before| before.change.target() == target)
            {
                return Err(refusal(
                    ScenarioOutcome::AlreadyChanged,
                    ALREADY_CHANGED_MESSAGE,
                ));
            }
        }
        Ok(Self {
            id: description.id,
            forecast_id: description.forecast_id,
            name,
            changes: description.changes,
        })
    }

    /// What the scenario is defined with.
    pub fn description(&self) -> ScenarioDescription {
        ScenarioDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            name: self.name.value().to_string(),
            changes: self.changes.clone(),
        }
    }

    pub fn id(&self) -> ScenarioId {
        self.id
    }

    pub fn forecast_id(&self) -> ForecastId {
        self.forecast_id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    /// Its changes, in the order they were made.
    pub fn changes(&self) -> &[ChangeOfAScenario] {
        &self.changes
    }

    /// This scenario in a forecast.
    pub(crate) fn in_the_forecast(self, forecast_id: ForecastId) -> Self {
        Self {
            forecast_id,
            ..self
        }
    }

    /// This scenario under another name, refused as a definition is.
    pub fn renamed(&self, name: &str) -> Result<Self, Refusal<ScenarioOutcome>> {
        Self::define(ScenarioDescription {
            name: name.to_string(),
            ..self.description()
        })
    }

    /// This scenario with a change after the others, refused `invalid_change` for a value below
    /// zero, `nothing_to_change` when the base scenario holds nothing it can change, and
    /// `already_changed` when another change changes the same value.
    pub fn with_change(
        &self,
        change: ChangeOfAScenario,
        base: &BaseScenario<'_>,
    ) -> Result<Self, Refusal<ScenarioOutcome>> {
        if !change.change.is_counted() {
            return Err(refusal(
                ScenarioOutcome::InvalidChange,
                INVALID_CHANGE_MESSAGE,
            ));
        }
        if change.change.in_the_base(base).is_none() {
            return Err(refusal(
                ScenarioOutcome::NothingToChange,
                NOTHING_TO_CHANGE_MESSAGE,
            ));
        }
        let mut changes = self.changes.clone();
        changes.push(change);
        Self::define(ScenarioDescription {
            changes,
            ..self.description()
        })
    }

    /// This scenario without one of its changes, refused `unknown_change` when none has the
    /// identifier.
    pub fn without_change(&self, id: ScenarioChangeId) -> Result<Self, Refusal<ScenarioOutcome>> {
        if !self.changes.iter().any(|one| one.id == id) {
            return Err(refusal(
                ScenarioOutcome::UnknownChange,
                UNKNOWN_SCENARIO_CHANGE_MESSAGE,
            ));
        }
        let changes = (self.changes.iter())
            .filter(|one| one.id != id)
            .cloned()
            .collect();
        Ok(Self {
            changes,
            ..self.clone()
        })
    }

    /// Each change beside what the base scenario holds where it sets its value, in their order.
    pub fn beside_the_base(&self, base: &BaseScenario<'_>) -> Vec<ChangeBesideTheBase> {
        (self.changes.iter())
            .map(|one| ChangeBesideTheBase {
                change: one.clone(),
                in_the_base: one.change.in_the_base(base),
            })
            .collect()
    }

    /// The fields whose value differs from another scenario's, in their order.
    pub fn fields_that_differ(&self, other: &Self) -> Vec<ScenarioField> {
        (ScenarioField::ALL.into_iter())
            .filter(|field| match field {
                ScenarioField::ForecastId => self.forecast_id != other.forecast_id,
                ScenarioField::Name => self.name.value() != other.name.value(),
                ScenarioField::Changes => self.changes != other.changes,
            })
            .collect()
    }
}

/// The changes of a scenario as they apply to the base scenario, or those of the sensitivity:
/// every sale at one percentage.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScenarioChanges(Vec<ChangeOfAScenario>);

impl ScenarioChanges {
    /// The changes of the scenario, in the order they were made.
    pub fn of(scenario: &Scenario) -> Self {
        Self(scenario.changes.clone())
    }

    /// Every sale at the percentage, 80 for 80 %, and nothing else.
    pub fn every_sale_at(percentage: Ratio) -> Self {
        Self(vec![ChangeOfAScenario {
            id: uuid::Uuid::nil().into(),
            change: ScenarioChange::EverySale { percentage },
        }])
    }

    /// The percentage of every sale, in percent; none when no change sets one.
    fn percentage_of_every_sale(&self) -> Option<&Ratio> {
        self.0.iter().find_map(|one| match &one.change {
            ScenarioChange::EverySale { percentage } => Some(percentage),
            _ => None,
        })
    }

    /// The forecast of the scenario: the base's, with the net pay aimed for it sets.
    pub fn applied_to_the_forecast(&self, forecast: Forecast) -> Forecast {
        let pay = self.0.iter().find_map(|one| match &one.change {
            ScenarioChange::NetPayAimedFor { pay } => Some(pay.clone()),
            _ => None,
        });
        let Some(pay) = pay else {
            return forecast;
        };
        let change = ForecastChange {
            net_pay_aimed_for: Some(Some(pay)),
            ..ForecastChange::default()
        };
        match forecast.changed_by(change) {
            Ok(changing) => changing.forecast,
            Err(_) => forecast,
        }
    }

    /// The sales of the scenario: each sale of the base with the values the changes set first,
    /// then the percentage of every sale on its units on top, whatever the order the changes were
    /// made in (decisions.md, "The choices of the tickets of M4", 15).
    pub fn applied_to_the_sales(&self, sales: Vec<Sale>) -> Vec<Sale> {
        sales
            .into_iter()
            .map(|sale| {
                let mut way = sale.way().clone();
                for one in &self.0 {
                    if let ScenarioChange::OfASale { sale: id, value } = &one.change
                        && *id == sale.id()
                    {
                        way = with_the_value(way, value);
                    }
                }
                if let Some(percentage) = self.percentage_of_every_sale() {
                    way = at_the_percentage(way, percentage);
                }
                let description = SaleDescription {
                    way,
                    ..sale.description()
                };
                sale.redefined(description).unwrap_or(sale)
            })
            .collect()
    }

    /// The charges of the scenario: each charge of the base with the amount kept it sets.
    pub fn applied_to_the_charges(&self, charges: Vec<Charge>) -> Vec<Charge> {
        charges
            .into_iter()
            .map(|charge| {
                let kept = self.0.iter().find_map(|one| match &one.change {
                    ScenarioChange::ChargeKept { charge: id, kept } if *id == charge.id() => {
                        Some(kept)
                    }
                    _ => None,
                });
                let Some(kept) = kept else {
                    return charge;
                };
                let description = ChargeDescription {
                    kind: with_the_charge_kept(charge.kind().clone(), kept),
                    ..charge.description()
                };
                charge.redefined(description).unwrap_or(charge)
            })
            .collect()
    }

    /// The investments of the scenario: each investment of the base with the amount kept it sets.
    pub fn applied_to_the_investments(&self, investments: Vec<Investment>) -> Vec<Investment> {
        investments
            .into_iter()
            .map(|investment| {
                let kept = self.0.iter().find_map(|one| match &one.change {
                    ScenarioChange::InvestmentKept {
                        investment: id,
                        kept,
                    } if *id == investment.id() => Some(kept),
                    _ => None,
                });
                let Some(kept) = kept else {
                    return investment;
                };
                let mut description = investment.description();
                description.estimate.kept = kept.clone();
                investment.redefined(description).unwrap_or(investment)
            })
            .collect()
    }

    /// The loans and the aids of the scenario: each of the base, a loan with the amount it sets.
    pub fn applied_to_the_financing(&self, financing: Vec<Financing>) -> Vec<Financing> {
        financing
            .into_iter()
            .map(|one| {
                let amount = self.0.iter().find_map(|change| match &change.change {
                    ScenarioChange::LoanAmount { loan, amount } if *loan == one.id() => {
                        Some(amount)
                    }
                    _ => None,
                });
                let (
                    Some(set),
                    FinancingKind::Loan {
                        yearly_rate,
                        months,
                        deferral,
                        ..
                    },
                ) = (amount, one.kind().clone())
                else {
                    return one;
                };
                let description = FinancingDescription {
                    kind: FinancingKind::Loan {
                        amount: set.clone(),
                        yearly_rate,
                        months,
                        deferral,
                    },
                    ..one.description()
                };
                one.redefined(description).unwrap_or(one)
            })
            .collect()
    }
}

/// The way with a value of it set; a value of another way leaves it as it is.
fn with_the_value(way: SaleWay, value: &SaleValue) -> SaleWay {
    match (way, value) {
        (
            SaleWay::VisitorsAndBasket {
                visitors_in_summer,
                basket,
                ..
            },
            SaleValue::VisitorsInWinter(set),
        ) => SaleWay::VisitorsAndBasket {
            visitors_in_winter: set.clone(),
            visitors_in_summer,
            basket,
        },
        (
            SaleWay::VisitorsAndBasket {
                visitors_in_winter,
                basket,
                ..
            },
            SaleValue::VisitorsInSummer(set),
        ) => SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer: set.clone(),
            basket,
        },
        (
            SaleWay::VisitorsAndBasket {
                visitors_in_winter,
                visitors_in_summer,
                mut basket,
            },
            SaleValue::BasketLine { line, quantity },
        ) => {
            for kept in basket.iter_mut().filter(|kept| kept.id == *line) {
                kept.quantity = quantity.clone();
            }
            SaleWay::VisitorsAndBasket {
                visitors_in_winter,
                visitors_in_summer,
                basket,
            }
        }
        (
            SaleWay::ByMarket {
                mut pieces,
                placement,
                one_amount,
                markets,
            },
            SaleValue::MarketPieces { line, pieces: set },
        ) => {
            for kept in pieces.iter_mut().filter(|kept| kept.id == *line) {
                kept.pieces = set.clone();
            }
            SaleWay::ByMarket {
                pieces,
                placement,
                one_amount,
                markets,
            }
        }
        (
            SaleWay::ByMarket {
                pieces,
                placement,
                one_amount,
                ..
            },
            SaleValue::Markets(set),
        ) => SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            markets: set.as_ref().clone(),
        },
        (
            SaleWay::ByMarket {
                pieces,
                placement,
                one_amount: Some(one),
                markets,
            },
            SaleValue::Amount(set),
        ) => SaleWay::ByMarket {
            pieces,
            placement,
            one_amount: Some(MarketAmount {
                amount: set.clone(),
                ..one
            }),
            markets,
        },
        (way @ SaleWay::Gathering { .. }, value) => with_the_gathering_value(way, value),
        (
            SaleWay::AmountOverTheYear {
                shares,
                hours_per_100_euros,
                last_year_shares,
                ..
            },
            SaleValue::Amount(set),
        ) => SaleWay::AmountOverTheYear {
            amount: set.clone(),
            shares,
            hours_per_100_euros,
            last_year_shares,
        },
        (way, _) => way,
    }
}

fn with_the_gathering_value(way: SaleWay, value: &SaleValue) -> SaleWay {
    let SaleWay::Gathering {
        price_per_person,
        mut people_in_winter,
        mut people_in_summer,
        formula,
        mut dates,
        hours_per_date,
        helper,
    } = way
    else {
        return way;
    };
    match value {
        SaleValue::PeopleInWinter(set) => people_in_winter = set.clone(),
        SaleValue::PeopleInSummer(set) => people_in_summer = set.clone(),
        SaleValue::Dates(set) => dates = set.as_ref().clone(),
        _ => {}
    }
    SaleWay::Gathering {
        price_per_person,
        people_in_winter,
        people_in_summer,
        formula,
        dates,
        hours_per_date,
        helper,
    }
}

/// The way with its units at a percentage: the visitors a day, the markets of each month, the
/// participants and the amount over the year; its prices, its basket, its pieces, its dates, its
/// hours and its helper stay.
fn at_the_percentage(way: SaleWay, percentage: &Ratio) -> SaleWay {
    let factor = percentage.times(&Ratio::of(1, WHOLE_PERCENT));
    let times = |value: &Ratio| value.times(&factor);
    match way {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => SaleWay::VisitorsAndBasket {
            visitors_in_winter: times(&visitors_in_winter),
            visitors_in_summer: times(&visitors_in_summer),
            basket,
        },
        SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            markets,
        } => SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            markets: markets.map(|count| times(&count)),
        },
        SaleWay::Gathering {
            price_per_person,
            people_in_winter,
            people_in_summer,
            formula,
            dates,
            hours_per_date,
            helper,
        } => SaleWay::Gathering {
            price_per_person,
            people_in_winter: times(&people_in_winter),
            people_in_summer: times(&people_in_summer),
            formula,
            dates,
            hours_per_date,
            helper,
        },
        SaleWay::AmountOverTheYear {
            amount,
            shares,
            hours_per_100_euros,
            last_year_shares,
        } => SaleWay::AmountOverTheYear {
            amount: amount.times(&factor),
            shares,
            hours_per_100_euros,
            last_year_shares,
        },
    }
}

/// The kind of a charge with its amount kept, or the amount of a charge of the start; a share of
/// sales has none and stays as it is.
fn with_the_charge_kept(kind: ChargeKind, kept: &Amount) -> ChargeKind {
    match kind {
        ChargeKind::EachMonth {
            mut estimate,
            changes,
        } => {
            estimate.kept = kept.clone();
            ChargeKind::EachMonth { estimate, changes }
        }
        ChargeKind::EachYear {
            mut estimate,
            month,
            is_a_tax,
        } => {
            estimate.kept = kept.clone();
            ChargeKind::EachYear {
                estimate,
                month,
                is_a_tax,
            }
        }
        ChargeKind::Start { is_a_charge, .. } => ChargeKind::Start {
            amount: kept.clone(),
            is_a_charge,
        },
        share @ ChargeKind::ShareOfSales { .. } => share,
    }
}
