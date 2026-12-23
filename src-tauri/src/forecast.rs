//! The forecast composed at the root of the application (CPT-27.20): its use cases on the stores of
//! SQLite, with the identifiers, the time at the venue and the actor of every write; and what it
//! reads of Profitability, the one place where the two contexts meet.
//!
//! The products of a channel and the cost of a recipe come from the full costs of Profitability
//! (`ProductsOfProfitability`, decisions.md, "The choices of the tickets of M4", 2): a piece costs
//! its material, its energy and the costs of its channel, its packaging and the flat amount, read
//! today at the venue; its working time counts in minutes, never in its cost, the labour and the
//! share of the workshop staying with the forecast's own charges. What the cost leaves out is
//! named, each item with its reason and the recipe that holds it. Nothing of it is stored: a price
//! changed in Purchasing changes the forecast at its next read. Each channel and each recipe is
//! read once in a read of the forecast, whatever the number of its sales, so that the statements
//! of a read do not grow with them.
//!
//! The fixed charges, the target hourly rate and whether the venue is subject to VAT come from
//! Profitability's own stores (`VenueOfProfitability`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use comptoir_forecast::{
    ChannelId, FixedChargesOfTheVenue, MissingItem, MissingReason, NamedRecipe, PieceCost,
    ProductForTheForecast, ProductsForTheForecast, RecipeCost, RecipeId,
    TargetHourlyRateOfTheVenue, VenueFixedCharge,
};
use comptoir_journal::{Actor, ChangeRecorder, StationId};
use comptoir_kernel::{Amount, CalendarDay, Clock, IdGenerator, Ratio, StationTime};
use comptoir_profitability::{
    self as profitability, ApplianceReading, Channel, ChannelCostPart, ChannelFullCost,
    ChannelFullCostPorts, CostBeforeTheChannel, CostReadFailure, CountedParts, FixedChargeReading,
    FullCost, FullCostCause, FullCostPorts, MissingItemReason, ProductsOfChannelPorts,
    ReadFixedChargesPorts, ReadWorkSettingPorts, VenueReading, WorkSettingReading,
    read_fixed_charges, read_full_cost, read_full_costs_on_channel, read_products_of_channel,
    read_target_hourly_rate,
};
use comptoir_purchasing::{ArticleReading, OfferReading};
use comptoir_recipes::{IngredientReading, RecipeReading, list_recipes};
use comptoir_sqlite::{Database, SqliteWriteUnit};
use uuid::Uuid;

use crate::profitability::{FullCostsPorts, VenueReadings};

/// What the operations of the forecast go through: the write unit, which also reads outside any
/// unit, what gives an identifier, the time at the venue, which today is read from, and the actor
/// every write is journaled with.
pub struct ForecastPorts<'a, U> {
    pub unit: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
    pub actor: &'a Actor,
}

/// The forecast on the database of the station: its write unit, which journals each change with
/// the station, the clock, the identifiers it is given and its actor.
pub struct ForecastOfTheStation {
    unit: SqliteWriteUnit,
    ids: Arc<dyn IdGenerator>,
    station_time: Arc<dyn StationTime>,
    actor: Actor,
}

impl ForecastOfTheStation {
    /// The forecast written by the person at the station.
    pub fn of_the_person_at_the_station(
        database: &Database,
        station: StationId,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGenerator>,
        station_time: Arc<dyn StationTime>,
    ) -> Self {
        Self::on(database, station, clock, ids, station_time, Actor::Person)
    }

    /// The forecast on the database, each of its writes journaled with `actor`.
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
            ids,
            station_time,
            actor,
        }
    }

    /// The ports the operations take, the time at the venue read again first (`read_again`).
    pub async fn ports(&self) -> ForecastPorts<'_, SqliteWriteUnit> {
        self.station_time.read_again().await;
        ForecastPorts {
            unit: &self.unit,
            ids: self.ids.as_ref(),
            station_time: self.station_time.as_ref(),
            actor: &self.actor,
        }
    }
}

