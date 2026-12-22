use comptoir_kernel::{Amount, MAXIMUM_NAME_LENGTH, Name, Ratio, Refusal, Sign, optional_line_of};
use uuid::Uuid;

use super::assumption::{AssumptionSource, Note};
use super::forecast::ForecastId;
use super::month::MONTHS_IN_A_YEAR;

identifier!(
    /// The identifier of a sale of the forecast, made by the core when it is added (UUID v7).
    SaleId
);

identifier!(
    /// The identifier of a line of a basket, made by the core when it is added (UUID v7).
    BasketLineId
);

identifier!(
    /// The identifier of the pieces of a product a market sells, made by the core when they are
    /// added (UUID v7).
    MarketPiecesId
);

identifier!(
    /// The identifier of a channel of Profitability, as the forecast names it.
    ChannelId
);

identifier!(
    /// The identifier of a recipe of the station, as the forecast names it: the formula of a
    /// gathering, or a product.
    RecipeId
);

identifier!(
    /// The identifier of an article, as the forecast names it: one resold as it is, or one whose
    /// price a cost misses.
    ArticleId
);

/// A value for each month of the first year, from its first month.
pub type OfTheMonths = [Ratio; MONTHS_IN_A_YEAR];

/// A whole, in percent.
const WHOLE_PERCENT: i64 = 100;

/// The message of a name another sale has.
pub const NAME_TAKEN_MESSAGE: &str = "another sale of the forecast has this name";

/// The message of a quantity, a count, a price or an amount below zero.
pub const AMOUNT_MESSAGE: &str = "a quantity, a count, a price or an amount of a sale is 0 or more";

/// The message of shares of the months that do not make 100 %.
pub const SHARES_MESSAGE: &str =
    "the shares of the months of an amount over the year are 0 % or more and make 100 %";

/// The message of a product listed twice in a basket or a market.
pub const PRODUCT_TWICE_MESSAGE: &str = "a product is listed once in a basket or at a market";

/// What is sold on a channel: a recipe whose yield is in pieces, or an article resold as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Product {
    Recipe(RecipeId),
    Article(ArticleId),
}

impl Product {
    /// The key of the kind of the product: `recipe` or `article`.
    pub fn kind_key(self) -> &'static str {
        match self {
            Self::Recipe(_) => "recipe",
            Self::Article(_) => "article",
        }
    }

    /// The product of a kind's key and an identifier, none for a key that is not one.
    pub fn of_kind(key: &str, id: Uuid) -> Option<Self> {
        match key {
            "recipe" => Some(Self::Recipe(id.into())),
            "article" => Some(Self::Article(id.into())),
            _ => None,
        }
    }

    /// The identifier of the recipe or of the article.
    pub fn id(self) -> Uuid {
        match self {
            Self::Recipe(id) => id.into(),
            Self::Article(id) => id.into(),
        }
    }
}

/// A product of the channel in the basket of a visitor, and the quantity of it a visitor takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasketLine {
    pub id: BasketLineId,
    pub product: Product,
    pub quantity: Ratio,
}

/// A product of the channel sold at a market, and the pieces of it a market sells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketPieces {
    pub id: MarketPiecesId,
    pub product: Product,
    pub pieces: Ratio,
}

/// A market forecast as one amount, what the stall brings in all, and its cost rate, in percent:
/// that of its own pieces when it was switched (decisions.md, "The choices of the tickets of M4",
/// 3), which the person may change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarketAmount {
    pub amount: Amount,
    /// In percent, 24,8 for 24,8 %: the material, the packaging, the energy and the flat amounts
    /// of the pieces over what they bring.
    pub cost_rate: Ratio,
}

/// The person paid at each date of a gathering, counted in the staff: a name, a description of one
/// line, and a cost a date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Helper {
    pub name: String,
    pub description: Option<String>,
    pub cost_per_date: Amount,
}

