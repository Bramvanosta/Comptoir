//! The stations the operations of Purchasing are tested on: Purchasing in
//! memory, as the route tests of the TypeScript kept their ports, and Purchasing on SQLite, as the
//! application composes it; what writes their examples (an offer, a price), and the arguments of
//! a command read from the JSON a route took; the venue and its settings in memory and on SQLite,
//! and the settings of the venue of the mockup of Établissement, written through the operations;
//! the channels of a venue and the products sold on them, written through their use cases; the
//! requests of a station, waiting, accepted and refused, kept through their stores.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use comptoir_example_data::{
    ExampleAllergens, ExampleArticleType, ExampleData, ExampleNutrition, example_data,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit};
use comptoir_journal::{
    Actor, ActorKind, ChangeAction, ChangeJournalReading, ChangeRecorder, Entries, EntriesAsked,
    FieldChange, ObjectChange, Outcome, RecordedEntry, WriteId, WriteUnit,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, IdGenerator, Quantity, Ratio, TimeZone, Unit};
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::assistant_names::AssistantNames;
use comptoir_lib::commands::{
    add_fixed_charge_amount_inner, add_step_inner, create_appliance_inner, create_article_inner,
    create_fixed_charge_inner, create_recipe_inner, read_recipe_inner, set_production_hours_inner,
    set_target_hourly_rate_inner,
};
use comptoir_lib::contract::ShownFixedCharges;
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::journal::{ImportedStationNames, JournalPorts};
use comptoir_lib::purchasing::{
    Purchasing, PurchasingPorts, PurchasingUnit, WhatUsesAnArticle, WhereAnArticleIsUsed,
};
use comptoir_lib::recipes::{Recipes, RecipesAndPurchasing};
use comptoir_lib::sales::SalesOfProfitability;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, StepsNamingAnAppliance, VenueMakingPorts, VenueSettings,
    VenueSettingsPorts, VenueSettingsUnit, venue_made_when_none,
};
use comptoir_profitability::testing::{
    InMemoryProductsToSell, InMemoryVenue, InMemoryVenueSettings, a_venue,
};
use comptoir_profitability::{
    AddFixedChargeAmountRequest, Appliance, ApplianceReading, ApplianceWithIdsPorts, ChargePeriod,
    CreateApplianceRequest, CreateFixedChargeRequest, FixedCharge, FixedChargeReading,
    FixedChargeWithIdsPorts, History, KwhPrice, KwhPriceReading, ProductionHours,
    SetKwhPriceRequest, SetProductionHoursRequest, SetTargetHourlyRateRequest, TargetHourlyRate,
    TypedFixedChargeAmount, WorkSettingReading, WorkSettingWithIdsPorts, add_fixed_charge_amount,
    create_appliance, create_fixed_charge, set_kwh_price, set_production_hours,
    set_target_hourly_rate,
};
use comptoir_profitability::{
    AddPackagingPorts, AddPackagingRequest, ArticleToSell, ArticleTypeToSell, ChangeChannelRequest,
    Channel, ChannelChange, ChannelPorts, ChannelReading, ChannelWithIdsPorts,
    CreateChannelRequest, Product, ProductToSell, ProductsToSell, RecipeToSell, Sale, SalePorts,
    SaleReading, SellProductPorts, SellProductRequest, SetProductVatRateRequest, add_packaging,
    change_channel, create_channel, sell_product, set_product_vat_rate,
};
use comptoir_purchasing::testing::{
    InMemoryArticleSales, InMemoryArticleUses, InMemoryArticleUsesReading, InMemoryPurchasing,
    a_purchase_price, a_supplier, an_article, an_offer, day,
};
use comptoir_purchasing::{
    AddOfferPorts, AddOfferRequest, AddPurchasePricePorts, AddPurchasePriceRequest, Allergen,
    Allergens, ArticleType, Cereal, Nut, NutritionChange, NutritionValues, OfferDetails,
    PurchasePriceRepository, SourcedValues, ValuesSource, add_offer, add_purchase_price,
};
use comptoir_requests::testing::{a_request, a_request_id, a_write_id};
use comptoir_requests::{Request, RequestReading, RequestRepository, RequestState};
use comptoir_sqlite::{Database, SqliteReadUnit, SqliteStores, SqliteWriteUnit};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tempfile::TempDir;
use uuid::Uuid;

/// The time of these tests: today is 2 March 2026 at the example venue, one hour ahead of UTC.
pub const NOW: &str = "2026-03-02T08:30:00Z";

/// The time zone of the system in the cases that make a venue: an example, Europe/Paris.
pub fn the_systems_zone() -> TimeZone {
    TimeZone::parse("Europe/Paris").expect("the tz database knows Europe/Paris")
}

/// What the core makes a venue with in these cases: their time, identifiers of the machine, and
/// `zone` as the system's.
pub fn venue_making(zone: &TimeZone) -> VenueMakingPorts<'_> {
    VenueMakingPorts {
        clock: Arc::new(FixedClock::at(time(NOW))),
        ids: Arc::new(UuidV7Generator),
        time_zone: zone,
    }
}

/// The identifier of an example object, as the route tests wrote them:
/// `00000000-0000-4000-8000-0000000000c1` is `example_id(0xc1)`.
pub fn example_id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// The identifiers the objects are given, in the order of their creations: 1, 2, 3, as the route
/// tests gave them.
#[derive(Default)]
pub struct ExampleIds(AtomicU64);

impl IdGenerator for ExampleIds {
    fn new_id(&self) -> Uuid {
        example_id(u128::from(self.0.fetch_add(1, Ordering::Relaxed) + 1))
    }
}

/// Purchasing in memory: its stores written through the in-memory write unit, its entries at the
/// time of these tests under identifiers of their own, what uses an article (its offers, and what
/// a test tells, standing for the recipes) inside the unit and outside any, the objects under
/// `ExampleIds`, every write by the person at the station.
pub struct InMemory {
    pub unit: InMemoryWriteUnit<InMemoryPurchasing>,
    pub uses: InMemoryArticleUses,
    uses_reading: InMemoryArticleUsesReading,
    /// Where the articles are sold and packaging, as a test tells it: nowhere until one says so.
    pub sales: InMemoryArticleSales,
    ids: ExampleIds,
    /// Today at the example venue, which a test moves with `set`.
    pub station_time: FixedStationTime,
    actor: Actor,
}

