//! The use cases of the packaging of a product on a channel: add an article of the type packaging
//! with the quantity of it each piece sold takes, change that quantity, remove it, and read the
//! costs of the channel for one piece of the product, its packaging and the flat amount of the
//! channel (Q-310). Packaging is not a component of a recipe: it belongs to the channels. Each write
//! is journaled as `sale-packaging` with its fields `saleId`, `articleId` and `quantityPerPiece`,
//! the quantity in the unit the article is dosed in, in the exact wire form of a ratio.

use comptoir_journal::{
    Actor, Entries, Outcome, UndoOutcome, ValuesBefore, WriteFailure, WriteUnit, undo_refused,
};
use comptoir_kernel::{IdGenerator, Ratio, Refusal};

use super::channel_ports::ChannelReading;
use super::recipe_costs::{ArticlesToCost, CostReadFailure};
use super::sale_ports::{
    PackagingAddition, ProductToSellReading, ProductsToSell, SaleReading, SaleRepository,
};
use super::sales::{
    JOURNALED_PACKAGING, PACKAGING_FIELDS, PackagingField, SalePorts, Written, not_sold,
};
use crate::domain::ArticleId;
use crate::domain::channel::{Channel, ChannelId, unknown_channel_message};
use crate::domain::channel_costs::{ChannelCosts, channel_costs_of};
use crate::domain::sale::{
    ALREADY_PACKING_MESSAGE, ArticleToSell, Packaging, PackagingId, Product, ProductToSell, Sale,
    SaleId, SaleOutcome, unknown_product_message,
};

/// What adding a packaging goes through: the write unit, the articles read through its stores,
/// and what gives the identifier of the packaging.
pub struct AddPackagingPorts<'a, U, P> {
    pub writes: &'a U,
    pub articles: &'a P,
    pub ids: &'a dyn IdGenerator,
}

/// The article a person adds as packaging of a product on a channel, the quantity of it each
/// piece takes, in the unit the article is dosed in, and who adds it, as the change journal names
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddPackagingRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub article_id: ArticleId,
    pub quantity_per_piece: Ratio,
    pub actor: Actor,
}

/// Adds an article as packaging of a product on a channel, after the packaging it has, and records
/// the packaging in the change journal with the value of every field, both as one unit. A quantity
/// of zero or below is refused; then a product without a price on the channel as not sold there;
/// an article none has; an article that is not of the type packaging, naming the rule; an article
/// that packs the product there already. The sale is read for a change and the article kept from
/// deletion and from any change until the unit ends, so that what Purchasing changes meanwhile
/// waits and then meets the packaging. Nothing is written on a refusal. Gives the sale after.
pub async fn add_packaging<U, P>(
    ports: AddPackagingPorts<'_, U, P>,
    request: AddPackagingRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let AddPackagingRequest {
        channel_id,
        product,
        article_id,
        quantity_per_piece,
        actor,
    } = request;
    let packaging = match Packaging::of(ports.ids.new_id().into(), article_id, quantity_per_piece) {
        Ok(packaging) => packaging,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let articles = ports.articles;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let packed = pack_in_a_unit(stores, articles, channel_id, product, &packaging).await?;
        Ok(match packed {
            Ok(after) => {
                let id = packaging.id.to_string();
                let added = (after.id(), packaging.clone());
                entries.record(JOURNALED_PACKAGING.created(id, &PACKAGING_FIELDS, &added));
                Outcome::Commit(Ok(after))
            }
            Err(refusal) => Outcome::Undo(Err(refusal)),
        })
    };
    ports.writes.run(&actor, work).await
}

