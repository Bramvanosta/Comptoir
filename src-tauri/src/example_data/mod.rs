//! The loading of the example data (feature `example-data`, binary `load-example-data`): the set of
//! `comptoir-example-data` written into the database of a data folder through the use cases of
//! Purchasing, Recipes and Profitability, as a person would enter it: the name of the venue the
//! core made, the settings of the venue and its appliances first, so that the steps naming an
//! appliance are linked to it as they are added, then the articles, the prices no invoice gives,
//! the invoices recorded in their order (CPT-29.12), each dropped, read as its file prints it, its
//! lines linked by a person and recorded, so that a price an invoice gives has it as its source,
//! then the recipes, then the channels and what they sell, then the forecast (`forecast.rs`).
//! Each object is under the set's identifier, every entry of the change journal naming the system
//! `example-data`. Two options leave the forecast out and make the venue not subject to VAT
//! (`LoadOptions`, CPT-27.20). The set's today is the day of the load: the
//! clock starts at noon of that day at the station and today at the station answers it, so the
//! price that waits, dated the day after, is accepted whatever the day the load runs.
//!
//! It loads into a database that holds no data, the row of `station` being none; on a database
//! that holds the set already, every object of the set and no other, it writes nothing; it refuses
//! any other, saying why, before writing anything. What the database of a folder holds is read
//! before the database is opened for writing as the application opens it, which migrates it and
//! makes its venue: a database it refuses, at any schema, is left as it was, and the application's
//! own folder of data is refused whatever it holds. Each object is written in a unit of its own: a
//! load stopped half way leaves part of the set, which a later load refuses as other data.
//!
//! The decision and the writes are not one transaction: run it on a folder no application, MCP
//! server or other loader has open.
//!
//! Never shipped: the binary is outside `src/bin/` and the feature is never turned on by the
//! release, the example data being a test crate (tests/dependency_rules.rs).

mod forecast;

use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use comptoir_example_data::{
    ExampleAllergens, ExampleArticle, ExampleChannel, ExampleChargePeriod, ExampleComponent,
    ExampleData, ExampleFixedCharge, ExampleInvoice, ExampleInvoiceLineLink, ExampleOffer,
    ExampleProduct, ExampleProposal, ExampleRecipe, ExampleSale, invoice_files,
};
use comptoir_journal::{Actor, StationId, WriteFailure};
use comptoir_kernel::{
    Amount, Clock, IdGenerator, Refusal, shown_amount_value, shown_quantity_value,
};
use comptoir_profitability::{
    AddFixedChargeAmountRequest, ApplianceWithIdsPorts, ChangeChannelRequest, ChangeVenueOutcome,
    ChangeVenuePorts, ChangeVenueRequest, ChannelChange, ChannelPorts, ChannelWithIdsPorts,
    ChargePeriod, CreateApplianceRequest, CreateChannelRequest, CreateFixedChargeRequest,
    FixedChargeWithIdsPorts, PackagingToAdd, Product, SellProductPorts,
    SellProductWithItsPackagingRequest, SetKwhPriceRequest, SetProductionHoursRequest,
    SetTargetHourlyRateRequest, TypedFixedChargeAmount, VenueChange, WorkSettingWithIdsPorts,
    add_fixed_charge_amount, change_channel, change_the_venue, create_appliance, create_channel,
    create_fixed_charge, sell_product_with_its_packaging, set_kwh_price, set_production_hours,
    set_target_hourly_rate,
};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, AddOfferPorts, AddOfferRequest, AddPurchasePricePorts,
    AddPurchasePriceRequest, ArticleChange, ArticleType, ChangeArticlePorts, ChangeArticleRequest,
    ChoosePreferredOfferPorts, ChoosePreferredOfferRequest, CreateArticlePorts,
    CreateArticleRequest, CreateSupplierPorts, CreateSupplierRequest, InvoiceAsRead,
    InvoiceLineAsRead, InvoiceLineProposalAsRead, KeepInvoiceReadingPorts,
    KeepInvoiceReadingRequest, LeaveInvoiceLineRequest, LineLinkedTo, LinkInvoiceLinePorts,
    LinkInvoiceLineRequest, NutritionChange, OfferDetails, RecordInvoicePorts,
    RecordInvoiceRequest, add_invoice_to_read, add_offer, add_purchase_price, change_article,
    choose_preferred_offer, create_article, create_supplier, keep_invoice_reading,
    leave_invoice_line, link_invoice_line, record_invoice,
};
use comptoir_recipes::{
    AddComponentPorts, AddComponentRequest, AddNestedRecipePorts, AddNestedRecipeRequest,
    AddStepPorts, AddStepRequest, ChangeComponentPorts, ChangeComponentRequest, ChangeRecipePorts,
    ChangeRecipeRequest, ComponentChange, CreateCategoryPorts, CreateCategoryRequest,
    CreateRecipePorts, CreateRecipeRequest, RecipeChange, StepContent, YieldDescription,
    add_component, add_nested_recipe, add_step, change_component, change_recipe, create_category,
    create_recipe,
};
use comptoir_sqlite::{Database, HeldAt, HeldData, HeldRow, MIGRATIONS, Schema};
use uuid::Uuid;

use crate::adapters::{ShellTime, SystemClock, UuidV7Generator, system_time_zone};
use crate::forecast::ForecastOfTheStation;
use crate::purchasing::{Purchasing, SqliteFailure};
use crate::recipes::Recipes;
use crate::startup::{OpenedData, opened_with_its_station};
use crate::venue::{VatOfTheVenue, VenueSettings};

/// The name of the system that writes the example data, which every entry of its load names.
pub use crate::journal::EXAMPLE_DATA_LOADER as LOADER;

/// What a load writes of the set (CPT-27.20): its forecast or not, and its venue as the set gives
/// it, subject to VAT, or made not subject to VAT through the venue's own use case, as the figures
/// of the forecast's reference cases read it (decisions.md, "The choices of the tickets of M4").
/// `load-example-data` takes them as `--without-forecast` and `--without-vat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadOptions {
    pub forecast: bool,
    pub subject_to_vat: bool,
}

impl Default for LoadOptions {
    /// The whole set, its venue as the set gives it.
    fn default() -> Self {
        Self {
            forecast: true,
            subject_to_vat: true,
        }
    }
}

