//! Purchasing composed at the root of the application: its use cases on the stores of SQLite, with
//! what uses an article (its offers, then the recipes it is a component of, `WhatUsesAnArticle`),
//! which also points the components of an article at another when two articles are merged
//! (CPT-15.10), then where it is sold and packaging, from the sales of Profitability
//! (`SalesOfProfitability`, CPT-13.9), the identifiers, the time at the station and the actor of
//! every write. A move of an offer and a merge of two articles are each one write unit of the one
//! database, whose stores are those of the three contexts: kept whole, entries included, or not
//! at all.
//! The operations of Purchasing (`commands`) take its ports, generic over the
//! write unit, so that their tests run them on the stores in memory as well. The actor is composed,
//! never given by a command: the application and the journeys' shell compose the person at the
//! station (`Purchasing::of_the_person_at_the_station`), the MCP server the assistant its client
//! declared (`Purchasing::on`, in `shells::mcp::server`).

use std::sync::Arc;

use comptoir_journal::{Actor, ChangeRecorder, Entries, StationId, WriteUnit};
use comptoir_kernel::{Clock, Conversion, IdGenerator, Quantity, Ratio, StationTime, Unit};
use comptoir_profitability::{
    ProductsToSell, packaging_of_article_for_change, quantity_converts_to, requantify_packaging,
};
use comptoir_purchasing::{
    ArticleComponents, ArticleId, ArticleMergeReading, ArticleReading, ArticleRepository,
    ArticleUse, ArticleUses, ArticleUsesReading, ArticlesToMerge, InvoiceListing, OfferCounts,
    OfferId, OfferMoveReading, OfferReading, OfferRepository, OfferToMove, PurchasePriceReading,
    PurchasePriceRepository, QuantityNotConverting, SupplierReading, SupplierRepository,
    SupplierUses, VariantId, read_articles_to_merge, read_offer_to_move,
};
use comptoir_purchasing::{
    ArticleDoseReading, ArticleToDose, ComponentId, ComponentToDose, PackagingId, PackagingToDose,
    WhatFollowsADose, read_article_to_dose,
};
use comptoir_recipes::{
    NamedRecipe, RecipeRepository, point_components_at_article, requantify_components,
};
use comptoir_sqlite::{Database, SqliteReadUnit, SqliteStores, SqliteWriteUnit};
use uuid::Uuid;

use crate::recipes::RecipesAndPurchasing;
use crate::sales::SalesOfProfitability;

/// The stores of a unit, as the operations of Purchasing write through them.
pub trait PurchasingStores<E>:
    ArticleRepository<Error = E>
    + SupplierRepository<Error = E>
    + SupplierUses<Error = E>
    + OfferRepository<Error = E>
    + PurchasePriceRepository<Error = E>
{
}

impl<E, S> PurchasingStores<E> for S where
    S: ArticleRepository<Error = E>
        + SupplierRepository<Error = E>
        + SupplierUses<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>
{
}

/// The write unit of Purchasing, which also reads outside any unit, its failures of one type `E`.
pub trait PurchasingUnit<E>:
    WriteUnit<Error = E, Stores: PurchasingStores<E>>
    + ArticleReading<Error = E>
    + SupplierReading<Error = E>
    + OfferReading<Error = E>
    + OfferCounts<Error = E>
    + PurchasePriceReading<Error = E>
    + InvoiceListing<Error = E>
{
}

impl<E, U> PurchasingUnit<E> for U where
    U: WriteUnit<Error = E, Stores: PurchasingStores<E>>
        + ArticleReading<Error = E>
        + SupplierReading<Error = E>
        + OfferReading<Error = E>
        + OfferCounts<Error = E>
        + PurchasePriceReading<Error = E>
        + InvoiceListing<Error = E>
{
}

/// What the operations of Purchasing go through: the write unit, what uses an
/// article inside it and where an article is used read outside any unit, where an article is sold
/// or packaging, read inside the unit that deletes it or changes it (`sales`), what gives an
/// identifier, the time at the station, which today is read from, and the actor every write is
/// journaled with.
pub struct PurchasingPorts<'a, U, A, R, C> {
    pub unit: &'a U,
    pub uses: &'a A,
    pub uses_reading: &'a R,
    pub sales: &'a C,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
    pub actor: &'a Actor,
}

/// A failure of SQLite, as its write unit answers it.
pub(crate) type SqliteFailure = <SqliteWriteUnit as WriteUnit>::Error;

