//! The undo of a deletion on SQLite (decisions.md, "A deletion written at once, undone from the
//! journal"): the example data set loaded, a deletion written at once through the operation a
//! screen calls, then undone through `undo_deletion` as its banner's "Annuler" asks it. For each
//! kind a screen deletes, what the deletion removed comes back with its identifiers and every
//! value it had, the rows of the database the very ones before the deletion, the full costs and
//! the margins as before, and the undo journaled as the creation of each thing back, naming the
//! deletion's write as the write it undoes (CPT-16.6).

use std::sync::Arc;

use comptoir_journal::{ActorKind, ChangeAction, RecordedEntry, WriteId};
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    DeletionOf, add_offer_inner, add_purchase_price_inner, add_step_inner, add_variant_inner,
    create_article_inner, create_supplier_inner, create_variants_inner, delete_article_inner,
    delete_fixed_charge_inner, delete_offer_inner, delete_recipe_inner, delete_supplier_inner,
    delete_variant_inner, deletion_of, list_full_costs_inner, read_margins_of_product_inner,
    remove_component_inner, remove_fixed_charge_amount_inner, remove_packaging_inner,
    remove_purchase_price_inner, remove_step_inner, stop_selling_inner,
    undo_profitability_deletion_inner, undo_purchasing_deletion_inner, undo_recipes_deletion_inner,
};
use comptoir_lib::contract::{
    CountedParts, DeletedKind, DeletionToUndo, ErrorDto, ProductKind, ShownChannelOfAProduct,
    ShownFullCost, SoldProduct, UndoReason,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::test_database::TestDatabase;
use serde_json::json;
use sqlx::AssertSqlSafe;
use uuid::Uuid;

/// Every table that holds what a screen deletes behind its banner, or what hangs on it.
const TABLES: [&str; 15] = [
    "article",
    "article_allergen",
    "article_allergen_kind",
    "article_values",
    "article_variant",
    "supplier",
    "offer",
    "purchase_price",
    "recipe",
    "recipe_component",
    "recipe_step",
    "fixed_charge",
    "fixed_charge_amount",
    "sale",
    "sale_packaging",
];

/// The example data set loaded into a database of its own, the venue made by the core in Paris,
/// and the three contexts composed on it as the person at the station writes them.
struct LoadedSet {
    database: TestDatabase,
    purchasing: Purchasing,
    recipes: Recipes,
    venue: VenueSettings,
}

impl LoadedSet {
    async fn new() -> Self {
        let database = TestDatabase::new().await;
        let station = database
            .database()
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let set = comptoir_example_data::example_data();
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
            station_time,
        );
        Self {
            database,
            purchasing,
            recipes,
            venue,
        }
    }

    /// Every row of the tables of what a screen deletes, each written as JSON, in the order of
    /// their identifiers.
    async fn rows(&self) -> Vec<String> {
        let mut rows = Vec::new();
        for table in TABLES {
            let columns: Vec<String> =
                sqlx::query_scalar("SELECT name FROM pragma_table_info(?) ORDER BY cid")
                    .bind(table)
                    .fetch_all(self.database.pool())
                    .await
                    .expect("the columns");
            let select = format!(
                "SELECT '{table} ' || json_array({}) FROM {table} ORDER BY id",
                columns.join(", ")
            );
            let kept: Vec<String> = sqlx::query_scalar(AssertSqlSafe(select))
                .fetch_all(self.database.pool())
                .await
                .expect("the rows");
            rows.extend(kept);
        }
        rows
    }

    /// The identifier of the first row a query finds.
    async fn id_of(&self, query: &str) -> Uuid {
        let id: String = sqlx::query_scalar(AssertSqlSafe(query.to_owned()))
            .fetch_one(self.database.pool())
            .await
            .unwrap_or_else(|e| panic!("{query}: {e}"));
        Uuid::parse_str(&id).expect("an identifier")
    }

    async fn full_costs(&self) -> Vec<ShownFullCost> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let mut costs = list_full_costs_inner(&ports, CountedParts::ALL)
            .await
            .expect("the full costs");
        costs.extend(
            list_full_costs_inner(
                &ports,
                CountedParts {
                    labour: false,
                    ..CountedParts::ALL
                },
            )
            .await
            .expect("the full costs"),
        );
        costs
    }

    async fn margins_of(&self, product: SoldProduct) -> Vec<ShownChannelOfAProduct> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        read_margins_of_product_inner(&ports, product, CountedParts::ALL)
            .await
            .expect("the margins")
    }

    async fn undo(&self, kind: DeletedKind, id: Uuid) -> Result<(), ErrorDto> {
        match deletion_of(DeletionToUndo { kind, id }) {
            DeletionOf::Purchasing(object) => {
                undo_purchasing_deletion_inner(&self.purchasing.ports().await, object).await
            }
            DeletionOf::Recipes(object) => {
                undo_recipes_deletion_inner(&self.recipes.ports(), object).await
            }
            DeletionOf::Profitability(object) => {
                undo_profitability_deletion_inner(&self.venue.ports().await, object).await
            }
            DeletionOf::Forecast(_) => unreachable!("this set deletes nothing of the forecast"),
        }
    }

    async fn recorded(&self) -> Vec<RecordedEntry> {
        self.database.recorded().await
    }
}

