//! The sales of the forecast, in `forecast_sale`, with their basket lines, their pieces at a market
//! and their months, in `forecast_basket_line`, `forecast_market_pieces` and `forecast_sale_month`.

use comptoir_forecast::{
    BasketLine, Helper, MarketAmount, MarketPieces, OfTheMonths, Product, Sale, SaleAddition,
    SaleDescription, SaleId, SaleReading, SaleRepository, SaleWay, WayKind,
};
use comptoir_kernel::{Amount, Ratio};
use sqlx::SqliteConnection;
use sqlx::sqlite::SqliteRow;

use super::{
    ARow, ByObject, all_months_of, months_of, optional_months, place, with_optional_ratio,
    with_ratio,
};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

const OBJECT: &str = "sale of the forecast";

/// The sales of the forecast in the order they were added, in four statements whatever their
/// number.
pub(super) async fn sales_in(connection: &mut SqliteConnection) -> Result<Vec<Sale>, sqlx::Error> {
    let sales = sqlx::query("SELECT * FROM forecast_sale ORDER BY position")
        .fetch_all(&mut *connection)
        .await?;
    let lines = sqlx::query("SELECT * FROM forecast_basket_line ORDER BY sale_id, position")
        .fetch_all(&mut *connection)
        .await?;
    let pieces = sqlx::query("SELECT * FROM forecast_market_pieces ORDER BY sale_id, position")
        .fetch_all(&mut *connection)
        .await?;
    let months = sqlx::query("SELECT * FROM forecast_sale_month ORDER BY id, place")
        .fetch_all(&mut *connection)
        .await?;
    let mut lines = ByObject::of(lines, "sale_id")?;
    let mut pieces = ByObject::of(pieces, "sale_id")?;
    let mut months = ByObject::of(months, "id")?;
    sales
        .iter()
        .map(|row| {
            let sale = ARow::of(row, OBJECT, "id")?;
            let held = Held {
                lines: lines.take(sale.id()),
                pieces: pieces.take(sale.id()),
                months: months.take(sale.id()),
            };
            sale_of(&sale, &held)
        })
        .collect()
}

/// The rows of the lists a sale holds.
struct Held {
    lines: Vec<SqliteRow>,
    pieces: Vec<SqliteRow>,
    months: Vec<SqliteRow>,
}

fn sale_of(sale: &ARow<'_>, held: &Held) -> Result<Sale, sqlx::Error> {
    let description = SaleDescription {
        id: sale.id().into(),
        forecast_id: sale.uuid("forecast_id")?.into(),
        name: sale.text("name")?,
        channel_id: sale.uuid("channel_id")?.into(),
        way: way_of(sale, held)?,
        source: sale.source()?,
        note: sale.optional_text("note")?,
        last_year: sale.optional_amount("last_year")?,
    };
    Sale::define(description).map_err(|refusal| sale.corrupted(&refusal.message))
}

fn product_of(line: &ARow<'_>) -> Result<Product, sqlx::Error> {
    let kind = line.text("product_kind")?;
    let id = line.uuid("product_id")?;
    Product::of_kind(&kind, id)
        .ok_or_else(|| line.corrupted("a product of it is neither a recipe nor an article"))
}

