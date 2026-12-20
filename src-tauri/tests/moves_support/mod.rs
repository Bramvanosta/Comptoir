//! The move of an offer and the merge of two articles on SQLite (CPT-15.11), composed as the
//! application composes them: the example data set loaded through the use cases of the three
//! contexts (`load_example_data`), the venue made by the core, read on the set's today, Purchasing,
//! Recipes, the venue settings and the journal of the person at the station, labour included.
//! Examples of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{example_data, supplier_id};
use comptoir_journal::{Actor, WriteId};
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    ArticleMergeAsked, OfferMoveAsked, add_component_inner, add_offer_inner,
    change_article_dose_inner, create_article_inner, create_recipe_inner,
    list_offers_of_article_inner, list_shown_changes_inner, merge_articles_inner, move_offer_inner,
    preview_article_dose_inner, preview_article_merge_inner, preview_offer_move_inner,
};
use comptoir_lib::contract::{
    CountedParts, ErrorDto, OfferWithItsUnitPrice, ShownArticleDose, ShownArticleDosed,
    ShownArticleMerge, ShownOfferMove,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::journal::Journal;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::{Purchasing, WhatFollowsADoseInTheContexts};
use comptoir_lib::recipes::Recipes;
use comptoir_lib::undo::{UndoWriteOutcome, UndoWriteRequest, undo_write};
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::test_database::TestDatabase;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::{arguments, id_of, json_of};

/// The example data set on a database of the test helper, with the contexts and the journal
/// composed on it as the person at the station writes and reads them.
pub struct MovesOnSqlite {
    database: TestDatabase,
    pub purchasing: Purchasing,
    pub recipes: Recipes,
    venue: VenueSettings,
    journal: Journal,
}

impl MovesOnSqlite {
    pub async fn new() -> Self {
        let database = TestDatabase::new().await;
        let station = database
            .database()
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let set = example_data();
        load_example_data(database.database(), station, &set)
            .await
            .expect("the set loaded");
        let paris = TimeZone::parse("Europe/Paris").expect("an example zone");
        venue_made_when_none(
            database.database(),
            station,
            MADE_AT_THE_OPENING,
            VenueMakingPorts {
                clock: Arc::new(SystemClock),
                ids: Arc::new(UuidV7Generator),
                time_zone: &paris,
            },
        )
        .await
        .expect("the venue made");
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(set.today), SystemClock, database.database())
            .await
            .expect("a noon");
        let ids = || Arc::new(UuidV7Generator);
        let purchasing = Purchasing::of_the_person_at_the_station(
            database.database(),
            station,
            Arc::clone(&clock),
            ids(),
            Arc::clone(&station_time),
        );
        let recipes = Recipes::of_the_person_at_the_station(
            database.database(),
            station,
            Arc::clone(&clock),
            ids(),
        );
        let venue = VenueSettings::of_the_person_at_the_station(
            database.database(),
            station,
            clock,
            ids(),
            Arc::clone(&station_time),
        );
        let journal = Journal::on(database.database(), station, station_time);
        Self {
            database,
            purchasing,
            recipes,
            venue,
            journal,
        }
    }

    /// An article made for the test beside those of the set: an ingredient by default.
    pub async fn article(&self, creation: Value) -> Uuid {
        let ports = self.purchasing.ports().await;
        let created = create_article_inner(&ports, arguments(creation)).await;
        id_of(&created.expect("the article").id)
    }

    /// "Beurre doux", made beside "Beurre doux 82 %": an ingredient dosed in grams.
    pub async fn beurre_doux(&self) -> Uuid {
        self.article(json!({ "name": "Beurre doux", "type": "ingredient", "unit": "gram" }))
            .await
    }

    /// Laiterie exemple's motte of 5 kg added to the article, without a price.
    pub async fn motte_of(&self, article: Uuid) -> Uuid {
        let addition = json!({
            "supplierId": supplier_id::LAITERIE,
            "packSize": { "value": "5", "unit": "kilogram" },
            "packName": "motte",
        });
        let ports = self.purchasing.ports().await;
        let added = add_offer_inner(&ports, article, arguments(addition)).await;
        id_of(
            json_of(added.expect("the offer"))["id"]
                .as_str()
                .expect("an id"),
        )
    }

    /// A recipe made for the test, of 1 kg, holding 100 g of each article given.
    pub async fn recipe_holding(&self, name: &str, articles: &[Uuid]) -> Uuid {
        let creation = json!({ "name": name, "yield": { "value": "1", "unit": "kilogram" } });
        let created = create_recipe_inner(&self.recipes.ports(), arguments(creation)).await;
        let recipe = id_of(&created.expect("the recipe").id);
        for article in articles {
            let component = json!({
                "articleId": article,
                "quantity": { "value": "100", "unit": "gram" },
            });
            add_component_inner(&self.recipes.ports(), recipe, arguments(component))
                .await
                .expect("the component");
        }
        recipe
    }

    pub async fn moved(
        &self,
        offer_id: Uuid,
        article_id: Uuid,
    ) -> Result<OfferWithItsUnitPrice, ErrorDto> {
        self.moved_to(offer_id, article_id, None).await
    }

    /// The offer moved to the article, and to its variant when one is given.
    pub async fn moved_to(
        &self,
        offer_id: Uuid,
        article_id: Uuid,
        variant_id: Option<Uuid>,
    ) -> Result<OfferWithItsUnitPrice, ErrorDto> {
        let asked = OfferMoveAsked {
            offer_id,
            article_id,
            variant_id,
        };
        move_offer_inner(&self.purchasing.ports().await, asked).await
    }

    pub async fn move_previewed(
        &self,
        offer_id: Uuid,
        article_id: Uuid,
    ) -> Result<ShownOfferMove, ErrorDto> {
        self.move_previewed_to(offer_id, article_id, None).await
    }

    /// The move of the offer to the article, and to its variant when one is given, previewed.
    pub async fn move_previewed_to(
        &self,
        offer_id: Uuid,
        article_id: Uuid,
        variant_id: Option<Uuid>,
    ) -> Result<ShownOfferMove, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let asked = OfferMoveAsked {
            offer_id,
            article_id,
            variant_id,
        };
        preview_offer_move_inner(&ports, purchasing.uses_reading, asked, CountedParts::ALL).await
    }

    pub async fn merge_previewed(
        &self,
        kept_article_id: Uuid,
        merged_article_id: Uuid,
        preferred_offer_id: Option<Uuid>,
    ) -> Result<ShownArticleMerge, ErrorDto> {
        let asked = ArticleMergeAsked {
            kept_article_id,
            merged_article_id,
            preferred_offer_id,
        };
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        preview_article_merge_inner(&purchasing, &costs, asked, CountedParts::ALL).await
    }

    pub async fn merged(
        &self,
        kept_article_id: Uuid,
        merged_article_id: Uuid,
        preferred_offer_id: Option<Uuid>,
    ) -> Result<ShownArticleMerge, ErrorDto> {
        let asked = ArticleMergeAsked {
            kept_article_id,
            merged_article_id,
            preferred_offer_id,
        };
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        merge_articles_inner(&purchasing, &costs, asked, CountedParts::ALL).await
    }

    /// What dosing the article as typed would change (CPT-6), on every part.
    pub async fn dose_previewed(
        &self,
        article: Uuid,
        dose: Value,
    ) -> Result<ShownArticleDose, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        preview_article_dose_inner(
            &purchasing,
            &costs,
            article,
            arguments(dose),
            CountedParts::ALL,
        )
        .await
    }

    /// The article dosed as typed (CPT-6).
    pub async fn dosed(&self, article: Uuid, dose: Value) -> Result<ShownArticleDosed, ErrorDto> {
        let purchasing = self.purchasing.ports().await;
        change_article_dose_inner(
            &purchasing,
            &WhatFollowsADoseInTheContexts,
            article,
            arguments(dose),
        )
        .await
    }

    /// The offers of an article as their list answers them, as JSON.
    pub async fn offers_of(&self, article: Uuid) -> Value {
        let ports = self.purchasing.ports().await;
        json_of(
            list_offers_of_article_inner(&ports, article)
                .await
                .expect("the offers"),
        )
    }

    /// How many entries the journal holds.
    pub async fn entries(&self) -> usize {
        self.database.recorded().await.len()
    }

    /// The changes Activité shows, the latest first, as JSON.
    pub async fn said(&self) -> Vec<Value> {
        let ports = self.journal.ports().await.expect("the ports");
        let page = list_shown_changes_inner(&ports, arguments(json!({})))
            .await
            .expect("the page");
        json_of(page)["days"]
            .as_array()
            .expect("the days")
            .iter()
            .flat_map(|day| day["changes"].as_array().expect("the changes").clone())
            .collect()
    }

    /// The identifier of the latest write of the journal (CPT-16.18).
    pub async fn latest_write(&self) -> WriteId {
        let recorded = self.database.recorded().await;
        let latest = recorded.last().expect("an entry");
        latest.entry.write().expect("a write")
    }

    /// The write undone across the contexts by the person at the station (CPT-16.18).
    pub async fn undone(&self, write: WriteId) -> Result<(), UndoWriteOutcome> {
        let request = UndoWriteRequest {
            write,
            actor: Actor::Person,
        };
        undo_write(self.recipes.ports().unit, request)
            .await
            .expect("the unit")
            .map_err(|refusal| refusal.outcome)
    }

    /// The texts read by a statement of one column, in its order.
    pub async fn texts(&self, statement: &'static str, bound: &[String]) -> Vec<String> {
        let mut query = sqlx::query_scalar(statement);
        for value in bound {
            query = query.bind(value);
        }
        query
            .fetch_all(self.database.pool())
            .await
            .expect("the texts")
    }

    /// A number read by a statement of one column, such as a count.
    pub async fn number(&self, statement: &'static str, bound: &[String]) -> i64 {
        let mut query = sqlx::query_scalar(statement);
        for value in bound {
            query = query.bind(value);
        }
        query
            .fetch_one(self.database.pool())
            .await
            .expect("a number")
    }
}

/// What Activité says of a change: its actor's kind, its sentence's kind and action, its object's
/// names and its detail.
pub fn said_of(change: &Value) -> Value {
    json!({
        "actor": change["actor"]["kind"],
        "said": change["said"],
        "action": change["action"],
        "names": change["namesShown"],
        "detail": change["detailShown"],
    })
}
