use comptoir_kernel::{Amount, Ratio, Refusal, Sign};

use super::calendar::{
    DAYS_MESSAGE, DaysOfTheMonths, SeasonsOfTheMonths, are_days_of, proposed_days, proposed_seasons,
};
use super::month::{MONTHS_IN_A_YEAR, Month};
use super::vat::{VAT_RATE_MESSAGE, VatPeriod, default_purchases_vat_rate, is_a_vat_rate};

identifier!(
    /// The identifier of the forecast, made by the core when it starts (UUID v7).
    ForecastId
);

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

/// The message of a contribution rate below zero, or of 100 % or more.
pub const RATE_MESSAGE: &str = "the contribution rate is 0 % or more and below 100 %, such as 13 %";

/// The message of a net pay aimed for below zero.
pub const PAY_MESSAGE: &str = "the net pay aimed for is 0 € or more, such as 1 800 €";

/// The message of an own contribution below zero.
pub const OWN_CONTRIBUTION_MESSAGE: &str = "the own contribution is 0 € or more, such as 8 000 €";

/// The message of hours of a month below zero.
pub const HOURS_MESSAGE: &str = "the hours of a month are 0 or more, such as 115";

/// The message of a change of the sales of a year below -100 %.
pub const CHANGE_MESSAGE: &str =
    "the change of the sales of a year is -100 % or more, such as 8 % or -5 %";

/// What the contributions are worked out on, as the person's status says (decisions.md, "The
/// forecast, redrawn from a spreadsheet", choice 6): their base ("assiette").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContributionBase {
    /// `turnover`: the turnover of each month.
    Turnover,
    /// `result`: the result before contributions, worked out on the year.
    Result,
}

impl ContributionBase {
    /// The key of the base, as it travels and as the journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::Turnover => "turnover",
            Self::Result => "result",
        }
    }

    /// The base of a key, none for a text that is not one.
    pub fn of_key(key: &str) -> Option<Self> {
        [Self::Turnover, Self::Result]
            .into_iter()
            .find(|base| base.key() == key)
    }
}

/// The settings of the forecast a person sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForecastField {
    FirstMonth,
    ContributionRate,
    ContributionBase,
    NetPayAimedFor,
    Hours,
    ChangeOfTheSecondYear,
    ChangeOfTheThirdYear,
    /// The days open of each month of the first year, its calendar with the seasons.
    DaysOpen,
    Seasons,
    /// What the person puts into the venue at the start, beside the loans and the aids.
    OwnContribution,
    /// The rate of VAT of the purchases of the recipes, at a venue subject to VAT.
    PurchasesVatRate,
    /// How often the VAT due is paid, at a venue subject to VAT.
    VatPeriod,
    /// What the person writes of the project for the dossier, its page "Le projet".
    Presentation,
    /// The four facts of the project page "Le projet" sets beside the presentation (decisions.md,
    /// "The choices of the tickets of M4", 23): its activity, its place, its opening and its status.
    Activity,
    Place,
    Opening,
    Status,
}

impl ForecastField {
    /// Every setting, in the order a change lists those that differ.
    pub const ALL: [Self; 17] = [
        Self::FirstMonth,
        Self::ContributionRate,
        Self::ContributionBase,
        Self::NetPayAimedFor,
        Self::Hours,
        Self::ChangeOfTheSecondYear,
        Self::ChangeOfTheThirdYear,
        Self::DaysOpen,
        Self::Seasons,
        Self::OwnContribution,
        Self::PurchasesVatRate,
        Self::VatPeriod,
        Self::Presentation,
        Self::Activity,
        Self::Place,
        Self::Opening,
        Self::Status,
    ];
}

/// Why a setting of the forecast is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForecastOutcome {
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
}

impl ForecastOutcome {
    /// The setting the refusal is about.
    pub fn field(self) -> ForecastField {
        match self {
            Self::InvalidRate => ForecastField::ContributionRate,
            Self::InvalidAmount(field) | Self::InvalidChange(field) => field,
            Self::InvalidDays => ForecastField::DaysOpen,
            Self::InvalidVatRate => ForecastField::PurchasesVatRate,
        }
    }
}

/// The hours of the person, one for each month of the first year from its first month.
pub type HoursOfTheMonths = [Ratio; MONTHS_IN_A_YEAR];