/// What holds before a deletion and must hold again once it is undone.
struct Before {
    rows: Vec<String>,
    full_costs: Vec<ShownFullCost>,
    entries: usize,
}

async fn before(set: &LoadedSet) -> Before {
    Before {
        rows: set.rows().await,
        full_costs: set.full_costs().await,
        entries: set.recorded().await.len(),
    }
}

/// Undoes the deletion just written, and holds the rows and the full costs to what they were
/// before it: the deletion having changed them, and the undo journaled as the creation, by the
/// person, of each thing back, the first named `kind` and `id`, each entry of the restore naming
/// the deletion's write as the write it undoes (CPT-16.6 AC3). Answers the kinds created.
async fn undone_as_before(
    set: &LoadedSet,
    before: &Before,
    kind: DeletedKind,
    object_kind: &str,
    id: Uuid,
) -> Vec<String> {
    assert_ne!(
        set.rows().await,
        before.rows,
        "the deletion is written at once"
    );
    let deleted = set.recorded().await.len();
    set.undo(kind, id).await.expect("the deletion undone");
    assert_eq!(set.rows().await, before.rows, "every row is back as it was");
    assert_eq!(set.full_costs().await, before.full_costs);
    let entries = set.recorded().await;
    assert!(deleted > before.entries);
    let created: Vec<&RecordedEntry> = entries[deleted..].iter().collect();
    assert!(!created.is_empty(), "the undo is journaled");
    assert!(created.iter().all(|recorded| {
        recorded.entry.action() == ChangeAction::Created
            && recorded.entry.actor().kind() == ActorKind::Person
    }));
    assert!(created.iter().any(|recorded| {
        recorded.entry.object_kind() == object_kind && recorded.entry.object_id() == id.to_string()
    }));
    let deletion = the_write_undone(&entries[before.entries..deleted], &created);
    assert!(
        created.iter().all(|r| r.entry.write() != Some(deletion)),
        "the restore is a write of its own"
    );
    let again = set.undo(kind, id).await.expect_err("nothing left to undo");
    assert!(matches!(
        again,
        ErrorDto::DeletionNotUndone { data, .. } if data.reason == UndoReason::NothingToUndo
    ));
    created
        .iter()
        .map(|recorded| recorded.entry.object_kind().to_string())
        .collect()
}

/// The write of the deletion, each of its entries holding it and undoing none, which each entry of
/// the restore names as the write it undoes, the restore one write.
fn the_write_undone(deletion: &[RecordedEntry], restore: &[&RecordedEntry]) -> WriteId {
    let write = deletion[0]
        .entry
        .write()
        .expect("the write of the deletion");
    assert!(
        deletion
            .iter()
            .all(|r| r.entry.write() == Some(write) && r.entry.undoes().is_none())
    );
    let undo = restore[0].entry.write().expect("the write of the restore");
    assert!(
        restore
            .iter()
            .all(|r| r.entry.write() == Some(undo) && r.entry.undoes() == Some(write)),
        "each entry of the restore names the deletion's write"
    );
    write
}