/// What a load did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loaded {
    /// The database held no data: the set is written into it.
    Written,
    /// The database held the set already: nothing is written.
    AlreadyThere,
}

/// Why a load wrote nothing more, or stopped.
#[derive(Debug)]
pub enum LoadFailure {
    /// The folder is the application's own folder of data: nothing was read or written.
    OwnFolder(PathBuf),
    /// The database holds data at another schema than this loader's: nothing was written, nothing
    /// migrated.
    OtherSchema { found: i64, known: i64 },
    /// The database holds data other than the set: nothing was written.
    OtherData(String),
    /// A rule of the domain refused an object of the set: the objects written before it are kept.
    Refused { object: String, message: String },
    /// The database failed, or the set's today has no noon at the station.
    Failed(String),
}

impl fmt::Display for LoadFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnFolder(folder) => write!(
                f,
                "{} is the application's own folder of data, which the example data never goes into",
                folder.display()
            ),
            Self::OtherSchema { found, known } => write!(
                f,
                "the database holds data at schema {found}, where this loader knows schema {known}: \
                 nothing was written or migrated"
            ),
            Self::OtherData(why) => write!(
                f,
                "the database holds data other than the example data, {why}: nothing was written"
            ),
            Self::Refused { object, message } => {
                write!(f, "{object} of the example data was refused: {message}")
            }
            Self::Failed(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for LoadFailure {}

/// Loads `set` into the database of `folder`, created when missing and opened as the application
/// opens it, its venue made by the core in the zone of the system on the set's today, unless
/// `folder` is `own`, the application's own folder of data in a release. What its database holds
/// is read first, without migrating it: one that holds the set is left as it is, one that holds
/// other data, or data at another schema, is refused and left as it was.
pub async fn load_example_data_into(
    folder: &Path,
    own: &Path,
    set: &ExampleData,
    options: LoadOptions,
) -> Result<Loaded, LoadFailure> {
    if is_the_same_folder(folder, own) {
        return Err(LoadFailure::OwnFolder(folder.to_path_buf()));
    }
    let held = Database::held_in(folder, &MIGRATIONS)
        .await
        .map_err(|e| LoadFailure::Failed(format!("the database could not be read: {e}")))?;
    if let Some(HeldAt { schema, data }) = held
        && !data.is_empty()
    {
        if let Schema::Older { found, known } | Schema::Newer { found, known } = schema {
            return Err(LoadFailure::OtherSchema { found, known });
        }
        return match other_data_in(&data, set, options) {
            None => Ok(Loaded::AlreadyThere),
            Some(why) => Err(LoadFailure::OtherData(why)),
        };
    }
    std::fs::create_dir_all(folder)
        .map_err(|e| LoadFailure::Failed(format!("the folder could not be created: {e}")))?;
    let OpenedData { database, station } =
        opened_with_its_station(folder, &system_time_zone(), Some(set.today))
            .await
            .map_err(LoadFailure::Failed)?;
    let loaded = load_example_data_with(&database, station, set, options).await;
    database.close().await;
    loaded
}

/// Whether two folders are one: the same once resolved, when they exist, whatever the case of their
/// letters, as the file system of a Mac compares names.
fn is_the_same_folder(folder: &Path, own: &Path) -> bool {
    let resolved = |path: &Path| {
        path.canonicalize()
            .unwrap_or_else(|_| path.to_path_buf())
            .to_string_lossy()
            .to_lowercase()
    };
    resolved(folder) == resolved(own)
}

/// Loads the whole `set` into `database`, of `station`, its venue as the set gives it
/// (`load_example_data_with`).
pub async fn load_example_data(
    database: &Database,
    station: StationId,
    set: &ExampleData,
) -> Result<Loaded, LoadFailure> {
    load_example_data_with(database, station, set, LoadOptions::default()).await
}

/// Loads `set` into `database`, of `station`, as `options` ask, unless it holds what they load
/// already; refuses a database holding other data before writing anything. The venue the core made
/// is named as the set names it; a database without a venue keeps none.
pub async fn load_example_data_with(
    database: &Database,
    station: StationId,
    set: &ExampleData,
    options: LoadOptions,
) -> Result<Loaded, LoadFailure> {
    let held = database
        .held_data()
        .await
        .map_err(|e| LoadFailure::Failed(format!("the database could not be read: {e}")))?;
    if !held.is_empty() {
        return match other_data_in(&held, set, options) {
            None => Ok(Loaded::AlreadyThere),
            Some(why) => Err(LoadFailure::OtherData(why)),
        };
    }
    let loader = Loader::on(database, station, set).await?;
    loader.load(set, options).await?;
    Ok(Loaded::Written)
}

/// Every identifier of the whole set, each object's, its forecast's among them.
pub fn identifiers_of(set: &ExampleData) -> BTreeSet<String> {
    identifiers_loaded(set, LoadOptions::default())
}

/// Every identifier a load of `set` as `options` ask writes, each object's.
pub fn identifiers_loaded(set: &ExampleData, options: LoadOptions) -> BTreeSet<String> {
    let suppliers = set.suppliers.iter().map(|supplier| supplier.id);
    let articles = set.articles.iter().map(|article| article.id);
    let offers = set.offers.iter().map(|offer| offer.id);
    let prices = set.purchase_prices.iter().map(|price| price.id);
    let categories = set.categories.iter().map(|category| category.id);
    let recipes = set.recipes.iter().flat_map(|recipe| {
        let components = recipe.components.iter().map(ExampleComponent::id);
        let steps = recipe.steps.iter().map(|step| step.id);
        std::iter::once(recipe.id).chain(components).chain(steps)
    });
    let charges = set.fixed_charges.iter().flat_map(|charge| {
        std::iter::once(charge.id).chain(charge.amounts.iter().map(|amount| amount.id))
    });
    let rates = set.target_hourly_rates.iter().map(|rate| rate.id);
    let hours = set.production_hours.iter().map(|hours| hours.id);
    let appliances = set.appliances.iter().map(|appliance| appliance.id);
    let kwh_prices = set.kwh_prices.iter().map(|price| price.id);
    let channels = set.channels.iter().map(|channel| channel.id);
    let sales = set.sales.iter().flat_map(|sale| {
        std::iter::once(sale.id).chain(sale.packaging.iter().map(|packaging| packaging.id))
    });
    let invoices = set.invoices.iter().flat_map(|invoice| {
        std::iter::once(invoice.id).chain(invoice.lines.iter().map(|line| line.id))
    });
    let labels = set.labels_confirmed().into_iter().map(|label| label.id);
    let forecast = if options.forecast {
        forecast::identifiers_of_the_forecast(&set.forecast)
    } else {
        Vec::new()
    };
    suppliers
        .chain(articles)
        .chain(offers)
        .chain(prices)
        .chain(categories)
        .chain(recipes)
        .chain(charges)
        .chain(rates)
        .chain(hours)
        .chain(appliances)
        .chain(kwh_prices)
        .chain(channels)
        .chain(sales)
        .chain(invoices)
        .chain(labels)
        .chain(forecast)
        .map(|id| id.to_string())
        .collect()
}

/// Why a database that holds data does not hold the set as `options` load it, or `None` when it
/// holds every object of it and no other, whatever its change journal holds.
fn other_data_in(held: &HeldData, set: &ExampleData, options: LoadOptions) -> Option<String> {
    let of_the_set = identifiers_loaded(set, options);
    let not_of_the_set: Vec<_> = held
        .rows
        .iter()
        .filter(|row| !of_the_set.contains(&row.id))
        .collect();
    if let Some(first) = not_of_the_set.first() {
        return Some(format!(
            "{} object(s) that are not of the set, the first {}",
            not_of_the_set.len(),
            said(first)
        ));
    }
    let kept: BTreeSet<&str> = held.rows.iter().map(|row| row.id.as_str()).collect();
    let missing: Vec<&String> = of_the_set
        .iter()
        .filter(|id| !kept.contains(id.as_str()))
        .collect();
    if let Some(first) = missing.first() {
        if held.rows.is_empty() {
            return Some(format!(
                "{} entries of the change journal and no object",
                held.entries
            ));
        }
        return Some(format!(
            "part of the set alone, {} object(s) of it missing, the first {first}; a load stopped \
             half way leaves it: delete the folder and load again",
            missing.len()
        ));
    }
    None
}

/// A row held, named by the word of the glossary for what its table keeps, and its identifier.
fn said(row: &HeldRow) -> String {
    let word = match row.table.as_str() {
        "supplier" => "the supplier",
        "article" | "article_allergen" | "article_allergen_kind" | "article_values" => {
            "the article"
        }
        "offer" => "the offer",
        "purchase_price" => "the purchase price",
        "category" => "the category",
        "recipe" => "the recipe",
        "recipe_component" => "the component",
        "recipe_step" => "the step",
        "fixed_charge" => "the fixed charge",
        "fixed_charge_amount" => "the amount of a fixed charge",
        "target_hourly_rate" => "the target hourly rate",
        "production_hours" => "the production hours",
        "appliance" => "the appliance",
        "kwh_price" => "the price of the kWh",
        "channel" => "the channel",
        "sale" => "the sale",
        "sale_packaging" => "the packaging",
        "invoice" => "the invoice",
        "invoice_file" => "the file of the invoice",
        "invoice_line" => "the line of an invoice",
        "invoice_label" => "the label confirmed",
        "forecast" | "forecast_month" => "the forecast",
        "forecast_sale" | "forecast_sale_month" => "the sale of the forecast",
        "forecast_basket_line" => "the line of a basket",
        "forecast_market_pieces" => "the pieces of a market",
        "forecast_charge" | "forecast_charge_sale" => "the charge of the forecast",
        "forecast_charge_change" => "the dated change of a charge",
        "forecast_staff_member" | "forecast_staff_month" => "the staff member",
        "forecast_investment" => "the investment",
        "forecast_financing" => "the loan or the aid",
        "forecast_scenario" => "the scenario",
        "forecast_scenario_change" | "forecast_scenario_change_month" => "the change of a scenario",
        other => return format!("a row of the table {other}, {}", row.id),
    };
    format!("{word} {}", row.id)
}

/// The identifiers a use case draws: those of the objects of the set it writes, given in the order
/// it draws them before it is called. A use case draws its identifiers before it judges what it
/// writes: one for most, a charge then its first amount, a sale then each of its packaging.
#[derive(Default)]
struct TheSetsIdentifier {
    next: Mutex<VecDeque<Uuid>>,
}

impl TheSetsIdentifier {
    fn give(&self, ids: &[Uuid]) {
        *self.next.lock().unwrap_or_else(PoisonError::into_inner) = ids.iter().copied().collect();
    }

    /// Whether every identifier given was drawn, taking back those that were not.
    fn drawn(&self) -> bool {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        let all = next.is_empty();
        next.clear();
        all
    }
}

impl IdGenerator for TheSetsIdentifier {
    fn new_id(&self) -> Uuid {
        self.next
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
            .expect(
                "a use case draws the identifiers of the objects of the set it writes, no other",
            )
    }
}

/// Purchasing, Recipes and the venue's settings composed on the database as the application
/// composes them, their actor the system `example-data`, their clock and today at the venue those
/// of the set's today. The entries of the journal take identifiers of their own; the objects, the
/// set's.
struct Loader {
    purchasing: Purchasing,
    recipes: Recipes,
    venue: VenueSettings,
    forecast: ForecastOfTheStation,
    ids: TheSetsIdentifier,
    /// The clock of the set's today, at which each invoice's file comes.
    clock: Arc<dyn Clock>,
}

type Written<T, O> = Result<Result<T, Refusal<O>>, WriteFailure<SqliteFailure>>;

impl Loader {
    async fn on(
        database: &Database,
        station: StationId,
        set: &ExampleData,
    ) -> Result<Self, LoadFailure> {
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(set.today), SystemClock, database)
            .await
            .map_err(|e| LoadFailure::Failed(e.to_string()))?;
        let actor = Actor::System {
            name: LOADER.to_string(),
        };
        let purchasing = Purchasing::on(
            database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
            actor.clone(),
        );
        let venue = VenueSettings::on(
            database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            Arc::clone(&station_time),
            actor.clone(),
        );
        let forecast = ForecastOfTheStation::on(
            database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            station_time,
            actor.clone(),
        );
        let recipes = Recipes::on(
            database,
            station,
            Arc::clone(&clock),
            Arc::new(UuidV7Generator),
            actor,
        );
        Ok(Self {
            purchasing,
            recipes,
            venue,
            forecast,
            ids: TheSetsIdentifier::default(),
            clock,
        })
    }

    async fn load(&self, set: &ExampleData, options: LoadOptions) -> Result<(), LoadFailure> {
        self.load_the_settings_of_the_venue(set).await?;
        for supplier in &set.suppliers {
            let request = CreateSupplierRequest {
                name: supplier.name.to_string(),
                note: supplier.note.map(str::to_string),
                actor: self.actor(),
            };
            let unit = self.purchasing.ports().await.unit;
            let ports = CreateSupplierPorts {
                suppliers: unit,
                writes: unit,
                ids: &self.ids,
            };
            self.with_id(supplier.id, "the supplier", create_supplier(ports, request))
                .await?;
        }
        for article in &set.articles {
            self.create_article(article).await?;
        }
        for offer in &set.offers {
            self.add_offer(offer).await?;
        }
        for offer in set.offers.iter().filter(|offer| offer.is_preferred) {
            let request = ChoosePreferredOfferRequest {
                article_id: offer.article_id.into(),
                offer_id: offer.id.into(),
                actor: self.actor(),
            };
            let ports = ChoosePreferredOfferPorts {
                writes: self.purchasing.ports().await.unit,
            };
            let chosen = choose_preferred_offer(ports, request).await;
            written(offer.id, "the preferred offer", chosen)?;
        }
        for article in &set.articles {
            self.type_the_facts(article).await?;
        }
        let given: BTreeSet<Uuid> = set
            .invoices
            .iter()
            .flat_map(ExampleInvoice::prices_given)
            .collect();
        for price in set
            .purchase_prices
            .iter()
            .filter(|price| !given.contains(&price.id))
        {
            let request = AddPurchasePriceRequest {
                offer_id: price.offer_id.into(),
                date: price.date,
                amount: price.amount.clone(),
                actor: self.actor(),
            };
            let ports = self.purchasing.ports().await;
            let ports = AddPurchasePricePorts {
                writes: ports.unit,
                ids: &self.ids,
                station_time: ports.station_time,
            };
            self.with_id(
                price.id,
                "the purchase price",
                add_purchase_price(ports, request),
            )
            .await?;
        }
        for invoice in &set.invoices {
            self.record_invoice(set, invoice).await?;
        }
        for category in &set.categories {
            let request = CreateCategoryRequest {
                name: category.name.to_string(),
                colour: category.colour.key().to_string(),
                icon: category.icon.key().to_string(),
                actor: self.actor(),
            };
            let unit = self.recipes.ports().unit;
            let ports = CreateCategoryPorts {
                categories: unit,
                writes: unit,
                ids: &self.ids,
            };
            self.with_id(category.id, "the category", create_category(ports, request))
                .await?;
        }
        for recipe in &set.recipes {
            self.create_recipe(recipe).await?;
        }
        for channel in &set.channels {
            self.create_channel(channel).await?;
        }
        for sale in &set.sales {
            self.sell(sale).await?;
        }
        if options.forecast {
            self.load_the_forecast(set).await?;
        }
        if !options.subject_to_vat {
            self.make_the_venue_not_subject_to_vat().await?;
        }
        Ok(())
    }

    /// The name of the venue, then the target hourly rates, the production hours, the fixed
    /// charges, the appliances and the price of the kWh, each dated value from its day.
    async fn load_the_settings_of_the_venue(&self, set: &ExampleData) -> Result<(), LoadFailure> {
        self.name_the_venue(set).await?;
        let ports = self.venue.ports().await;
        let with_ids = || WorkSettingWithIdsPorts {
            writes: ports.unit,
            ids: &self.ids,
        };
        for rate in &set.target_hourly_rates {
            let request = SetTargetHourlyRateRequest {
                date: rate.date,
                amount: rate.amount.clone(),
                actor: self.actor(),
            };
            let set_rate = set_target_hourly_rate(with_ids(), request);
            self.with_id(rate.id, "the target hourly rate", set_rate)
                .await?;
        }
        for hours in &set.production_hours {
            let request = SetProductionHoursRequest {
                date: hours.date,
                hours_per_week: hours.hours_per_week.clone(),
                weeks_per_year: hours.weeks_per_year,
                actor: self.actor(),
            };
            let set_hours = set_production_hours(with_ids(), request);
            self.with_id(hours.id, "the production hours", set_hours)
                .await?;
        }
        for charge in &set.fixed_charges {
            self.create_fixed_charge(charge).await?;
        }
        for appliance in &set.appliances {
            let request = CreateApplianceRequest {
                name: appliance.name.to_string(),
                power: appliance.power.clone(),
                utilisation: Some(appliance.utilisation.clone()),
                actor: self.actor(),
            };
            let create = ApplianceWithIdsPorts {
                writes: ports.unit,
                ids: &self.ids,
            };
            let created = create_appliance(create, request);
            self.with_id(appliance.id, "the appliance", created).await?;
        }
        for price in &set.kwh_prices {
            let request = SetKwhPriceRequest {
                date: price.date,
                amount: price.amount.clone(),
                actor: self.actor(),
            };
            let set_price = set_kwh_price(with_ids(), request);
            self.with_id(price.id, "the price of the kWh", set_price)
                .await?;
        }
        Ok(())
    }

    /// The charge with its first amount, then each of its other amounts.
    async fn create_fixed_charge(&self, charge: &ExampleFixedCharge) -> Result<(), LoadFailure> {
        let ports = self.venue.ports().await;
        let with_ids = || FixedChargeWithIdsPorts {
            writes: ports.unit,
            ids: &self.ids,
        };
        let typed = |at: usize| {
            let amount = &charge.amounts[at];
            TypedFixedChargeAmount {
                date: amount.date,
                amount: amount.amount.clone(),
                period: match amount.period {
                    ExampleChargePeriod::Month => ChargePeriod::Month,
                    ExampleChargePeriod::Year => ChargePeriod::Year,
                },
            }
        };
        let request = CreateFixedChargeRequest {
            name: charge.name.to_string(),
            first_amount: typed(0),
            actor: self.actor(),
        };
        let created = create_fixed_charge(with_ids(), request);
        let ids = [charge.id, charge.amounts[0].id];
        drawing(&self.ids, &ids, "the fixed charge", created).await?;
        for (at, amount) in charge.amounts.iter().enumerate().skip(1) {
            let request = AddFixedChargeAmountRequest {
                charge_id: charge.id.into(),
                amount: typed(at),
                actor: self.actor(),
            };
            let added = add_fixed_charge_amount(with_ids(), request);
            self.with_id(amount.id, "the amount of a fixed charge", added)
                .await?;
        }
        Ok(())
    }

    /// The channel by its name, then its settings.
    async fn create_channel(&self, channel: &ExampleChannel) -> Result<(), LoadFailure> {
        let ports = self.venue.ports().await;
        let request = CreateChannelRequest {
            name: channel.name.to_string(),
            actor: self.actor(),
        };
        let create = ChannelWithIdsPorts {
            writes: ports.unit,
            ids: &self.ids,
        };
        self.with_id(channel.id, "the channel", create_channel(create, request))
            .await?;
        let request = ChangeChannelRequest {
            id: channel.id.into(),
            change: ChannelChange {
                name: None,
                default_vat_rate: Some(channel.default_vat_rate.clone()),
                flat_amount_per_piece: Some(channel.flat_amount_per_piece.clone()),
                target_margin_rate: Some(channel.target_margin_rate.clone()),
            },
            actor: self.actor(),
        };
        let changed = change_channel(ChannelPorts { writes: ports.unit }, request).await;
        written(channel.id, "the settings of the channel", changed)
    }

    /// The product sold on its channel at its price, at its own VAT rate or else the channel's,
    /// with its packaging in its order.
    async fn sell(&self, sale: &ExampleSale) -> Result<(), LoadFailure> {
        let ports = self.venue.ports().await;
        let request = SellProductWithItsPackagingRequest {
            channel_id: sale.channel_id.into(),
            product: match sale.product {
                ExampleProduct::Recipe(id) => Product::Recipe(id.into()),
                ExampleProduct::Article(id) => Product::Article(id.into()),
            },
            price: sale.price.clone(),
            vat_rate: sale.vat_rate.clone(),
            packaging: sale
                .packaging
                .iter()
                .map(|packaging| PackagingToAdd {
                    article_id: packaging.article_id.into(),
                    quantity_per_piece: packaging.quantity_per_piece.clone(),
                })
                .collect(),
            actor: self.actor(),
        };
        let sell = SellProductPorts {
            writes: ports.unit,
            products: ports.contexts,
            ids: &self.ids,
        };
        let ids: Vec<Uuid> = std::iter::once(sale.id)
            .chain(sale.packaging.iter().map(|packaging| packaging.id))
            .collect();
        let sold = sell_product_with_its_packaging(sell, request);
        drawing(&self.ids, &ids, "the sale", sold).await
    }

    fn actor(&self) -> Actor {
        Actor::System {
            name: LOADER.to_string(),
        }
    }

    /// Names the venue the core made as the set names it, with its logo and its colour, through
    /// the change a person makes of it, its zone left as the core made it (decision of
    /// 2026-12-18); a database without a venue keeps none.
    async fn name_the_venue(&self, set: &ExampleData) -> Result<(), LoadFailure> {
        self.change_the_venue(
            "the name of the venue",
            VenueChange {
                name: Some(set.venue.name.to_string()),
                logo: Some(Some(set.venue.logo.to_string())),
                colour: Some(Some(set.venue.colour.to_string())),
                ..VenueChange::default()
            },
        )
        .await
    }

    /// Makes the venue not subject to VAT once the set is written, through the change a person
    /// makes of it: the prices the invoices gave stay those of a venue subject to VAT, excluding
    /// tax, as the reference cases of the forecast read them (CPT-27.19); a database without a
    /// venue keeps none.
    async fn make_the_venue_not_subject_to_vat(&self) -> Result<(), LoadFailure> {
        self.change_the_venue(
            "the VAT of the venue",
            VenueChange {
                subject_to_vat: Some(false),
                ..VenueChange::default()
            },
        )
        .await
    }

    /// The change of the venue the core made; none for a database without a venue.
    async fn change_the_venue(&self, object: &str, change: VenueChange) -> Result<(), LoadFailure> {
        let request = ChangeVenueRequest {
            change,
            actor: self.actor(),
        };
        let ports = self.venue.ports().await;
        let named = change_the_venue(ChangeVenuePorts { writes: ports.unit }, request).await;
        match named {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(refusal)) if refusal.outcome == ChangeVenueOutcome::NoVenue => Ok(()),
            Ok(Err(refusal)) => Err(LoadFailure::Refused {
                object: object.to_string(),
                message: refusal.message,
            }),
            Err(failure) => Err(LoadFailure::Failed(format!("{object}: {failure}"))),
        }
    }

    async fn create_article(&self, article: &ExampleArticle) -> Result<(), LoadFailure> {
        let article_type = ArticleType::ALL
            .into_iter()
            .find(|of_purchasing| of_purchasing.word() == article.r#type.key())
            .ok_or_else(|| LoadFailure::Refused {
                object: format!("the article {}", article.id),
                message: format!("Purchasing has no type `{}`", article.r#type.key()),
            })?;
        let request = CreateArticleRequest {
            name: article.name.to_string(),
            article_type,
            unit: article.unit,
            piece_weight: article.piece_weight.clone(),
            litre_weight: None,
            // The icon its name suggests, or its type's.
            icon: None,
            actor: self.actor(),
        };
        let unit = self.purchasing.ports().await.unit;
        let ports = CreateArticlePorts {
            articles: unit,
            writes: unit,
            ids: &self.ids,
        };
        self.with_id(article.id, "the article", create_article(ports, request))
            .await
    }

    /// Gives the article its allergens, its traces, its values and its name on the label, those of
    /// them the set types, as a person does from its sheet "Modifier" once its offers are chosen:
    /// a change that draws no identifier, whose values take the set's today and the preferred
    /// offer of the article (CPT-26.16).
    async fn type_the_facts(&self, article: &ExampleArticle) -> Result<(), LoadFailure> {
        if article.allergens.is_none()
            && article.nutrition.is_none()
            && article.label_name.is_none()
        {
            return Ok(());
        }
        let allergens = article.allergens.as_ref();
        let nutrition = article.nutrition.as_ref();
        let keys = |key_of: fn(&ExampleAllergens) -> Vec<&'static str>| {
            allergens.map(|a| key_of(a).into_iter().map(str::to_string).collect())
        };
        let change = ArticleChange {
            allergens: keys(|a| a.contained.iter().map(|x| x.key()).collect()),
            cereals: keys(|a| a.cereals.iter().map(|x| x.key()).collect()),
            nut_kinds: keys(|a| a.nuts.iter().map(|x| x.key()).collect()),
            traces: keys(|a| a.traces.iter().map(|x| x.key()).collect()),
            nutrition: nutrition.map(|n| NutritionChange {
                energy: Some(n.energy.clone()),
                fat: Some(n.fat.clone()),
                saturates: Some(n.saturates.clone()),
                carbohydrate: Some(n.carbohydrate.clone()),
                sugars: Some(n.sugars.clone()),
                protein: Some(n.protein.clone()),
                salt: Some(n.salt.clone()),
            }),
            values_source: nutrition.map(|n| n.source.key().to_string()),
            label_name: article.label_name.map(str::to_string),
            ..ArticleChange::default()
        };
        let request = ChangeArticleRequest {
            id: article.id.into(),
            change,
            actor: self.actor(),
        };
        let ports = self.purchasing.ports().await;
        let ports = ChangeArticlePorts {
            articles: ports.unit,
            writes: ports.unit,
            uses: ports.uses,
            sales: ports.sales,
            station_time: ports.station_time,
        };
        written(
            article.id,
            "the facts of the article for its label",
            change_article(ports, request).await,
        )
    }

    async fn add_offer(&self, offer: &ExampleOffer) -> Result<(), LoadFailure> {
        let request = AddOfferRequest {
            article_id: offer.article_id.into(),
            supplier_id: offer.supplier_id.into(),
            pack_size: offer.pack_size.clone(),
            pack_name: Some(offer.pack_name.to_string()),
            actor: self.actor(),
            details: OfferDetails::default(),
            variant_id: None,
        };
        let ports = AddOfferPorts {
            writes: self.purchasing.ports().await.unit,
            ids: &self.ids,
        };
        self.with_id(offer.id, "the offer", add_offer(ports, request))
            .await
    }

    /// The recipe, created in its category, then its components and its steps in their order, then
    /// what a piece weighs after baking and its mark without nutrition values, as a person types
    /// them once it is made.
    async fn create_recipe(&self, recipe: &ExampleRecipe) -> Result<(), LoadFailure> {
        let ports = self.recipes.ports();
        let request = CreateRecipeRequest {
            name: recipe.name.to_string(),
            r#yield: YieldDescription {
                quantity: recipe.r#yield.quantity.clone(),
                noun: recipe.r#yield.noun.map(str::to_string),
            },
            category_id: Some(recipe.category_id.into()),
            icon: recipe.icon.map(str::to_string),
            actor: self.actor(),
        };
        let create = CreateRecipePorts {
            recipes: ports.unit,
            writes: ports.unit,
            ids: &self.ids,
        };
        self.with_id(recipe.id, "the recipe", create_recipe(create, request))
            .await?;
        for component in &recipe.components {
            match component {
                ExampleComponent::Ingredient(ingredient) => {
                    let request = AddComponentRequest {
                        recipe_id: recipe.id.into(),
                        article_id: ingredient.article_id.into(),
                        quantity: ingredient.quantity.clone(),
                        note: ingredient.note.map(str::to_string),
                        loss: ingredient.loss.clone(),
                        offer_id: None,
                        variant_id: None,
                        actor: self.actor(),
                    };
                    let add = AddComponentPorts {
                        writes: ports.unit,
                        ingredients: ports.ingredients,
                        ids: &self.ids,
                    };
                    self.with_id(ingredient.id, "the component", add_component(add, request))
                        .await?;
                    if ingredient.on_demand {
                        self.set_on_demand(recipe.id, ingredient.id).await?;
                    }
                }
                ExampleComponent::Recipe(nested) => {
                    let request = AddNestedRecipeRequest {
                        recipe_id: recipe.id.into(),
                        nested_recipe_id: nested.nested_recipe_id.into(),
                        quantity: nested.quantity.clone(),
                        note: None,
                        actor: self.actor(),
                    };
                    let add = AddNestedRecipePorts {
                        writes: ports.unit,
                        ids: &self.ids,
                    };
                    let added = add_nested_recipe(add, request);
                    self.with_id(nested.id, "the component", added).await?;
                }
            }
        }
        for step in &recipe.steps {
            let request = AddStepRequest {
                recipe_id: recipe.id.into(),
                content: StepContent {
                    text: step.text.to_string(),
                    working_time: step.working_time,
                    appliance: step.appliance.map(str::to_string),
                    appliance_id: None,
                    appliance_time: step.appliance_time,
                    resting_time: step.resting_time,
                },
                actor: self.actor(),
            };
            let add = AddStepPorts {
                writes: ports.unit,
                ids: &self.ids,
                appliances: &ports.appliances,
            };
            self.with_id(step.id, "the step", add_step(add, request))
                .await?;
        }
        self.weigh_and_mark(recipe).await
    }

    /// Gives the recipe what a piece weighs after baking and marks it without nutrition values,
    /// those of the two it has, as a person does from its yield: a change that draws no identifier.
    async fn weigh_and_mark(&self, recipe: &ExampleRecipe) -> Result<(), LoadFailure> {
        if recipe.piece_weight_after_baking.is_none() && !recipe.without_nutrition_values {
            return Ok(());
        }
        let ports = self.recipes.ports();
        let request = ChangeRecipeRequest {
            id: recipe.id.into(),
            change: RecipeChange {
                piece_weight_after_baking: recipe.piece_weight_after_baking.clone().map(Some),
                without_nutrition_values: recipe.without_nutrition_values.then_some(true),
                ..RecipeChange::default()
            },
            actor: self.actor(),
        };
        let change = ChangeRecipePorts {
            recipes: ports.unit,
            writes: ports.unit,
            sales: ports.sales,
        };
        written(
            recipe.id,
            "the weight after baking of the recipe",
            change_recipe(change, request).await,
        )
    }

    /// Sets the component on demand, out of the cost, as a person does from its row: a change
    /// that draws no identifier.
    async fn set_on_demand(&self, recipe_id: Uuid, component_id: Uuid) -> Result<(), LoadFailure> {
        let ports = self.recipes.ports();
        let request = ChangeComponentRequest {
            recipe_id: recipe_id.into(),
            component_id: component_id.into(),
            change: ComponentChange {
                on_demand: Some(true),
                ..ComponentChange::default()
            },
            actor: self.actor(),
        };
        let change = ChangeComponentPorts {
            writes: ports.unit,
            ingredients: ports.ingredients,
        };
        written(
            component_id,
            "the component on demand",
            change_component(change, request).await,
        )
    }

    /// The invoice dropped with its file, read as its file prints it, the identifiers of its
    /// lines the set's, each of its lines linked by a person to its offer or left, then recorded:
    /// the prices it gives drawn under the set's identifiers, in the order of its lines, then the
    /// labels it confirms first, under the identifiers of the lines that confirm them.
    async fn record_invoice(
        &self,
        set: &ExampleData,
        invoice: &ExampleInvoice,
    ) -> Result<(), LoadFailure> {
        let ports = self.purchasing.ports().await;
        let file = invoice_files()
            .into_iter()
            .find(|file| file.name == invoice.file_name)
            .ok_or_else(|| LoadFailure::Refused {
                object: format!("the invoice {}", invoice.id),
                message: format!("the set has no file {}", invoice.file_name),
            })?;
        let request = AddInvoiceRequest {
            file_name: file.name.to_string(),
            bytes: file.bytes,
            actor: self.actor(),
        };
        let add = AddInvoicePorts {
            writes: ports.unit,
            ids: &self.ids,
            clock: self.clock.as_ref(),
        };
        self.with_id(invoice.id, "the invoice", add_invoice_to_read(add, request))
            .await?;
        let request = KeepInvoiceReadingRequest {
            invoice_id: invoice.id.into(),
            answer: Ok(as_printed(set, invoice)?),
            reading: None,
            actor: self.actor(),
        };
        let keep = KeepInvoiceReadingPorts {
            writes: ports.unit,
            ids: &self.ids,
            station_time: ports.station_time,
        };
        let lines: Vec<Uuid> = invoice.lines.iter().map(|line| line.id).collect();
        let read = keep_invoice_reading(keep, request);
        drawing_for(
            &self.ids,
            invoice.id,
            &lines,
            "the reading of the invoice",
            read,
        )
        .await?;
        for line in &invoice.lines {
            let link = LinkInvoiceLinePorts { writes: ports.unit };
            let linked = match line.link {
                ExampleInvoiceLineLink::Gives { offer_id, .. }
                | ExampleInvoiceLineLink::Matches { offer_id, .. } => {
                    let request = LinkInvoiceLineRequest {
                        invoice_id: invoice.id.into(),
                        line_id: line.id.into(),
                        to: LineLinkedTo::Offer(offer_id.into()),
                        actor: self.actor(),
                    };
                    link_invoice_line(link, request).await
                }
                ExampleInvoiceLineLink::Left => {
                    let request = LeaveInvoiceLineRequest {
                        invoice_id: invoice.id.into(),
                        line_id: line.id.into(),
                        actor: self.actor(),
                    };
                    leave_invoice_line(link, request).await
                }
            };
            written(line.id, "the line of the invoice", linked)?;
        }
        let labels = set
            .labels_confirmed()
            .into_iter()
            .filter(|label| lines.contains(&label.line_id))
            .map(|label| label.id);
        let ids: Vec<Uuid> = invoice.prices_given().into_iter().chain(labels).collect();
        let request = RecordInvoiceRequest {
            invoice_id: invoice.id.into(),
            actor: self.actor(),
        };
        let record = RecordInvoicePorts {
            writes: ports.unit,
            venue: &VatOfTheVenue(ports.unit),
            ids: &self.ids,
            station_time: ports.station_time,
        };
        let recorded = record_invoice(record, request);
        drawing_for(
            &self.ids,
            invoice.id,
            &ids,
            "the recording of the invoice",
            recorded,
        )
        .await
    }

    /// Writes the object `id` of the set through `write`, a use case that draws `id` as the
    /// identifier of what it creates.
    async fn with_id<T, O>(
        &self,
        id: Uuid,
        object: &str,
        write: impl Future<Output = Written<T, O>>,
    ) -> Result<(), LoadFailure> {
        drawing(&self.ids, &[id], object, write).await
    }
}

