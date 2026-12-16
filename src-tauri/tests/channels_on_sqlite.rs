//! The operations of the channels and of the sales (CPT-13.8 AC1 to AC3) on SQLite, composed as
//! the application composes them at its root (`VenueSettings`), the person at the station their
//! actor: the flows of `channels_operations.rs` and `sales_operations.rs` answer the same here,
//! the products read from Recipes and Purchasing in the unit that sells or packs them; the sale of
//! the lemonade and its packaging kept in one unit; and Activité saying the sale with its product,
//! its channel and its price. Examples of a fictional tea room in Paris. And what the screen Canaux
//! reads beside the channels (CPT-13.11 AC2 to AC4) on the example data set loaded through the use
//! cases of the three contexts, answering what `products_to_sell.rs` answers in memory, a recipe
//! said with its category, which the set in memory does not hold.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod channels_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use channels_support::{
    TheProducts, as_json, commande, refused, the_answers_of_ac1, the_answers_of_the_sales,
    the_channel_refusals_of_ac2, the_channel_refusals_said, the_flow_of_ac1, the_flow_of_the_sales,
    the_lemonade_sold, the_sale, the_sale_refusals_of_ac2, the_sale_refusals_said,
};
use comptoir_example_data::example_data;
use comptoir_journal::testing::contract::time;
use comptoir_kernel::TimeZone;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    change_product_vat_rate_inner, change_venue_inner, choose_packaging_inner, list_channels_inner,
    list_packaging_choices_inner, list_products_to_sell_inner, list_shown_changes_inner,
    list_vat_rate_choices_inner, read_products_sold_on_channel_inner, sell_product_inner,
    stop_selling_inner,
};
use comptoir_lib::contract::{
    CountedParts, ErrorDto, PackagingChoice, ProductProposals, ProductsSoldOnChannel, VatRateChoice,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::journal::Journal;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::test_database::TestDatabase;
use full_costs_support::{id_of_example, written};
use serde_json::{Value, json};
use support::{FIRST_OF_DECEMBER, NOW, VenueOnSqlite, arguments, id_of, json_of, without_ids};

/// The products of the example tea room written on the database through Recipes and Purchasing.
async fn the_products_on(station: &VenueOnSqlite) -> TheProducts {
    let article =
        |name: &str, kind: &str, unit: &str| json!({ "name": name, "type": kind, "unit": unit });
    TheProducts {
        lemonade: station
            .an_article(article("Limonade exemple", "resold_as_it_is", "piece"))
            .await,
        cup: station
            .an_article(article("Gobelet exemple", "packaging", "piece"))
            .await,
        straw: station
            .an_article(article("Paille exemple", "packaging", "piece"))
            .await,
        flour: station
            .an_article(article("Farine exemple", "ingredient", "gram"))
            .await,
        cream: station
            .a_recipe(json!({
                "name": "Cr\u{E8}me exemple",
                "yield": { "value": "1", "unit": "kilogram" },
            }))
            .await,
    }
}

/// The changes Activité shows, the latest first, as JSON.
async fn the_changes_shown(station: &VenueOnSqlite) -> Vec<Value> {
    let kept = station
        .database
        .kept_station()
        .await
        .expect("the station")
        .expect("a station made");
    let journal = Journal::on(
        &station.database,
        kept,
        Arc::new(FixedStationTime::at(time(NOW), 1)),
    );
    let ports = journal.ports().await.expect("the ports");
    let page = list_shown_changes_inner(&ports, arguments(json!({})))
        .await
        .expect("the page");
    let page = json_of(page);
    page["days"]
        .as_array()
        .expect("the days")
        .iter()
        .flat_map(|day| day["changes"].as_array().expect("the changes").clone())
        .collect()
}

/// AC1: on SQLite, "Traiteur" created by its name with "10 %", "0,15 €" and "35 %" typed reads
/// them back as typed.
#[tokio::test]
async fn ac1_on_sqlite_a_channel_created_by_its_name_reads_back_10_percent_0_15_euros_and_35_percent()
 {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let before = station.entries().await;

    let (answers, _) = the_flow_of_ac1(&station.ports().await).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!(answers, the_answers_of_ac1());
    assert_eq!(station.entries().await, before + 2);
}

/// AC2: on SQLite, the refusals of the channels cross with their kind and their field, and
/// nothing is written.
#[tokio::test]
async fn ac2_on_sqlite_the_refusals_of_the_channels_cross_and_write_nothing() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let ports = station.ports().await;
    let (_, id) = the_flow_of_ac1(&ports).await;
    let written = station.entries().await;
    let listed = as_json(list_channels_inner(&ports).await);

    let refusals = the_channel_refusals_of_ac2(&ports, id).await;

    assert_eq!(refusals, the_channel_refusals_said());
    assert_eq!(station.entries().await, written);
    assert_eq!(as_json(list_channels_inner(&ports).await), listed);
}