/// CPT-16.6 AC3: a price deleted on a screen and brought back by the banner's "Annuler" is
/// journaled as the undo of the deletion's write, read back so from SQLite.
#[tokio::test]
async fn cpt_16_6_ac3_the_restore_of_a_price_names_the_deletion_s_write_as_the_write_it_undoes() {
    let set = LoadedSet::new().await;
    let id = set
        .id_of("SELECT id FROM purchase_price ORDER BY id LIMIT 1")
        .await;
    let before = set.recorded().await.len();
    remove_purchase_price_inner(&set.purchasing.ports().await, id)
        .await
        .expect("removed");
    let deleted = set.recorded().await.len();

    set.undo(DeletedKind::PurchasePrice, id)
        .await
        .expect("the deletion undone");

    let entries = set.recorded().await;
    let restore: Vec<&RecordedEntry> = entries[deleted..].iter().collect();
    let deletion = the_write_undone(&entries[before..deleted], &restore);
    assert_eq!(deletion, WriteId::new(entries[before].entry.id()));
    assert_eq!(
        restore
            .iter()
            .map(|r| (r.entry.object_kind(), r.entry.action(), r.entry.undoes()))
            .collect::<Vec<_>>(),
        [("purchase-price", ChangeAction::Created, Some(deletion))]
    );
}

/// The deletion's entries as a station keeps those it wrote before writes were kept (migration
/// 0030): their write is taken away, the journal's triggers dropped for that alone and made again
/// as the migrations made them.
async fn as_written_before_writes_were_kept(set: &LoadedSet, first: i64) {
    let pool = set.database.pool();
    let triggers: Vec<(String, String)> = sqlx::query_as(
        "SELECT name, sql FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'change_entry'",
    )
    .fetch_all(pool)
    .await
    .expect("the triggers");
    let mut connection = pool.acquire().await.expect("a connection");
    for (name, _) in &triggers {
        sqlx::query(AssertSqlSafe(format!("DROP TRIGGER {name}")))
            .execute(&mut *connection)
            .await
            .expect("a trigger dropped");
    }
    sqlx::query("UPDATE change_entry SET write_id = NULL WHERE recording_number >= ?")
        .bind(first)
        .execute(&mut *connection)
        .await
        .expect("the writes taken away");
    for (_, sql) in &triggers {
        sqlx::query(AssertSqlSafe(sql.clone()))
            .execute(&mut *connection)
            .await
            .expect("a trigger made again");
    }
}

/// CPT-16.6: an offer deleted before writes were kept, its entries holding no write, is undone as
/// any other: its restore names the older write by its first entry, the write read as the entries of its time, its station and its actor that follow each other.
#[tokio::test]
async fn cpt_16_6_the_restore_of_an_older_deletion_names_its_write_by_its_first_entry() {
    let set = LoadedSet::new().await;
    let id = set
        .id_of(
            "SELECT offer.id FROM offer WHERE is_preferred = 0 \
             AND id NOT IN (SELECT offer_id FROM recipe_component WHERE offer_id IS NOT NULL) \
             AND (SELECT count(*) FROM purchase_price WHERE offer_id = offer.id) > 1 \
             ORDER BY id LIMIT 1",
        )
        .await;
    let before = set.recorded().await.len();
    delete_offer_inner(&set.purchasing.ports().await, id)
        .await
        .expect("deleted");
    let entries = set.recorded().await;
    let deleted = entries.len();
    as_written_before_writes_were_kept(&set, entries[before].recording_number).await;
    let older = set.recorded().await;
    assert!(deleted - before > 1, "the offer and its prices");
    assert!(older[before..].iter().all(|r| r.entry.write().is_none()));

    set.undo(DeletedKind::Offer, id)
        .await
        .expect("the deletion undone");

    let entries = set.recorded().await;
    let first = WriteId::new(entries[before].entry.id());
    assert!(
        entries[before..deleted]
            .iter()
            .any(|r| r.entry.object_id() == id.to_string())
    );
    let restore = &entries[deleted..];
    assert!(restore.len() > 1, "the offer and its prices back");
    assert!(
        restore
            .iter()
            .all(|r| r.entry.undoes() == Some(first) && r.entry.write().is_some()),
        "each entry of the restore names the older write by its first entry"
    );
}

#[tokio::test]
async fn a_purchase_price_removed_comes_back_on_its_day() {
    let set = LoadedSet::new().await;
    let id = set
        .id_of("SELECT id FROM purchase_price ORDER BY id LIMIT 1")
        .await;
    let before = before(&set).await;

    remove_purchase_price_inner(&set.purchasing.ports().await, id)
        .await
        .expect("removed");

    let kinds = undone_as_before(
        &set,
        &before,
        DeletedKind::PurchasePrice,
        "purchase-price",
        id,
    )
    .await;
    assert_eq!(kinds, ["purchase-price"]);
}