impl InMemory {
    pub fn new() -> Self {
        Self::used(InMemoryArticleUses::default())
    }

    /// Purchasing in memory where these uses are told besides the offers.
    pub fn used(uses: InMemoryArticleUses) -> Self {
        Self::holding(InMemoryPurchasing::default(), uses)
    }

    /// Purchasing in memory holding the example data set, its suppliers, its articles with their
    /// facts for the label, its offers and its prices, as the loading command keeps them
    /// (CPT-26.17).
    pub fn of_the_example_data() -> Self {
        Self::of_the_example_data_used(InMemoryArticleUses::default())
    }

    /// Purchasing in memory holding the example data set, where these uses are told besides the
    /// offers, as the recipes of the set would tell them (CPT-26.3).
    pub fn of_the_example_data_used(uses: InMemoryArticleUses) -> Self {
        Self::holding(example_purchasing(&example_data()), uses)
    }

    fn holding(stores: InMemoryPurchasing, uses: InMemoryArticleUses) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let unit = InMemoryWriteUnit::new(stores, recorder);
        let uses_reading = InMemoryArticleUsesReading {
            unit: unit.clone(),
            uses: uses.clone(),
        };
        Self {
            unit,
            uses,
            uses_reading,
            sales: InMemoryArticleSales::default(),
            ids: ExampleIds::default(),
            station_time: FixedStationTime::at(time(NOW), 1),
            actor: Actor::Person,
        }
    }

    /// The journal of the unit, as the screens read it at this station, its assistants unnamed.
    pub fn journal(&self) -> JournalPorts<'_, InMemoryWriteUnit<InMemoryPurchasing>> {
        JournalPorts {
            journal: &self.unit,
            station_time: &self.station_time,
            station: example_station(),
            assistant_names: AssistantNames::default(),
            imported_stations: ImportedStationNames::default(),
        }
    }

    pub fn ports(
        &self,
    ) -> PurchasingPorts<
        '_,
        InMemoryWriteUnit<InMemoryPurchasing>,
        InMemoryArticleUses,
        InMemoryArticleUsesReading,
        InMemoryArticleSales,
    > {
        PurchasingPorts {
            unit: &self.unit,
            uses: &self.uses,
            uses_reading: &self.uses_reading,
            sales: &self.sales,
            ids: &self.ids,
            station_time: &self.station_time,
            actor: &self.actor,
        }
    }

    /// The entries of the change journal, in the order of their recording.
    pub fn entries(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }

    /// What the change journal says of each write, in the order of their recording.
    pub fn writes(&self) -> Vec<Write> {
        self.entries()
            .into_iter()
            .map(|recorded| {
                let entry = recorded.entry;
                Write {
                    actor: entry.actor().kind(),
                    object_kind: entry.object_kind().to_string(),
                    object_id: entry.object_id().to_string(),
                    action: entry.action(),
                    fields: entry.fields().to_vec(),
                }
            })
            .collect()
    }
}

/// The stores of Purchasing holding the example data set, as the loading command keeps it: its
/// suppliers, its articles with their allergens, their values and their names on the label, its
/// offers and its prices.
fn example_purchasing(set: &ExampleData) -> InMemoryPurchasing {
    let mut stores = InMemoryPurchasing::default();
    for supplier in &set.suppliers {
        let built = a_supplier()
            .with_id(supplier.id.into())
            .named(supplier.name);
        let built = match supplier.note {
            Some(note) => built.noted(note),
            None => built,
        };
        stores = stores.holding_supplier(built.build());
    }
    for article in &set.articles {
        let article_type = match article.r#type {
            ExampleArticleType::Ingredient => ArticleType::Ingredient,
            ExampleArticleType::Packaging => ArticleType::Packaging,
            ExampleArticleType::ResoldAsItIs => ArticleType::ResoldAsItIs,
        };
        let mut built = an_article()
            .with_id(article.id.into())
            .named(article.name)
            .of_type(article_type)
            .dosed_in(article.unit);
        if let Some(weight) = &article.piece_weight {
            built = built.with_piece_weight(weight.clone());
        }
        if let Some(allergens) = &article.allergens {
            built = built.with_allergens(example_allergens(allergens));
        }
        if let Some(nutrition) = &article.nutrition {
            built = built.with_values(example_values(nutrition));
        }
        if let Some(typed) = article.label_name {
            built = built.with_label_name(typed);
        }
        stores = stores.holding_article(built.build());
    }
    for offer in &set.offers {
        let built = an_offer()
            .with_id(offer.id.into())
            .of_article(offer.article_id.into())
            .from_supplier(offer.supplier_id.into())
            .packed_by(offer.pack_size.clone())
            .in_a_pack_named(offer.pack_name);
        let built = if offer.is_preferred {
            built.preferred()
        } else {
            built
        };
        stores = stores.holding_offer(built.build());
    }
    for price in &set.purchase_prices {
        let built = a_purchase_price()
            .with_id(price.id.into())
            .of_offer(price.offer_id.into())
            .dated(&price.date.to_string())
            .of(price.amount.clone());
        stores = stores.holding_purchase_price(built.build());
    }
    stores
}

/// The allergens of an article of the set, read by their keys.
fn example_allergens(allergens: &ExampleAllergens) -> Allergens {
    let allergen = |key: &str| Allergen::of_key(key).expect("an allergen of the set");
    Allergens::typed(
        allergens.contained.iter().map(|a| allergen(a.key())),
        allergens
            .cereals
            .iter()
            .map(|c| Cereal::of_key(c.key()).expect("a cereal of the set")),
        allergens
            .nuts
            .iter()
            .map(|n| Nut::of_key(n.key()).expect("a nut of the set")),
        allergens.traces.iter().map(|a| allergen(a.key())),
    )
    .unwrap_or_else(|refusal| panic!("the allergens of the set: {}", refusal.message))
}

/// The values of an article of the set, with their source, their day and their offer.
fn example_values(nutrition: &ExampleNutrition) -> SourcedValues {
    let change = NutritionChange {
        energy: Some(nutrition.energy.clone()),
        fat: Some(nutrition.fat.clone()),
        saturates: Some(nutrition.saturates.clone()),
        carbohydrate: Some(nutrition.carbohydrate.clone()),
        sugars: Some(nutrition.sugars.clone()),
        protein: Some(nutrition.protein.clone()),
        salt: Some(nutrition.salt.clone()),
    };
    let values = NutritionValues::typed(&change)
        .unwrap_or_else(|refusal| panic!("the values of the set: {}", refusal.message))
        .expect("seven values");
    let source = ValuesSource::of_key(nutrition.source.key()).expect("a source of the set");
    SourcedValues::of(
        values,
        source,
        nutrition.date,
        nutrition.offer_id.map(Into::into),
    )
}