/// AC2: on SQLite, the refusals of the sales cross with their kind and their field, the products
/// read from Recipes and Purchasing, and nothing is written.
#[tokio::test]
async fn ac2_on_sqlite_the_refusals_of_the_sales_cross_and_write_nothing() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let products = the_products_on(&station).await;
    let ports = station.ports().await;
    let channel = commande(&ports).await;
    the_lemonade_sold(&ports, channel, &products)
        .await
        .expect("the lemonade sold");
    let written = station.entries().await;

    let refusals = the_sale_refusals_of_ac2(&ports, channel, &products).await;

    assert_eq!(refusals, the_sale_refusals_said());
    assert_eq!(station.entries().await, written);
}

/// AC3: on SQLite, the lemonade sold on Commande at "3,50 €" with the channel's rate and one cup a
/// piece is kept with its two entries in one unit, each naming the person at the station, and
/// Activité says the unit as one change (CPT-16.16), the sale with the product, the channel and the
/// price, then the packaging counted.
#[tokio::test]
async fn ac3_on_sqlite_the_lemonade_sold_on_commande_is_kept_in_one_unit_and_said_on_activite() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let products = the_products_on(&station).await;
    let ports = station.ports().await;
    let channel = commande(&ports).await;
    let none = id_of("00000000-0000-4000-8000-000000000f99");
    let refused_sale = json!({
        "product": products.the_lemonade(),
        "price": "3,50",
        "vatRate": "",
        "packaging": [
            { "articleId": products.cup, "quantityPerPiece": "1" },
            { "articleId": none, "quantityPerPiece": "1" },
        ],
    });
    let before = station.entries().await;
    let refused_answer =
        as_json(sell_product_inner(&ports, channel, arguments(refused_sale)).await);
    assert_eq!(refused(refused_answer).0, json!("unknown_article"));
    assert_eq!(station.entries().await, before);

    let sold = the_lemonade_sold(&ports, channel, &products).await;

    assert_eq!(
        without_ids(sold.expect("the lemonade sold")),
        the_sale(channel, "3,50", None, &[(products.cup, "1")])
    );
    assert_eq!(station.entries().await, before + 2);
    let changes = the_changes_shown(&station).await;
    let said = |change: &Value| {
        (
            change["said"].clone(),
            change["action"].clone(),
            change["actor"]["kind"].clone(),
            change["namesShown"]["channel"].clone(),
            change["namesShown"]["product"].clone(),
            change["namesShown"]["article"].clone(),
            change["detailShown"].clone(),
        )
    };
    let narrow = "\u{202F}";
    // The sale and its packaging, one unit, are one change (CPT-16.16), told by the sale, which
    // counts the packaging.
    assert_eq!(
        said(&changes[0]),
        (
            json!("sale"),
            json!("created"),
            json!("person"),
            json!("Commande"),
            json!("Limonade exemple"),
            json!("Limonade exemple"),
            json!(format!("Prix{narrow}: 3,50\u{A0}\u{20AC}. 1 emballage.")),
        )
    );
    assert_eq!(
        (said(&changes[1]).0, &changes[1]["namesShown"]["name"]),
        (json!("channel"), &json!("Commande"))
    );
}