#[tokio::test]
async fn an_offer_deleted_comes_back_with_its_prices() {
    let set = LoadedSet::new().await;
    let id = set
        .id_of(
            "SELECT offer.id FROM offer WHERE is_preferred = 0 \
             AND id NOT IN (SELECT offer_id FROM recipe_component WHERE offer_id IS NOT NULL) \
             AND (SELECT count(*) FROM purchase_price WHERE offer_id = offer.id) > 1 \
             ORDER BY id LIMIT 1",
        )
        .await;
    let before = before(&set).await;

    delete_offer_inner(&set.purchasing.ports().await, id)
        .await
        .expect("deleted");

    let kinds = undone_as_before(&set, &before, DeletedKind::Offer, "offer", id).await;
    assert_eq!(kinds[0], "offer");
    assert!(kinds.len() > 2, "the offer and its prices: {kinds:?}");
    assert!(kinds[1..].iter().all(|kind| kind == "purchase-price"));
}

#[tokio::test]
async fn a_supplier_deleted_comes_back_under_its_name_unless_another_took_it() {
    let set = LoadedSet::new().await;
    let ports = set.purchasing.ports().await;
    let creation = serde_json::from_value(
        json!({ "name": "Fournisseur exemple bis", "note": "Livre le lundi." }),
    )
    .expect("a creation");
    let supplier = create_supplier_inner(&ports, creation)
        .await
        .expect("created");
    let id = Uuid::parse_str(&supplier.id).expect("an identifier");
    let before = before(&set).await;

    delete_supplier_inner(&ports, id).await.expect("deleted");

    let kinds = undone_as_before(&set, &before, DeletedKind::Supplier, "supplier", id).await;
    assert_eq!(kinds, ["supplier"]);

    delete_supplier_inner(&ports, id)
        .await
        .expect("deleted again");
    let creation =
        serde_json::from_value(json!({ "name": "FOURNISSEUR EXEMPLE BIS" })).expect("a creation");
    create_supplier_inner(&ports, creation)
        .await
        .expect("another under its name");
    let refused = set
        .undo(DeletedKind::Supplier, id)
        .await
        .expect_err("refused");
    assert!(matches!(
        refused,
        ErrorDto::DeletionNotUndone { data, .. } if data.reason == UndoReason::NameTaken && data.said == "Son nom a \u{E9}t\u{E9} pris depuis."
    ));
}

#[tokio::test]
async fn an_article_deleted_comes_back_with_its_variants() {
    let set = LoadedSet::new().await;
    let ports = set.purchasing.ports().await;
    let creation = serde_json::from_value(json!({
        "name": "Article exemple",
        "type": "ingredient",
        "unit": "kilogram",
        "pieceWeight": { "value": "60", "unit": "gram" },
    }))
    .expect("a creation");
    let article = create_article_inner(&ports, creation)
        .await
        .expect("created");
    let variants = serde_json::from_value(json!({ "firstName": "Exemple A", "name": "Exemple B" }))
        .expect("the variants");
    let id = Uuid::parse_str(&article.id).expect("an identifier");
    create_variants_inner(&ports, id, variants)
        .await
        .expect("its variants");
    let before = before(&set).await;

    delete_article_inner(&ports, id).await.expect("deleted");

    let kinds = undone_as_before(&set, &before, DeletedKind::Article, "article", id).await;
    assert_eq!(kinds, ["article", "variant", "variant"]);
}

