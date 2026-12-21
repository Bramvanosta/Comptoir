//! How the change journal keeps a sale of the forecast: one object `forecast-sale`, with the
//! fields every sale has (`forecastId`, `name`, `channelId`, `way`, `source`, `note`, `lastYear`)
//! and those of its way, each `null` on a sale of another way. Its basket and its market's pieces
//! are fields of it, each line with its identifier, so that the undo of a write brings them back
//! under their identifiers; the months are lists of twelve, each number in the exact wire form of
//! a ratio, an amount in euros.

use comptoir_journal::{Journaled, journaled_ratio};
use comptoir_kernel::{Amount, Ratio, RatioWireForm};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::domain::assumption::AssumptionSource;
use crate::domain::forecast::ForecastId;
use crate::domain::month::MONTHS_IN_A_YEAR;
use crate::domain::sale::{
    BasketLine, ChannelId, Helper, MarketAmount, MarketPieces, OfTheMonths, Product, RecipeId,
    Sale, SaleDescription, SaleField, SaleWay, WayKind,
};

/// The kind of object a sale of the forecast is in the change journal.
pub const SALE_OBJECT_KIND: &str = "forecast-sale";

pub(super) fn name_of(field: SaleField) -> &'static str {
    match field {
        SaleField::ForecastId => "forecastId",
        SaleField::Name => "name",
        SaleField::ChannelId => "channelId",
        SaleField::Way => "way",
        SaleField::Source => "source",
        SaleField::Note => "note",
        SaleField::LastYear => "lastYear",
        SaleField::VisitorsInWinter => "visitorsInWinter",
        SaleField::VisitorsInSummer => "visitorsInSummer",
        SaleField::Basket => "basket",
        SaleField::Pieces => "pieces",
        SaleField::Placement => "placement",
        SaleField::OneAmount => "oneAmount",
        SaleField::Markets => "markets",
        SaleField::PricePerPerson => "pricePerPerson",
        SaleField::PeopleInWinter => "peopleInWinter",
        SaleField::PeopleInSummer => "peopleInSummer",
        SaleField::Formula => "formula",
        SaleField::Dates => "dates",
        SaleField::HoursPerDate => "hoursPerDate",
        SaleField::Helper => "helper",
        SaleField::Amount => "amount",
        SaleField::Shares => "shares",
        SaleField::HoursPer100Euros => "hoursPer100Euros",
        SaleField::LastYearShares => "lastYearShares",
    }
}

/// Every field of a sale, the order of the journal's names.
pub(super) const ALL_FIELDS: [SaleField; 25] = [
    SaleField::ForecastId,
    SaleField::Name,
    SaleField::ChannelId,
    SaleField::Way,
    SaleField::Source,
    SaleField::Note,
    SaleField::LastYear,
    SaleField::VisitorsInWinter,
    SaleField::VisitorsInSummer,
    SaleField::Basket,
    SaleField::Pieces,
    SaleField::Placement,
    SaleField::OneAmount,
    SaleField::Markets,
    SaleField::PricePerPerson,
    SaleField::PeopleInWinter,
    SaleField::PeopleInSummer,
    SaleField::Formula,
    SaleField::Dates,
    SaleField::HoursPerDate,
    SaleField::Helper,
    SaleField::Amount,
    SaleField::Shares,
    SaleField::HoursPer100Euros,
    SaleField::LastYearShares,
];

fn value_of(sale: &Sale, field: SaleField) -> Value {
    FlatSale::of(sale).value(field)
}

/// How the change journal tells the changes of the sales of the forecast.
pub const JOURNALED_SALE: Journaled<Sale, SaleField> = Journaled {
    object_kind: SALE_OBJECT_KIND,
    name_of,
    value_of,
};