/// What an entry of the change journal in memory says: who wrote what, how, and its fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Write {
    pub actor: ActorKind,
    pub object_kind: String,
    pub object_id: String,
    pub action: ChangeAction,
    pub fields: Vec<FieldChange>,
}

/// Purchasing on the SQLite of a temporary folder, composed as the application composes it (the
/// person at the station its actor), its station made at the first opening, at the time of these
/// tests.
pub struct OnSqlite {
    pub purchasing: Purchasing,
    pub database: Database,
    _folder: TempDir,
}

/// What an entry of the change journal says, as SQLite keeps it: its actor's kind, its object and
/// its action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptEntry {
    pub actor_kind: String,
    pub object_kind: String,
    pub object_id: String,
    pub action: String,
}

impl OnSqlite {
    pub async fn new() -> Self {
        Self::opened(false).await
    }

    /// Purchasing on the example data set, loaded through the use cases of the three contexts
    /// (CPT-26.17).
    pub async fn of_the_example_data() -> Self {
        Self::opened(true).await
    }

    async fn opened(with_the_example_data: bool) -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        if with_the_example_data {
            load_example_data(&database, station, &example_data())
                .await
                .expect("the set loaded");
        }
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(NOW), 1)),
        );
        Self {
            purchasing,
            database,
            _folder: folder,
        }
    }

    pub async fn ports(
        &self,
    ) -> PurchasingPorts<
        '_,
        SqliteWriteUnit,
        WhatUsesAnArticle,
        WhereAnArticleIsUsed,
        SalesOfProfitability,
    > {
        self.purchasing.ports().await
    }

    /// The entries of the change journal of an object, in the order of their recording.
    pub async fn entries_of(&self, object_id: &str) -> Vec<KeptEntry> {
        let rows: Vec<(String, String, String, String)> = sqlx::query_as(
            "SELECT actor_kind, object_kind, object_id, action FROM change_entry \
             WHERE object_id = ? ORDER BY recording_number",
        )
        .bind(object_id)
        .fetch_all(self.database.pool())
        .await
        .expect("the entries");
        rows.into_iter()
            .map(|(actor_kind, object_kind, object_id, action)| KeptEntry {
                actor_kind,
                object_kind,
                object_id,
                action,
            })
            .collect()
    }
}

/// The arguments of a command, read from the JSON its route took, as the shell reads them.
pub fn arguments<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap_or_else(|e| panic!("the arguments are unreadable: {e}"))
}

/// Whether the JSON is refused as the arguments of a command, before any operation runs.
pub fn unreadable<T: DeserializeOwned>(json: Value) -> bool {
    serde_json::from_value::<T>(json).is_err()
}

/// What a command answers, as JSON.
pub fn json_of<T: Serialize>(answer: T) -> Value {
    serde_json::to_value(answer).expect("a wire type is written as JSON")
}

/// An identifier as the bindings send it.
pub fn id_of(text: &str) -> Uuid {
    arguments(Value::String(text.to_string()))
}

/// An example of an offer of the article by the supplier, in a pack, added by the person at the
/// station: its identifier.
pub async fn offer_added<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article: &str,
    supplier: &str,
    pack_size: Quantity,
    pack_name: Option<&str>,
) -> String
where
    U: PurchasingUnit<E>,
    E: std::fmt::Display,
{
    let request = AddOfferRequest {
        article_id: id_of(article).into(),
        supplier_id: id_of(supplier).into(),
        pack_size,
        pack_name: pack_name.map(str::to_string),
        actor: Actor::Person,
        details: OfferDetails::default(),
        variant_id: None,
    };
    let ports = AddOfferPorts {
        writes: ports.unit,
        ids: ports.ids,
    };
    match add_offer(ports, request).await {
        Ok(Ok(added)) => added.offer.id().to_string(),
        Ok(Err(refusal)) => panic!("the offer: {}", refusal.message),
        Err(e) => panic!("the offer: {e}"),
    }
}

/// An example of a price of the offer from a day, added by the person at the station.
pub async fn price_added<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    offer: &str,
    date: &str,
    euros: &str,
) where
    U: PurchasingUnit<E>,
    U::Stores: PurchasePriceRepository<Error = E>,
    E: std::fmt::Display,
{
    let request = AddPurchasePriceRequest {
        offer_id: id_of(offer).into(),
        date: day(date),
        amount: Amount::parse(euros).unwrap_or_else(|refusal| panic!("{}", refusal.message)),
        actor: Actor::Person,
    };
    let ports = AddPurchasePricePorts {
        writes: ports.unit,
        ids: ports.ids,
        station_time: ports.station_time,
    };
    match add_purchase_price(ports, request).await {
        Ok(Ok(_)) => {}
        Ok(Err(refusal)) => panic!("the price: {}", refusal.message),
        Err(e) => panic!("the price: {e}"),
    }
}

/// A quantity of a whole number of a unit.
pub fn of(value: i64, unit: Unit) -> Quantity {
    Quantity::of(value, unit)
}

/// The settings of the venue a database holds, read back outside any unit: its fixed charges in
/// the order of their identifiers, each with its amounts, the histories of its target hourly
/// rate and of its production hours, its appliances in the order of their identifiers, and the
/// history of its price of the kWh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsOfTheVenue {
    pub fixed_charges: Vec<FixedCharge>,
    pub target_hourly_rate: History<TargetHourlyRate>,
    pub production_hours: History<ProductionHours>,
    pub appliances: Vec<Appliance>,
    pub kwh_price: History<KwhPrice>,
}

