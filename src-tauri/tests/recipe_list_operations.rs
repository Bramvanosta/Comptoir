//! The list of recipes on a channel (`list_recipe_tiles_inner`) read by its command on the example
//! data loaded into a SQLite of the test helper, the venue made by the core, on the set's today:
//! the drinks of the category "Boissons" and the table "Ce qu'il y a dans une tasse" under their
//! cards (CPT-14.14), every figure and every line written by the core.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use std::sync::Arc;

use comptoir_example_data::{category_id, channel_id, example_data};
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{list_recipe_tiles_inner, recipes_counted_inner};
use comptoir_lib::contract::{CountedParts, MarginStateShown, RecipeTiles, RecipesInTheSidebar};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::test_database::TestDatabase;
use full_costs_support::written;
use serde_json::json;
use uuid::Uuid;

/// The example data loaded into a database of the test helper, the venue made by the core in
/// Paris, and the three contexts on it as the person at the station reads them, on the set's
/// today.
struct LoadedSet {
    _database: TestDatabase,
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
            station_time,
        );
        Self {
            _database: database,
            purchasing,
            recipes,
            venue,
        }
    }

    /// The list as the screen asks it: the category chosen, none for every recipe, on Salon de
    /// thé with labour.
    async fn list_of(&self, category: Option<Uuid>) -> RecipeTiles {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let filter = serde_json::from_value(json!({
            "search": "",
            "toLookAt": false,
            "categoryId": category,
        }))
        .expect("a filter");
        list_recipe_tiles_inner(
            &ports,
            filter,
            Some(channel_id::SALON_DE_THE),
            CountedParts::ALL,
        )
        .await
        .expect("the list is read")
    }

    /// The counts of the sidebar on Salon de thé with labour, as the list's.
    async fn sidebar(&self) -> RecipesInTheSidebar {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        recipes_counted_inner(&ports, Some(channel_id::SALON_DE_THE), CountedParts::ALL)
            .await
            .expect("the sidebar is counted")
    }
}

/// CPT-14.14 AC2: "Boissons" chosen on Salon de thé, each card gives the cost per cup and the
/// margin rate there, and the table "Ce qu'il y a dans une tasse" one line per drink in the order
/// of the cards, each figure and each line written by the core.
#[tokio::test]
async fn cpt_14_14_ac2_boissons_chosen_each_card_gives_the_cost_per_cup_and_the_rate_and_the_table_one_line_per_drink_in_the_order_of_the_cards()
 {
    let set = LoadedSet::new().await;

    let list = set.list_of(Some(category_id::BOISSONS)).await;

    assert_eq!(list.summary_shown, "4 recettes d'une tasse");
    let [line] = list.lines.as_slice() else {
        panic!("one line, the category chosen");
    };
    let cards: Vec<(&str, &str, &str, String, String)> = line
        .recipes
        .iter()
        .map(|recipe| {
            let tile = recipe.tile.as_ref().expect("its tile");
            let rate = tile.rate.as_ref().expect("its rate");
            assert_eq!(rate.state, MarginStateShown::Reached, "{}", recipe.name);
            (
                recipe.name.as_str(),
                recipe.batch_shown.as_str(),
                recipe.icon.as_str(),
                tile.amount_shown.clone(),
                rate.rate_shown.clone(),
            )
        })
        .collect();
    assert_eq!(
        cards,
        [
            ("Café crème", "1 tasse", "coffee", "0,85 €", "73,4 %"),
            (
                "Chocolat chaud",
                "1 tasse",
                "chocolat-chaud",
                "1,63 €",
                "57,3 %"
            ),
            ("Matcha latte", "1 tasse", "matcha", "1,60 €", "64,8 %"),
            (
                "Thé vert sencha",
                "1 tasse",
                "tasse-the",
                "0,66 €",
                "83,9 %"
            ),
        ]
        .map(|(name, batch, icon, cost, rate)| (
            name,
            batch,
            icon,
            written(cost),
            written(rate)
        ))
    );

    let cups = list.cups.as_ref().expect("the table of the cups");
    let table: Vec<Vec<String>> = cups
        .iter()
        .map(|cup| {
            vec![
                cup.name.clone(),
                cup.icon.clone(),
                cup.in_it_shown.clone(),
                cup.material_shown.clone(),
                cup.working_time_shown.clone(),
                cup.full_cost_shown.clone(),
                cup.price_shown.clone(),
                cup.rate.as_ref().expect("its rate").rate_shown.clone(),
            ]
        })
        .collect();
    let line = |cells: [&str; 8]| cells.map(written).to_vec();
    assert_eq!(
        table,
        [
            line([
                "Café crème",
                "coffee",
                "8 g de café en grains, 120 ml de lait entier",
                "0,32 €",
                "1 min",
                "0,85 €",
                "3,50 €",
                "73,4 %",
            ]),
            line([
                "Chocolat chaud",
                "chocolat-chaud",
                "25 g de chocolat en poudre, 200 ml de lait entier",
                "0,61 €",
                "2 min",
                "1,63 €",
                "4,20 €",
                "57,3 %",
            ]),
            line([
                "Matcha latte",
                "matcha",
                "3 g de thé matcha, 200 ml de lait entier",
                "0,59 €",
                "2 min",
                "1,60 €",
                "5,00 €",
                "64,8 %",
            ]),
            // The milk on demand is left out of what is in the cup, as of its cost.
            line([
                "Thé vert sencha",
                "tasse-the",
                "4 g de thé vert en vrac, 5 g de sucre semoule",
                "0,16 €",
                "1 min",
                "0,66 €",
                "4,50 €",
                "83,9 %",
            ]),
        ]
    );
    let in_the_order_of_the_cards: Vec<&str> = line_names(&list);
    assert_eq!(
        cups.iter().map(|cup| cup.name.as_str()).collect::<Vec<_>>(),
        in_the_order_of_the_cards
    );

    // The answers the stage shows (apps/web/src/testing/drinks-of-the-example.ts), the list and the
    // sidebar, written to the file `COMPTOIR_DUMP_THE_DRINKS` names when it is set, to draw that
    // file again.
    if let Ok(path) = std::env::var("COMPTOIR_DUMP_THE_DRINKS") {
        let sidebar = set.sidebar().await;
        let dumped = serde_json::to_string_pretty(&json!({ "list": list, "sidebar": sidebar }))
            .expect("JSON");
        std::fs::write(path, dumped).expect("written");
    }
}

/// The names of the cards of the list, in their order.
fn line_names(list: &RecipeTiles) -> Vec<&str> {
    list.lines
        .iter()
        .flat_map(|line| &line.recipes)
        .map(|recipe| recipe.name.as_str())
        .collect()
}

/// CPT-14.14 AC3: a category whose recipes do not all yield one cup has no table, nor has the list
/// of every recipe, the drinks among them; the toolbar counts the recipes of the category chosen.
#[tokio::test]
async fn cpt_14_14_ac3_a_category_whose_recipes_do_not_all_yield_one_cup_has_no_table() {
    let set = LoadedSet::new().await;

    let tarts = set.list_of(Some(category_id::TARTES_ET_FLANS)).await;
    let bases = set.list_of(Some(category_id::BASES)).await;
    let every = set.list_of(None).await;

    assert_eq!(tarts.cups, None);
    assert_eq!(tarts.summary_shown, "2 recettes");
    assert_eq!(bases.cups, None);
    assert_eq!(every.cups, None);
    assert!(line_names(&every).contains(&"Thé vert sencha"));
    assert_eq!(
        every.summary_shown,
        "14 recettes, 2 \u{E0} regarder sur Salon de th\u{E9}"
    );
}