/// How a sale is forecast, chosen per sale (decisions.md, "The forecast, redrawn from a
/// spreadsheet", choices 1, 3, 12, 16 and 19), each way with what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaleWay {
    /// Visitors a day in each season, times a basket of products of the channel.
    VisitorsAndBasket {
        visitors_in_winter: Ratio,
        visitors_in_summer: Ratio,
        basket: Vec<BasketLine>,
    },
    /// The pieces of each product of the channel a market sells, or one amount a market, the
    /// placement of a market, and the markets of each month. A market forecast as one amount keeps
    /// its pieces as they were, so that switched back it sells them again.
    ByMarket {
        pieces: Vec<MarketPieces>,
        placement: Amount,
        /// None while the market is forecast product by product.
        one_amount: Option<MarketAmount>,
        markets: OfTheMonths,
    },
    /// Dates times participants times a price; a recipe of the station as its formula, whose
    /// cost of one piece is what one person costs; its hours a date; a helper paid at each date.
    Gathering {
        price_per_person: Amount,
        people_in_winter: Ratio,
        people_in_summer: Ratio,
        formula: RecipeId,
        dates: OfTheMonths,
        hours_per_date: Ratio,
        helper: Option<Box<Helper>>,
    },
    /// An amount over the year spread by month in shares making 100 %, its cost following the
    /// products of its channel, its hours for each 100 € sold, and last year's spread it may take.
    AmountOverTheYear {
        amount: Amount,
        /// In percent.
        shares: OfTheMonths,
        hours_per_100_euros: Ratio,
        /// In percent, none when the person gives none.
        last_year_shares: Option<Box<OfTheMonths>>,
    },
}

/// The ways a sale is forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WayKind {
    VisitorsAndBasket,
    ByMarket,
    Gathering,
    AmountOverTheYear,
}

impl WayKind {
    pub const ALL: [Self; 4] = [
        Self::VisitorsAndBasket,
        Self::ByMarket,
        Self::Gathering,
        Self::AmountOverTheYear,
    ];

    /// The key of the way, as it travels and as the journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::VisitorsAndBasket => "visitors_and_basket",
            Self::ByMarket => "by_market",
            Self::Gathering => "gathering",
            Self::AmountOverTheYear => "amount_over_the_year",
        }
    }

    /// The way of a key, none for a text that is not one.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|way| way.key() == key)
    }

    /// The fields of a sale of this way beside those every sale has, in their order.
    pub fn fields(self) -> &'static [SaleField] {
        match self {
            Self::VisitorsAndBasket => &[
                SaleField::VisitorsInWinter,
                SaleField::VisitorsInSummer,
                SaleField::Basket,
            ],
            Self::ByMarket => &[
                SaleField::Pieces,
                SaleField::Placement,
                SaleField::OneAmount,
                SaleField::Markets,
            ],
            Self::Gathering => &[
                SaleField::PricePerPerson,
                SaleField::PeopleInWinter,
                SaleField::PeopleInSummer,
                SaleField::Formula,
                SaleField::Dates,
                SaleField::HoursPerDate,
                SaleField::Helper,
            ],
            Self::AmountOverTheYear => &[
                SaleField::Amount,
                SaleField::Shares,
                SaleField::HoursPer100Euros,
                SaleField::LastYearShares,
            ],
        }
    }
}

impl SaleWay {
    pub fn kind(&self) -> WayKind {
        match self {
            Self::VisitorsAndBasket { .. } => WayKind::VisitorsAndBasket,
            Self::ByMarket { .. } => WayKind::ByMarket,
            Self::Gathering { .. } => WayKind::Gathering,
            Self::AmountOverTheYear { .. } => WayKind::AmountOverTheYear,
        }
    }

