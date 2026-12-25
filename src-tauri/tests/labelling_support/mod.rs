//! The stations a recipe's allergens, values and label are read on (CPT-26.19): the example data
//! in memory, as the tests of `comptoir-labelling` hold it, and the example data on SQLite, loaded
//! through the use cases of the contexts, at noon on 30 November 2026 at the venue, the day the
//! set types its allergens and values and changes its components. What each command answers is
//! read as JSON. Every recipe, article and figure is an example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the set")]
#[path = "../../crates/labelling/tests/the_set/mod.rs"]
pub mod the_set;

use std::convert::Infallible;
use std::sync::Arc;

use comptoir_example_data::example_data;
use comptoir_journal::testing::FixedClock;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::TimeZone;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_labelling::LabellingPorts;
use comptoir_lib::adapters::UuidV7Generator;
use comptoir_lib::commands::{
    Printing, allergen_poster_inner, printed_sheet_inner, product_labels_inner,
    read_recipe_allergens_inner, read_recipe_label_inner, read_recipe_values_inner,
    read_shown_recipe_sheet_inner, window_labels_inner,
};
use comptoir_lib::contract::{
    ErrorDto, PrintColour, ProductLabelsOfARecipe, ProductLabelsOfARecipeShown,
    WindowLabelsOfARecipe,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::labelling::LabellingOnSqlite;
use comptoir_lib::printing::WrittenDocument;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{MADE_AT_THE_OPENING, VenueMakingPorts, venue_made_when_none};
use comptoir_profitability::testing::a_venue;
use comptoir_profitability::{Venue, VenueReading};
use comptoir_sqlite::Database;
use serde::Serialize;
use serde_json::Value;
use tempfile::TempDir;
use uuid::Uuid;

/// Noon on 30 November 2026 at the example venue, one hour ahead of UTC: the day of the set.
pub const THE_DAY_OF_THE_SET: &str = "2026-11-30T11:00:00Z";

/// What French writes between the groups of three digits.
pub const GROUPS: &str = "\u{202F}";

/// The name of the example venue.
pub const VENUE: &str = "Pâtisserie exemple";

/// The station at the time of these tests.
pub fn at_the_station() -> FixedStationTime {
    FixedStationTime::at(time(THE_DAY_OF_THE_SET), 1)
}

/// An answer as JSON, its value or its error.
pub fn as_json<T: Serialize>(answer: Result<T, ErrorDto>) -> Result<Value, Value> {
    match answer {
        Ok(value) => Ok(serde_json::to_value(value).expect("an answer serialises")),
        Err(error) => Err(serde_json::to_value(error).expect("an error serialises")),
    }
}

/// The example venue in memory, named, read without failing as the set in memory is.
pub struct TheVenue(Venue);

impl TheVenue {
    pub fn named(name: &str) -> Self {
        Self(a_venue().named(name).build())
    }
}

impl VenueReading for TheVenue {
    type Error = Infallible;

    async fn find_venue(&self) -> Result<Option<Venue>, Infallible> {
        Ok(Some(self.0.clone()))
    }
}

/// The identifier of a recipe of the set by its name.
pub fn recipe_of_the_set(name: &str) -> Uuid {
    (example_data().recipes.iter())
        .find(|recipe| recipe.name == name)
        .unwrap_or_else(|| panic!("the set has no recipe {name}"))
        .id
}

/// The identifier of an article of the set by its name.
pub fn article_of_the_set(name: &str) -> Uuid {
    (example_data().articles.iter())
        .find(|article| article.name == name)
        .unwrap_or_else(|| panic!("the set has no article {name}"))
        .id
}

/// The example data on the SQLite of a temporary folder, loaded through the use cases, read by
/// the person at the station at the time of these tests.
pub struct ExampleOnSqlite {
    pub database: Database,
    pub purchasing: Purchasing,
    pub recipes: Recipes,
    pub station_time: FixedStationTime,
    _folder: TempDir,
}

impl ExampleOnSqlite {
    pub async fn loaded() -> Self {
        Self::loaded_with(&example_data()).await
    }

    /// The set given, the example data with recipes of a test added, loaded as `loaded` loads it.
    pub async fn loaded_with(set: &comptoir_example_data::ExampleData) -> Self {
        let folder = TempDir::with_prefix("comptoir-test-").expect("a temporary folder");
        let database = Database::open(folder.path()).await.expect("the database");
        let station = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        // The venue the core makes at the opening, which the set names.
        let zone = TimeZone::parse("Europe/Paris").expect("the tz database knows Europe/Paris");
        let making = VenueMakingPorts {
            clock: Arc::new(FixedClock::at(time(THE_DAY_OF_THE_SET))),
            ids: Arc::new(UuidV7Generator),
            time_zone: &zone,
        };
        venue_made_when_none(&database, station, MADE_AT_THE_OPENING, making)
            .await
            .expect("the venue");
        load_example_data(&database, station, set)
            .await
            .expect("the set loaded");
        let clock = Arc::new(FixedClock::at(time(THE_DAY_OF_THE_SET)));
        let purchasing = Purchasing::of_the_person_at_the_station(
            &database,
            station,
            clock.clone(),
            Arc::new(UuidV7Generator),
            Arc::new(at_the_station()),
        );
        let recipes = Recipes::of_the_person_at_the_station(
            &database,
            station,
            clock,
            Arc::new(UuidV7Generator),
        );
        Self {
            database,
            purchasing,
            recipes,
            station_time: at_the_station(),
            _folder: folder,
        }
    }

    /// The technical sheet of the recipe, as JSON.
    pub async fn sheet(&self, recipe: Uuid) -> Value {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let read = read_shown_recipe_sheet_inner(
            &self.recipes.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.unit,
            purchasing.unit,
            &self.station_time,
            Printing::Available,
            recipe,
        )
        .await;
        as_json(read).unwrap_or_else(|e| panic!("the sheet: {e}"))
    }

    /// The detail of the recipe's allergens, as JSON.
    pub async fn allergens(&self, recipe: Uuid) -> Result<Value, Value> {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        as_json(read_recipe_allergens_inner(ports, recipe).await)
    }

    /// The detail of the recipe's values, as JSON.
    pub async fn values(&self, recipe: Uuid) -> Result<Value, Value> {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        as_json(read_recipe_values_inner(ports, recipe).await)
    }

    /// The tab Étiquette of the recipe, as JSON.
    pub async fn label(&self, recipe: Uuid) -> Result<Value, Value> {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        let read =
            read_recipe_label_inner(ports, purchasing.unit, &self.station_time, recipe).await;
        as_json(read)
    }

    /// The poster of the allergens of the recipe, in colour or in black and white, and what the
    /// sheet says before printing it.
    pub async fn poster(
        &self,
        recipe: Uuid,
        colour: PrintColour,
    ) -> Result<(WrittenDocument, Option<String>), Value> {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let labelling = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        allergen_poster_inner(
            &self.recipes.ports(),
            labelling,
            purchasing.unit,
            &self.station_time,
            recipe,
            colour,
        )
        .await
        .map_err(|error| serde_json::to_value(error).expect("an error serialises"))
    }

    /// The window labels of the recipes given, each with its number of labels, and what the
    /// sheet says before printing them.
    pub async fn window_labels(
        &self,
        recipes: &[WindowLabelsOfARecipe],
    ) -> Result<(WrittenDocument, Option<String>), Value> {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let labelling = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        window_labels_inner(
            &self.recipes.ports(),
            labelling,
            &self.station_time,
            recipes,
        )
        .await
        .map_err(|error| serde_json::to_value(error).expect("an error serialises"))
    }

    /// The technical sheet of the recipe on paper (CPT-26.13), in colour or in black and white,
    /// its count of pages and what the sheet "Imprimer" says before printing it.
    pub async fn printed_sheet(
        &self,
        recipe: Uuid,
        colour: PrintColour,
    ) -> Result<(WrittenDocument, usize, Option<String>), Value> {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let labelling = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        printed_sheet_inner(
            &self.recipes.ports(),
            labelling,
            purchasing.unit,
            purchasing.unit,
            purchasing.unit,
            &self.station_time,
            recipe,
            colour,
        )
        .await
        .map_err(|error| serde_json::to_value(error).expect("an error serialises"))
    }

    /// The product labels of the recipes given, made on the day typed, today without one, each
    /// recipe as its row shows it and what the sheet says before printing them.
    pub async fn product_labels(
        &self,
        recipes: &[ProductLabelsOfARecipe],
        made: Option<&str>,
    ) -> Result<
        (
            WrittenDocument,
            Vec<ProductLabelsOfARecipeShown>,
            Vec<String>,
        ),
        Value,
    > {
        let purchasing = self.purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &self.database, &self.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let labelling = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        product_labels_inner(
            labelling,
            purchasing.unit,
            &self.station_time,
            recipes,
            made,
        )
        .await
        .map_err(|error| serde_json::to_value(error).expect("an error serialises"))
    }
}