/// The work of the unit that adds a packaging: the sale, then the article, then whether it is
/// packaging, then the packaging kept unless the article packs the sale already.
async fn pack_in_a_unit<S, P>(
    stores: &mut S,
    articles: &P,
    channel_id: ChannelId,
    product: Product,
    packaging: &Packaging,
) -> Result<Written<Sale>, S::Error>
where
    S: SaleRepository,
    P: ProductsToSell<S, Error = S::Error>,
{
    let Some(before) = stores.find_sale_for_change(channel_id, product).await? else {
        return Ok(Err(not_sold(channel_id, product)));
    };
    let article_id = packaging.article_id;
    let found = articles
        .find_product_to_sell(stores, Product::Article(article_id))
        .await?;
    let Some(ProductToSell::Article(to_pack)) = found else {
        return Ok(Err(unknown_article(article_id)));
    };
    if let Err(refused) = to_pack.may_pack() {
        return Ok(Err(refused));
    }
    let after = match before.packed_in(packaging.clone()) {
        Ok(after) => after,
        Err(refusal) => return Ok(Err(refusal)),
    };
    Ok(match stores.add_packaging(before.id(), packaging).await? {
        PackagingAddition::Added => Ok(after),
        PackagingAddition::AlreadyPacking => Err(Refusal {
            outcome: SaleOutcome::AlreadyPacking,
            message: ALREADY_PACKING_MESSAGE.to_string(),
        }),
        PackagingAddition::UnknownSale => Err(not_sold(channel_id, product)),
    })
}

/// A packaging a removal took off its sale, back under its identifier with the article and the
/// quantity per piece it had, after the packaging the sale has, with the entry of its creation, as
/// `add_packaging` records it. Its sale gone since, or its article gone or no longer packaging,
/// refuses it (`gone`); its article packing the sale again since (`place_taken`).
pub(super) async fn restore_packaging<S, P>(
    stores: &mut S,
    entries: &mut Entries,
    articles: &P,
    before: ValuesBefore<'_>,
) -> Result<Result<(), Refusal<UndoOutcome>>, S::Error>
where
    S: SaleRepository,
    P: ProductsToSell<S, Error = S::Error>,
{
    let read = (|| {
        let sale_id = before.uuid("saleId")?;
        let packaging = Packaging::of(
            before.id()?.into(),
            before.uuid("articleId")?.into(),
            before.ratio("quantityPerPiece")?,
        )
        .map_err(|refusal| undo_refused(UndoOutcome::Unreadable, refusal.message))?;
        Ok::<_, Refusal<UndoOutcome>>((SaleId::from(sale_id), packaging))
    })();
    let (sale_id, packaging) = match read {
        Ok(read) => read,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let Some(sale) = stores.find_sale_by_id_for_change(sale_id).await? else {
        return Ok(Err(undo_refused(
            UndoOutcome::Gone,
            "its sale is gone since",
        )));
    };
    let (channel_id, product) = (sale.channel_id(), sale.product());
    match pack_in_a_unit(stores, articles, channel_id, product, &packaging).await? {
        Ok(_) => {
            let id = packaging.id.to_string();
            let added = (sale_id, packaging);
            entries.record(JOURNALED_PACKAGING.created(id, &PACKAGING_FIELDS, &added));
            Ok(Ok(()))
        }
        Err(refusal) => {
            let outcome = match refusal.outcome {
                SaleOutcome::AlreadyPacking => UndoOutcome::PlaceTaken,
                _ => UndoOutcome::Gone,
            };
            Ok(Err(undo_refused(outcome, refusal.message)))
        }
    }
}

fn unknown_article(article_id: ArticleId) -> Refusal<SaleOutcome> {
    Refusal {
        outcome: SaleOutcome::UnknownArticle,
        message: unknown_product_message(Product::Article(article_id)),
    }
}

/// The new quantity per piece of the packaging of an article of a product on a channel, in the
/// unit the article is dosed in, and who gives it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangePackagingQuantityRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub article_id: ArticleId,
    pub quantity_per_piece: Ratio,
    pub actor: Actor,
}

/// Changes the quantity per piece of the packaging of an article of a product on a channel, and
/// records in the change journal the quantity before and after, both as one unit. A quantity of
/// zero or below is refused; a product without a price on the channel as not sold there; an
/// article that does not pack it as such. The quantity it has, however it is written, keeps nothing
/// and records nothing. Gives the sale after.
pub async fn change_packaging_quantity<U>(
    ports: SalePorts<'_, U>,
    request: ChangePackagingQuantityRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let ChangePackagingQuantityRequest {
        channel_id,
        product,
        article_id,
        quantity_per_piece,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        quantity_with_its_entry(
            stores,
            entries,
            channel_id,
            product,
            article_id,
            quantity_per_piece.clone(),
        )
        .await
    };
    ports.writes.run(&actor, work).await
}