/// Writes the settings of an example venue into `database` through their use cases, by the person
/// at its station, at the time of these tests: a rent of 680,00 € a month from 1 September 2026
/// raised to 714,50 € from 1 November, an insurance of 576,00 € a year, a rate of 18,00 € an hour
/// then 20,00 € from 1 November, 37,5 hours a week over 46 weeks, an oven of 6 kW used at 60 %
/// and a plate of 3,5 kW at full utilisation, and a kWh at 0,2516 € from 1 March 2026 then
/// 0,25 € from 1 August.
pub async fn the_settings_of_a_venue(database: &Database) {
    let station = database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(UuidV7Generator),
        station,
    );
    let unit = SqliteWriteUnit::new(database.pool().clone(), recorder);
    let ids = UuidV7Generator;
    let charges = || FixedChargeWithIdsPorts {
        writes: &unit,
        ids: &ids,
    };
    let typed = |date: &str, cents: i64, period: ChargePeriod| TypedFixedChargeAmount {
        date: day(date),
        amount: Amount::of_cents(cents),
        period,
    };
    let mut created = Vec::new();
    for (name, amount) in [
        (
            "Loyer exemple",
            typed("2026-09-01", 68000, ChargePeriod::Month),
        ),
        (
            "Assurance exemple",
            typed("2026-09-01", 57600, ChargePeriod::Year),
        ),
    ] {
        let request = CreateFixedChargeRequest {
            name: name.to_string(),
            first_amount: amount,
            actor: Actor::Person,
        };
        let charge = create_fixed_charge(charges(), request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the charge {name}: {}", refusal.message));
        created.push(charge);
    }
    let request = AddFixedChargeAmountRequest {
        charge_id: created[0].id(),
        amount: typed("2026-11-01", 71450, ChargePeriod::Month),
        actor: Actor::Person,
    };
    add_fixed_charge_amount(charges(), request)
        .await
        .expect("the unit")
        .unwrap_or_else(|refusal| panic!("the raise: {}", refusal.message));
    let settings = || WorkSettingWithIdsPorts {
        writes: &unit,
        ids: &ids,
    };
    for (date, cents) in [("2026-09-01", 1800), ("2026-11-01", 2000)] {
        let request = SetTargetHourlyRateRequest {
            date: day(date),
            amount: Amount::of_cents(cents),
            actor: Actor::Person,
        };
        set_target_hourly_rate(settings(), request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the rate: {}", refusal.message));
    }
    let request = SetProductionHoursRequest {
        date: day("2026-09-01"),
        hours_per_week: Ratio::of(75, 2),
        weeks_per_year: 46,
        actor: Actor::Person,
    };
    set_production_hours(settings(), request)
        .await
        .expect("the unit")
        .unwrap_or_else(|refusal| panic!("the hours: {}", refusal.message));
    for (name, power, utilisation) in [
        ("Four exemple", Ratio::of(6, 1), Some(Ratio::of(60, 1))),
        ("Plaque exemple", Ratio::of(7, 2), None),
    ] {
        let request = CreateApplianceRequest {
            name: name.to_string(),
            power,
            utilisation,
            actor: Actor::Person,
        };
        let ports = ApplianceWithIdsPorts {
            writes: &unit,
            ids: &ids,
        };
        create_appliance(ports, request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the appliance {name}: {}", refusal.message));
    }
    for (date, euros) in [
        ("2026-03-01", Ratio::of(2516, 10000)),
        ("2026-08-01", Ratio::of(1, 4)),
    ] {
        let request = SetKwhPriceRequest {
            date: day(date),
            amount: Amount::of_euros(euros),
            actor: Actor::Person,
        };
        set_kwh_price(settings(), request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the price of the kWh: {}", refusal.message));
    }
}

/// The settings of the venue `database` holds, read back outside any unit.
pub async fn settings_of_the_venue(database: &Database) -> SettingsOfTheVenue {
    let reading = SqliteReadUnit::new(database.pool().clone());
    let mut fixed_charges = reading
        .list_fixed_charges()
        .await
        .expect("the fixed charges");
    fixed_charges.sort_by_key(|charge| Uuid::from(charge.id()));
    let mut appliances = reading.list_appliances().await.expect("the appliances");
    appliances.sort_by_key(|appliance| Uuid::from(appliance.id()));
    SettingsOfTheVenue {
        fixed_charges,
        target_hourly_rate: reading
            .target_hourly_rate_history()
            .await
            .expect("the target hourly rate"),
        production_hours: reading
            .production_hours_history()
            .await
            .expect("the production hours"),
        appliances,
        kwh_price: reading
            .kwh_price_history()
            .await
            .expect("the price of the kWh"),
    }
}

/// The channels a database holds in the order they were created, and the sales on them, those of
/// each channel in the order of their identifiers, each with its rate of its own and its
/// packaging, read back outside any unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelsAndSales {
    pub channels: Vec<Channel>,
    pub sales: Vec<Sale>,
}

/// The products Recipes and Purchasing give the sales of these tests, as they keep them.
struct ProductsGiven(Vec<ProductToSell>);

impl ProductsToSell<SqliteStores> for ProductsGiven {
    type Error = sqlx::Error;

    async fn find_product_to_sell(
        &self,
        _: &mut SqliteStores,
        product: Product,
    ) -> Result<Option<ProductToSell>, sqlx::Error> {
        Ok(self
            .0
            .iter()
            .find(|kept| kept.product() == product)
            .cloned())
    }
}

/// Writes the channels of an example venue and what it sells into `database`, through the use
/// cases, by the person at its station: Salon de thé at 10 % of VAT, then Marché at 5,5 % with a
/// flat amount of 0,15 € a piece and a target of 35 %; a tart of 8 parts sold at 6,90 € in the tea
/// room and at 7,20 € at the market with 10 % of its own and one box a piece, and a lemonade
/// resold as it is at 3,00 € at the market.
pub async fn the_channels_and_sales_of_a_venue(database: &Database) {
    let station = database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    let clock = Arc::new(FixedClock::at(time(NOW)));
    let recorder = ChangeRecorder::new(clock.clone(), Arc::new(UuidV7Generator), station);
    let unit = SqliteWriteUnit::new(database.pool().clone(), recorder);
    let ids = UuidV7Generator;
    let purchasing = Purchasing::of_the_person_at_the_station(
        database,
        station,
        clock.clone(),
        Arc::new(UuidV7Generator),
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let article = async |creation: Value| {
        let created = create_article_inner(&purchasing.ports().await, arguments(creation)).await;
        id_of(&created.unwrap_or_else(|e| panic!("the article: {e:?}")).id)
    };
    let lemonade = article(json!({
        "name": "Limonade exemple", "type": "resold_as_it_is", "unit": "piece"
    }))
    .await;
    let a_box =
        article(json!({ "name": "Boîte exemple", "type": "packaging", "unit": "piece" })).await;
    let recipes =
        Recipes::of_the_person_at_the_station(database, station, clock, Arc::new(UuidV7Generator));
    let creation = json!({
        "name": "Tartelette exemple",
        "yield": { "value": "8", "unit": "piece" },
        "yieldNoun": "parts"
    });
    let tart = create_recipe_inner(&recipes.ports(), arguments(creation))
        .await
        .unwrap_or_else(|e| panic!("the recipe: {e:?}"));
    let tart = id_of(&tart.id);
    let products = ProductsGiven(vec![
        ProductToSell::Recipe(RecipeToSell {
            id: tart.into(),
            name: "Tartelette exemple".to_string(),
            yield_unit: Unit::Piece,
        }),
        ProductToSell::Article(ArticleToSell {
            id: lemonade.into(),
            name: "Limonade exemple".to_string(),
            article_type: ArticleTypeToSell::ResoldAsItIs,
            unit: Unit::Piece,
        }),
        ProductToSell::Article(ArticleToSell {
            id: a_box.into(),
            name: "Boîte exemple".to_string(),
            article_type: ArticleTypeToSell::Packaging,
            unit: Unit::Piece,
        }),
    ]);
    let mut channels = Vec::new();
    for (name, change) in [
        (
            "Salon de thé",
            ChannelChange {
                default_vat_rate: Some(Some(Ratio::of(10, 1))),
                ..ChannelChange::default()
            },
        ),
        (
            "Marché",
            ChannelChange {
                default_vat_rate: Some(Some(Ratio::of(11, 2))),
                flat_amount_per_piece: Some(Some(Amount::of_cents(15))),
                target_margin_rate: Some(Some(Ratio::of(35, 1))),
                ..ChannelChange::default()
            },
        ),
    ] {
        let ports = ChannelWithIdsPorts {
            writes: &unit,
            ids: &ids,
        };
        let request = CreateChannelRequest {
            name: name.to_string(),
            actor: Actor::Person,
        };
        let created = create_channel(ports, request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the channel {name}: {}", refusal.message));
        let request = ChangeChannelRequest {
            id: created.id(),
            change,
            actor: Actor::Person,
        };
        change_channel(ChannelPorts { writes: &unit }, request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the settings of {name}: {}", refusal.message));
        channels.push(created.id());
    }
    let (tea_room, market) = (channels[0], channels[1]);
    let the_tart = Product::Recipe(tart.into());
    for (channel_id, product, cents) in [
        (tea_room, the_tart, 690),
        (market, the_tart, 720),
        (market, Product::Article(lemonade.into()), 300),
    ] {
        let ports = SellProductPorts {
            writes: &unit,
            products: &products,
            ids: &ids,
        };
        let request = SellProductRequest {
            channel_id,
            product,
            price: Amount::of_cents(cents),
            actor: Actor::Person,
        };
        sell_product(ports, request)
            .await
            .expect("the unit")
            .unwrap_or_else(|refusal| panic!("the sale: {}", refusal.message));
    }
    let request = SetProductVatRateRequest {
        channel_id: market,
        product: the_tart,
        vat_rate: Ratio::of(10, 1),
        actor: Actor::Person,
    };
    set_product_vat_rate(SalePorts { writes: &unit }, request)
        .await
        .expect("the unit")
        .unwrap_or_else(|refusal| panic!("the rate: {}", refusal.message));
    let ports = AddPackagingPorts {
        writes: &unit,
        articles: &products,
        ids: &ids,
    };
    let request = AddPackagingRequest {
        channel_id: market,
        product: the_tart,
        article_id: a_box.into(),
        quantity_per_piece: Ratio::of(1, 1),
        actor: Actor::Person,
    };
    add_packaging(ports, request)
        .await
        .expect("the unit")
        .unwrap_or_else(|refusal| panic!("the packaging: {}", refusal.message));
}

/// The channels and the sales `database` holds, read back outside any unit.
pub async fn channels_and_sales_of(database: &Database) -> ChannelsAndSales {
    let reading = SqliteReadUnit::new(database.pool().clone());
    let channels = reading.list_channels().await.expect("the channels");
    let mut sales = Vec::new();
    for channel in &channels {
        let mut on_it = reading
            .sales_on_channel(channel.id())
            .await
            .expect("the sales");
        on_it.sort_by_key(|sale| Uuid::from(sale.id()));
        sales.extend(on_it);
    }
    ChannelsAndSales { channels, sales }
}

/// The time of the cases of the venue: 1 December 2026 at 10:00 in Paris, one hour ahead of UTC,
/// the day the mockup of Établissement reads its settings on.
pub const FIRST_OF_DECEMBER: &str = "2026-12-01T09:00:00Z";

/// The steps of the recipes in memory beside the venue alone: no recipe, so no step to link to an
/// appliance created or renamed.
pub struct NoStepInMemory;

impl StepsNamingAnAppliance<InMemoryVenueSettings> for NoStepInMemory {
    type Error = InMemoryFailure;

    async fn link_steps_named_as(
        &self,
        _: &mut InMemoryVenueSettings,
        _: &mut Entries,
        _: &Appliance,
    ) -> Result<(), InMemoryFailure> {
        Ok(())
    }
}

/// Recipes and Purchasing in memory beside the venue, as the sales ask them: no step to link to an
/// appliance, and the products to sell a test gives.
pub struct ProductsInMemory(pub InMemoryProductsToSell);

impl StepsNamingAnAppliance<InMemoryVenueSettings> for ProductsInMemory {
    type Error = InMemoryFailure;

    async fn link_steps_named_as(
        &self,
        _: &mut InMemoryVenueSettings,
        _: &mut Entries,
        _: &Appliance,
    ) -> Result<(), InMemoryFailure> {
        Ok(())
    }
}

impl ProductsToSell<InMemoryVenueSettings> for ProductsInMemory {
    type Error = InMemoryFailure;

    async fn find_product_to_sell(
        &self,
        stores: &mut InMemoryVenueSettings,
        product: Product,
    ) -> Result<Option<ProductToSell>, InMemoryFailure> {
        self.0.find_product_to_sell(stores, product).await
    }
}

/// The venue and its settings in memory: their stores behind one write unit, the venue made in
/// Paris without a name, its entries at the time given under identifiers of their own, the objects
/// under `ExampleIds`, every write by the person at the station.
pub struct VenueInMemory {
    pub unit: InMemoryWriteUnit<InMemoryVenueSettings>,
    ids: ExampleIds,
    pub station_time: FixedStationTime,
    actor: Actor,
}

impl VenueInMemory {
    /// The venue at `now`, in Paris, one hour ahead of UTC in winter.
    pub fn at(now: &str) -> Self {
        let stores = InMemoryVenueSettings {
            venue: InMemoryVenue::holding(a_venue().build()),
            ..InMemoryVenueSettings::default()
        };
        Self::holding(stores, now)
    }

    /// The venue and its settings as `stores` hold them, at `now`.
    pub fn holding(stores: InMemoryVenueSettings, now: &str) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(now))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ids: ExampleIds::default(),
            station_time: FixedStationTime::at(time(now), 1),
            actor: Actor::Person,
        }
    }

    pub fn ports(
        &self,
    ) -> VenueSettingsPorts<'_, InMemoryWriteUnit<InMemoryVenueSettings>, NoStepInMemory> {
        self.ports_with(&NoStepInMemory)
    }

    /// The ports, Recipes and Purchasing as they are asked inside the unit those given: the steps
    /// of the recipes that name an appliance, the products to sell.
    pub fn ports_with<'a, L>(
        &'a self,
        contexts: &'a L,
    ) -> VenueSettingsPorts<'a, InMemoryWriteUnit<InMemoryVenueSettings>, L> {
        VenueSettingsPorts {
            unit: &self.unit,
            contexts,
            ids: &self.ids,
            station_time: &self.station_time,
            actor: &self.actor,
        }
    }

    /// The entries of the change journal, in the order of their recording.
    pub fn entries(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }
}