    /// The products of the channel the way names, in their order: those of the basket or the
    /// market's pieces.
    pub fn products(&self) -> Vec<Product> {
        match self {
            Self::VisitorsAndBasket { basket, .. } => basket.iter().map(|l| l.product).collect(),
            Self::ByMarket { pieces, .. } => pieces.iter().map(|p| p.product).collect(),
            Self::Gathering { .. } | Self::AmountOverTheYear { .. } => Vec::new(),
        }
    }
}

/// The fields of a sale, as the journal names them and a refusal names the one it is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleField {
    ForecastId,
    Name,
    ChannelId,
    Way,
    Source,
    Note,
    LastYear,
    VisitorsInWinter,
    VisitorsInSummer,
    Basket,
    Pieces,
    Placement,
    OneAmount,
    Markets,
    PricePerPerson,
    PeopleInWinter,
    PeopleInSummer,
    Formula,
    Dates,
    HoursPerDate,
    Helper,
    Amount,
    Shares,
    HoursPer100Euros,
    LastYearShares,
}

impl SaleField {
    /// The fields every sale has, in their order.
    pub const COMMON: [Self; 7] = [
        Self::ForecastId,
        Self::Name,
        Self::ChannelId,
        Self::Way,
        Self::Source,
        Self::Note,
        Self::LastYear,
    ];

    /// The fields of a sale of a way: those every sale has, then those of its way.
    pub fn of_the_way(way: WayKind) -> Vec<Self> {
        let mut fields = Self::COMMON.to_vec();
        fields.extend_from_slice(way.fields());
        fields
    }
}

/// Why a sale is refused, by its rules or by those of its use cases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleOutcome {
    /// `invalid_name`: the name of the sale is not a name.
    InvalidName,
    /// `invalid_note`: the note is not one (`Note::parse`).
    InvalidNote,
    /// `invalid_helper`: the helper's name is not a name, or its description is longer than a
    /// name.
    InvalidHelper,
    /// `invalid_amount`: a quantity, a count, a price, an amount or hours below zero, on its field.
    InvalidAmount(SaleField),
    /// `shares_not_whole`: the shares of the months do not make 100 %, or one is below zero.
    SharesNotWhole(SaleField),
    /// `product_listed_twice`: a product is listed twice in a basket or at a market.
    ProductListedTwice,
    /// `name_taken`: another sale of the forecast has the name, whatever the case of its letters.
    NameTaken,
    /// `product_not_on_the_channel`: a product of the basket or of the market is not sold on the
    /// channel of the sale.
    ProductNotOnTheChannel,
    /// `unknown_channel`: no channel has the identifier.
    UnknownChannel,
    /// `unknown_formula`: no recipe of the station has the identifier of the formula.
    UnknownFormula,
    /// `no_forecast`: the station has not started its forecast.
    NoForecast,
    /// `unknown_sale`: no sale of the forecast has the identifier.
    UnknownSale,
    /// `not_a_market`: the sale is not forecast by market.
    NotAMarket,
    /// `no_last_year_spread`: the sale is not an amount over the year with last year's spread.
    NoLastYearSpread,
}

/// What a sale is defined with, as it is kept, its name and its note as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleDescription {
    pub id: SaleId,
    pub forecast_id: ForecastId,
    pub name: String,
    pub channel_id: ChannelId,
    pub way: SaleWay,
    pub source: AssumptionSource,
    pub note: Option<String>,
    /// Last year's turnover of the sale, for reference.
    pub last_year: Option<Amount>,
}

/// A sale of the forecast, one way the venue expects to sell (glossary, "Forecast sale"): its
/// name, unique in the forecast whatever the case of its letters, its channel, its way, its
/// source, its note and, for reference, last year's figure. Never changed: a change gives another
/// sale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    id: SaleId,
    forecast_id: ForecastId,
    name: Name,
    channel_id: ChannelId,
    way: SaleWay,
    source: AssumptionSource,
    note: Option<Note>,
    last_year: Option<Amount>,
}