/// What uses an article, read through the stores of the unit that deletes it or turns it into
/// packaging, from the two contexts that refer to one: its offers, as Purchasing names them, then
/// the recipes that have it among their components, as Recipes names them, each once in the order
/// of their names. What uses it as an ingredient is those recipes alone: Purchasing asks, and never
/// learns what a recipe is.
#[derive(Debug, Clone, Copy, Default)]
pub struct WhatUsesAnArticle;

impl<S> ArticleUses<S> for WhatUsesAnArticle
where
    S: OfferRepository + RecipeRepository<Error = <S as OfferRepository>::Error>,
{
    type Error = <S as OfferRepository>::Error;

    async fn uses_of(
        &self,
        stores: &mut S,
        article_id: ArticleId,
    ) -> Result<Vec<ArticleUse>, Self::Error> {
        let mut uses = stores.offer_uses_of_article(article_id).await?;
        uses.extend(self.uses_as_an_ingredient(stores, article_id).await?);
        Ok(uses)
    }

    async fn uses_as_an_ingredient(
        &self,
        stores: &mut S,
        article_id: ArticleId,
    ) -> Result<Vec<ArticleUse>, Self::Error> {
        let recipes = stores
            .recipes_using_article(Uuid::from(article_id).into())
            .await?;
        let as_uses = recipes
            .into_iter()
            .map(|NamedRecipe { id, name }| ArticleUse::Recipe {
                id: Uuid::from(id).into(),
                name,
            });
        Ok(as_uses.collect())
    }

    async fn uses_of_offer(
        &self,
        stores: &mut S,
        offer_id: OfferId,
    ) -> Result<Vec<ArticleUse>, Self::Error> {
        let recipes = stores
            .recipes_pinned_on_offer(Uuid::from(offer_id).into())
            .await?;
        let as_uses = recipes
            .into_iter()
            .map(|NamedRecipe { id, name }| ArticleUse::Recipe {
                id: Uuid::from(id).into(),
                name,
            });
        Ok(as_uses.collect())
    }

    async fn uses_of_variant(
        &self,
        stores: &mut S,
        variant_id: VariantId,
    ) -> Result<Vec<ArticleUse>, Self::Error> {
        let recipes = stores
            .recipes_asking_for_variant(Uuid::from(variant_id).into())
            .await?;
        let as_uses = recipes
            .into_iter()
            .map(|NamedRecipe { id, name }| ArticleUse::Recipe {
                id: Uuid::from(id).into(),
                name,
            });
        Ok(as_uses.collect())
    }
}

/// The components of the recipes that name an article, as a merge of two articles reads and points
/// them: their quantities read from the recipes Recipes keeps and converted by the rule of the cost
/// of Profitability (`quantity_converts_to`, CPT-15.17), then pointed at the article kept and each
/// journaled by Recipes (`point_components_at_article`), through the stores of the unit, so that
/// Purchasing never learns what a component is.
impl<S> ArticleComponents<S> for WhatUsesAnArticle
where
    S: OfferRepository + RecipeRepository<Error = <S as OfferRepository>::Error>,
{
    type Error = <S as OfferRepository>::Error;

    async fn quantities_not_converting(
        &self,
        stores: &mut S,
        article_id: ArticleId,
        unit: Unit,
        conversions: &[Conversion],
    ) -> Result<Vec<QuantityNotConverting>, Self::Error> {
        let article = Uuid::from(article_id).into();
        let mut not_converting = Vec::new();
        for NamedRecipe { id, name } in stores.recipes_using_article(article).await? {
            let Some(recipe) = stores.find_recipe_for_change(id).await? else {
                continue;
            };
            let quantities = recipe
                .components()
                .iter()
                .filter(|component| component.article_id() == Some(article))
                .map(comptoir_recipes::Component::quantity)
                .filter(|quantity| !quantity_converts_to(quantity, unit, conversions));
            not_converting.extend(quantities.map(|quantity| QuantityNotConverting {
                recipe: ArticleUse::Recipe {
                    id: Uuid::from(id).into(),
                    name: name.clone(),
                },
                from: quantity.dimension(),
            }));
        }
        Ok(not_converting)
    }

    async fn point_components_at(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        from: ArticleId,
        to: ArticleId,
    ) -> Result<(), Self::Error> {
        let (from, to) = (Uuid::from(from).into(), Uuid::from(to).into());
        point_components_at_article(stores, entries, from, to).await
    }
}