/// The venue and its settings on the SQLite of a temporary folder, composed as the application
/// composes them (the person at the station their actor), the venue made at the opening in Paris,
/// at the time given, one hour ahead of UTC.
pub struct VenueOnSqlite {
    pub venue: VenueSettings,
    pub database: Database,
    _folder: TempDir,
}

impl VenueOnSqlite {
    pub async fn at(now: &str) -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let zone = the_systems_zone();
        venue_made_when_none(&database, station, MADE_AT_THE_OPENING, venue_making(&zone))
            .await
            .expect("the venue");
        let venue = VenueSettings::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(FixedClock::at(time(now))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(now), 1)),
        );
        Self {
            venue,
            database,
            _folder: folder,
        }
    }

    /// The example data set loaded through the use cases of the three contexts, then the venue
    /// made at the opening, the venue and its settings composed on it as the person at the
    /// station writes them, at the time given.
    pub async fn of_the_example_data(now: &str) -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        load_example_data(&database, station, &example_data())
            .await
            .expect("the set loaded");
        let zone = the_systems_zone();
        venue_made_when_none(&database, station, MADE_AT_THE_OPENING, venue_making(&zone))
            .await
            .expect("the venue");
        let venue = VenueSettings::of_the_person_at_the_station(
            &database,
            station,
            Arc::new(FixedClock::at(time(now))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(now), 1)),
        );
        Self {
            venue,
            database,
            _folder: folder,
        }
    }

    pub async fn ports(&self) -> VenueSettingsPorts<'_, SqliteWriteUnit, RecipesAndPurchasing> {
        self.venue.ports().await
    }

    /// The latest entries of the change journal, the latest last.
    pub async fn latest_entries(&self, count: usize) -> Vec<RecordedEntry> {
        let asked = EntriesAsked {
            count,
            before: None,
            actor: None,
        };
        let reads = SqliteReadUnit::new(self.database.pool().clone());
        let mut latest = reads.latest_entries(asked).await.expect("the entries");
        latest.reverse();
        latest
    }

    /// An article written on the database by the person at the station through the operation of
    /// Purchasing, from what creates it: its identifier.
    pub async fn an_article(&self, creation: Value) -> Uuid {
        let station = self
            .database
            .kept_station()
            .await
            .expect("the station")
            .expect("a station made");
        let purchasing = Purchasing::of_the_person_at_the_station(
            &self.database,
            station,
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            Arc::new(FixedStationTime::at(time(NOW), 1)),
        );
        let created = create_article_inner(&purchasing.ports().await, arguments(creation)).await;
        id_of(&created.unwrap_or_else(|e| panic!("the article: {e:?}")).id)
    }

    /// A recipe written on the database by the person at the station through the operation of
    /// Recipes, from what creates it: its identifier.
    pub async fn a_recipe(&self, creation: Value) -> Uuid {
        let station = self
            .database
            .kept_station()
            .await
            .expect("the station")
            .expect("a station made");
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let recipes = Recipes::of_the_person_at_the_station(
            &self.database,
            station,
            clock,
            Arc::new(UuidV7Generator),
        );
        let created = create_recipe_inner(&recipes.ports(), arguments(creation)).await;
        id_of(&created.unwrap_or_else(|e| panic!("the recipe: {e:?}")).id)
    }

    /// How many entries the change journal holds.
    pub async fn entries(&self) -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM change_entry")
            .fetch_one(self.database.pool())
            .await
            .expect("the entries")
    }
}