/// CPT-16.16: on SQLite, the straw chosen for the lemonade sold in a cup is one change told by the
/// packaging chosen, recorded after the cup it replaces, which it counts.
#[tokio::test]
async fn cpt_16_16_on_sqlite_a_packaging_chosen_is_told_by_the_packaging_chosen_not_the_one_it_replaces()
 {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let products = the_products_on(&station).await;
    let ports = station.ports().await;
    let channel = commande(&ports).await;
    the_lemonade_sold(&ports, channel, &products)
        .await
        .expect("the lemonade sold");
    let before = station.entries().await;

    let chosen = arguments(json!({ "articleId": products.straw }));
    as_json(
        choose_packaging_inner(&ports, channel, arguments(products.the_lemonade()), chosen).await,
    )
    .expect("the straw chosen");

    assert_eq!(station.entries().await, before + 2);
    let changes = the_changes_shown(&station).await;
    let told = (
        changes[0]["said"].clone(),
        changes[0]["action"].clone(),
        changes[0]["namesShown"]["article"].clone(),
        changes[0]["detailShown"].clone(),
    );
    assert_eq!(
        told,
        (
            json!("salePackaging"),
            json!("created"),
            json!("Paille exemple"),
            json!("Quantit\u{E9} par pi\u{E8}ce\u{202F}: 1. 1 emballage."),
        )
    );
    assert_eq!(changes[1]["said"], json!("sale"));
}

/// On SQLite, the flow of the sales answers what it answers in memory.
#[tokio::test]
async fn on_sqlite_a_rate_a_price_and_packaging_changed_and_the_sale_stopped_answer_as_in_memory() {
    let station = VenueOnSqlite::at(FIRST_OF_DECEMBER).await;
    let products = the_products_on(&station).await;
    let ports = station.ports().await;
    let channel = commande(&ports).await;
    the_lemonade_sold(&ports, channel, &products)
        .await
        .expect("the lemonade sold");

    let answers = the_flow_of_the_sales(&ports, channel, &products).await;

    let answers: Vec<Value> = answers.into_iter().map(without_ids).collect();
    assert_eq!(answers, the_answers_of_the_sales(channel, &products));
}

/// The example data set loaded into a database of the test helper through the use cases of the
/// three contexts, the venue made by the core in Paris, and the contexts composed on it as the
/// person at the station reads and writes them, on the set's today; the lemonade taken off
/// Commande, as the mockup draws it.
struct TheExampleSet {
    _database: TestDatabase,
    purchasing: Purchasing,
    recipes: Recipes,
    venue: VenueSettings,
}

impl TheExampleSet {
    async fn without_the_lemonade_on_commande() -> Self {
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
        let making = VenueMakingPorts {
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7Generator),
            time_zone: &paris,
        };
        venue_made_when_none(database.database(), station, MADE_AT_THE_OPENING, making)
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
        let loaded = Self {
            _database: database,
            purchasing,
            recipes,
            venue,
        };
        let lemonade =
            arguments(json!({ "kind": "article", "id": id_of_example("Limonade 33 cl") }));
        stop_selling_inner(
            &loaded.venue.ports().await,
            id_of_example("Commande"),
            lemonade,
        )
        .await
        .expect("the lemonade taken off Commande");
        loaded
    }

    async fn proposals(&self, channel: &str, search: &str) -> ProductProposals {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let channel = id_of_example(channel);
        list_products_to_sell_inner(&ports, channel, search.to_string(), CountedParts::ALL)
            .await
            .expect("the proposals")
    }

    async fn vat_choices(&self, channel: &str, product: &str) -> Vec<VatRateChoice> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let product = arguments(json!({ "kind": "recipe", "id": id_of_example(product) }));
        list_vat_rate_choices_inner(&ports, id_of_example(channel), product)
            .await
            .expect("the choices of VAT")
    }

    async fn packaging_choices(
        &self,
        channel: &str,
        product: &str,
    ) -> Result<Vec<PackagingChoice>, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let product = arguments(json!({ "kind": "recipe", "id": id_of_example(product) }));
        list_packaging_choices_inner(&ports, id_of_example(channel), product).await
    }

    async fn sold_on(&self, channel: &str) -> ProductsSoldOnChannel {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        read_products_sold_on_channel_inner(&ports, id_of_example(channel), CountedParts::ALL)
            .await
            .expect("the products sold")
    }

    /// Gives the recipe a rate of its own on the channel, typed as a person types it.
    async fn given_a_rate(&self, channel: &str, recipe: &str, rate: &str) {
        let product = arguments(json!({ "kind": "recipe", "id": id_of_example(recipe) }));
        let change = arguments(json!({ "vatRate": rate }));
        let ports = self.venue.ports().await;
        change_product_vat_rate_inner(&ports, id_of_example(channel), product, change)
            .await
            .expect("the rate given");
    }
}