/// Where an article is used on SQLite, read outside any write unit: the article and what uses it
/// (`WhatUsesAnArticle`: its offers, then the recipes it is a component of), in one read
/// transaction, as a unit that deletes it would read them; and what a merge of two articles is
/// judged by, as the unit of the merge reads it (`ArticleMergeReading`).
pub struct WhereAnArticleIsUsed {
    reads: SqliteReadUnit,
}

impl WhereAnArticleIsUsed {
    /// Where an article is used on the database.
    pub fn on(database: &Database) -> Self {
        Self {
            reads: SqliteReadUnit::new(database.pool().clone()),
        }
    }
}

impl ArticleUsesReading for WhereAnArticleIsUsed {
    type Error = SqliteFailure;

    async fn uses_of_article(
        &self,
        id: ArticleId,
    ) -> Result<Option<Vec<ArticleUse>>, SqliteFailure> {
        self.reads
            .read(async |stores| {
                // Read for a change, the article is kept from any other write until a write unit
                // ends; in a read transaction it is read as the database was at its first read.
                if stores.find_article_for_change(id).await?.is_none() {
                    return Ok(None);
                }
                Ok(Some(WhatUsesAnArticle.uses_of(stores, id).await?))
            })
            .await
    }
}

/// What a merge of two articles is judged by on SQLite, read outside any write unit for its
/// preview: `read_articles_to_merge` through the stores of one read transaction, with what uses an
/// article (`WhatUsesAnArticle`) and where it is sold or packaging (`SalesOfProfitability`), as the
/// unit of the merge reads them, so that the preview takes no lock of writing.
impl ArticleMergeReading for WhereAnArticleIsUsed {
    type Error = SqliteFailure;

    async fn articles_to_merge(
        &self,
        merged_id: ArticleId,
        kept_id: ArticleId,
    ) -> Result<ArticlesToMerge, SqliteFailure> {
        let ports = (&WhatUsesAnArticle, &SalesOfProfitability);
        self.reads
            .read(async |stores| read_articles_to_merge(stores, ports, merged_id, kept_id).await)
            .await
    }
}

/// What follows a change of the dose of an article in Recipes and Profitability, through the stores
/// of the one database (CPT-6): the lines of the recipes that hold the article, read for a change
/// and requantified as Recipes journals them (`requantify_components`), and the packaging of the
/// products on the channels it is, each with the name of its channel and of its product, read for a
/// change and requantified as Profitability journals them (`requantify_packaging`), so that
/// Purchasing never learns what a component or a packaging is.
#[derive(Debug, Clone, Copy, Default)]
pub struct WhatFollowsADoseInTheContexts;

impl WhatFollowsADose<SqliteStores> for WhatFollowsADoseInTheContexts {
    type Error = SqliteFailure;

    async fn components_holding(
        &self,
        stores: &mut SqliteStores,
        article_id: ArticleId,
    ) -> Result<Vec<ComponentToDose>, SqliteFailure> {
        let article = Uuid::from(article_id).into();
        let mut holding = Vec::new();
        for NamedRecipe { id, name } in stores.recipes_using_article(article).await? {
            let Some(recipe) = stores.find_recipe_for_change(id).await? else {
                continue;
            };
            let of_the_article = recipe
                .components()
                .iter()
                .filter(|component| component.article_id() == Some(article));
            holding.extend(of_the_article.map(|component| ComponentToDose {
                id: Uuid::from(component.id()).into(),
                recipe_id: Uuid::from(id).into(),
                recipe_name: name.clone(),
                quantity: component.quantity().clone(),
                variant_id: component.variant_id().map(|id| Uuid::from(id).into()),
                offer_id: component.offer_id().map(|id| Uuid::from(id).into()),
            }));
        }
        Ok(holding)
    }

    async fn packaging_of(
        &self,
        stores: &mut SqliteStores,
        article_id: ArticleId,
    ) -> Result<Vec<PackagingToDose>, SqliteFailure> {
        let article = Uuid::from(article_id).into();
        let mut packaging = Vec::new();
        for (channel, sale, packed) in packaging_of_article_for_change(stores, article).await? {
            let product = RecipesAndPurchasing
                .find_product_to_sell(stores, sale.product())
                .await?
                .map(|product| product.name().to_string())
                .unwrap_or_default();
            packaging.push(PackagingToDose {
                id: Uuid::from(packed.id).into(),
                channel: comptoir_purchasing::NamedChannel {
                    id: Uuid::from(channel.id()).into(),
                    name: channel.name().value().to_string(),
                },
                product,
                quantity_per_piece: packed.quantity_per_piece,
            });
        }
        Ok(packaging)
    }