/// What the forecast is defined with, as it is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastDescription {
    pub id: ForecastId,
    pub first_month: Month,
    /// In percent, 13 for 13 %; none until the person gives it.
    pub contribution_rate: Option<Ratio>,
    pub contribution_base: ContributionBase,
    /// Each month; none until the person gives it.
    pub net_pay_aimed_for: Option<Amount>,
    /// None until the person types them.
    pub hours: Option<HoursOfTheMonths>,
    /// The change of the sales of year 2 on year 1, in percent, 8 for + 8 %.
    pub change_of_the_second_year: Ratio,
    /// The change of the sales of year 3 on year 2, in percent.
    pub change_of_the_third_year: Ratio,
    /// The calendar: the days open of each month of the first year, from its first month.
    pub days_open: DaysOfTheMonths,
    /// The calendar: the season of each month of the first year, none for a month closed.
    pub seasons: SeasonsOfTheMonths,
    /// 0 € until the person gives it.
    pub own_contribution: Amount,
    /// In percent, 5,5 % until the person gives another.
    pub purchases_vat_rate: Ratio,
    /// Each month until the person chooses each quarter.
    pub vat_period: VatPeriod,
    /// What the dossier says of the project, each none until the person writes it.
    pub project: ProjectOfTheDossier,
}

/// What the dossier says of the project beside its figures, on its page "Le projet": the
/// presentation the person writes, and four facts, each one short line (decisions.md, "The choices
/// of the tickets of M4", 23). Each is kept without the spaces at either end, and is none when it
/// holds nothing else.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectOfTheDossier {
    pub presentation: Option<String>,
    /// What the venue does: "salon de thé et pâtisserie", for example.
    pub activity: Option<String>,
    /// Where it is: "un local de 40 m² en centre-ville", for example.
    pub place: Option<String>,
    /// When it opens: "février 2027", for example, as the person writes it.
    pub opening: Option<String>,
    /// Its legal form and its regime: "entreprise individuelle, micro-entreprise", for example.
    pub status: Option<String>,
}

impl ProjectOfTheDossier {
    /// The project as it is kept: each text without the spaces at either end, none when blank.
    fn kept(self) -> Self {
        Self {
            presentation: kept_text(self.presentation),
            activity: kept_text(self.activity),
            place: kept_text(self.place),
            opening: kept_text(self.opening),
            status: kept_text(self.status),
        }
    }

    /// The text of a field of the project, none for a field that is not one of it.
    pub fn text_of(&self, field: ForecastField) -> Option<&str> {
        match field {
            ForecastField::Presentation => self.presentation.as_deref(),
            ForecastField::Activity => self.activity.as_deref(),
            ForecastField::Place => self.place.as_deref(),
            ForecastField::Opening => self.opening.as_deref(),
            ForecastField::Status => self.status.as_deref(),
            _ => None,
        }
    }
}

/// A text without the spaces at either end, none when it holds nothing else.
fn kept_text(text: Option<String>) -> Option<String> {
    let text = text?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// What a person changes of the forecast: only the settings given change. A rate, a pay or hours
/// given as none are taken away, as the undo of their first value does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ForecastChange {
    pub first_month: Option<Month>,
    pub contribution_rate: Option<Option<Ratio>>,
    pub contribution_base: Option<ContributionBase>,
    pub net_pay_aimed_for: Option<Option<Amount>>,
    pub hours: Option<Option<HoursOfTheMonths>>,
    pub change_of_the_second_year: Option<Ratio>,
    pub change_of_the_third_year: Option<Ratio>,
    pub days_open: Option<DaysOfTheMonths>,
    pub seasons: Option<SeasonsOfTheMonths>,
    pub own_contribution: Option<Amount>,
    pub purchases_vat_rate: Option<Ratio>,
    pub vat_period: Option<VatPeriod>,
    /// A text given as none, or blank, is taken away.
    pub presentation: Option<Option<String>>,
    pub activity: Option<Option<String>>,
    pub place: Option<Option<String>>,
    pub opening: Option<Option<String>>,
    pub status: Option<Option<String>>,
}

/// The forecast once changed, with the settings whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastChanging {
    pub forecast: Forecast,
    pub changed_fields: Vec<ForecastField>,
}

