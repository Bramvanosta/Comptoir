//! The undo of a write on SQLite (CPT-16.9), composed as the application composes it: the example
//! data set loaded through the use cases of the three contexts, the venue made by the core, read
//! on the set's today, Purchasing, Recipes, the venue settings and the journal of the person at
//! the station, and Purchasing of an assistant, `Assistant exemple`, labour included. Examples of
//! a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{component_id, example_data, invoice_files, offer_id, recipe_id};
use comptoir_journal::Actor;
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    UndoReadPorts, add_purchase_price_inner, change_component_inner, change_invoice_inner,
    correct_purchase_price_inner, create_article_for_invoice_line_inner, list_shown_changes_inner,
    read_full_cost_inner, read_invoice_inner, read_write_to_undo_inner, record_invoice_inner,
    remove_component_inner, remove_purchase_price_inner, undo_write_inner,
};
use comptoir_lib::contract::{
    ArticleOfAnInvoiceLine, ArticleType, CountedParts, ErrorDto, InvoiceChangeGiven,
    ShownJournalChange, ShownWriteToUndo, TypedQuantity, Unit, WriteUndone,
};
use comptoir_lib::example_data::{load_example_data, the_invoice_to_read_as_read};
use comptoir_lib::journal::Journal;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VatOfTheVenue, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_purchasing::{
    AddInvoicePorts, AddInvoiceRequest, KeepInvoiceReadingPorts, KeepInvoiceReadingRequest,
    add_invoice_to_read, keep_invoice_reading,
};
use comptoir_sqlite::SqliteReadingLedger;
use comptoir_sqlite::test_database::TestDatabase;
use serde_json::json;
use uuid::Uuid;

use crate::support::{arguments, json_of};

/// The name the assistant of the examples declares.
pub const ASSISTANT: &str = "Assistant exemple";

/// The example data set on a database of the test helper, with the contexts and the journal
/// composed on it, and Purchasing of an assistant.
pub struct UndoOnSqlite {
    pub database: TestDatabase,
    pub purchasing: Purchasing,
    pub assistant: Purchasing,
    pub recipes: Recipes,
    pub venue: VenueSettings,
    pub journal: Journal,
}