/// The invoice to read of the set, EX-2041, as its reading answers it: each text as the set
/// writes it, which no loader records; a person or a journey drops its file (CPT-29.13).
pub fn the_invoice_to_read_as_read(set: &ExampleData) -> InvoiceAsRead {
    let answer = &set.invoice_to_read.as_read;
    InvoiceAsRead {
        is_an_invoice: answer.is_an_invoice,
        supplier_written: Some(answer.supplier_written.to_string()),
        supplier_proposed: answer.supplier_proposed.map(str::to_string),
        number: Some(answer.number.to_string()),
        date: Some(answer.date.to_string()),
        amount_excluding_vat: Some(answer.amount_excluding_vat.to_string()),
        vat: Some(answer.vat.to_string()),
        amount_including_vat: Some(answer.amount_including_vat.to_string()),
        lines: answer
            .lines
            .iter()
            .map(|line| InvoiceLineAsRead {
                label: line.label.to_string(),
                quantity: Some(line.quantity.to_string()),
                pack_name: line.pack_name.map(str::to_string),
                unit_price: Some(line.unit_price.to_string()),
                amount: Some(line.amount.to_string()),
                vat_rate: Some(line.vat_rate.to_string()),
                article_proposed: line.article_proposed.map(str::to_string),
                proposal: Some(proposal_as_read(&line.proposal)),
            })
            .collect(),
    }
}

