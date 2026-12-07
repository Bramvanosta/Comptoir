//! Purchasing composed at the root of the application: its use cases on the stores of SQLite, with
//! what uses an article (its offers, then the recipes it is a component of, `WhatUsesAnArticle`),
//! then where it is sold and packaging, from the sales of Profitability (`SalesOfProfitability`,
//! CPT-13.9), the identifiers, the time at the station and the actor of every write.
//! The operations of Purchasing (`commands`) take its ports, generic over the
//! write unit, so that their tests run them on the stores in memory as well. The actor is composed,
//! never given by a command: the application and the journeys' shell compose the person at the
//! station (`Purchasing::of_the_person_at_the_station`), the MCP server the assistant its client
//! declared (`Purchasing::on`, in `shells::mcp::server`).

use std::sync::Arc;

use comptoir_journal::{Actor, ChangeRecorder, StationId, WriteUnit};
use comptoir_kernel::{Clock, IdGenerator, StationTime};
use comptoir_purchasing::{
    ArticleId, ArticleReading, ArticleRepository, ArticleUse, ArticleUses, ArticleUsesReading,
    OfferCounts, OfferId, OfferReading, OfferRepository, PurchasePriceReading,
    PurchasePriceRepository, SupplierReading, SupplierRepository, SupplierUses, VariantId,
};
use comptoir_recipes::{NamedRecipe, RecipeRepository};
use comptoir_sqlite::{Database, SqliteReadUnit, SqliteWriteUnit};
use uuid::Uuid;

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
{
}

impl<E, U> PurchasingUnit<E> for U where
    U: WriteUnit<Error = E, Stores: PurchasingStores<E>>
        + ArticleReading<Error = E>
        + SupplierReading<Error = E>
        + OfferReading<Error = E>
        + OfferCounts<Error = E>
        + PurchasePriceReading<Error = E>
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

/// Where an article is used on SQLite, read outside any write unit: the article and what uses it
/// (`WhatUsesAnArticle`: its offers, then the recipes it is a component of), in one read
/// transaction, as a unit that deletes it would read them.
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