/// Changes the quantity per piece of a packaging and records it before and after, as
/// `change_packaging_quantity` does, through the stores of a unit.
pub(super) async fn quantity_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    channel_id: ChannelId,
    product: Product,
    article_id: ArticleId,
    quantity_per_piece: Ratio,
) -> Result<Outcome<Written<Sale>>, S::Error>
where
    S: SaleRepository,
{
    let Some(before) = stores.find_sale_for_change(channel_id, product).await? else {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    };
    let quantity = quantity_per_piece.clone();
    let (after, was, changed) = match before.with_packaging_quantity(article_id, quantity) {
        Ok(Some(changed)) => changed,
        Ok(None) => return Ok(Outcome::Commit(Ok(before))),
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if !stores.replace_packaging(before.id(), &changed).await? {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    }
    let (id, fields) = (changed.id.to_string(), [PackagingField::QuantityPerPiece]);
    let (was, changed) = ((before.id(), was), (after.id(), changed));
    entries.record(JOURNALED_PACKAGING.changed(id, &fields, &was, &changed));
    Ok(Outcome::Commit(Ok(after)))
}

/// The article whose packaging of a product on a channel a person removes, and who removes it, as
/// the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovePackagingRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub article_id: ArticleId,
    pub actor: Actor,
}

/// Removes the packaging of an article of a product on a channel, and records its removal in the
/// change journal with the value every field had, both as one unit. A product without a price on
/// the channel is refused as not sold there; an article that does not pack it as such. Gives the
/// sale after.
pub async fn remove_packaging<U>(
    ports: SalePorts<'_, U>,
    request: RemovePackagingRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
{
    let RemovePackagingRequest {
        channel_id,
        product,
        article_id,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        remove_with_its_entry(stores, entries, channel_id, product, article_id).await
    };
    ports.writes.run(&actor, work).await
}

/// Removes the packaging of an article of a product on a channel and records its deletion, as
/// `remove_packaging` does, through the stores of a unit.
pub(super) async fn remove_with_its_entry<S>(
    stores: &mut S,
    entries: &mut Entries,
    channel_id: ChannelId,
    product: Product,
    article_id: ArticleId,
) -> Result<Outcome<Written<Sale>>, S::Error>
where
    S: SaleRepository,
{
    let Some(before) = stores.find_sale_for_change(channel_id, product).await? else {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    };
    let (after, removed) = match before.without_packaging(article_id) {
        Ok(removal) => removal,
        Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
    };
    if !stores.remove_packaging(before.id(), removed.id).await? {
        return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
    }
    let (id, removed) = (removed.id.to_string(), (before.id(), removed));
    entries.record(JOURNALED_PACKAGING.deleted(id, &PACKAGING_FIELDS, &removed));
    Ok(Outcome::Commit(Ok(after)))
}

/// The packaging a person chooses for a product on a channel in the pop-up of its row: an article,
/// or none, and who chooses it, as the change journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoosePackagingRequest {
    pub channel_id: ChannelId,
    pub product: Product,
    pub article_id: Option<ArticleId>,
    pub actor: Actor,
}