    async fn requantify_components(
        &self,
        stores: &mut SqliteStores,
        entries: &mut Entries,
        quantities: &[(ComponentId, Quantity)],
    ) -> Result<(), SqliteFailure> {
        let quantities: Vec<_> = quantities
            .iter()
            .map(|(id, quantity)| (Uuid::from(*id).into(), quantity.clone()))
            .collect();
        requantify_components(stores, entries, &quantities).await
    }

    async fn requantify_packaging(
        &self,
        stores: &mut SqliteStores,
        entries: &mut Entries,
        quantities: &[(PackagingId, Ratio)],
    ) -> Result<(), SqliteFailure> {
        let quantities: Vec<_> = quantities
            .iter()
            .map(|(id, quantity)| (Uuid::from(*id).into(), quantity.clone()))
            .collect();
        requantify_packaging(stores, entries, &quantities).await
    }
}

/// What a change of the dose of an article is judged by on SQLite, read outside any write unit for
/// its preview: `read_article_to_dose` through the stores of one read transaction, with what follows
/// a dose in the contexts (`WhatFollowsADoseInTheContexts`) and where the article is sold
/// (`SalesOfProfitability`), as the unit of the change reads them.
impl ArticleDoseReading for WhereAnArticleIsUsed {
    type Error = SqliteFailure;

    async fn article_to_dose(&self, id: ArticleId) -> Result<Option<ArticleToDose>, SqliteFailure> {
        let ports = (&WhatFollowsADoseInTheContexts, &SalesOfProfitability);
        self.reads
            .read(async |stores| read_article_to_dose(stores, ports, id).await)
            .await
    }
}

/// What a move of an offer is judged by on SQLite, read outside any write unit for its preview:
/// `read_offer_to_move` through the stores of one read transaction, with what tells the recipes
/// pinned on an offer (`WhatUsesAnArticle`), as the unit of the move reads them, so that the
/// preview takes no lock of writing.
impl OfferMoveReading for WhereAnArticleIsUsed {
    type Error = SqliteFailure;

    async fn offer_to_move(
        &self,
        offer_id: OfferId,
        article_id: ArticleId,
    ) -> Result<OfferToMove, SqliteFailure> {
        self.reads
            .read(async |stores| {
                read_offer_to_move(stores, &WhatUsesAnArticle, offer_id, article_id).await
            })
            .await
    }
}

/// Purchasing on the database of the station: its write unit, which journals each change with the
/// station, the clock, the identifiers it is given and its actor, what uses an article inside a unit
/// (`WhatUsesAnArticle`, the two contexts), and its read unit.
pub struct Purchasing {
    unit: SqliteWriteUnit,
    uses: WhatUsesAnArticle,
    uses_reading: WhereAnArticleIsUsed,
    ids: Arc<dyn IdGenerator>,
    station_time: Arc<dyn StationTime>,
    actor: Actor,
}

impl Purchasing {
    /// Purchasing written by the person at the station: the one the application composes, and the
    /// journeys' shell with it.
    pub fn of_the_person_at_the_station(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        station_time: Arc<dyn StationTime>,
    ) -> Self {
        Self::on(database, station, clock, ids, station_time, Actor::Person)
    }

    /// Purchasing on the database, each of its writes journaled with `actor`.
    pub fn on(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        station_time: Arc<dyn StationTime>,
        actor: Actor,
    ) -> Self {
        let recorder = ChangeRecorder::new(clock, Arc::clone(&ids), station);
        Self {
            unit: SqliteWriteUnit::new(database.pool().clone(), recorder),
            uses: WhatUsesAnArticle,
            uses_reading: WhereAnArticleIsUsed::on(database),
            ids,
            station_time,
            actor,
        }
    }

    /// The ports the operations take, the time at the venue read again first (`read_again`), so
    /// that the operation reads the venue's zone as it is now.
    pub async fn ports(
        &self,
    ) -> PurchasingPorts<
        '_,
        SqliteWriteUnit,
        WhatUsesAnArticle,
        WhereAnArticleIsUsed,
        SalesOfProfitability,
    > {
        self.station_time.read_again().await;
        PurchasingPorts {
            unit: &self.unit,
            uses: &self.uses,
            uses_reading: &self.uses_reading,
            sales: &SalesOfProfitability,
            ids: self.ids.as_ref(),
            station_time: self.station_time.as_ref(),
            actor: &self.actor,
        }
    }
}