/// CPT-10: an article is deleted with its offers and their prices, in one write, and the banner's
/// "Annuler" brings everything back as it was: its variants, its offers each preferred where it
/// was, of the article or of its variant, and their prices.
#[tokio::test]
async fn an_article_deleted_with_its_offers_comes_back_with_them_and_their_prices() {
    let set = LoadedSet::new().await;
    let ports = set.purchasing.ports().await;
    let creation = serde_json::from_value(json!({
        "name": "Article exemple",
        "type": "ingredient",
        "unit": "kilogram",
        "pieceWeight": { "value": "60", "unit": "gram" },
    }))
    .expect("a creation");
    let article = create_article_inner(&ports, creation)
        .await
        .expect("created");
    let id = Uuid::parse_str(&article.id).expect("an identifier");
    let variants = serde_json::from_value(json!({ "firstName": "Exemple A", "name": "Exemple B" }))
        .expect("the variants");
    create_variants_inner(&ports, id, variants)
        .await
        .expect("its variants");
    let supplier = set
        .id_of("SELECT id FROM supplier ORDER BY id LIMIT 1")
        .await;
    let variant = |name: &str| {
        format!("SELECT id FROM article_variant WHERE article_id = '{id}' AND name = '{name}'")
    };
    let (first, second) = (
        set.id_of(&variant("Exemple A")).await,
        set.id_of(&variant("Exemple B")).await,
    );
    let mut offers = Vec::new();
    for (variant, size) in [(first, "1"), (first, "5"), (second, "2")] {
        let addition = serde_json::from_value(json!({
            "supplierId": supplier,
            "packSize": { "value": size, "unit": "kilogram" },
            "variantId": variant,
        }))
        .expect("an addition");
        let offer = add_offer_inner(&ports, id, addition)
            .await
            .expect("an offer");
        offers.push(Uuid::parse_str(&offer.id).expect("an identifier"));
    }
    for (offer, date) in [
        (offers[0], "2026-10-01"),
        (offers[0], "2026-11-01"),
        (offers[2], "2026-11-01"),
    ] {
        let addition =
            serde_json::from_value(json!({ "date": date, "amount": "4,00" })).expect("a price");
        add_purchase_price_inner(&ports, offer, addition)
            .await
            .expect("a price");
    }
    let before = before(&set).await;

    delete_article_inner(&ports, id).await.expect("deleted");

    let kinds = undone_as_before(&set, &before, DeletedKind::Article, "article", id).await;
    assert_eq!(kinds[..3], ["article", "variant", "variant"]);
    let count = |kind: &str| kinds.iter().filter(|created| *created == kind).count();
    assert_eq!(
        (count("offer"), count("purchase-price"), kinds.len()),
        (3, 3, 9)
    );
}

#[tokio::test]
async fn a_variant_deleted_comes_back_among_the_variants_of_its_article() {
    let set = LoadedSet::new().await;
    let ports = set.purchasing.ports().await;
    let article = set
        .id_of(
            "SELECT article_id FROM offer WHERE id NOT IN \
             (SELECT offer_id FROM recipe_component WHERE offer_id IS NOT NULL) \
             ORDER BY article_id LIMIT 1",
        )
        .await;
    let variants = serde_json::from_value(json!({ "firstName": "Exemple A", "name": "Exemple B" }))
        .expect("the variants");
    create_variants_inner(&ports, article, variants)
        .await
        .expect("its variants");
    let third = serde_json::from_value(json!({ "name": "Exemple C" })).expect("a variant");
    add_variant_inner(&ports, article, third)
        .await
        .expect("a third");
    let id = set
        .id_of("SELECT id FROM article_variant WHERE name = 'Exemple C'")
        .await;
    let before = before(&set).await;

    delete_variant_inner(&ports, id).await.expect("deleted");

    let kinds = undone_as_before(&set, &before, DeletedKind::Variant, "variant", id).await;
    assert_eq!(kinds, ["variant"]);
}

#[tokio::test]
async fn a_component_removed_comes_back_at_its_position_and_the_cost_with_it() {
    let set = LoadedSet::new().await;
    let (recipe, id) = {
        let recipe = set
            .id_of(
                "SELECT recipe_id FROM recipe_component GROUP BY recipe_id \
                 HAVING count(*) > 2 ORDER BY recipe_id LIMIT 1",
            )
            .await;
        let component = set
            .id_of(&format!(
                "SELECT id FROM recipe_component WHERE recipe_id = '{recipe}' \
                 ORDER BY position LIMIT 1 OFFSET 1"
            ))
            .await;
        (recipe, component)
    };
    let before = before(&set).await;

    remove_component_inner(&set.recipes.ports(), recipe, id)
        .await
        .expect("removed");

    assert_ne!(set.full_costs().await, before.full_costs);
    let kinds = undone_as_before(
        &set,
        &before,
        DeletedKind::Component,
        "recipe-component",
        id,
    )
    .await;
    assert_eq!(kinds, ["recipe-component"]);
}

