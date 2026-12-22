//! The use cases of the sales of the forecast: added, changed, a market switched between its
//! pieces and one amount, last year's spread taken, deleted, listed, and the unit of a sale read.
//! Each write is journaled as `forecast-sale` (`sale_journal.rs`), the sale the lead of its write.
//! The products of a channel and the cost of a formula are read through `ProductsForTheForecast`
//! before the unit, the sale itself inside it.

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, Ratio, Refusal};

use super::forecast::no_forecast;
use super::ports::{
    ForecastRepository, ProductsForTheForecast, SaleAddition, SaleReading, SaleRepository, VenueVat,
};
use super::sale_journal::JOURNALED_SALE;
use crate::domain::assumption::AssumptionSource;
use crate::domain::forecast::ForecastId;
use crate::domain::product::ProductForTheForecast;
use crate::domain::sale::{
    ChannelId, MarketAmount, NAME_TAKEN_MESSAGE, Sale, SaleDescription, SaleField, SaleId,
    SaleOutcome, SaleWay,
};
use crate::domain::sale_unit::{SaleUnit, VatOnTheChannel, unit_on};

/// The message of a channel none has.
pub const UNKNOWN_CHANNEL_MESSAGE: &str = "no channel has this identifier";

/// The message of a product the channel of the sale does not sell.
pub const NOT_ON_THE_CHANNEL_MESSAGE: &str =
    "a product of the basket or of the market is not sold on the channel of the sale";

/// The message of a formula no recipe of the station is.
pub const UNKNOWN_FORMULA_MESSAGE: &str =
    "no recipe of the station is the formula of the gathering";

/// The message of a sale none has.
pub const UNKNOWN_SALE_MESSAGE: &str = "no sale of the forecast has this identifier";

/// The message of a switch of a sale that is not forecast by market.
pub const NOT_A_MARKET_MESSAGE: &str = "the sale is not forecast by market";

/// The message of last year's spread taken by a sale that has none.
pub const NO_LAST_YEAR_SPREAD_MESSAGE: &str =
    "the sale is not an amount over the year with last year's spread";

type Written<T> = Result<T, Refusal<SaleOutcome>>;

fn refusal(outcome: SaleOutcome, message: &str) -> Refusal<SaleOutcome> {
    Refusal {
        outcome,
        message: message.to_string(),
    }
}

fn unknown_sale() -> Refusal<SaleOutcome> {
    refusal(SaleOutcome::UnknownSale, UNKNOWN_SALE_MESSAGE)
}

fn no_forecast_for_a_sale() -> Refusal<SaleOutcome> {
    let message = no_forecast().message;
    Refusal {
        outcome: SaleOutcome::NoForecast,
        message,
    }
}

/// The products of the channel of a sale, read before its unit: what a check of its products and
/// a switch of its market go by.
struct ProductsRead {
    channel_id: ChannelId,
    products: Vec<ProductForTheForecast>,
}

impl ProductsRead {
    /// Whether every product of the sale's way is sold on its channel; refused
    /// `product_not_on_the_channel` otherwise, and when the sale is on another channel than the
    /// one the products were read for, its channel changed since.
    fn check(&self, sale: &Sale) -> Result<(), Refusal<SaleOutcome>> {
        let sold = |product| self.products.iter().any(|p| p.product == product);
        if sale.channel_id() != self.channel_id || !sale.way().products().into_iter().all(sold) {
            return Err(refusal(
                SaleOutcome::ProductNotOnTheChannel,
                NOT_ON_THE_CHANNEL_MESSAGE,
            ));
        }
        Ok(())
    }
}

/// The products of the sale's channel, its products each sold there and its formula a recipe of
/// the station, in that order: refused `unknown_channel`, `product_not_on_the_channel` or
/// `unknown_formula`.
async fn products_for<P: ProductsForTheForecast>(
    products: &P,
    sale: &Sale,
) -> Result<Written<ProductsRead>, P::Error> {
    let channel_id = sale.channel_id();
    let Some(of_the_channel) = products.products_of_channel(channel_id).await? else {
        return Ok(Err(refusal(
            SaleOutcome::UnknownChannel,
            UNKNOWN_CHANNEL_MESSAGE,
        )));
    };
    let read = ProductsRead {
        channel_id,
        products: of_the_channel,
    };
    if let Err(refused) = read.check(sale) {
        return Ok(Err(refused));
    }
    if let SaleWay::Gathering { formula, .. } = sale.way()
        && products.cost_of_a_recipe(*formula).await?.is_none()
    {
        return Ok(Err(refusal(
            SaleOutcome::UnknownFormula,
            UNKNOWN_FORMULA_MESSAGE,
        )));
    }
    Ok(Ok(read))
}