impl UndoOnSqlite {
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
        let assistant = Purchasing::on(
            database.database(),
            station,
            Arc::clone(&clock),
            ids(),
            Arc::clone(&station_time),
            Actor::Assistant {
                name: ASSISTANT.to_string(),
            },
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
            assistant,
            recipes,
            venue,
            journal,
        }
    }

    /// The identifier of the latest write of the journal.
    pub async fn latest_write(&self) -> Uuid {
        let recorded = self.database.recorded().await;
        let latest = recorded.last().expect("an entry");
        latest.entry.write().expect("a write").uuid()
    }

    /// The assistant adds a price of 9,70 € from 30 November 2026 to Beurre doux 82 % at Laiterie
    /// exemple: the write.
    pub async fn butter_at_9_70_by_the_assistant(&self) -> Uuid {
        let addition = arguments(json!({ "date": "2026-11-30", "amount": "9,70" }));
        add_purchase_price_inner(
            &self.assistant.ports().await,
            offer_id::BEURRE_LAITERIE,
            addition,
        )
        .await
        .expect("the price added");
        self.latest_write().await
    }

    /// The identifier of the butter's price of 12 November 2026 at Laiterie exemple, 9,40 €.
    pub async fn butters_price_of_the_12th(&self) -> Uuid {
        let id: String = sqlx::query_scalar(
            "SELECT id FROM purchase_price WHERE offer_id = ? AND date = '2026-11-12'",
        )
        .bind(offer_id::BEURRE_LAITERIE.to_string())
        .fetch_one(self.database.pool())
        .await
        .expect("the price of 12 November");
        Uuid::parse_str(&id).expect("an identifier")
    }

    /// The person at the station corrects the butter's price of 12 November: the write.
    pub async fn butters_price_corrected_to(&self, euros: &str) -> Uuid {
        let id = self.butters_price_of_the_12th().await;
        let correction = arguments(json!({ "amount": euros }));
        correct_purchase_price_inner(&self.purchasing.ports().await, id, correction)
            .await
            .expect("the price corrected");
        self.latest_write().await
    }

    /// The person at the station removes the butter's price of 12 November: the write.
    pub async fn butters_price_removed(&self) -> Uuid {
        let id = self.butters_price_of_the_12th().await;
        remove_purchase_price_inner(&self.purchasing.ports().await, id)
            .await
            .expect("the price removed");
        self.latest_write().await
    }

    /// The person at the station removes the price of the offer dated on the day: the write.
    pub async fn price_removed(&self, offer: Uuid, date: &str) -> Uuid {
        let id: String =
            sqlx::query_scalar("SELECT id FROM purchase_price WHERE offer_id = ? AND date = ?")
                .bind(offer.to_string())
                .bind(date)
                .fetch_one(self.database.pool())
                .await
                .expect("the price");
        let id = Uuid::parse_str(&id).expect("an identifier");
        remove_purchase_price_inner(&self.purchasing.ports().await, id)
            .await
            .expect("the price removed");
        self.latest_write().await
    }

    /// The person at the station adds a price to the offer: the write.
    pub async fn price_added(&self, offer: Uuid, date: &str, euros: &str) -> Uuid {
        let addition = arguments(json!({ "date": date, "amount": euros }));
        add_purchase_price_inner(&self.purchasing.ports().await, offer, addition)
            .await
            .expect("the price added");
        self.latest_write().await
    }

    /// The person at the station changes the quantity of Crème citron in the tart: the write.
    pub async fn creme_citron_of_the_tart_at(&self, grams: &str) -> Uuid {
        let change = arguments(json!({ "quantity": { "value": grams, "unit": "gram" } }));
        change_component_inner(
            &self.recipes.ports(),
            recipe_id::TARTELETTE,
            component_id(5, 1),
            change,
        )
        .await
        .expect("the component changed");
        self.latest_write().await
    }

    /// The person at the station removes Crème citron from the tart: the write.
    pub async fn creme_citron_removed_from_the_tart(&self) -> Uuid {
        remove_component_inner(
            &self.recipes.ports(),
            recipe_id::TARTELETTE,
            component_id(5, 1),
        )
        .await
        .expect("the component removed");
        self.latest_write().await
    }

    /// EX-2041 dropped, read as its reading answers it, its mascarpone marked to create Mascarpone
    /// 40 % in pots of 500 g: the invoice, to record (CPT-29.17).
    pub async fn ex_2041_to_record(&self) -> Uuid {
        let set = example_data();
        let ports = self.purchasing.ports().await;
        let file = invoice_files()
            .into_iter()
            .find(|file| file.name == set.invoice_to_read.file_name)
            .expect("the file of EX-2041");
        let added = add_invoice_to_read(
            AddInvoicePorts {
                writes: ports.unit,
                ids: ports.ids,
                clock: &SystemClock,
            },
            AddInvoiceRequest {
                file_name: file.name.to_string(),
                bytes: file.bytes,
                actor: Actor::Person,
            },
        )
        .await
        .expect("the unit")
        .expect("the invoice dropped");
        keep_invoice_reading(
            KeepInvoiceReadingPorts {
                writes: ports.unit,
                ids: ports.ids,
                station_time: ports.station_time,
            },
            KeepInvoiceReadingRequest {
                invoice_id: added.id(),
                answer: Ok(the_invoice_to_read_as_read(&set)),
                reading: None,
                actor: Actor::Person,
            },
        )
        .await
        .expect("the unit")
        .expect("the reading kept");
        let id = Uuid::from(added.id());
        let ledger = SqliteReadingLedger::on(self.database.database());
        let read = read_invoice_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            &ledger,
            ports.station_time,
            id,
        )
        .await
        .expect("the invoice read");
        let mascarpone = read
            .lines
            .iter()
            .find(|line| line.label == "MASCARPONE 500G")
            .expect("the mascarpone")
            .id;
        let article = ArticleOfAnInvoiceLine {
            name: "Mascarpone 40 %".to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            pack_size: TypedQuantity {
                value: "500".to_string(),
                unit: Unit::Gram,
            },
            pack_name: None,
            note: None,
            variant: None,
            brand: None,
            range: None,
            label: None,
        };
        create_article_for_invoice_line_inner(&ports, id, mascarpone, article)
            .await
            .expect("the mascarpone to create");
        id
    }

    /// EX-2041 to record, as `ex_2041_to_record` leaves it, recorded by the person at the station:
    /// the write of its recording, as `record_invoice` answers it (CPT-29.17).
    pub async fn ex_2041_recorded(&self) -> Uuid {
        let id = self.ex_2041_to_record().await;
        self.recorded(id).await
    }

    /// EX-2041 to record, its number emptied, recorded by the person at the station: the write of
    /// its recording.
    pub async fn ex_2041_recorded_without_its_number(&self) -> Uuid {
        let id = self.ex_2041_to_record().await;
        let ports = self.purchasing.ports().await;
        let emptied = InvoiceChangeGiven {
            supplier_id: None,
            number: Some(String::new()),
            date: None,
            amount: None,
        };
        change_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id, emptied)
            .await
            .expect("its number emptied");
        self.recorded(id).await
    }

    /// The invoice recorded by the person at the station: the write of its recording.
    async fn recorded(&self, id: Uuid) -> Uuid {
        let ports = self.purchasing.ports().await;
        let recorded = record_invoice_inner(&ports, &VatOfTheVenue(ports.unit), id)
            .await
            .expect("the invoice recorded");
        recorded.write.parse().expect("a UUID")
    }

    /// The write read to undo, as the command answers it.
    pub async fn read_to_undo(&self, write: Uuid) -> Result<ShownWriteToUndo, ErrorDto> {
        let journal = self.journal.ports().await?;
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = UndoReadPorts {
            journal,
            costs: FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue),
            unit: purchasing.unit,
            actor: purchasing.actor,
            counted_parts: CountedParts::ALL,
        };
        read_write_to_undo_inner(&ports, write).await
    }

    /// The write undone by the person at the station, as the command undoes it.
    pub async fn undone(&self, write: Uuid) -> Result<(), ErrorDto> {
        self.undo_of(write).await.map(|_| ())
    }

    /// The write undone by the person at the station, as the command undoes it, and the write of
    /// its undo, as the command answers it.
    pub async fn undo_of(&self, write: Uuid) -> Result<WriteUndone, ErrorDto> {
        let journal = self.journal.ports().await?;
        let purchasing = self.purchasing.ports().await;
        undo_write_inner(&journal, purchasing.unit, purchasing.actor, write).await
    }

    /// The full cost of the recipe per unit, labour included, as its panel reads it now: the
    /// figure a sheet's `now` and `after` are compared with.
    pub async fn cost_per_unit_of(&self, recipe: &str) -> String {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let id = Uuid::parse_str(recipe).expect("an identifier");
        read_full_cost_inner(&ports, id, CountedParts::ALL)
            .await
            .expect("the full cost")
            .cost_shown
    }

    /// The changes Activité shows, the latest first.
    pub async fn changes(&self) -> Vec<ShownJournalChange> {
        let ports = self.journal.ports().await.expect("the ports");
        let page = list_shown_changes_inner(&ports, arguments(json!({})))
            .await
            .expect("the page");
        page.days.into_iter().flat_map(|day| day.changes).collect()
    }

    /// The changes as JSON, for an assertion on their wire.
    pub async fn changes_as_json(&self) -> Vec<serde_json::Value> {
        self.changes().await.into_iter().map(json_of).collect()
    }
}