/// A sale field by field, each none when the sale has no value for it: what a sale is journaled
/// from, and what the undo of a write puts back together from the values its entries hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct FlatSale {
    forecast_id: Option<ForecastId>,
    name: Option<String>,
    channel_id: Option<ChannelId>,
    way: Option<WayKind>,
    source: Option<AssumptionSource>,
    note: Option<String>,
    last_year: Option<Amount>,
    visitors_in_winter: Option<Ratio>,
    visitors_in_summer: Option<Ratio>,
    basket: Option<Vec<BasketLine>>,
    pieces: Option<Vec<MarketPieces>>,
    placement: Option<Amount>,
    one_amount: Option<MarketAmount>,
    markets: Option<OfTheMonths>,
    price_per_person: Option<Amount>,
    people_in_winter: Option<Ratio>,
    people_in_summer: Option<Ratio>,
    formula: Option<RecipeId>,
    dates: Option<OfTheMonths>,
    hours_per_date: Option<Ratio>,
    helper: Option<Helper>,
    amount: Option<Amount>,
    shares: Option<OfTheMonths>,
    hours_per_100_euros: Option<Ratio>,
    last_year_shares: Option<OfTheMonths>,
}

impl FlatSale {
    pub(super) fn of(sale: &Sale) -> Self {
        let description = sale.description();
        let mut flat = Self {
            forecast_id: Some(description.forecast_id),
            name: Some(description.name),
            channel_id: Some(description.channel_id),
            way: Some(description.way.kind()),
            source: Some(description.source),
            note: description.note,
            last_year: description.last_year,
            ..Self::default()
        };
        match description.way {
            SaleWay::VisitorsAndBasket {
                visitors_in_winter,
                visitors_in_summer,
                basket,
            } => {
                flat.visitors_in_winter = Some(visitors_in_winter);
                flat.visitors_in_summer = Some(visitors_in_summer);
                flat.basket = Some(basket);
            }
            SaleWay::ByMarket {
                pieces,
                placement,
                one_amount,
                markets,
            } => {
                flat.pieces = Some(pieces);
                flat.placement = Some(placement);
                flat.one_amount = one_amount;
                flat.markets = Some(markets);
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
                flat.price_per_person = Some(price_per_person);
                flat.people_in_winter = Some(people_in_winter);
                flat.people_in_summer = Some(people_in_summer);
                flat.formula = Some(formula);
                flat.dates = Some(dates);
                flat.hours_per_date = Some(hours_per_date);
                flat.helper = helper.map(|helper| *helper);
            }
            SaleWay::AmountOverTheYear {
                amount,
                shares,
                hours_per_100_euros,
                last_year_shares,
            } => {
                flat.amount = Some(amount);
                flat.shares = Some(shares);
                flat.hours_per_100_euros = Some(hours_per_100_euros);
                flat.last_year_shares = last_year_shares.map(|shares| *shares);
            }
        }
        flat
    }

    /// The value of a field as the change journal keeps it, `null` for none.
    fn value(&self, field: SaleField) -> Value {
        let amount = |amount: &Option<Amount>| journaled_ratio(amount.as_ref().map(Amount::euros));
        match field {
            SaleField::ForecastId => text(self.forecast_id.map(|id| id.to_string())),
            SaleField::Name => text(self.name.clone()),
            SaleField::ChannelId => text(self.channel_id.map(|id| id.to_string())),
            SaleField::Way => text(self.way.map(|way| way.key().to_string())),
            SaleField::Source => text(self.source.map(|source| source.key().to_string())),
            SaleField::Note => text(self.note.clone()),
            SaleField::LastYear => amount(&self.last_year),
            SaleField::VisitorsInWinter => journaled_ratio(self.visitors_in_winter.as_ref()),
            SaleField::VisitorsInSummer => journaled_ratio(self.visitors_in_summer.as_ref()),
            SaleField::Basket => self.basket.as_ref().map_or(Value::Null, |basket| {
                let lines = basket.iter().map(|line| {
                    line_value(line.id.into(), line.product, "quantity", &line.quantity)
                });
                Value::Array(lines.collect())
            }),
            SaleField::Pieces => self.pieces.as_ref().map_or(Value::Null, |pieces| {
                let lines = pieces.iter().map(|piece| {
                    line_value(piece.id.into(), piece.product, "pieces", &piece.pieces)
                });
                Value::Array(lines.collect())
            }),
            SaleField::Placement => amount(&self.placement),
            SaleField::OneAmount => self.one_amount.as_ref().map_or(Value::Null, |one| {
                json!({
                    "amount": journaled_ratio(Some(one.amount.euros())),
                    "costRate": journaled_ratio(Some(&one.cost_rate)),
                })
            }),
            SaleField::Markets => months_value(self.markets.as_ref()),
            SaleField::PricePerPerson => amount(&self.price_per_person),
            SaleField::PeopleInWinter => journaled_ratio(self.people_in_winter.as_ref()),
            SaleField::PeopleInSummer => journaled_ratio(self.people_in_summer.as_ref()),
            SaleField::Formula => text(self.formula.map(|id| id.to_string())),
            SaleField::Dates => months_value(self.dates.as_ref()),
            SaleField::HoursPerDate => journaled_ratio(self.hours_per_date.as_ref()),
            SaleField::Helper => self.helper.as_ref().map_or(Value::Null, |helper| {
                json!({
                    "name": helper.name,
                    "description": helper.description,
                    "costPerDate": journaled_ratio(Some(helper.cost_per_date.euros())),
                })
            }),
            SaleField::Amount => amount(&self.amount),
            SaleField::Shares => months_value(self.shares.as_ref()),
            SaleField::HoursPer100Euros => journaled_ratio(self.hours_per_100_euros.as_ref()),
            SaleField::LastYearShares => months_value(self.last_year_shares.as_ref()),
        }
    }