/// The forecast of the venue over three years, one per station, its variants being scenarios
/// (decisions.md, "The choices of the tickets of M4", 13): its first month, the contribution rate
/// the person gives and its base, the net pay they aim for each month, their hours of each month
/// of the first year, the change of the sales of years 2 and 3, each on the year before, and its
/// calendar, the days open and the season of each month of the first year, each month by its place
/// from the first month, and the person's own contribution; at a venue subject to VAT, the rate of
/// VAT of the purchases of the recipes and how often the VAT due is paid; and what the dossier says
/// of the project. The tool decides no rate. Never changed: a change gives another forecast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forecast {
    id: ForecastId,
    first_month: Month,
    contribution_rate: Option<Ratio>,
    contribution_base: ContributionBase,
    net_pay_aimed_for: Option<Amount>,
    hours: Option<HoursOfTheMonths>,
    change_of_the_second_year: Ratio,
    change_of_the_third_year: Ratio,
    days_open: DaysOfTheMonths,
    seasons: SeasonsOfTheMonths,
    own_contribution: Amount,
    purchases_vat_rate: Ratio,
    vat_period: VatPeriod,
    project: ProjectOfTheDossier,
}

impl Forecast {
    /// The forecast as it starts, from its first month: no contribution rate, on the turnover, no
    /// pay aimed for, no hours, the sales of years 2 and 3 as those of the year before, and the
    /// calendar it proposes, Monday to Friday of each month open, winter from October to April and
    /// summer from May to September, and no own contribution; the purchases at 5,5 % of VAT and
    /// the VAT due paid each month (decisions.md, "The choices of the tickets of M4", 8).
    pub fn started(id: ForecastId, first_month: Month) -> Self {
        Self {
            id,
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
        }
    }

    /// The forecast a description defines, or the refusal of its first setting that is not one, in
    /// the order of `ForecastField::ALL`. Each month's days open are those of its place from the
    /// first month, so a first month changed keeps them and is refused `invalid_days` when a month
    /// would have more days open than it has days. The texts of the project are kept without the
    /// spaces at either end, none when blank.
    pub fn define(description: ForecastDescription) -> Result<Self, Refusal<ForecastOutcome>> {
        if let Some(rate) = &description.contribution_rate {
            check(is_a_rate(rate), ForecastOutcome::InvalidRate, RATE_MESSAGE)?;
        }
        if let Some(pay) = &description.net_pay_aimed_for {
            let field = ForecastField::NetPayAimedFor;
            check(
                pay.sign() != Sign::Negative,
                ForecastOutcome::InvalidAmount(field),
                PAY_MESSAGE,
            )?;
        }
        if let Some(hours) = &description.hours {
            let all_counted = hours.iter().all(|hours| hours.sign() != Sign::Negative);
            let outcome = ForecastOutcome::InvalidAmount(ForecastField::Hours);
            check(all_counted, outcome, HOURS_MESSAGE)?;
        }
        for (change, field) in [
            (
                &description.change_of_the_second_year,
                ForecastField::ChangeOfTheSecondYear,
            ),
            (
                &description.change_of_the_third_year,
                ForecastField::ChangeOfTheThirdYear,
            ),
        ] {
            check(
                is_a_change(change),
                ForecastOutcome::InvalidChange(field),
                CHANGE_MESSAGE,
            )?;
        }
        let all_days = (description.days_open.iter().enumerate())
            .all(|(at, days)| are_days_of(days, description.first_month.after(at)));
        check(all_days, ForecastOutcome::InvalidDays, DAYS_MESSAGE)?;
        check(
            description.own_contribution.sign() != Sign::Negative,
            ForecastOutcome::InvalidAmount(ForecastField::OwnContribution),
            OWN_CONTRIBUTION_MESSAGE,
        )?;
        check(
            is_a_vat_rate(&description.purchases_vat_rate),
            ForecastOutcome::InvalidVatRate,
            VAT_RATE_MESSAGE,
        )?;
        Ok(Self {
            id: description.id,
            first_month: description.first_month,
            contribution_rate: description.contribution_rate,
            contribution_base: description.contribution_base,
            net_pay_aimed_for: description.net_pay_aimed_for,
            hours: description.hours,
            change_of_the_second_year: description.change_of_the_second_year,
            change_of_the_third_year: description.change_of_the_third_year,
            days_open: description.days_open,
            seasons: description.seasons,
            own_contribution: description.own_contribution,
            purchases_vat_rate: description.purchases_vat_rate,
            vat_period: description.vat_period,
            project: description.project.kept(),
        })
    }