/// Whether another sale than the one of the identifier has the name, whatever the case of its
/// letters.
fn name_taken_by_another(sales: &[Sale], sale: &Sale) -> bool {
    sales
        .iter()
        .any(|other| other.id() != sale.id() && other.name() == sale.name())
}

/// What adding a sale goes through: the write unit, and the products of the forecast.
pub struct AddSalePorts<'a, U, P> {
    pub writes: &'a U,
    pub products: &'a P,
}

/// The sale a person adds, under the identifiers the core made for it and its lines, and who adds
/// it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddSaleRequest {
    pub id: SaleId,
    pub name: String,
    pub channel_id: ChannelId,
    pub way: SaleWay,
    pub source: AssumptionSource,
    pub note: Option<String>,
    pub last_year: Option<Amount>,
    pub actor: Actor,
}

/// Adds a sale to the forecast, after the others, and records its creation in the change journal
/// with every field of its way, as the lead of the write, both as one unit. Refused by the rules
/// of a sale first (`Sale::define`), then a channel none has, a product the channel does not sell
/// and a formula no recipe is; then a station without a forecast and a name another sale has.
/// Nothing is written on a refusal. Gives the sale.
pub async fn add_sale<U, P>(
    ports: AddSalePorts<'_, U, P>,
    request: AddSaleRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ForecastRepository<Error = U::Error> + SaleRepository<Error = U::Error>,
    P: ProductsForTheForecast<Error = U::Error>,
{
    let AddSaleRequest {
        id,
        name,
        channel_id,
        way,
        source,
        note,
        last_year,
        actor,
    } = request;
    // The forecast is read in the unit: until then, the sale is checked under a forecast of none.
    let checked = match Sale::define(SaleDescription {
        id,
        forecast_id: ForecastId::from(uuid::Uuid::nil()),
        name,
        channel_id,
        way,
        source,
        note,
        last_year,
    }) {
        Ok(sale) => sale,
        Err(refused) => return Ok(Err(refused)),
    };
    match products_for(ports.products, &checked).await {
        Ok(Ok(_)) => {}
        Ok(Err(refused)) => return Ok(Err(refused)),
        Err(failure) => return Err(WriteFailure::Failed(failure)),
    }
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(forecast) = stores.find_forecast_for_change().await? else {
            return Ok(Outcome::Undo(Err(no_forecast_for_a_sale())));
        };
        let sale = checked.clone().in_the_forecast(forecast.id());
        let sales = stores.find_sales_for_change().await?;
        if name_taken_by_another(&sales, &sale)
            || stores.add_sale(&sale).await? == SaleAddition::NameTaken
        {
            return Ok(Outcome::Undo(Err(refusal(
                SaleOutcome::NameTaken,
                NAME_TAKEN_MESSAGE,
            ))));
        }
        let fields = SaleField::of_the_way(sale.way().kind());
        entries.record_lead(JOURNALED_SALE.created(sale.id().to_string(), &fields, &sale));
        Ok(Outcome::Commit(Ok(sale)))
    };
    ports.writes.run(&actor, work).await
}

/// What a person changes of a sale: only what is given changes. A note or last year's figure given
/// as none is taken away; a way given replaces the sale's whole way, another way too.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaleChange {
    pub name: Option<String>,
    pub channel_id: Option<ChannelId>,
    pub way: Option<SaleWay>,
    pub source: Option<AssumptionSource>,
    pub note: Option<Option<String>>,
    pub last_year: Option<Option<Amount>>,
}

impl SaleChange {
    /// Whether the change gives the products or the channel of the sale, which the channel must
    /// sell.
    fn moves_the_products(&self) -> bool {
        self.channel_id.is_some() || self.way.is_some()
    }

    fn applied_to(&self, sale: &Sale) -> Result<Sale, Refusal<SaleOutcome>> {
        let before = sale.description();
        sale.redefined(SaleDescription {
            name: self.name.clone().unwrap_or(before.name),
            channel_id: self.channel_id.unwrap_or(before.channel_id),
            way: self.way.clone().unwrap_or(before.way),
            source: self.source.unwrap_or(before.source),
            note: self.note.clone().unwrap_or(before.note),
            last_year: self.last_year.clone().unwrap_or(before.last_year),
            ..before
        })
    }
}

/// A sale once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleChanging {
    pub sale: Sale,
    pub changed_fields: Vec<SaleField>,
}