/// Packs a product on a channel in the article chosen alone, or in none, as its pop-up chooses it
/// (CPT-13.10): every other packaging it has there is removed, then the article is added at one per
/// piece, in the unit it is dosed in, unless it packs the product already, when it keeps its
/// quantity; each removal and the addition recorded in the change journal, all as one unit. A
/// product without a price on the channel is refused as not sold there; an article none has, and
/// an article that is not of the type packaging, naming the rule. A choice the product has already
/// keeps everything and records nothing; nothing is written on a refusal. Gives the sale after.
pub async fn choose_packaging<U, P>(
    ports: AddPackagingPorts<'_, U, P>,
    request: ChoosePackagingRequest,
) -> Result<Written<Sale>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: SaleRepository<Error = U::Error>,
    P: ProductsToSell<U::Stores, Error = U::Error>,
{
    let ChoosePackagingRequest {
        channel_id,
        product,
        article_id,
        actor,
    } = request;
    // The packaging the article chosen would be added as: one per piece, which is above zero.
    let chosen = article_id
        .map(|article_id| Packaging::of(ports.ids.new_id().into(), article_id, Ratio::one()))
        .transpose()
        .expect("one per piece is above zero");
    let articles = ports.articles;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let Some(before) = stores.find_sale_for_change(channel_id, product).await? else {
            return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
        };
        if let Some(packaging) = &chosen {
            let found = articles
                .find_product_to_sell(stores, Product::Article(packaging.article_id))
                .await?;
            let Some(ProductToSell::Article(to_pack)) = found else {
                return Ok(Outcome::Undo(Err(unknown_article(packaging.article_id))));
            };
            if let Err(refused) = to_pack.may_pack() {
                return Ok(Outcome::Undo(Err(refused)));
            }
        }
        let mut after = before.clone();
        let others: Vec<Packaging> = before
            .packaging()
            .iter()
            .filter(|kept| Some(kept.article_id) != article_id)
            .cloned()
            .collect();
        for other in others {
            let (without, removed) = match after.without_packaging(other.article_id) {
                Ok(removal) => removal,
                Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
            };
            if !stores.remove_packaging(before.id(), removed.id).await? {
                return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
            }
            let (id, removed) = (removed.id.to_string(), (before.id(), removed));
            entries.record(JOURNALED_PACKAGING.deleted(id, &PACKAGING_FIELDS, &removed));
            after = without;
        }
        if let Some(packaging) = chosen.as_ref()
            && after.packaging_of(packaging.article_id).is_none()
        {
            let packed = match after.packed_in(packaging.clone()) {
                Ok(packed) => packed,
                Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
            };
            match stores.add_packaging(before.id(), packaging).await? {
                PackagingAddition::Added => {}
                PackagingAddition::AlreadyPacking => {
                    return Ok(Outcome::Undo(Err(Refusal {
                        outcome: SaleOutcome::AlreadyPacking,
                        message: ALREADY_PACKING_MESSAGE.to_string(),
                    })));
                }
                PackagingAddition::UnknownSale => {
                    return Ok(Outcome::Undo(Err(not_sold(channel_id, product))));
                }
            }
            let id = packaging.id.to_string();
            let added = (before.id(), packaging.clone());
            // The packaging chosen is what the write is about, after those it replaces.
            entries.record_lead(JOURNALED_PACKAGING.created(id, &PACKAGING_FIELDS, &added));
            after = packed;
        }
        Ok(Outcome::Commit(Ok(after)))
    };
    ports.writes.run(&actor, work).await
}

/// What the costs of a channel are read through: the channels, the sales, the articles of the
/// packaging as Purchasing gives them to sell, which says the unit they are dosed in, and as it
/// gives them to cost, with their unit price today at the venue.
pub struct ChannelCostsPorts<'a, C, R, P, A> {
    pub channels: &'a C,
    pub sales: &'a R,
    pub articles: &'a P,
    pub prices: &'a A,
}