/// The settings of the venue of the mockup of Établissement, typed as a person types them through
/// the operations: a target hourly rate of 18,00 € from 1 September 2026 then 20,00 € from 1
/// November, 30 hours a week over 46 weeks from 1 September, and seven fixed charges of 1 035 € a
/// month on 1 December, the bank's 90 € until 31 October and 100 € from 1 November. Gives the
/// charges as the last write answers them.
pub async fn the_settings_of_the_mockup<U, L, E>(
    ports: &VenueSettingsPorts<'_, U, L>,
) -> ShownFixedCharges
where
    U: VenueSettingsUnit<E>,
    E: std::fmt::Display,
{
    let rate = |date: &str, amount: &str| json!({ "date": date, "amount": amount });
    for (date, amount) in [("1er sept. 2026", "18,00"), ("1er nov. 2026", "20,00 €")] {
        set_target_hourly_rate_inner(ports, arguments(rate(date, amount)))
            .await
            .unwrap_or_else(|e| panic!("{e:?}"));
    }
    let hours = json!({ "date": "2026-09-01", "hoursPerWeek": "30", "weeksPerYear": "46" });
    set_production_hours_inner(ports, arguments(hours))
        .await
        .unwrap_or_else(|e| panic!("{e:?}"));
    let mut charges = None;
    for (name, amount, period) in [
        ("Loyer du laboratoire", "680,00", "month"),
        ("Assurance", "576,00", "year"),
        ("Expert-comptable", "1 140,00", "year"),
        ("\u{C9}lectricit\u{E9}", "55,00", "month"),
        ("Eau", "22,00", "month"),
        ("Abonnements", "35,00", "month"),
        ("Banque et terminal", "90,00", "month"),
    ] {
        let creation =
            json!({ "name": name, "amount": amount, "period": period, "date": "1er sept. 2026" });
        charges = Some(
            create_fixed_charge_inner(ports, arguments(creation))
                .await
                .unwrap_or_else(|e| panic!("{e:?}")),
        );
    }
    let bank = charges
        .expect("the charges")
        .charges
        .into_iter()
        .find(|charge| charge.name == "Banque et terminal")
        .expect("the bank");
    let raised = json!({ "amount": "100,00", "period": "month", "date": "1er nov. 2026" });
    add_fixed_charge_amount_inner(ports, id_of(&bank.id), arguments(raised))
        .await
        .unwrap_or_else(|e| panic!("{e:?}"))
}