#[tokio::test]
async fn a_step_removed_comes_back_at_its_place_the_steps_after_it_moving_back() {
    let set = LoadedSet::new().await;
    let recipe = set
        .id_of(
            "SELECT recipe_id FROM recipe_step GROUP BY recipe_id \
             HAVING count(*) > 2 ORDER BY recipe_id LIMIT 1",
        )
        .await;
    let id = set
        .id_of(&format!(
            "SELECT id FROM recipe_step WHERE recipe_id = '{recipe}' AND position = 2"
        ))
        .await;
    let before = before(&set).await;

    remove_step_inner(&set.recipes.ports(), recipe, id)
        .await
        .expect("removed");

    let kinds = undone_as_before(&set, &before, DeletedKind::Step, "recipe-step", id).await;
    assert_eq!(kinds, ["recipe-step"]);
}

#[tokio::test]
async fn a_recipe_deleted_comes_back_with_its_components_and_its_steps() {
    let set = LoadedSet::new().await;
    let id = set
        .id_of(
            "SELECT id FROM recipe WHERE id NOT IN \
             (SELECT nested_recipe_id FROM recipe_component WHERE nested_recipe_id IS NOT NULL) \
             AND id IN (SELECT recipe_id FROM recipe_component) \
             ORDER BY id LIMIT 1",
        )
        .await;
    // Every recipe of the example data is sold: this one stops being sold first.
    let channels: Vec<String> =
        sqlx::query_scalar("SELECT channel_id FROM sale WHERE recipe_id = ?")
            .bind(id.to_string())
            .fetch_all(set.database.pool())
            .await
            .expect("its channels");
    let product = SoldProduct {
        kind: ProductKind::Recipe,
        id,
    };
    for channel in channels {
        let channel = Uuid::parse_str(&channel).expect("an identifier");
        stop_selling_inner(&set.venue.ports().await, channel, product)
            .await
            .expect("no longer sold");
    }
    for text in ["Peser les ingrédients.", "Mélanger."] {
        let addition =
            serde_json::from_value(json!({ "text": text, "workingTime": 5 })).expect("a step");
        add_step_inner(&set.recipes.ports(), id, addition)
            .await
            .expect("its step");
    }
    let before = before(&set).await;

    delete_recipe_inner(&set.recipes.ports(), id)
        .await
        .expect("deleted");

    let kinds = undone_as_before(&set, &before, DeletedKind::Recipe, "recipe", id).await;
    assert_eq!(kinds[0], "recipe");
    assert!(kinds.contains(&"recipe-component".to_string()));
    assert!(kinds.contains(&"recipe-step".to_string()));
}

#[tokio::test]
async fn a_fixed_charge_deleted_comes_back_with_its_amounts_and_the_full_costs_with_it() {
    let set = LoadedSet::new().await;
    let id = set
        .id_of("SELECT id FROM fixed_charge ORDER BY id LIMIT 1")
        .await;
    let before = before(&set).await;

    delete_fixed_charge_inner(&set.venue.ports().await, id)
        .await
        .expect("deleted");

    assert_ne!(set.full_costs().await, before.full_costs);
    let kinds = undone_as_before(&set, &before, DeletedKind::FixedCharge, "fixed-charge", id).await;
    assert_eq!(kinds[0], "fixed-charge");
    assert!(kinds[1..].iter().all(|kind| kind == "fixed-charge-amount"));
    assert!(kinds.len() > 1);
}

#[tokio::test]
async fn a_sale_stopped_comes_back_with_its_packaging_and_its_margins() {
    let set = LoadedSet::new().await;
    let id = set
        .id_of("SELECT sale_id FROM sale_packaging ORDER BY sale_id LIMIT 1")
        .await;
    let (channel, kind, product): (String, String, String) = sqlx::query_as(
        "SELECT channel_id, CASE WHEN recipe_id IS NULL THEN 'article' ELSE 'recipe' END, \
             coalesce(recipe_id, article_id) FROM sale WHERE id = ?",
    )
    .bind(id.to_string())
    .fetch_one(set.database.pool())
    .await
    .expect("the sale");
    let product = SoldProduct {
        kind: if kind == "recipe" {
            ProductKind::Recipe
        } else {
            ProductKind::Article
        },
        id: Uuid::parse_str(&product).expect("an identifier"),
    };
    let channel = Uuid::parse_str(&channel).expect("an identifier");
    let margins = set.margins_of(product).await;
    let before = before(&set).await;

    stop_selling_inner(&set.venue.ports().await, channel, product)
        .await
        .expect("stopped");

    assert_ne!(set.margins_of(product).await, margins);
    let kinds = undone_as_before(&set, &before, DeletedKind::Sale, "sale", id).await;
    assert_eq!(kinds[0], "sale");
    assert!(kinds[1..].iter().all(|kind| kind == "sale-packaging"));
    assert!(kinds.len() > 1);
    assert_eq!(set.margins_of(product).await, margins);
}