fn way_of(sale: &ARow<'_>, held: &Held) -> Result<SaleWay, sqlx::Error> {
    let key = sale.text("way")?;
    let way =
        WayKind::of_key(&key).ok_or_else(|| sale.corrupted("its way is not one of the domain"))?;
    Ok(match way {
        WayKind::VisitorsAndBasket => SaleWay::VisitorsAndBasket {
            visitors_in_winter: sale.ratio("visitors_in_winter")?,
            visitors_in_summer: sale.ratio("visitors_in_summer")?,
            basket: (held.lines.iter())
                .map(|row| {
                    let line = sale.on(row);
                    Ok(BasketLine {
                        id: line.uuid("id")?.into(),
                        product: product_of(&line)?,
                        quantity: line.ratio("quantity")?,
                    })
                })
                .collect::<Result<_, sqlx::Error>>()?,
        },
        WayKind::ByMarket => SaleWay::ByMarket {
            pieces: (held.pieces.iter())
                .map(|row| {
                    let line = sale.on(row);
                    Ok(MarketPieces {
                        id: line.uuid("id")?.into(),
                        product: product_of(&line)?,
                        pieces: line.ratio("pieces")?,
                    })
                })
                .collect::<Result<_, sqlx::Error>>()?,
            placement: sale.amount("placement")?,
            one_amount: match sale.optional_amount("one_amount")? {
                None => None,
                Some(amount) => Some(MarketAmount {
                    amount,
                    cost_rate: sale.ratio("one_amount_cost_rate")?,
                }),
            },
            markets: all_months_of(sale, &held.months, "value")?,
        },
        WayKind::Gathering => SaleWay::Gathering {
            price_per_person: sale.amount("price_per_person")?,
            people_in_winter: sale.ratio("people_in_winter")?,
            people_in_summer: sale.ratio("people_in_summer")?,
            formula: sale.uuid("formula_id")?.into(),
            dates: all_months_of(sale, &held.months, "value")?,
            hours_per_date: sale.ratio("hours_per_date")?,
            helper: match sale.optional_text("helper_name")? {
                None => None,
                Some(name) => Some(Box::new(Helper {
                    name,
                    description: sale.optional_text("helper_description")?,
                    cost_per_date: sale.amount("helper_cost_per_date")?,
                })),
            },
        },
        WayKind::AmountOverTheYear => {
            let last_year = months_of(sale, &held.months, |month| {
                month.optional_ratio("last_year_share")
            })?
            .map(|shares| optional_months(sale, shares, "last year's shares"))
            .transpose()?
            .flatten();
            SaleWay::AmountOverTheYear {
                amount: sale.amount("amount")?,
                shares: all_months_of(sale, &held.months, "value")?,
                hours_per_100_euros: sale.ratio("hours_per_100_euros")?,
                last_year_shares: last_year.map(Box::new),
            }
        }
    })
}

/// The values of the columns of a way, each none but those of its way.
#[derive(Default)]
struct WayColumns<'s> {
    visitors_in_winter: Option<&'s Ratio>,
    visitors_in_summer: Option<&'s Ratio>,
    placement: Option<&'s Amount>,
    one_amount: Option<&'s MarketAmount>,
    price_per_person: Option<&'s Amount>,
    people_in_winter: Option<&'s Ratio>,
    people_in_summer: Option<&'s Ratio>,
    hours_per_date: Option<&'s Ratio>,
    helper: Option<&'s Helper>,
    formula: Option<String>,
    amount: Option<&'s Amount>,
    hours_per_100_euros: Option<&'s Ratio>,
    months: Option<&'s OfTheMonths>,
    last_year_shares: Option<&'s OfTheMonths>,
}

fn columns_of(way: &SaleWay) -> WayColumns<'_> {
    match way {
        SaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            ..
        } => WayColumns {
            visitors_in_winter: Some(visitors_in_winter),
            visitors_in_summer: Some(visitors_in_summer),
            ..WayColumns::default()
        },
        SaleWay::ByMarket {
            placement,
            one_amount,
            markets,
            ..
        } => WayColumns {
            placement: Some(placement),
            one_amount: one_amount.as_ref(),
            months: Some(markets),
            ..WayColumns::default()
        },
        SaleWay::Gathering {
            price_per_person,
            people_in_winter,
            people_in_summer,
            formula,
            dates,
            hours_per_date,
            helper,
        } => WayColumns {
            price_per_person: Some(price_per_person),
            people_in_winter: Some(people_in_winter),
            people_in_summer: Some(people_in_summer),
            hours_per_date: Some(hours_per_date),
            helper: helper.as_deref(),
            formula: Some(formula.to_string()),
            months: Some(dates),
            ..WayColumns::default()
        },
        SaleWay::AmountOverTheYear {
            amount,
            shares,
            hours_per_100_euros,
            last_year_shares,
        } => WayColumns {
            amount: Some(amount),
            hours_per_100_euros: Some(hours_per_100_euros),
            months: Some(shares),
            last_year_shares: last_year_shares.as_deref(),
            ..WayColumns::default()
        },
    }
}