/// The costs of a channel for one piece of a product sold there, read outside any unit: each
/// packaging at the unit price of its article, then the flat amount of the channel, each part
/// named, exact; a packaging without a unit price left out and named with its reason, the costs
/// incomplete. A product without a price on the channel is refused as not sold there. The
/// articles are not read for a product without packaging.
pub async fn read_channel_costs<C, R, P, A>(
    ports: ChannelCostsPorts<'_, C, R, P, A>,
    channel_id: ChannelId,
    product: Product,
) -> Result<Result<ChannelCosts, Refusal<SaleOutcome>>, CostReadFailure<C::Error>>
where
    C: ChannelReading,
    R: SaleReading<Error = C::Error>,
    P: ProductToSellReading<Error = C::Error>,
    A: ArticlesToCost<Error = C::Error>,
{
    let sales = ports.sales.sales_of_product(product);
    let sales = sales.await.map_err(CostReadFailure::Reading)?;
    let Some(sale) = sales
        .into_iter()
        .find(|sale| sale.channel_id() == channel_id)
    else {
        return Ok(Err(not_sold(channel_id, product)));
    };
    let channels = ports.channels.list_channels();
    let channels = channels.await.map_err(CostReadFailure::Reading)?;
    let Some(channel) = channels
        .into_iter()
        .find(|channel| channel.id() == channel_id)
    else {
        return Ok(Err(Refusal {
            outcome: SaleOutcome::UnknownChannel,
            message: unknown_channel_message(channel_id),
        }));
    };
    let (articles, prices) = if sale.packaging().is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let packing: Vec<Product> = sale
            .packaging()
            .iter()
            .map(|packaging| Product::Article(packaging.article_id))
            .collect();
        let articles = ports.articles.products_to_sell(&packing);
        let articles = articles.await.map_err(CostReadFailure::Reading)?;
        let prices = ports.prices.every_article_to_cost();
        let prices = prices.await.map_err(CostReadFailure::Reading)?;
        (articles_of(articles), prices)
    };
    let costs = channel_costs_of(&sale, &channel, &articles, &prices);
    Ok(Ok(costs.map_err(CostReadFailure::Fault)?))
}

fn articles_of(products: Vec<ProductToSell>) -> Vec<ArticleToSell> {
    products
        .into_iter()
        .filter_map(|product| match product {
            ProductToSell::Article(article) => Some(article),
            ProductToSell::Recipe(_) => None,
        })
        .collect()
}

/// The packaging of products on channels that the article is, each with its channel and its sale, read for a
/// change through the stores of the unit that changes the dose of the article (CPT-6), so that a
/// packaging added meanwhile is either met here or meets the article as that unit leaves it: in
/// the order of the channels then of the products the stores give.
pub async fn packaging_of_article_for_change<S: SaleRepository>(
    stores: &mut S,
    article_id: ArticleId,
) -> Result<Vec<(Channel, Sale, Packaging)>, S::Error> {
    let mut packed = Vec::new();
    for channel in stores.channels_packed_with_for_change(article_id).await? {
        let channel_id = channel.id();
        for product in stores.products_sold_on_for_change(channel_id).await? {
            let Some(sale) = stores.find_sale_for_change(channel_id, product).await? else {
                continue;
            };
            if let Some(packaging) = sale.packaging_of(article_id).cloned() {
                packed.push((channel.clone(), sale, packaging));
            }
        }
    }
    Ok(packed)
}

/// Gives each packaging its quantity per piece through the stores of the unit that changes the
/// dose of its article (CPT-6), and records the change of each as `change_packaging_quantity`
/// journals it, in the order given. What Profitability offers Purchasing, through the app crate;
/// a packaging gone, or given the quantity it has, is passed by, and a quantity of zero or below
/// changes nothing.
pub async fn requantify_packaging<S: SaleRepository>(
    stores: &mut S,
    entries: &mut Entries,
    quantities: &[(PackagingId, Ratio)],
) -> Result<(), S::Error> {
    for (id, quantity) in quantities {
        let Some(sale_id) = stores.sale_of_packaging_for_change(*id).await? else {
            continue;
        };
        let Some(sale) = stores.find_sale_by_id_for_change(sale_id).await? else {
            continue;
        };
        let Some(article_id) = sale
            .packaging()
            .iter()
            .find(|packaging| packaging.id == *id)
            .map(|packaging| packaging.article_id)
        else {
            continue;
        };
        let (channel_id, product) = (sale.channel_id(), sale.product());
        // A refusal keeps nothing of the unit: the quantity given is above zero.
        let _ = quantity_with_its_entry(
            stores,
            entries,
            channel_id,
            product,
            article_id,
            quantity.clone(),
        )
        .await?;
    }
    Ok(())
}