    /// Sets a field to the value the journal keeps, `null` taking it away; nothing when the value
    /// is of another shape.
    pub(super) fn set(&mut self, field: SaleField, value: &Value) -> Option<()> {
        let is_null = value.is_null();
        let amount = || ratio_of(value).map(Amount::of_euros);
        match field {
            SaleField::ForecastId => {
                self.forecast_id = optional(is_null, || uuid_of(value).map(ForecastId::from))?
            }
            SaleField::Name => self.name = optional(is_null, || text_of(value))?,
            SaleField::ChannelId => {
                self.channel_id = optional(is_null, || uuid_of(value).map(ChannelId::from))?
            }
            SaleField::Way => self.way = optional(is_null, || WayKind::of_key(value.as_str()?))?,
            SaleField::Source => {
                self.source = optional(is_null, || AssumptionSource::of_key(value.as_str()?))?;
            }
            SaleField::Note => self.note = optional(is_null, || text_of(value))?,
            SaleField::LastYear => self.last_year = optional(is_null, amount)?,
            SaleField::VisitorsInWinter => {
                self.visitors_in_winter = optional(is_null, || ratio_of(value))?
            }
            SaleField::VisitorsInSummer => {
                self.visitors_in_summer = optional(is_null, || ratio_of(value))?
            }
            SaleField::Basket => {
                self.basket = optional(is_null, || {
                    lines_of(value, "quantity", |id, product, quantity| BasketLine {
                        id: id.into(),
                        product,
                        quantity,
                    })
                })?;
            }
            SaleField::Pieces => {
                self.pieces = optional(is_null, || {
                    lines_of(value, "pieces", |id, product, pieces| MarketPieces {
                        id: id.into(),
                        product,
                        pieces,
                    })
                })?;
            }
            SaleField::Placement => self.placement = optional(is_null, amount)?,
            SaleField::OneAmount => {
                self.one_amount = optional(is_null, || {
                    Some(MarketAmount {
                        amount: Amount::of_euros(ratio_of(value.get("amount")?)?),
                        cost_rate: ratio_of(value.get("costRate")?)?,
                    })
                })?;
            }
            SaleField::Markets => self.markets = optional(is_null, || months_of(value))?,
            SaleField::PricePerPerson => self.price_per_person = optional(is_null, amount)?,
            SaleField::PeopleInWinter => {
                self.people_in_winter = optional(is_null, || ratio_of(value))?
            }
            SaleField::PeopleInSummer => {
                self.people_in_summer = optional(is_null, || ratio_of(value))?
            }
            SaleField::Formula => {
                self.formula = optional(is_null, || uuid_of(value).map(RecipeId::from))?
            }
            SaleField::Dates => self.dates = optional(is_null, || months_of(value))?,
            SaleField::HoursPerDate => self.hours_per_date = optional(is_null, || ratio_of(value))?,
            SaleField::Helper => {
                self.helper = optional(is_null, || {
                    let description = value.get("description")?;
                    Some(Helper {
                        name: text_of(value.get("name")?)?,
                        description: if description.is_null() {
                            None
                        } else {
                            Some(text_of(description)?)
                        },
                        cost_per_date: Amount::of_euros(ratio_of(value.get("costPerDate")?)?),
                    })
                })?;
            }
            SaleField::Amount => self.amount = optional(is_null, amount)?,
            SaleField::Shares => self.shares = optional(is_null, || months_of(value))?,
            SaleField::HoursPer100Euros => {
                self.hours_per_100_euros = optional(is_null, || ratio_of(value))?;
            }
            SaleField::LastYearShares => {
                self.last_year_shares = optional(is_null, || months_of(value))?;
            }
        }
        Some(())
    }