/// Writes a sale at a position, with its lists.
async fn insert(
    connection: &mut SqliteConnection,
    sale: &Sale,
    position: i64,
) -> Result<(), sqlx::Error> {
    let way = columns_of(sale.way());
    let statement = sqlx::query(
        "INSERT INTO forecast_sale (id, forecast_id, name, folded_name, position, channel_id, way, \
         source, note, last_year_numerator, last_year_denominator, visitors_in_winter_numerator, \
         visitors_in_winter_denominator, visitors_in_summer_numerator, \
         visitors_in_summer_denominator, placement_numerator, placement_denominator, \
         one_amount_numerator, one_amount_denominator, one_amount_cost_rate_numerator, \
         one_amount_cost_rate_denominator, price_per_person_numerator, \
         price_per_person_denominator, people_in_winter_numerator, people_in_winter_denominator, \
         people_in_summer_numerator, people_in_summer_denominator, hours_per_date_numerator, \
         hours_per_date_denominator, helper_cost_per_date_numerator, \
         helper_cost_per_date_denominator, formula_id, helper_name, helper_description, \
         amount_numerator, amount_denominator, hours_per_100_euros_numerator, \
         hours_per_100_euros_denominator) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, \
         ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(sale.id().to_string())
    .bind(sale.forecast_id().to_string())
    .bind(sale.name().value().to_string())
    .bind(sale.name().folded().to_string())
    .bind(position)
    .bind(sale.channel_id().to_string())
    .bind(sale.way().kind().key())
    .bind(sale.source().key())
    .bind(sale.note().map(|note| note.value().to_string()));
    let statement = with_optional_ratio(statement, sale.last_year().map(Amount::euros));
    let statement = with_optional_ratio(statement, way.visitors_in_winter);
    let statement = with_optional_ratio(statement, way.visitors_in_summer);
    let statement = with_optional_ratio(statement, way.placement.map(Amount::euros));
    let statement = with_optional_ratio(statement, way.one_amount.map(|one| one.amount.euros()));
    let statement = with_optional_ratio(statement, way.one_amount.map(|one| &one.cost_rate));
    let statement = with_optional_ratio(statement, way.price_per_person.map(Amount::euros));
    let statement = with_optional_ratio(statement, way.people_in_winter);
    let statement = with_optional_ratio(statement, way.people_in_summer);
    let statement = with_optional_ratio(statement, way.hours_per_date);
    let statement = with_optional_ratio(
        statement,
        way.helper.map(|helper| helper.cost_per_date.euros()),
    )
    .bind(way.formula.clone())
    .bind(way.helper.map(|helper| helper.name.clone()))
    .bind(way.helper.and_then(|helper| helper.description.clone()));
    let statement = with_optional_ratio(statement, way.amount.map(Amount::euros));
    with_optional_ratio(statement, way.hours_per_100_euros)
        .execute(&mut *connection)
        .await?;
    insert_lists(connection, sale, &way).await
}

async fn insert_lists(
    connection: &mut SqliteConnection,
    sale: &Sale,
    way: &WayColumns<'_>,
) -> Result<(), sqlx::Error> {
    let lines: Vec<(String, Product, &Ratio)> = match sale.way() {
        SaleWay::VisitorsAndBasket { basket, .. } => (basket.iter())
            .map(|line| (line.id.to_string(), line.product, &line.quantity))
            .collect(),
        SaleWay::ByMarket { pieces, .. } => (pieces.iter())
            .map(|line| (line.id.to_string(), line.product, &line.pieces))
            .collect(),
        _ => Vec::new(),
    };
    let statement = match sale.way() {
        SaleWay::ByMarket { .. } => {
            "INSERT INTO forecast_market_pieces (id, sale_id, position, product_kind, product_id, \
             pieces_numerator, pieces_denominator) VALUES (?, ?, ?, ?, ?, ?, ?)"
        }
        _ => {
            "INSERT INTO forecast_basket_line (id, sale_id, position, product_kind, product_id, \
             quantity_numerator, quantity_denominator) VALUES (?, ?, ?, ?, ?, ?, ?)"
        }
    };
    for (at, (id, product, value)) in lines.into_iter().enumerate() {
        let written = sqlx::query(statement)
            .bind(id)
            .bind(sale.id().to_string())
            .bind(place(at) + 1)
            .bind(product.kind_key())
            .bind(product.id().to_string());
        with_ratio(written, value).execute(&mut *connection).await?;
    }
    if let Some(months) = way.months {
        for (at, value) in months.iter().enumerate() {
            let written = sqlx::query(
                "INSERT INTO forecast_sale_month (id, place, value_numerator, value_denominator, \
                 last_year_share_numerator, last_year_share_denominator) \
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(sale.id().to_string())
            .bind(place(at));
            let written = with_ratio(written, value);
            let last_year = way.last_year_shares.map(|shares| &shares[at]);
            with_optional_ratio(written, last_year)
                .execute(&mut *connection)
                .await?;
        }
    }
    Ok(())
}

/// Removes a sale and its lists: its position, none when no sale has the identifier.
async fn delete(connection: &mut SqliteConnection, id: SaleId) -> Result<Option<i64>, sqlx::Error> {
    let position: Option<i64> =
        sqlx::query_scalar("SELECT position FROM forecast_sale WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&mut *connection)
            .await?;
    if position.is_none() {
        return Ok(None);
    }
    for statement in [
        "DELETE FROM forecast_basket_line WHERE sale_id = ?",
        "DELETE FROM forecast_market_pieces WHERE sale_id = ?",
        "DELETE FROM forecast_sale_month WHERE id = ?",
        "DELETE FROM forecast_sale WHERE id = ?",
    ] {
        sqlx::query(statement)
            .bind(id.to_string())
            .execute(&mut *connection)
            .await?;
    }
    Ok(position)
}

impl SaleRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_sales_for_change(&mut self) -> Result<Vec<Sale>, sqlx::Error> {
        sales_in(self.connection()).await
    }

    async fn add_sale(&mut self, sale: &Sale) -> Result<SaleAddition, sqlx::Error> {
        let taken: Option<i64> =
            sqlx::query_scalar("SELECT 1 FROM forecast_sale WHERE folded_name = ?")
                .bind(sale.name().folded())
                .fetch_optional(self.connection())
                .await?;
        if taken.is_some() {
            return Ok(SaleAddition::NameTaken);
        }
        let position: i64 =
            sqlx::query_scalar("SELECT coalesce(max(position), 0) + 1 FROM forecast_sale")
                .fetch_one(self.connection())
                .await?;
        insert(self.connection(), sale, position).await?;
        Ok(SaleAddition::Added)
    }

    async fn replace_sale(&mut self, sale: &Sale) -> Result<bool, sqlx::Error> {
        let Some(position) = delete(self.connection(), sale.id()).await? else {
            return Ok(false);
        };
        insert(self.connection(), sale, position).await?;
        Ok(true)
    }

    async fn remove_sale(&mut self, id: SaleId) -> Result<bool, sqlx::Error> {
        Ok(delete(self.connection(), id).await?.is_some())
    }
}

impl SaleReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    /// One read transaction, so one snapshot: the sales, then their lists.
    async fn list_sales(&self) -> Result<Vec<Sale>, sqlx::Error> {
        SqliteReadUnit::new(self.pool().clone()).list_sales().await
    }
}

impl SaleReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_sales(&self) -> Result<Vec<Sale>, sqlx::Error> {
        self.read(async |stores| sales_in(stores.connection()).await)
            .await
    }
}