/// What the reading of a line of the set proposes to create of it, each part none when empty.
pub fn proposal_as_read(proposal: &ExampleProposal) -> InvoiceLineProposalAsRead {
    let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
    InvoiceLineProposalAsRead {
        kind: given(proposal.kind),
        name: given(proposal.name),
        article_type: given(proposal.article_type),
        dosed_in: given(proposal.dosed_in),
        pack_count: given(proposal.pack_count),
        pack_size: given(proposal.pack_size),
        pack_unit: given(proposal.pack_unit),
        pack_name: given(proposal.pack_name),
        reference: given(proposal.reference),
        ..InvoiceLineProposalAsRead::default()
    }
}

/// The invoice as a reading answers what its file prints: the supplier as written and proposed by
/// its name in the set, the number, the day and each total and figure of its lines as printed,
/// without their unit; no article proposed, each line being linked by a person.
fn as_printed(set: &ExampleData, invoice: &ExampleInvoice) -> Result<InvoiceAsRead, LoadFailure> {
    let supplier = set
        .suppliers
        .iter()
        .find(|supplier| supplier.id == invoice.supplier_id)
        .ok_or_else(|| LoadFailure::Refused {
            object: format!("the invoice {}", invoice.id),
            message: "its supplier is none of the set".to_string(),
        })?;
    let vat = invoice
        .vat
        .iter()
        .fold(Amount::zero(), |sum, at_rate| sum.plus(&at_rate.amount));
    let date = &invoice.date;
    Ok(InvoiceAsRead {
        is_an_invoice: true,
        supplier_written: Some(supplier.name.to_uppercase()),
        supplier_proposed: Some(supplier.name.to_string()),
        number: Some(invoice.number.to_string()),
        date: Some(format!(
            "{:02}/{:02}/{}",
            date.day(),
            date.month(),
            date.year()
        )),
        amount_excluding_vat: Some(shown_amount_value(&invoice.amount_excluding_vat)),
        vat: Some(shown_amount_value(&vat)),
        amount_including_vat: Some(shown_amount_value(&invoice.amount_including_vat)),
        lines: invoice
            .lines
            .iter()
            .map(|line| InvoiceLineAsRead {
                label: line.label.to_string(),
                quantity: Some(line.quantity.to_string()),
                pack_name: line.pack_name.map(str::to_string),
                unit_price: Some(shown_amount_value(&line.unit_price)),
                amount: Some(shown_amount_value(&line.amount)),
                vat_rate: Some(shown_quantity_value(&line.vat_rate)),
                article_proposed: None,
                proposal: None,
            })
            .collect(),
    })
}