    /// The description of the sale the fields hold, under its identifier; nothing when a field its
    /// way needs is none.
    pub(super) fn description(self, id: crate::domain::sale::SaleId) -> Option<SaleDescription> {
        let way = match self.way? {
            WayKind::VisitorsAndBasket => SaleWay::VisitorsAndBasket {
                visitors_in_winter: self.visitors_in_winter?,
                visitors_in_summer: self.visitors_in_summer?,
                basket: self.basket?,
            },
            WayKind::ByMarket => SaleWay::ByMarket {
                pieces: self.pieces?,
                placement: self.placement?,
                one_amount: self.one_amount,
                markets: self.markets?,
            },
            WayKind::Gathering => SaleWay::Gathering {
                price_per_person: self.price_per_person?,
                people_in_winter: self.people_in_winter?,
                people_in_summer: self.people_in_summer?,
                formula: self.formula?,
                dates: self.dates?,
                hours_per_date: self.hours_per_date?,
                helper: self.helper.map(Box::new),
            },
            WayKind::AmountOverTheYear => SaleWay::AmountOverTheYear {
                amount: self.amount?,
                shares: self.shares?,
                hours_per_100_euros: self.hours_per_100_euros?,
                last_year_shares: self.last_year_shares.map(Box::new),
            },
        };
        Some(SaleDescription {
            id,
            forecast_id: self.forecast_id?,
            name: self.name?,
            channel_id: self.channel_id?,
            way,
            source: self.source?,
            note: self.note,
            last_year: self.last_year,
        })
    }
}

/// None for `null`, the value read otherwise, nothing when it is of another shape.
fn optional<T>(is_null: bool, read: impl FnOnce() -> Option<T>) -> Option<Option<T>> {
    if is_null {
        return Some(None);
    }
    read().map(Some)
}

fn text(value: Option<String>) -> Value {
    value.map_or(Value::Null, Value::String)
}

fn text_of(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

fn uuid_of(value: &Value) -> Option<Uuid> {
    Uuid::parse_str(value.as_str()?).ok()
}

/// A ratio as `journaled_ratio` writes it.
pub(super) fn ratio_of(value: &Value) -> Option<Ratio> {
    let wire = RatioWireForm {
        numerator: value.get("numerator")?.as_str()?.to_string(),
        denominator: value.get("denominator")?.as_str()?.to_string(),
    };
    wire.read().ok()
}

fn months_value(months: Option<&OfTheMonths>) -> Value {
    months.map_or(Value::Null, |months| {
        Value::Array(months.iter().map(|m| journaled_ratio(Some(m))).collect())
    })
}

/// The twelve months as `months_value` writes them.
pub(super) fn months_of(value: &Value) -> Option<OfTheMonths> {
    let months = value.as_array()?;
    if months.len() != MONTHS_IN_A_YEAR {
        return None;
    }
    let read: Option<Vec<Ratio>> = months.iter().map(ratio_of).collect();
    read?.try_into().ok()
}

fn line_value(id: Uuid, product: Product, counted: &str, count: &Ratio) -> Value {
    let mut line = Map::new();
    line.insert("id".to_string(), json!(id.to_string()));
    line.insert("productKind".to_string(), json!(product.kind_key()));
    line.insert("productId".to_string(), json!(product.id().to_string()));
    line.insert(counted.to_string(), journaled_ratio(Some(count)));
    Value::Object(line)
}

fn lines_of<T>(
    value: &Value,
    counted: &str,
    line: impl Fn(Uuid, Product, Ratio) -> T,
) -> Option<Vec<T>> {
    value
        .as_array()?
        .iter()
        .map(|told| {
            let id = uuid_of(told.get("id")?)?;
            let product = Product::of_kind(
                told.get("productKind")?.as_str()?,
                uuid_of(told.get("productId")?)?,
            )?;
            Some(line(id, product, ratio_of(told.get(counted)?)?))
        })
        .collect()
}