/// The venue as the forecast reads it from Profitability's own stores, outside any unit: its fixed
/// charges, its target hourly rate and whether it is subject to VAT. Make one for each read of the
/// forecast: whether the venue is subject to VAT is read once in it, whatever the number of the
/// sales that ask.
pub struct VenueOfProfitability<'a, V> {
    venue: &'a V,
    station_time: &'a dyn StationTime,
    subject_to_vat: Mutex<Option<bool>>,
}

impl<'a, V> VenueOfProfitability<'a, V> {
    pub fn of(venue: &'a V, station_time: &'a dyn StationTime) -> Self {
        Self {
            venue,
            station_time,
            subject_to_vat: Mutex::new(None),
        }
    }
}

impl<V: FixedChargeReading> FixedChargesOfTheVenue for VenueOfProfitability<'_, V> {
    type Error = V::Error;

    /// Each fixed charge in the order of their names, at what it counts for a month on the day, a
    /// yearly amount a twelfth; those without an amount that day are left out.
    async fn fixed_charges_on(&self, day: CalendarDay) -> Result<Vec<VenueFixedCharge>, V::Error> {
        let ports = ReadFixedChargesPorts {
            charges: self.venue,
            station_time: self.station_time,
        };
        let read = read_fixed_charges(ports, Some(day)).await?;
        Ok(read
            .charges
            .iter()
            .filter_map(|charge| {
                Some(VenueFixedCharge {
                    name: charge.name().value().to_string(),
                    per_month: charge.per_month_on(&day)?,
                })
            })
            .collect())
    }
}

impl<V: WorkSettingReading> TargetHourlyRateOfTheVenue for VenueOfProfitability<'_, V> {
    type Error = V::Error;

    async fn target_hourly_rate_on(&self, day: CalendarDay) -> Result<Option<Amount>, V::Error> {
        let ports = ReadWorkSettingPorts {
            settings: self.venue,
            station_time: self.station_time,
        };
        let read = read_target_hourly_rate(ports, Some(day)).await?;
        Ok(read.value.ok().map(|rate| rate.value().amount().clone()))
    }
}

impl<V: VenueReading> comptoir_forecast::VenueVat for VenueOfProfitability<'_, V> {
    type Error = V::Error;

    /// A station without a venue yet is subject to VAT, as the venue the core makes for it.
    async fn venue_is_subject_to_vat(&self) -> Result<bool, V::Error> {
        let kept = *self
            .subject_to_vat
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(subject_to_vat) = kept {
            return Ok(subject_to_vat);
        }
        let venue = self.venue.find_venue().await?;
        let subject_to_vat = venue.is_none_or(|venue| venue.is_subject_to_vat());
        *self
            .subject_to_vat
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(subject_to_vat);
        Ok(subject_to_vat)
    }
}

/// The parts of a full cost the forecast counts: the material, always, and the energy; neither the
/// labour nor the share of the workshop, which stay with its own charges.
const COUNTED_BY_THE_FORECAST: CountedParts = CountedParts {
    labour: false,
    energy: true,
    workshop: false,
};

/// What a read of the forecast read of Profitability already: the channels, the products of each
/// channel and the cost of each recipe asked, so that each is read once.
#[derive(Default)]
struct ReadOnce {
    channels: Option<Vec<Channel>>,
    products: HashMap<Uuid, Option<Vec<ProductForTheForecast>>>,
    recipes: HashMap<Uuid, Option<RecipeCost>>,
}

/// The products of the forecast read from the full costs of Profitability, through the ports of
/// the full costs as the application composes them. Make one for each read of the forecast: what
/// it read is kept until it is dropped.
pub struct ProductsOfProfitability<'a, P, R, I, A, V, E> {
    ports: &'a FullCostsPorts<'a, P, R, I, A, V, E>,
    read: Mutex<ReadOnce>,
}

impl<'a, P, R, I, A, V, E> ProductsOfProfitability<'a, P, R, I, A, V, E> {
    pub fn of(ports: &'a FullCostsPorts<'a, P, R, I, A, V, E>) -> Self {
        Self {
            ports,
            read: Mutex::new(ReadOnce::default()),
        }
    }