    /// What the forecast is defined with.
    pub fn description(&self) -> ForecastDescription {
        ForecastDescription {
            id: self.id,
            first_month: self.first_month,
            contribution_rate: self.contribution_rate.clone(),
            contribution_base: self.contribution_base,
            net_pay_aimed_for: self.net_pay_aimed_for.clone(),
            hours: self.hours.clone(),
            change_of_the_second_year: self.change_of_the_second_year.clone(),
            change_of_the_third_year: self.change_of_the_third_year.clone(),
            days_open: self.days_open.clone(),
            seasons: self.seasons,
            own_contribution: self.own_contribution.clone(),
            purchases_vat_rate: self.purchases_vat_rate.clone(),
            vat_period: self.vat_period,
            project: self.project.clone(),
        }
    }

    pub fn id(&self) -> ForecastId {
        self.id
    }

    /// The first month of the first year.
    pub fn first_month(&self) -> Month {
        self.first_month
    }

    /// In percent, none until the person gives it.
    pub fn contribution_rate(&self) -> Option<&Ratio> {
        self.contribution_rate.as_ref()
    }

    pub fn contribution_base(&self) -> ContributionBase {
        self.contribution_base
    }

    /// Each month, none until the person gives it.
    pub fn net_pay_aimed_for(&self) -> Option<&Amount> {
        self.net_pay_aimed_for.as_ref()
    }

    /// The person's hours of each month of the first year, none until typed.
    pub fn hours(&self) -> Option<&HoursOfTheMonths> {
        self.hours.as_ref()
    }

    /// In percent, on year 1.
    pub fn change_of_the_second_year(&self) -> &Ratio {
        &self.change_of_the_second_year
    }

    /// In percent, on year 2.
    pub fn change_of_the_third_year(&self) -> &Ratio {
        &self.change_of_the_third_year
    }

    /// The days open of each month of the first year, from its first month, half days counted.
    pub fn days_open(&self) -> &DaysOfTheMonths {
        &self.days_open
    }

    /// The season of each month of the first year, from its first month: none for a month closed.
    pub fn seasons(&self) -> &SeasonsOfTheMonths {
        &self.seasons
    }

    /// What the person puts into the venue at the start, 0 € until given.
    pub fn own_contribution(&self) -> &Amount {
        &self.own_contribution
    }

    /// The rate of VAT of the purchases of the recipes, in percent: 5,5 % until given.
    pub fn purchases_vat_rate(&self) -> &Ratio {
        &self.purchases_vat_rate
    }

    /// How often the VAT due is paid: each month until the person chooses each quarter.
    pub fn vat_period(&self) -> VatPeriod {
        self.vat_period
    }

    /// What the dossier says of the project: the presentation and the four facts.
    pub fn project(&self) -> &ProjectOfTheDossier {
        &self.project
    }

    /// The days open of the first year, half days counted.
    pub fn days_open_in_the_year(&self) -> Ratio {
        (self.days_open.iter()).fold(Ratio::zero(), |total, days| total.plus(days))
    }

    /// The months of the first year with a day open or more; a month without one is closed.
    pub fn months_open(&self) -> usize {
        self.days_open.iter().filter(|days| !days.is_zero()).count()
    }

    /// The first month of the first year with a day open, which the drawings start from
    /// (decisions.md, "The choices of the tickets of M4", 11); none when every month is closed.
    pub fn first_month_open(&self) -> Option<Month> {
        let place = self.days_open.iter().position(|days| !days.is_zero())?;
        self.first_month.after(place)
    }

    /// The months of the first year, from its first month.
    pub fn months(&self) -> Vec<Month> {
        self.first_month.twelve()
    }

    /// The place of a month in the first year, from 0 for its first month; none for a month
    /// outside it.
    pub fn place_of(&self, month: Month) -> Option<usize> {
        self.months()
            .iter()
            .position(|of_the_year| *of_the_year == month)
    }

    /// The settings the person has not given yet that the forecast needs to say what is left to
    /// pay them: the contribution rate and the net pay aimed for, in that order.
    pub fn missing(&self) -> Vec<ForecastField> {
        let mut missing = Vec::new();
        if self.contribution_rate.is_none() {
            missing.push(ForecastField::ContributionRate);
        }
        if self.net_pay_aimed_for.is_none() {
            missing.push(ForecastField::NetPayAimedFor);
        }
        missing
    }