// What French writes between the groups of digits, and before the symbol of the euro.
pub const NARROW: &str = "\u{202F}";
pub const EURO: &str = "\u{A0}\u{20AC}";

/// An answer as JSON without the identifiers its objects were given, which differ from a station
/// to another: what the screen shows.
pub fn without_ids(mut value: Value) -> Value {
    match &mut value {
        Value::Object(fields) => {
            fields.remove("id");
            for field in fields.values_mut() {
                *field = without_ids(field.take());
            }
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                *item = without_ids(item.take());
            }
        }
        _ => {}
    }
    value
}

/// The hourly cost of the workshop of the mockup on 1 December 2026: `9,00 €`, from 1 035 € of
/// fixed charges a month and 115 hours of production.
pub fn the_workshop_hourly_cost_of_the_mockup() -> Value {
    json!({
        "day": "2026-12-01",
        "dayShown": "1er d\u{E9}c. 2026",
        "perHour": format!("9,00{EURO}"),
        "fixedChargesPerMonth": format!("1{NARROW}035{EURO}"),
        "productionHoursPerMonth": "115 h",
        "explanation": format!("1{NARROW}035{EURO} de charges fixes par mois \u{F7} 115 h de production"),
        "missing": null,
    })
}

/// The work of the venue of the mockup on 1 December 2026, as Établissement shows it, without
/// the identifiers.
pub fn the_work_settings_of_the_mockup() -> Value {
    json!({
        "day": "2026-12-01",
        "dayShown": "1er d\u{E9}c. 2026",
        "targetHourlyRate": {
            "amount": format!("20,00{EURO}"),
            "missing": null,
            "values": [
                {
                    "date": "2026-11-01",
                    "amount": format!("20,00{EURO}"),
                    "value": "20,00",
                    "label": format!("20,00{EURO} de l'heure"),
                    "held": "depuis le 1er nov. 2026",
                    "standing": "current",
                },
                {
                    "date": "2026-09-01",
                    "amount": format!("18,00{EURO}"),
                    "value": "18,00",
                    "label": format!("18,00{EURO} de l'heure"),
                    "held": "du 1er sept. au 31 oct.",
                    "standing": "past",
                },
            ],
        },
        "productionHours": {
            "perMonth": "115 h",
            "explanation": "30 h par semaine \u{D7} 46 semaines travaill\u{E9}es \u{F7} 12 mois. \
                Les semaines de fermeture ne produisent rien, mais le loyer court quand m\u{EA}me : \
                elles comptent dans le co\u{FB}t de l'atelier.",
            "missing": null,
            "values": [{
                "date": "2026-09-01",
                "hoursPerWeek": "30",
                "weeksPerYear": "46",
                "label": "30 h par semaine, 46 semaines par an",
                "held": "depuis le 1er sept. 2026",
                "standing": "current",
            }],
        },
        "workshopHourlyCost": the_workshop_hourly_cost_of_the_mockup(),
    })
}

/// Each fixed charge of the mockup on 1 December 2026 as its line shows it: its name, what its
/// line says beneath it and its amount per month, in the order of their names.
pub fn the_charge_lines_of_the_mockup() -> Vec<(String, String, String)> {
    let line = |name: &str, said: String, per_month: &str| {
        (name.to_string(), said, format!("{per_month}{EURO}"))
    };
    vec![
        line(
            "Abonnements",
            "depuis le 1er sept. 2026".to_string(),
            "35,00",
        ),
        line("Assurance", format!("576,00{EURO} par an"), "48,00"),
        line(
            "Banque et terminal",
            format!("depuis le 1er nov., 90{EURO} avant"),
            "100,00",
        ),
        line("Eau", "depuis le 1er sept. 2026".to_string(), "22,00"),
        line(
            "\u{C9}lectricit\u{E9}",
            "depuis le 1er sept. 2026".to_string(),
            "55,00",
        ),
        line(
            "Expert-comptable",
            format!("1{NARROW}140,00{EURO} par an"),
            "95,00",
        ),
        line(
            "Loyer du laboratoire",
            "depuis le 1er sept. 2026".to_string(),
            "680,00",
        ),
    ]
}

/// The lines of the charges an answer shows: each one's name, what its line says and its amount
/// per month.
pub fn charge_lines(charges: &ShownFixedCharges) -> Vec<(String, String, String)> {
    charges
        .charges
        .iter()
        .map(|charge| {
            (
                charge.name.clone(),
                charge.said.clone(),
                charge.per_month.clone(),
            )
        })
        .collect()
}

/// Recipes and the venue with its appliances on the SQLite of a temporary folder, composed as the
/// application composes them (CPT-11.9), every write by the person at the station.
pub struct RecipesAndVenueOnSqlite {
    pub on: VenueOnSqlite,
    pub recipes: Recipes,
}

impl RecipesAndVenueOnSqlite {
    pub async fn at(now: &str) -> Self {
        let on = VenueOnSqlite::at(now).await;
        let station = on
            .database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let recipes = Recipes::of_the_person_at_the_station(
            &on.database,
            station,
            Arc::new(FixedClock::at(time(now))),
            Arc::new(UuidV7Generator),
        );
        Self { on, recipes }
    }