    fn kept<T>(&self, read: impl FnOnce(&ReadOnce) -> Option<T>) -> Option<T> {
        read(&self.read.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn keep(&self, write: impl FnOnce(&mut ReadOnce)) {
        write(&mut self.read.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// The failure a read of the full costs gives: the failure of a port, or a fault of what the
    /// ports answered, as the failure of a product not kept says it.
    fn failed(&self, failure: CostReadFailure<E>) -> E {
        match failure {
            CostReadFailure::Reading(failure) => failure,
            CostReadFailure::Fault(fault) => (self.ports.not_kept)(fault.to_string()),
        }
    }
}

impl<P, R, I, A, V, E> ProductsOfProfitability<'_, P, R, I, A, V, E>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
{
    async fn channels(&self) -> Result<Vec<Channel>, E> {
        if let Some(channels) = self.kept(|read| read.channels.clone()) {
            return Ok(channels);
        }
        let channels = self.ports.venue.list_channels().await?;
        self.keep(|read| read.channels = Some(channels.clone()));
        Ok(channels)
    }

    async fn products_read(
        &self,
        channel_id: ChannelId,
    ) -> Result<Option<Vec<ProductForTheForecast>>, E> {
        let channel_id = profitability::ChannelId::from(Uuid::from(channel_id));
        let channels = self.channels().await?;
        let Some(channel) = channels.iter().find(|channel| channel.id() == channel_id) else {
            return Ok(None);
        };
        let (recipes, articles) = (
            self.ports.costs.recipes_to_cost(),
            self.ports.costs.articles_to_cost(),
        );
        let products = self.ports.products_to_sell();
        let full_costs = ChannelFullCostPorts {
            costs: FullCostPorts {
                recipes: &recipes,
                articles: &articles,
                charges: self.ports.venue,
                settings: self.ports.venue,
                kwh_prices: self.ports.venue,
                station_time: self.ports.costs.station_time,
            },
            channels: self.ports.venue,
            sales: self.ports.venue,
            products: &products,
        };
        let costs = match read_full_costs_on_channel(full_costs, channel_id).await {
            Ok(Ok(costs)) => costs,
            Ok(Err(_)) => return Ok(None),
            Err(failure) => return Err(self.failed(failure)),
        };
        let sold = ProductsOfChannelPorts {
            sales: self.ports.venue,
            products: &products,
        };
        let sold = read_products_of_channel(sold, channel_id).await?;
        Ok(Some(
            costs
                .iter()
                .filter_map(|cost| {
                    let on_the_channel = sold.iter().find(|sold| sold.sale.id() == cost.sale_id)?;
                    let vat_rate = (on_the_channel.sale.vat_rate())
                        .or_else(|| channel.default_vat_rate())
                        .cloned()
                        .unwrap_or_else(Ratio::zero);
                    Some(ProductForTheForecast {
                        product: product_of(cost.product),
                        name: on_the_channel.product.name().to_string(),
                        price: on_the_channel.sale.price().clone(),
                        vat_rate,
                        cost: piece_cost_of(cost),
                    })
                })
                .collect(),
        ))
    }

    async fn recipe_cost_read(&self, recipe_id: RecipeId) -> Result<Option<RecipeCost>, E> {
        let id = profitability::RecipeId::from(Uuid::from(recipe_id));
        let (recipes, articles) = (
            self.ports.costs.recipes_to_cost(),
            self.ports.costs.articles_to_cost(),
        );
        let ports = FullCostPorts {
            recipes: &recipes,
            articles: &articles,
            charges: self.ports.venue,
            settings: self.ports.venue,
            kwh_prices: self.ports.venue,
            station_time: self.ports.costs.station_time,
        };
        let cost = match read_full_cost(ports, id).await {
            Ok(Ok(cost)) => cost,
            Ok(Err(_)) => return Ok(None),
            Err(failure) => return Err(self.failed(failure)),
        };
        let listed = list_recipes(self.ports.costs.recipes).await?;
        let name = (listed.iter())
            .find(|recipe| Uuid::from(recipe.id) == Uuid::from(id))
            .map(|recipe| recipe.name.value().to_string())
            .unwrap_or_default();
        Ok(Some(RecipeCost {
            recipe: recipe_id,
            name,
            material: cost.per_unit_of(&cost.material.total).amount().clone(),
            energy: cost.per_unit_of(&cost.energy.amount).amount().clone(),
            missing: missing_of_the_recipe(&cost),
        }))
    }
}

impl<P, R, I, A, V, E> ProductsForTheForecast for ProductsOfProfitability<'_, P, R, I, A, V, E>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
{
    type Error = E;

    /// The products sold on the channel, in the order Profitability lists them, each at its price
    /// as typed, at its rate of its own or the default of the channel, 0 % when neither has one.
    async fn products_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<Option<Vec<ProductForTheForecast>>, E> {
        let key = Uuid::from(channel_id);
        if let Some(products) = self.kept(|read| read.products.get(&key).cloned()) {
            return Ok(products);
        }
        let products = self.products_read(channel_id).await?;
        self.keep(|read| {
            read.products.insert(key, products.clone());
        });
        Ok(products)
    }

    async fn cost_of_a_recipe(&self, recipe_id: RecipeId) -> Result<Option<RecipeCost>, E> {
        let key = Uuid::from(recipe_id);
        if let Some(cost) = self.kept(|read| read.recipes.get(&key).cloned()) {
            return Ok(cost);
        }
        let cost = self.recipe_cost_read(recipe_id).await?;
        self.keep(|read| {
            read.recipes.insert(key, cost.clone());
        });
        Ok(cost)
    }

    async fn default_vat_rate_of_channel(&self, channel_id: ChannelId) -> Result<Option<Ratio>, E> {
        let channel_id = profitability::ChannelId::from(Uuid::from(channel_id));
        let channels = self.channels().await?;
        Ok(channels
            .iter()
            .find(|channel| channel.id() == channel_id)
            .and_then(|channel| channel.default_vat_rate().cloned()))
    }
}

fn product_of(product: profitability::Product) -> comptoir_forecast::Product {
    match product {
        profitability::Product::Recipe(id) => {
            comptoir_forecast::Product::Recipe(Uuid::from(id).into())
        }
        profitability::Product::Article(id) => {
            comptoir_forecast::Product::Article(Uuid::from(id).into())
        }
    }
}

/// What a piece of a product costs in the forecast, from its full cost on its channel: the
/// material and the energy of a piece of its recipe, or the purchase price of a piece of its
/// article as its material; the packaging and the flat amount of its channel; the working time of
/// a piece of its recipe, in minutes, none for an article.
fn piece_cost_of(cost: &ChannelFullCost) -> PieceCost {
    let (packaging, flat_amount) = cost.channel_costs.parts.iter().fold(
        (Amount::zero(), Amount::zero()),
        |(packaging, flat_amount), part| match part {
            ChannelCostPart::Packaging(_) => (packaging.plus(part.cost()), flat_amount),
            ChannelCostPart::FlatAmount(amount) => (packaging, flat_amount.plus(amount)),
        },
    );
    let packaging_missing = cost
        .channel_costs
        .missing
        .iter()
        .map(|missing| MissingItem {
            name: missing.article.name.clone(),
            article: Some(Uuid::from(missing.article.id).into()),
            reason: reason_of(missing.reason),
            recipe: None,
        });
    let (material, energy, working_time, missing) = match &cost.before_the_channel {
        CostBeforeTheChannel::Recipe(full_cost) => (
            full_cost
                .per_unit_of(&full_cost.material.total)
                .amount()
                .clone(),
            full_cost
                .per_unit_of(&full_cost.energy.amount)
                .amount()
                .clone(),
            // The minutes of the batch for one piece, as an amount of the batch is for one.
            (full_cost.per_unit_of(&Amount::of_euros(
                full_cost.labour.working_time.minutes.clone(),
            )))
            .amount()
            .euros()
            .clone(),
            missing_of_the_recipe(full_cost),
        ),
        CostBeforeTheChannel::Article(part) => (
            part.cost(),
            Amount::zero(),
            Ratio::zero(),
            match &part.priced {
                Ok(_) => Vec::new(),
                Err(reason) => vec![MissingItem {
                    name: part.article.name.clone(),
                    article: Some(Uuid::from(part.article.id).into()),
                    reason: reason_of(*reason),
                    recipe: None,
                }],
            },
        ),
    };
    PieceCost {
        material,
        energy,
        packaging,
        flat_amount,
        working_time,
        missing: missing.into_iter().chain(packaging_missing).collect(),
    }
}

/// What the material and the energy of a recipe leave out, in the order Profitability gives them,
/// each with the recipe that holds it: the last of its first path, the recipe itself or one nested
/// in it.
fn missing_of_the_recipe(cost: &FullCost) -> Vec<MissingItem> {
    let holder = |paths: &[Vec<profitability::NamedToCost<profitability::RecipeId>>]| {
        paths
            .first()
            .and_then(|path| path.last())
            .map(|recipe| NamedRecipe {
                id: Uuid::from(recipe.id).into(),
                name: recipe.name.clone(),
            })
    };
    cost.total(COUNTED_BY_THE_FORECAST)
        .missing
        .iter()
        .filter_map(|cause| match cause {
            FullCostCause::Article(item) => Some(MissingItem {
                name: item.article.name.clone(),
                article: Some(Uuid::from(item.article.id).into()),
                reason: reason_of(item.reason),
                recipe: holder(&item.paths),
            }),
            FullCostCause::NameWithoutAnAppliance { step, .. } => Some(MissingItem {
                name: step.name.clone(),
                article: None,
                reason: MissingReason::NameWithoutAnAppliance { step: step.number },
                recipe: Some(NamedRecipe {
                    id: Uuid::from(step.recipe_id).into(),
                    name: step.recipe_name.clone(),
                }),
            }),
            FullCostCause::MissingSetting(missing) => Some(MissingItem {
                // The key of the setting: the words come with the screens.
                name: missing.setting.name().to_string(),
                article: None,
                reason: MissingReason::MissingSetting,
                recipe: None,
            }),
            // The labour and the share of the workshop are not counted.
            FullCostCause::NoWorkingTime => None,
        })
        .collect()
}

fn reason_of(reason: MissingItemReason) -> MissingReason {
    match reason {
        MissingItemReason::NoOffer => MissingReason::NoOffer,
        MissingItemReason::NoPrice => MissingReason::NoPrice,
        MissingItemReason::PackDoesNotConvert { .. }
        | MissingItemReason::QuantityDoesNotConvert { .. } => MissingReason::DoesNotConvert,
    }
}

/// What the forecast needs before it starts, read from Profitability, Recipes and Purchasing
/// (`Previsionnel-vide`): the recipes whose cost the forecast counts leaves nothing out, among
/// every recipe, and the first of them in the order of their names that does; the channels and
/// the prices they give; the fixed charges per month today at the venue; and whether the venue is
/// subject to VAT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhatTheForecastNeeds {
    pub recipes: u64,
    pub recipes_at_full_cost: u64,
    pub first_incomplete_recipe: Option<Uuid>,
    pub channels: u64,
    pub prices: u64,
    pub fixed_charges_per_month: Amount,
    pub subject_to_vat: bool,
}

/// What the commands of the forecast read of the other contexts beside its products: what it needs
/// before it starts, and the names of the channels its sales are on.
pub trait ForecastNeedsReading {
    type Error;

    fn what_the_forecast_needs(
        &self,
    ) -> impl std::future::Future<Output = Result<WhatTheForecastNeeds, Self::Error>>;

    /// Each channel of the venue by its identifier, with its name.
    fn channel_names(
        &self,
    ) -> impl std::future::Future<Output = Result<Vec<(Uuid, String)>, Self::Error>>;

    /// The name of the venue, which the export of the forecast is titled with; none until one is
    /// typed.
    fn venue_name(&self) -> impl std::future::Future<Output = Result<Option<String>, Self::Error>>;

    /// The logo of the venue as its mark draws it, which heads every page of the dossier
    /// (CPT-27.16): its icon, or the first letter of its name, on its colour.
    fn venue_mark(
        &self,
    ) -> impl std::future::Future<Output = Result<profitability::VenueMark, Self::Error>>;
}

/// The mark of a station without a venue: the shop on the plum, as the venue's own without a name.
pub fn mark_without_a_venue() -> profitability::VenueMark {
    profitability::VenueMark {
        icon: comptoir_icons::IconKey::of(profitability::ICON_OF_A_VENUE_WITHOUT_A_NAME),
        letter: None,
        colour: profitability::VenueColour::OF_A_VENUE_WITHOUT_ONE,
    }
}

/// What the forecast needs read through the ports of the full costs as the application composes
/// them, the recipes at the cost the forecast counts (`ProductsOfProfitability`).
pub struct NeedsOfProfitability<'a, P, R, I, A, V, E> {
    ports: &'a FullCostsPorts<'a, P, R, I, A, V, E>,
}

impl<'a, P, R, I, A, V, E> NeedsOfProfitability<'a, P, R, I, A, V, E> {
    pub fn of(ports: &'a FullCostsPorts<'a, P, R, I, A, V, E>) -> Self {
        Self { ports }
    }
}

impl<P, R, I, A, V, E> ForecastNeedsReading for NeedsOfProfitability<'_, P, R, I, A, V, E>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
{
    type Error = E;

    async fn what_the_forecast_needs(&self) -> Result<WhatTheForecastNeeds, E> {
        let products = ProductsOfProfitability::of(self.ports);
        let listed = list_recipes(self.ports.costs.recipes).await?;
        let mut recipes_at_full_cost = 0_u64;
        let mut first_incomplete_recipe = None;
        for recipe in &listed {
            let id = Uuid::from(recipe.id);
            let cost = products.cost_of_a_recipe(id.into()).await?;
            if cost.is_some_and(|cost| cost.missing.is_empty()) {
                recipes_at_full_cost += 1;
            } else if first_incomplete_recipe.is_none() {
                first_incomplete_recipe = Some(id);
            }
        }
        let channels = self.ports.venue.list_channels().await?;
        let mut prices = 0_u64;
        for channel in &channels {
            let sales =
                profitability::SaleReading::sales_on_channel(self.ports.venue, channel.id())
                    .await?;
            prices += u64::try_from(sales.len()).expect("prices are given one by one");
        }
        let venue = VenueOfProfitability::of(self.ports.venue, self.ports.costs.station_time);
        let today = self.ports.costs.station_time.today();
        let fixed_charges_per_month = (venue.fixed_charges_on(today).await?.iter())
            .fold(Amount::zero(), |total, charge| {
                total.plus(&charge.per_month)
            });
        let subject_to_vat = comptoir_forecast::VenueVat::venue_is_subject_to_vat(&venue).await?;
        Ok(WhatTheForecastNeeds {
            recipes: u64::try_from(listed.len()).expect("recipes are created one by one"),
            recipes_at_full_cost,
            first_incomplete_recipe,
            channels: u64::try_from(channels.len()).expect("channels are created one by one"),
            prices,
            fixed_charges_per_month,
            subject_to_vat,
        })
    }

    async fn channel_names(&self) -> Result<Vec<(Uuid, String)>, E> {
        let channels = self.ports.venue.list_channels().await?;
        Ok(channels
            .iter()
            .map(|channel| (Uuid::from(channel.id()), channel.name().value().to_string()))
            .collect())
    }

    async fn venue_name(&self) -> Result<Option<String>, E> {
        let venue = self.ports.venue.find_venue().await?;
        Ok(venue.and_then(|venue| venue.name().map(|name| name.value().to_string())))
    }

    async fn venue_mark(&self) -> Result<profitability::VenueMark, E> {
        let venue = self.ports.venue.find_venue().await?;
        Ok(venue.map_or_else(mark_without_a_venue, |venue| venue.mark()))
    }
}