impl Sale {
    /// The sale a description defines, its name, its helper and its note made what they keep, or
    /// the refusal of its first field that is not one: the name, the note, last year's figure,
    /// then the fields of its way in their order. Whether its products are sold on its channel,
    /// its name free and its formula a recipe, its use cases read.
    pub fn define(description: SaleDescription) -> Result<Self, Refusal<SaleOutcome>> {
        let name = Name::parse(&description.name, "the name of a sale")
            .map_err(|refused| refusal(SaleOutcome::InvalidName, refused.message))?;
        let note = Note::parse(description.note.as_deref())
            .map_err(|refused| refusal(SaleOutcome::InvalidNote, refused.message))?;
        if let Some(last_year) = &description.last_year {
            counted(last_year.euros(), SaleField::LastYear)?;
        }
        let way = defined_way(description.way)?;
        Ok(Self {
            id: description.id,
            forecast_id: description.forecast_id,
            name,
            channel_id: description.channel_id,
            way,
            source: description.source,
            note,
            last_year: description.last_year,
        })
    }

    /// What the sale is defined with.
    pub fn description(&self) -> SaleDescription {
        SaleDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            name: self.name.value().to_string(),
            channel_id: self.channel_id,
            way: self.way.clone(),
            source: self.source,
            note: self.note.as_ref().map(|note| note.value().to_string()),
            last_year: self.last_year.clone(),
        }
    }

    pub fn id(&self) -> SaleId {
        self.id
    }

    pub fn forecast_id(&self) -> ForecastId {
        self.forecast_id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn channel_id(&self) -> ChannelId {
        self.channel_id
    }

    pub fn way(&self) -> &SaleWay {
        &self.way
    }

    pub fn source(&self) -> AssumptionSource {
        self.source
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    pub fn last_year(&self) -> Option<&Amount> {
        self.last_year.as_ref()
    }

    /// This sale with another description of the same identifier and forecast, refused as a
    /// definition is.
    pub fn redefined(&self, description: SaleDescription) -> Result<Self, Refusal<SaleOutcome>> {
        Self::define(SaleDescription {
            id: self.id,
            forecast_id: self.forecast_id,
            ..description
        })
    }

    /// This sale in a forecast.
    pub(crate) fn in_the_forecast(self, forecast_id: ForecastId) -> Self {
        Self {
            forecast_id,
            ..self
        }
    }

    /// The fields whose value differs from another sale's, in the order of the fields of both
    /// ways, those every sale has first.
    pub fn fields_that_differ(&self, other: &Self) -> Vec<SaleField> {
        let mut fields = SaleField::of_the_way(self.way.kind());
        for field in other.way.kind().fields() {
            if !fields.contains(field) {
                fields.push(*field);
            }
        }
        fields
            .into_iter()
            .filter(|&field| !self.has_same(field, other))
            .collect()
    }

    fn has_same(&self, field: SaleField, other: &Self) -> bool {
        match field {
            SaleField::ForecastId => self.forecast_id == other.forecast_id,
            SaleField::Name => self.name.value() == other.name.value(),
            SaleField::ChannelId => self.channel_id == other.channel_id,
            SaleField::Way => self.way.kind() == other.way.kind(),
            SaleField::Source => self.source == other.source,
            SaleField::Note => self.note == other.note,
            SaleField::LastYear => self.last_year == other.last_year,
            _ => way_field(&self.way, field) == way_field(&other.way, field),
        }
    }
}

/// What a field of a way holds, to tell whether two ways differ on it; none for a field of
/// another way.
#[derive(Debug, PartialEq)]
enum WayValue<'a> {
    Ratio(&'a Ratio),
    Amount(&'a Amount),
    Basket(&'a [BasketLine]),
    Pieces(&'a [MarketPieces]),
    OneAmount(Option<&'a MarketAmount>),
    Months(Option<&'a OfTheMonths>),
    Formula(RecipeId),
    Helper(Option<&'a Helper>),
}

fn way_field(way: &SaleWay, field: SaleField) -> Option<WayValue<'_>> {
    Some(match (way, field) {
        (
            SaleWay::VisitorsAndBasket {
                visitors_in_winter, ..
            },
            SaleField::VisitorsInWinter,
        ) => WayValue::Ratio(visitors_in_winter),
        (
            SaleWay::VisitorsAndBasket {
                visitors_in_summer, ..
            },
            SaleField::VisitorsInSummer,
        ) => WayValue::Ratio(visitors_in_summer),
        (SaleWay::VisitorsAndBasket { basket, .. }, SaleField::Basket) => WayValue::Basket(basket),
        (SaleWay::ByMarket { pieces, .. }, SaleField::Pieces) => WayValue::Pieces(pieces),
        (SaleWay::ByMarket { placement, .. }, SaleField::Placement) => WayValue::Amount(placement),
        (SaleWay::ByMarket { one_amount, .. }, SaleField::OneAmount) => {
            WayValue::OneAmount(one_amount.as_ref())
        }
        (SaleWay::ByMarket { markets, .. }, SaleField::Markets) => WayValue::Months(Some(markets)),
        (
            SaleWay::Gathering {
                price_per_person, ..
            },
            SaleField::PricePerPerson,
        ) => WayValue::Amount(price_per_person),
        (
            SaleWay::Gathering {
                people_in_winter, ..
            },
            SaleField::PeopleInWinter,
        ) => WayValue::Ratio(people_in_winter),
        (
            SaleWay::Gathering {
                people_in_summer, ..
            },
            SaleField::PeopleInSummer,
        ) => WayValue::Ratio(people_in_summer),
        (SaleWay::Gathering { formula, .. }, SaleField::Formula) => WayValue::Formula(*formula),
        (SaleWay::Gathering { dates, .. }, SaleField::Dates) => WayValue::Months(Some(dates)),
        (SaleWay::Gathering { hours_per_date, .. }, SaleField::HoursPerDate) => {
            WayValue::Ratio(hours_per_date)
        }
        (SaleWay::Gathering { helper, .. }, SaleField::Helper) => {
            WayValue::Helper(helper.as_deref())
        }
        (SaleWay::AmountOverTheYear { amount, .. }, SaleField::Amount) => WayValue::Amount(amount),
        (SaleWay::AmountOverTheYear { shares, .. }, SaleField::Shares) => {
            WayValue::Months(Some(shares))
        }
        (
            SaleWay::AmountOverTheYear {
                hours_per_100_euros,
                ..
            },
            SaleField::HoursPer100Euros,
        ) => WayValue::Ratio(hours_per_100_euros),
        (
            SaleWay::AmountOverTheYear {
                last_year_shares, ..
            },
            SaleField::LastYearShares,
        ) => WayValue::Months(last_year_shares.as_deref()),
        _ => return None,
    })
}

fn refusal(outcome: SaleOutcome, message: impl Into<String>) -> Refusal<SaleOutcome> {
    Refusal {
        outcome,
        message: message.into(),
    }
}

/// A value of zero or more, refused `invalid_amount` on its field otherwise.
fn counted(value: &Ratio, field: SaleField) -> Result<(), Refusal<SaleOutcome>> {
    if value.sign() == Sign::Negative {
        return Err(refusal(SaleOutcome::InvalidAmount(field), AMOUNT_MESSAGE));
    }
    Ok(())
}

fn all_counted(values: &OfTheMonths, field: SaleField) -> Result<(), Refusal<SaleOutcome>> {
    values.iter().try_for_each(|value| counted(value, field))
}

/// Shares of each month of zero or more making 100 %, refused `shares_not_whole` otherwise.
fn whole(shares: &OfTheMonths, field: SaleField) -> Result<(), Refusal<SaleOutcome>> {
    let total = shares
        .iter()
        .fold(Ratio::zero(), |sum, share| sum.plus(share));
    let each_counted = shares.iter().all(|share| share.sign() != Sign::Negative);
    if !each_counted || total != Ratio::from(WHOLE_PERCENT) {
        return Err(refusal(SaleOutcome::SharesNotWhole(field), SHARES_MESSAGE));
    }
    Ok(())
}

fn listed_once(products: &[Product]) -> Result<(), Refusal<SaleOutcome>> {
    let twice = (1..products.len()).any(|at| products[..at].contains(&products[at]));
    if twice {
        return Err(refusal(
            SaleOutcome::ProductListedTwice,
            PRODUCT_TWICE_MESSAGE,
        ));
    }
    Ok(())
}

/// The way, its helper made what it keeps, or the refusal of its first field that is not one.
fn defined_way(way: SaleWay) -> Result<SaleWay, Refusal<SaleOutcome>> {
    match way {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => {
            counted(&visitors_in_winter, SaleField::VisitorsInWinter)?;
            counted(&visitors_in_summer, SaleField::VisitorsInSummer)?;
            for line in &basket {
                counted(&line.quantity, SaleField::Basket)?;
            }
            listed_once(&basket.iter().map(|l| l.product).collect::<Vec<_>>())?;
            Ok(SaleWay::VisitorsAndBasket {
                visitors_in_winter,
                visitors_in_summer,
                basket,
            })
        }
        SaleWay::ByMarket {
            pieces,
            placement,
            one_amount,
            markets,
        } => {
            for piece in &pieces {
                counted(&piece.pieces, SaleField::Pieces)?;
            }
            listed_once(&pieces.iter().map(|p| p.product).collect::<Vec<_>>())?;
            counted(placement.euros(), SaleField::Placement)?;
            if let Some(one) = &one_amount {
                counted(one.amount.euros(), SaleField::OneAmount)?;
                counted(&one.cost_rate, SaleField::OneAmount)?;
            }
            all_counted(&markets, SaleField::Markets)?;
            Ok(SaleWay::ByMarket {
                pieces,
                placement,
                one_amount,
                markets,
            })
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
            counted(price_per_person.euros(), SaleField::PricePerPerson)?;
            counted(&people_in_winter, SaleField::PeopleInWinter)?;
            counted(&people_in_summer, SaleField::PeopleInSummer)?;
            all_counted(&dates, SaleField::Dates)?;
            counted(&hours_per_date, SaleField::HoursPerDate)?;
            let helper = helper
                .map(|helper| defined_helper(*helper).map(Box::new))
                .transpose()?;
            Ok(SaleWay::Gathering {
                price_per_person,
                people_in_winter,
                people_in_summer,
                formula,
                dates,
                hours_per_date,
                helper,
            })
        }
        SaleWay::AmountOverTheYear {
            amount,
            shares,
            hours_per_100_euros,
            last_year_shares,
        } => {
            counted(amount.euros(), SaleField::Amount)?;
            whole(&shares, SaleField::Shares)?;
            counted(&hours_per_100_euros, SaleField::HoursPer100Euros)?;
            if let Some(last_year) = &last_year_shares {
                whole(last_year, SaleField::LastYearShares)?;
            }
            Ok(SaleWay::AmountOverTheYear {
                amount,
                shares,
                hours_per_100_euros,
                last_year_shares,
            })
        }
    }
}

fn defined_helper(helper: Helper) -> Result<Helper, Refusal<SaleOutcome>> {
    let invalid = |said: String| refusal(SaleOutcome::InvalidHelper, said);
    let name = Name::parse(&helper.name, "the name of a helper")
        .map_err(|refused| invalid(refused.message))?;
    let description = optional_line_of(helper.description.as_deref(), MAXIMUM_NAME_LENGTH)
        .map_err(|said| invalid(format!("the description of a helper {said}")))?;
    counted(helper.cost_per_date.euros(), SaleField::Helper)?;
    Ok(Helper {
        name: name.value().to_string(),
        description,
        cost_per_date: helper.cost_per_date,
    })
}