    /// This forecast with the settings a change gives, and which of them differ: none when every
    /// setting given has the value it had, and the forecast is then this one. Refused as a
    /// definition is.
    pub fn changed_by(
        &self,
        change: ForecastChange,
    ) -> Result<ForecastChanging, Refusal<ForecastOutcome>> {
        let before = self.description();
        let project = before.project;
        let forecast = Self::define(ForecastDescription {
            id: self.id,
            first_month: change.first_month.unwrap_or(before.first_month),
            contribution_rate: change.contribution_rate.unwrap_or(before.contribution_rate),
            contribution_base: change.contribution_base.unwrap_or(before.contribution_base),
            net_pay_aimed_for: change.net_pay_aimed_for.unwrap_or(before.net_pay_aimed_for),
            hours: change.hours.unwrap_or(before.hours),
            change_of_the_second_year: change
                .change_of_the_second_year
                .unwrap_or(before.change_of_the_second_year),
            change_of_the_third_year: change
                .change_of_the_third_year
                .unwrap_or(before.change_of_the_third_year),
            days_open: change.days_open.unwrap_or(before.days_open),
            seasons: change.seasons.unwrap_or(before.seasons),
            own_contribution: change.own_contribution.unwrap_or(before.own_contribution),
            purchases_vat_rate: change
                .purchases_vat_rate
                .unwrap_or(before.purchases_vat_rate),
            vat_period: change.vat_period.unwrap_or(before.vat_period),
            project: ProjectOfTheDossier {
                presentation: change.presentation.unwrap_or(project.presentation),
                activity: change.activity.unwrap_or(project.activity),
                place: change.place.unwrap_or(project.place),
                opening: change.opening.unwrap_or(project.opening),
                status: change.status.unwrap_or(project.status),
            },
        })?;
        let changed_fields: Vec<ForecastField> = ForecastField::ALL
            .into_iter()
            .filter(|&field| !self.has_same(field, &forecast))
            .collect();
        Ok(ForecastChanging {
            forecast,
            changed_fields,
        })
    }

    fn has_same(&self, field: ForecastField, other: &Self) -> bool {
        match field {
            ForecastField::FirstMonth => self.first_month == other.first_month,
            ForecastField::ContributionRate => self.contribution_rate == other.contribution_rate,
            ForecastField::ContributionBase => self.contribution_base == other.contribution_base,
            ForecastField::NetPayAimedFor => self.net_pay_aimed_for == other.net_pay_aimed_for,
            ForecastField::Hours => self.hours == other.hours,
            ForecastField::ChangeOfTheSecondYear => {
                self.change_of_the_second_year == other.change_of_the_second_year
            }
            ForecastField::ChangeOfTheThirdYear => {
                self.change_of_the_third_year == other.change_of_the_third_year
            }
            ForecastField::DaysOpen => self.days_open == other.days_open,
            ForecastField::Seasons => self.seasons == other.seasons,
            ForecastField::OwnContribution => self.own_contribution == other.own_contribution,
            ForecastField::PurchasesVatRate => self.purchases_vat_rate == other.purchases_vat_rate,
            ForecastField::VatPeriod => self.vat_period == other.vat_period,
            ForecastField::Presentation
            | ForecastField::Activity
            | ForecastField::Place
            | ForecastField::Opening
            | ForecastField::Status => self.project.text_of(field) == other.project.text_of(field),
        }
    }
}

fn check(
    holds: bool,
    outcome: ForecastOutcome,
    message: &str,
) -> Result<(), Refusal<ForecastOutcome>> {
    if holds {
        return Ok(());
    }
    Err(Refusal {
        outcome,
        message: message.to_string(),
    })
}

/// A rate from 0 % to below 100 %.
fn is_a_rate(rate: &Ratio) -> bool {
    rate.sign() != Sign::Negative && rate.compare(&Ratio::from(WHOLE_PERCENT)) == Sign::Negative
}

/// A change of -100 % or more: the sales of a year may fall to nothing, not under it.
fn is_a_change(change: &Ratio) -> bool {
    change.compare(&Ratio::from(-WHOLE_PERCENT)) != Sign::Negative
}