fn names_of(proposals: &ProductProposals) -> Vec<String> {
    proposals
        .proposals
        .iter()
        .map(|proposal| proposal.name.clone())
        .collect()
}

/// CPT-13.11 AC2 on SQLite: Commande and "lim" propose the lemonade alone at its purchase price of
/// 1,10 €; a product sold there, a base, an article dosed in grams and a packaging are never
/// proposed; a recipe is said with its category.
#[tokio::test]
async fn cpt_13_11_ac2_on_sqlite_commande_and_lim_propose_the_lemonade_alone_at_1_10_euro() {
    let set = TheExampleSet::without_the_lemonade_on_commande().await;

    let lim = set.proposals("Commande", "lim").await;
    let paris_brest = set.proposals("Commande", "paris").await;

    assert_eq!(
        json_of(&lim),
        json!({
            "proposals": [{
                "product": { "kind": "article", "id": id_of_example("Limonade 33 cl") },
                "name": "Limonade 33 cl",
                "icon": lim.proposals[0].icon,
                "categoryId": null,
                "subtitleShown": written("Revendu tel quel, 1,10 € la pièce"),
                "countedParts": { "labour": true, "energy": true, "workshop": true },
                "fullCostShown": written("1,10 €"),
                "fullCostDetailShown": "son prix d'achat, sans main d'oeuvre ni atelier",
                "isIncomplete": false,
                "missing": [],
            }],
            "proposalsShown": "1 proposition",
        })
    );
    // The drinks, sold on Salon de thé and Marché alone, are proposed on Commande (CPT-14.14).
    for (search, proposed) in [
        ("tartelette", &[][..]),
        ("flan", &[]),
        ("cr\u{E8}me", &["Caf\u{E9} cr\u{E8}me"]),
        ("the", &["Th\u{E9} vert sencha"]),
        ("sucre", &[]),
    ] {
        let found = set.proposals("Commande", search).await;
        assert_eq!(names_of(&found), proposed, "{search}");
    }
    assert_eq!(
        names_of(&set.proposals("Commande", "noisette").await),
        ["Cookie chocolat noisette", "Financier noisette"]
    );
    assert!(
        names_of(&paris_brest).is_empty(),
        "the Paris-brest is sold on Commande"
    );
    let on_marche = set.proposals("March\u{E9}", "paris").await;
    assert_eq!(on_marche.proposals[0].subtitle_shown, "Recette, Choux");
    assert_eq!(
        on_marche.proposals[0].category_id,
        Some(id_of_example_category("Choux"))
    );
}

/// The identifier of a category of the example data set, by its name.
fn id_of_example_category(name: &str) -> String {
    example_data()
        .categories
        .iter()
        .find(|category| category.name == name)
        .map(|category| category.id.to_string())
        .unwrap_or_else(|| panic!("The example data set has no category {name}."))
}

fn a_choice(label: &str, vat_rate: &str, is_the_channels: bool, is_chosen: bool) -> VatRateChoice {
    VatRateChoice {
        label_shown: written(label),
        vat_rate: vat_rate.to_string(),
        is_the_channels,
        is_chosen,
    }
}

/// CPT-13.11 AC3 on SQLite: the tart on Commande offers "5,5 %, celle du canal" first, then each
/// other rate typed on a channel or a sale once, the rates of their own read from the sales; the
/// rate it has of its own chosen; none for a venue not subject to VAT.
#[tokio::test]
async fn cpt_13_11_ac3_on_sqlite_the_tart_on_commande_offers_the_rate_of_the_channel_then_each_other_once()
 {
    let set = TheExampleSet::without_the_lemonade_on_commande().await;
    let tart = "Tartelette citron meringu\u{E9}e";

    let before = set.vat_choices("Commande", tart).await;
    set.given_a_rate("Salon de th\u{E9}", "Paris-brest individuel", "20 %")
        .await;
    set.given_a_rate("March\u{E9}", "Flan vanille", "20").await;
    set.given_a_rate("March\u{E9}", "Cookie chocolat noisette", "10 %")
        .await;
    let after = set.vat_choices("Commande", tart).await;
    set.given_a_rate("Commande", tart, "20 %").await;
    let its_own = set.vat_choices("Commande", tart).await;
    let change = arguments(json!({ "subjectToVat": false }));
    change_venue_inner(&set.venue.ports().await, change)
        .await
        .expect("the venue not subject to VAT");
    let without_vat = set.vat_choices("Commande", tart).await;

    let canal = |chosen| a_choice("5,5 %, celle du canal", "", true, chosen);
    assert_eq!(before, [canal(true), a_choice("10 %", "10", false, false)]);
    assert_eq!(
        after,
        [
            canal(true),
            a_choice("10 %", "10", false, false),
            a_choice("20 %", "20", false, false),
        ]
    );
    assert_eq!(
        its_own,
        [
            canal(false),
            a_choice("10 %", "10", false, false),
            a_choice("20 %", "20", false, true),
        ]
    );
    assert_eq!(without_vat, []);
}