/// What changing a sale or switching its market goes through: the write unit, the sales read
/// outside it, and the products of the forecast.
pub struct ChangeSalePorts<'a, U, R, P> {
    pub writes: &'a U,
    pub sales: &'a R,
    pub products: &'a P,
}

/// What changes of a sale, and who changes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSaleRequest {
    pub id: SaleId,
    pub change: SaleChange,
    pub actor: Actor,
}

/// Keeps the sale changed in the place of the one before, and records the fields that differ, the
/// sale the lead of the write; nothing kept nor recorded when none differs.
async fn replaced_with_its_entry<S: SaleRepository>(
    stores: &mut S,
    entries: &mut Entries,
    before: Sale,
    after: Sale,
) -> Result<Outcome<Written<SaleChanging>>, S::Error> {
    let changed_fields = before.fields_that_differ(&after);
    if changed_fields.is_empty() {
        return Ok(Outcome::Commit(Ok(SaleChanging {
            sale: before,
            changed_fields,
        })));
    }
    if !stores.replace_sale(&after).await? {
        return Ok(Outcome::Undo(Err(unknown_sale())));
    }
    let id = after.id().to_string();
    entries.record_lead(JOURNALED_SALE.changed(id, &changed_fields, &before, &after));
    Ok(Outcome::Commit(Ok(SaleChanging {
        sale: after,
        changed_fields,
    })))
}

async fn sale_read<R: SaleReading>(sales: &R, id: SaleId) -> Result<Option<Sale>, R::Error> {
    let listed = sales.list_sales().await?;
    Ok(listed.into_iter().find(|sale| sale.id() == id))
}

async fn sale_for_change<S: SaleRepository>(
    stores: &mut S,
    id: SaleId,
) -> Result<Option<Sale>, S::Error> {
    let sales = stores.find_sales_for_change().await?;
    Ok(sales.into_iter().find(|sale| sale.id() == id))
}

/// Changes what a change gives of a sale, and records in the change journal the fields whose
/// value differs, each before and after, both as one unit. Refused `unknown_sale` for a sale none
/// has; then by the rules of a sale; then, when the change gives a way or a channel, as
/// `add_sale` refuses a channel, a product and a formula; then a name another sale has. A change
/// that changes nothing records nothing; a refused one writes nothing.
pub async fn change_sale<U, R, P>(
    ports: ChangeSalePorts<'_, U, R, P>,
    request: ChangeSaleRequest,
) -> Result<Written<SaleChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
    R: SaleReading<Error = U::Error>,
    P: ProductsForTheForecast<Error = U::Error>,
{
    let ChangeSaleRequest { id, change, actor } = request;
    let read = sale_read(ports.sales, id)
        .await
        .map_err(WriteFailure::Failed)?;
    let Some(read) = read else {
        return Ok(Err(unknown_sale()));
    };
    let after = match change.applied_to(&read) {
        Ok(after) => after,
        Err(refused) => return Ok(Err(refused)),
    };
    let products = if change.moves_the_products() {
        match products_for(ports.products, &after).await {
            Ok(Ok(products)) => Some(products),
            Ok(Err(refused)) => return Ok(Err(refused)),
            Err(failure) => return Err(WriteFailure::Failed(failure)),
        }
    } else {
        None
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = sale_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_sale())));
        };
        let after = match change.applied_to(&before) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        if let Some(Err(refused)) = products.as_ref().map(|read| read.check(&after)) {
            return Ok(Outcome::Undo(Err(refused)));
        }
        let sales = stores.find_sales_for_change().await?;
        if name_taken_by_another(&sales, &after) {
            return Ok(Outcome::Undo(Err(refusal(
                SaleOutcome::NameTaken,
                NAME_TAKEN_MESSAGE,
            ))));
        }
        replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// How a market is forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarketForecast {
    /// Product by product, its pieces as they were kept.
    ProductByProduct,
    /// One amount a market.
    OneAmount,
}

/// The sale by market a person switches, how it is forecast now, and who switches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchMarketRequest {
    pub id: SaleId,
    pub to: MarketForecast,
    pub actor: Actor,
}

/// What switching a sale by market goes through: the write unit, the sales, the products of the
/// forecast and the venue, whose VAT tells what the pieces bring.
pub struct SwitchMarketPorts<'a, U, R, P, V> {
    pub writes: &'a U,
    pub sales: &'a R,
    pub products: &'a P,
    pub venue: &'a V,
}