#[tokio::test]
async fn a_price_whose_offer_is_gone_since_stays_deleted_and_says_why() {
    let set = LoadedSet::new().await;
    let offer = set
        .id_of(
            "SELECT offer.id FROM offer WHERE is_preferred = 0 \
             AND id NOT IN (SELECT offer_id FROM recipe_component WHERE offer_id IS NOT NULL) \
             AND (SELECT count(*) FROM purchase_price WHERE offer_id = offer.id) > 1 \
             ORDER BY id LIMIT 1",
        )
        .await;
    let price = set
        .id_of(&format!(
            "SELECT id FROM purchase_price WHERE offer_id = '{offer}' ORDER BY date LIMIT 1"
        ))
        .await;
    let ports = set.purchasing.ports().await;
    remove_purchase_price_inner(&ports, price)
        .await
        .expect("removed");
    delete_offer_inner(&ports, offer)
        .await
        .expect("its offer deleted");
    let rows = set.rows().await;

    let refused = set
        .undo(DeletedKind::PurchasePrice, price)
        .await
        .expect_err("refused");

    assert!(matches!(
        refused,
        ErrorDto::DeletionNotUndone { data, .. } if data.reason == UndoReason::Gone
    ));
    assert_eq!(set.rows().await, rows);
}

/// CPT-16.9: an amount of a fixed charge removed comes back through `undo_deletion`, a kind the
/// banner of Profitability gained, the full costs as before.
#[tokio::test]
async fn an_amount_of_a_fixed_charge_removed_comes_back() {
    let set = LoadedSet::new().await;
    let (id, charge): (String, String) = sqlx::query_as(
        "SELECT id, charge_id FROM fixed_charge_amount WHERE charge_id IN \
             (SELECT charge_id FROM fixed_charge_amount GROUP BY charge_id HAVING count(*) > 1) \
         ORDER BY date DESC, id LIMIT 1",
    )
    .fetch_one(set.database.pool())
    .await
    .expect("an amount of a charge that has several");
    let (id, charge) = (
        Uuid::parse_str(&id).expect("an identifier"),
        Uuid::parse_str(&charge).expect("an identifier"),
    );
    let before = before(&set).await;

    remove_fixed_charge_amount_inner(&set.venue.ports().await, charge, id)
        .await
        .expect("removed");

    let kinds = undone_as_before(
        &set,
        &before,
        DeletedKind::FixedChargeAmount,
        "fixed-charge-amount",
        id,
    )
    .await;
    assert_eq!(kinds, ["fixed-charge-amount"]);
}

/// CPT-16.9: the packaging of a sale removed comes back through `undo_deletion`, a kind the
/// banner of Profitability gained, at its place and with the margins as before.
#[tokio::test]
async fn a_packaging_removed_comes_back_with_the_margins() {
    let set = LoadedSet::new().await;
    let (id, channel, kind, product, article): (String, String, String, String, String) =
        sqlx::query_as(
            "SELECT p.id, s.channel_id, CASE WHEN s.recipe_id IS NULL THEN 'article' ELSE 'recipe' END, \
                 coalesce(s.recipe_id, s.article_id), p.article_id \
             FROM sale_packaging p JOIN sale s ON s.id = p.sale_id ORDER BY p.id LIMIT 1",
        )
        .fetch_one(set.database.pool())
        .await
        .expect("a packaging");
    let product = SoldProduct {
        kind: if kind == "recipe" {
            ProductKind::Recipe
        } else {
            ProductKind::Article
        },
        id: Uuid::parse_str(&product).expect("an identifier"),
    };
    let id = Uuid::parse_str(&id).expect("an identifier");
    let channel = Uuid::parse_str(&channel).expect("an identifier");
    let article = Uuid::parse_str(&article).expect("an identifier");
    let margins = set.margins_of(product).await;
    let before = before(&set).await;

    remove_packaging_inner(&set.venue.ports().await, channel, product, article)
        .await
        .expect("removed");

    assert_ne!(set.margins_of(product).await, margins);
    let kinds = undone_as_before(&set, &before, DeletedKind::Packaging, "sale-packaging", id).await;
    assert_eq!(kinds, ["sale-packaging"]);
    assert_eq!(set.margins_of(product).await, margins);
}