/// CPT-13.11 AC4 on SQLite: the tart on Marché offers "Boîte à tartelette" at 0,28 € a piece,
/// chosen, then "Sachet kraft", then "aucun"; the flan, without packaging, "aucun" chosen; a
/// channel none has is refused.
#[tokio::test]
async fn cpt_13_11_ac4_on_sqlite_the_tart_on_marche_offers_the_box_at_0_28_euro_then_aucun() {
    let set = TheExampleSet::without_the_lemonade_on_commande().await;

    let tart = set
        .packaging_choices("March\u{E9}", "Tartelette citron meringu\u{E9}e")
        .await
        .expect("the choices");
    let flan = set
        .packaging_choices("March\u{E9}", "Flan vanille")
        .await
        .expect("the choices");

    let said = |choices: &[PackagingChoice]| -> Vec<Value> {
        choices
            .iter()
            .map(|choice| json!([choice.name, choice.unit_price_shown, choice.is_chosen]))
            .collect()
    };
    let choices = |box_chosen: bool| {
        vec![
            json!([
                "Bo\u{EE}te \u{E0} tartelette",
                written("0,28 € la pièce"),
                box_chosen
            ]),
            json!(["Gobelet \u{E0} emporter", written("0,12 € la pièce"), false]),
            json!(["Sachet kraft", written("0,05 € la pièce"), false]),
            json!(["aucun", null, !box_chosen]),
        ]
    };
    assert_eq!(said(&tart), choices(true));
    assert_eq!(said(&flan), choices(false));
    assert_eq!(
        tart[0].article_id,
        Some(id_of_example("Bo\u{EE}te \u{E0} tartelette").to_string())
    );
}

/// CPT-13.5 AC1 on SQLite: Marché sells nine products since the drinks (CPT-14.14), the tart first
/// and to look at, each recipe said by its category and the lemonade resold as it is, with its
/// packaging named.
#[tokio::test]
async fn cpt_13_5_ac1_on_sqlite_marche_says_each_product_by_its_category() {
    let set = TheExampleSet::without_the_lemonade_on_commande().await;

    let sold = set.sold_on("March\u{E9}").await;

    let rows: Vec<(&str, &str, Option<&str>, bool)> = sold
        .products
        .iter()
        .map(|product| {
            (
                product.name.as_str(),
                product.subtitle_shown.as_str(),
                product.packaging_named.as_deref(),
                product.is_to_look_at,
            )
        })
        .collect();
    assert_eq!(sold.products_shown, "9, dont 1 sous l'objectif");
    let cup = |name| (name, "Boissons", Some("Gobelet \u{E0} emporter"), false);
    assert_eq!(
        rows,
        [
            (
                "Tartelette citron meringu\u{E9}e",
                "Tartes et flans",
                Some("Bo\u{EE}te \u{E0} tartelette"),
                true
            ),
            cup("Caf\u{E9} cr\u{E8}me"),
            cup("Chocolat chaud"),
            (
                "Cookie chocolat noisette",
                "Biscuits",
                Some("Sachet kraft"),
                false
            ),
            ("Financier noisette", "Biscuits", None, false),
            ("Flan vanille", "Tartes et flans", None, false),
            ("Limonade 33 cl", "Revendu tel quel", None, false),
            cup("Matcha latte"),
            cup("Th\u{E9} vert sencha"),
        ]
    );
}