/// Switches a sale by market between its pieces and one amount a market (decisions.md, "The
/// forecast, redrawn from a spreadsheet", 19), and records the change of `oneAmount` as
/// `change_sale` does. As one amount, the market brings what its pieces bring at the prices of its
/// channel, without their VAT at a venue subject to it, at the cost rate of its pieces, their material, packaging, energy and flat amounts
/// over what they bring ("The choices of the tickets of M4", 3); its pieces are kept as they were,
/// and switched back it sells them again. A market forecast so already changes nothing. Refused
/// `unknown_sale`, `not_a_market`, or as `change_sale` refuses its channel.
pub async fn switch_market<U, R, P, V>(
    ports: SwitchMarketPorts<'_, U, R, P, V>,
    request: SwitchMarketRequest,
) -> Result<Written<SaleChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
    R: SaleReading<Error = U::Error>,
    P: ProductsForTheForecast<Error = U::Error>,
    V: VenueVat<Error = U::Error>,
{
    let SwitchMarketRequest { id, to, actor } = request;
    let read = sale_read(ports.sales, id)
        .await
        .map_err(WriteFailure::Failed)?;
    let Some(read) = read else {
        return Ok(Err(unknown_sale()));
    };
    let products = ports
        .products
        .products_of_channel(read.channel_id())
        .await
        .map_err(WriteFailure::Failed)?
        .map(|products| ProductsRead {
            channel_id: read.channel_id(),
            products,
        });
    let vat = vat_on_the_channel(ports.products, ports.venue, read.channel_id())
        .await
        .map_err(WriteFailure::Failed)?;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = sale_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_sale())));
        };
        let after = match switched(&before, to, products.as_ref(), &vat) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// A rate in percent rounded half away from zero to the whole percent, as its field shows it:
/// 24,77 % is 25 % (decisions.md, "The market and the gatherings on Ventes").
fn to_the_whole_percent(rate: &Ratio) -> Ratio {
    // An amount of `rate` hundredths of a euro, rounded to the cent, is the rate to the percent.
    let hundredths = rate
        .divided_by(&Ratio::from(100))
        .unwrap_or_else(|_| Ratio::zero());
    Ratio::of(Amount::of_euros(hundredths).rounded_to_cents(), 1)
}

/// The sale by market forecast as asked, its one amount that of its pieces, at their cost rate
/// to the whole percent.
fn switched(
    sale: &Sale,
    to: MarketForecast,
    products: Option<&ProductsRead>,
    vat: &VatOnTheChannel,
) -> Result<Sale, Refusal<SaleOutcome>> {
    let SaleWay::ByMarket {
        pieces,
        placement,
        one_amount,
        markets,
    } = sale.way()
    else {
        return Err(refusal(SaleOutcome::NotAMarket, NOT_A_MARKET_MESSAGE));
    };
    let one_amount = match (to, one_amount) {
        (MarketForecast::ProductByProduct, _) => None,
        (MarketForecast::OneAmount, Some(one)) => Some(one.clone()),
        (MarketForecast::OneAmount, None) => {
            let Some(products) = products.filter(|read| read.channel_id == sale.channel_id())
            else {
                return Err(refusal(
                    SaleOutcome::UnknownChannel,
                    UNKNOWN_CHANNEL_MESSAGE,
                ));
            };
            let of_the_pieces: SaleUnit = unit_on(sale, &products.products, None, vat);
            Some(MarketAmount {
                amount: of_the_pieces.value,
                cost_rate: to_the_whole_percent(
                    &of_the_pieces.cost_rate.unwrap_or_else(Ratio::zero),
                ),
            })
        }
    };
    let way = SaleWay::ByMarket {
        pieces: pieces.clone(),
        placement: placement.clone(),
        one_amount,
        markets: markets.clone(),
    };
    sale.redefined(SaleDescription {
        way,
        ..sale.description()
    })
}

/// What taking last year's spread or deleting a sale goes through: the write unit.
pub struct SaleWritePorts<'a, U> {
    pub writes: &'a U,
}

/// The sale a person names, and who writes it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaleRequest {
    pub id: SaleId,
    pub actor: Actor,
}