    pub async fn venue(&self) -> VenueSettingsPorts<'_, SqliteWriteUnit, RecipesAndPurchasing> {
        self.on.ports().await
    }

    /// A recipe yielding a kilogram: its identifier.
    pub async fn recipe(&self, name: &str) -> Uuid {
        let creation = json!({ "name": name, "yield": { "value": "1", "unit": "kilogram" } });
        let created = create_recipe_inner(&self.recipes.ports(), arguments(creation))
            .await
            .unwrap_or_else(|e| panic!("the recipe: {e:?}"));
        id_of(&created.id)
    }

    /// A step of the recipe written as the JSON a tool sends: the step answered.
    pub async fn step(&self, recipe: Uuid, step: Value) -> Value {
        let added = add_step_inner(&self.recipes.ports(), recipe, arguments(step)).await;
        json_of(added.unwrap_or_else(|e| panic!("the step: {e:?}")))
    }

    /// An appliance created from what was typed: its identifier.
    pub async fn appliance(&self, name: &str, power: &str, utilisation: &str) -> Uuid {
        let creation = json!({ "name": name, "power": power, "utilisation": utilisation });
        let created = create_appliance_inner(&self.venue().await, arguments(creation))
            .await
            .unwrap_or_else(|e| panic!("the appliance: {e:?}"));
        id_of(&created.id)
    }

    /// The recipe as `read_recipe_inner` answers it, as JSON.
    pub async fn read(&self, recipe: Uuid) -> Value {
        let read = read_recipe_inner(&self.recipes.ports(), recipe).await;
        json_of(read.unwrap_or_else(|e| panic!("the recipe: {e:?}")))
    }

    /// The latest entries of the change journal, the latest last.
    pub async fn latest_entries(&self, count: usize) -> Vec<RecordedEntry> {
        let asked = EntriesAsked {
            count,
            before: None,
            actor: None,
        };
        let reads = SqliteReadUnit::new(self.on.database.pool().clone());
        let mut latest = reads.latest_entries(asked).await.expect("the entries");
        latest.reverse();
        latest
    }
}

/// What each entry of the change journal keeps of its write, in the order of its recording: its
/// identifier, the identifier of its write and of the write it undoes, as SQLite keeps them.
pub type WriteOfAnEntry = (String, Option<String>, Option<String>);

/// The writes of the entries of a database, in the order of their recording.
pub async fn writes_of_the_entries(database: &Database) -> Vec<WriteOfAnEntry> {
    sqlx::query_as(
        "SELECT id, write_id, undoes_write_id FROM change_entry ORDER BY recording_number",
    )
    .fetch_all(database.pool())
    .await
    .expect("the writes of the entries")
}

/// The entries written before writes were kept that `entries_before_and_after_writes_were_kept`
/// writes, one unit.
pub const OLDER_ENTRIES: [&str; 2] = [
    "00000000-0000-4000-8000-0000000016a1",
    "00000000-0000-4000-8000-0000000016a2",
];

/// Entries before and after writes were kept (CPT-16.6), on the station of a database: two entries
/// of one unit written before, as their rows hold no write, then a write of the person, then a
/// write that undoes the first unit. Answers the writes of the entries.
pub async fn entries_before_and_after_writes_were_kept(database: &Database) -> Vec<WriteOfAnEntry> {
    let station = database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    for id in OLDER_ENTRIES {
        sqlx::query(
            "INSERT INTO change_entry (id, happened_at, station_id, actor_kind, actor_name, \
             object_kind, object_id, action, fields) VALUES (?, '2026-03-01T08:30:00.000000000Z', \
             ?, 'person', NULL, 'recipe', 'recette-exemple', 'deleted', \
             '[{\"name\":\"name\",\"before\":\"Cake exemple\"}]')",
        )
        .bind(id)
        .bind(station.uuid().hyphenated().to_string())
        .execute(database.pool())
        .await
        .expect("an entry written before writes were kept");
    }
    let unit = SqliteWriteUnit::new(
        database.pool().clone(),
        ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            station,
        ),
    );
    let older = WriteId::new(Uuid::parse_str(OLDER_ENTRIES[0]).expect("an id"));
    for undoing in [None, Some(older)] {
        unit.run(&Actor::Person, async |_, entries: &mut Entries| {
            if let Some(undone) = undoing {
                entries.undoing(undone);
            }
            entries.record(ObjectChange {
                object_kind: "recipe".to_string(),
                object_id: "recette-exemple".to_string(),
                action: ChangeAction::Created,
                fields: vec![FieldChange::created("name", json!("Cake exemple"))],
            });
            Ok(Outcome::Commit(()))
        })
        .await
        .expect("a write");
    }
    writes_of_the_entries(database).await
}

/// The requests of a station: one waiting, one accepted and one refused, each kept by a unit of its
/// own with the entry of its asking, as `ask_request` keeps it, the decided ones kept as decided.
/// Gives them as they were kept.
pub async fn the_requests_of_a_station(database: &Database) -> Vec<Request> {
    let station = database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    let unit = SqliteWriteUnit::new(
        database.pool().clone(),
        ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            station,
        ),
    );
    let requests = [
        a_request().with_id(a_request_id(1)).build(),
        a_request()
            .with_id(a_request_id(2))
            .in_state(RequestState::Accepted {
                at: time("2026-12-04T15:52:07.123456789Z"),
                write: a_write_id(7),
            })
            .build(),
        a_request()
            .with_id(a_request_id(3))
            .in_state(RequestState::Refused {
                at: time("2026-12-04T15:53:00Z"),
            })
            .build(),
    ];
    for request in &requests {
        unit.run(
            &Actor::Person,
            async |stores: &mut SqliteStores, entries: &mut Entries| {
                entries.record(request.asked());
                stores.add_request(request).await?;
                Ok(Outcome::Commit(()))
            },
        )
        .await
        .expect("a request kept");
    }
    requests.to_vec()
}

/// The requests a database holds: those waiting, in their order, and each of `the_requests_of_a_station`
/// read by its identifier.
pub async fn requests_of(database: &Database) -> (Vec<Request>, Vec<Option<Request>>) {
    let unit = SqliteWriteUnit::new(
        database.pool().clone(),
        ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(UuidV7Generator),
            example_station(),
        ),
    );
    let waiting = unit.waiting_requests().await.expect("the requests waiting");
    let mut each = Vec::new();
    for number in 1..=3 {
        let found = unit.find_request(a_request_id(number)).await;
        each.push(found.expect("a request"));
    }
    (waiting, each)
}