/// Writes the objects `ids` of the set through `write`, given `ids` to draw in their order, the
/// first the identifier of the object named: a write that does not draw them all fails the load,
/// since its objects would be kept under other identifiers or not at all.
async fn drawing<T, O>(
    given: &TheSetsIdentifier,
    ids: &[Uuid],
    object: &str,
    write: impl Future<Output = Written<T, O>>,
) -> Result<(), LoadFailure> {
    drawing_for(given, ids[0], ids, object, write).await
}

/// Writes the object `id` of the set through `write`, given `ids` to draw in their order, those of
/// what it writes: none, or others than `id`, for a write of an object that exists.
async fn drawing_for<T, O>(
    given: &TheSetsIdentifier,
    id: Uuid,
    ids: &[Uuid],
    object: &str,
    write: impl Future<Output = Written<T, O>>,
) -> Result<(), LoadFailure> {
    given.give(ids);
    let done = write.await;
    if !given.drawn() {
        return Err(LoadFailure::Failed(format!(
            "{object} {id} was written without drawing its identifiers"
        )));
    }
    written(id, object, done)
}

/// What a write of the object `id` of the set answered, its refusal or its failure said.
fn written<T, O>(id: Uuid, object: &str, done: Written<T, O>) -> Result<(), LoadFailure> {
    match done {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(refusal)) => Err(LoadFailure::Refused {
            object: format!("{object} {id}"),
            message: refusal.message,
        }),
        Err(failure) => Err(LoadFailure::Failed(format!("{object} {id}: {failure}"))),
    }
}