/// Gives an amount over the year the shares of last year's spread (decisions.md, "The forecast,
/// redrawn from a spreadsheet", 16), and records the change of `shares` as `change_sale` does.
/// Refused `unknown_sale`, and `no_last_year_spread` for a sale of another way or without last
/// year's spread. Shares already those of last year change nothing.
pub async fn take_last_year_spread<U>(
    ports: SaleWritePorts<'_, U>,
    request: SaleRequest,
) -> Result<Written<SaleChanging>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let SaleRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = sale_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_sale())));
        };
        let SaleWay::AmountOverTheYear {
            amount,
            hours_per_100_euros,
            last_year_shares: Some(last_year),
            ..
        } = before.way()
        else {
            return Ok(Outcome::Undo(Err(refusal(
                SaleOutcome::NoLastYearSpread,
                NO_LAST_YEAR_SPREAD_MESSAGE,
            ))));
        };
        let way = SaleWay::AmountOverTheYear {
            amount: amount.clone(),
            shares: (**last_year).clone(),
            hours_per_100_euros: hours_per_100_euros.clone(),
            last_year_shares: Some(last_year.clone()),
        };
        let after = match before.redefined(SaleDescription {
            way,
            ..before.description()
        }) {
            Ok(after) => after,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        replaced_with_its_entry(stores, entries, before, after).await
    };
    ports.writes.run(&actor, work).await
}

/// Deletes a sale with its basket, its pieces or its shares, and records its deletion in the
/// change journal with every field of its way, both as one unit, so that the undo of the write
/// brings it back under its identifiers. Refused `unknown_sale`, nothing written. Gives the sale as
/// it was.
pub async fn delete_sale<U>(
    ports: SaleWritePorts<'_, U>,
    request: SaleRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let SaleRequest { id, actor } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(sale) = sale_for_change(stores, id).await? else {
            return Ok(Outcome::Undo(Err(unknown_sale())));
        };
        if !stores.remove_sale(id).await? {
            return Ok(Outcome::Undo(Err(unknown_sale())));
        }
        let fields = SaleField::of_the_way(sale.way().kind());
        entries.record_lead(JOURNALED_SALE.deleted(id.to_string(), &fields, &sale));
        Ok(Outcome::Commit(Ok(sale)))
    };
    ports.writes.run(&actor, work).await
}

/// The sales of the forecast, read outside any unit, in the order they were added.
pub async fn list_sales<R: SaleReading>(sales: &R) -> Result<Vec<Sale>, R::Error> {
    sales.list_sales().await
}

/// What the unit of a sale is read through: the sales, the products of the forecast and the
/// venue, whose VAT tells what a unit brings.
pub struct SaleUnitPorts<'a, R, P, V> {
    pub sales: &'a R,
    pub products: &'a P,
    pub venue: &'a V,
}

/// The value and the cost of one unit of a sale (`unit_of`): a visitor, a market, a person or
/// 100 €, from the products of its channel as they are now, and for a gathering the cost of a
/// piece of its formula, without the VAT at a venue subject to it, which the unit collects beside
/// (`unit_on`). A product no longer sold on the channel, or a formula no longer a recipe,
/// is said missing. Refused `unknown_sale`.
pub async fn read_sale_unit<R, P, V>(
    ports: SaleUnitPorts<'_, R, P, V>,
    id: SaleId,
) -> Result<Written<SaleUnit>, R::Error>
where
    R: SaleReading,
    P: ProductsForTheForecast<Error = R::Error>,
    V: VenueVat<Error = R::Error>,
{
    let Some(sale) = sale_read(ports.sales, id).await? else {
        return Ok(Err(unknown_sale()));
    };
    let vat = vat_on_the_channel(ports.products, ports.venue, sale.channel_id()).await?;
    Ok(Ok(unit_read(ports.products, &sale, &vat).await?))
}

/// Whether the sales of a channel collect VAT, and its default rate when they do.
pub(super) async fn vat_on_the_channel<P, V, E>(
    products: &P,
    venue: &V,
    channel_id: ChannelId,
) -> Result<VatOnTheChannel, E>
where
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
{
    if !venue.venue_is_subject_to_vat().await? {
        return Ok(VatOnTheChannel::NotSubjectToVat);
    }
    let default_rate = products.default_vat_rate_of_channel(channel_id).await?;
    Ok(VatOnTheChannel::SubjectToVat { default_rate })
}

/// The unit of a sale, from the products of its channel as they are now and the cost of its
/// formula, under the VAT of its channel.
pub(super) async fn unit_read<P: ProductsForTheForecast>(
    products: &P,
    sale: &Sale,
    vat: &VatOnTheChannel,
) -> Result<SaleUnit, P::Error> {
    let of_the_channel = products
        .products_of_channel(sale.channel_id())
        .await?
        .unwrap_or_default();
    let formula = match sale.way() {
        SaleWay::Gathering { formula, .. } => products.cost_of_a_recipe(*formula).await?,
        _ => None,
    };
    Ok(unit_on(sale, &of_the_channel, formula.as_ref(), vat))
}