#[cfg(test)]
mod tests {
    use comptoir_kernel::Refusal;

    use super::*;

    const AN_EXAMPLE: Uuid = Uuid::from_u128(0x1000_0000_0000_4000_8000_0000_0000_0001);

    #[tokio::test]
    async fn a_write_that_draws_the_sets_identifier_is_written() {
        let ids = TheSetsIdentifier::default();
        let write = async {
            assert_eq!(ids.new_id(), AN_EXAMPLE);
            Ok::<Result<(), Refusal<()>>, _>(Ok(()))
        };

        let done = drawing(&ids, &[AN_EXAMPLE], "the supplier", write).await;

        assert!(done.is_ok(), "{done:?}");
    }

    #[tokio::test]
    async fn a_write_that_does_not_draw_the_sets_identifier_fails_the_load() {
        let ids = TheSetsIdentifier::default();
        let write = async { Ok::<Result<(), Refusal<()>>, _>(Ok(())) };

        let done = drawing(&ids, &[AN_EXAMPLE], "the supplier", write).await;

        let Err(LoadFailure::Failed(why)) = done else {
            panic!("not failed: {done:?}");
        };
        assert_eq!(
            why,
            format!("the supplier {AN_EXAMPLE} was written without drawing its identifiers")
        );
        assert!(
            ids.drawn(),
            "the identifier given is kept for the next write"
        );
    }

    #[tokio::test]
    async fn a_write_that_draws_part_of_the_sets_identifiers_fails_the_load() {
        let ids = TheSetsIdentifier::default();
        let another = Uuid::from_u128(0x1000_0000_0000_4000_8000_0000_0000_0002);
        let write = async {
            assert_eq!(ids.new_id(), AN_EXAMPLE);
            Ok::<Result<(), Refusal<()>>, _>(Ok(()))
        };

        let done = drawing(&ids, &[AN_EXAMPLE, another], "the sale", write).await;

        let Err(LoadFailure::Failed(why)) = done else {
            panic!("not failed: {done:?}");
        };
        assert_eq!(
            why,
            format!("the sale {AN_EXAMPLE} was written without drawing its identifiers")
        );
    }
}
