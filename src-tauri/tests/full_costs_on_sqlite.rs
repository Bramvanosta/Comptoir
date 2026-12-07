//! The operations of the full costs and the margins on SQLite (CPT-14.12), composed as the
//! application composes them (`FullCostsPorts::of` the ports of the costs and of the venue's
//! settings on one database): the example data set loaded through the use cases of the three
//! contexts (`load_example_data`), the venue made by the core, read on the set's today. Each
//! figure is the one the screens of M2 show, written by the core.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use std::sync::Arc;

use comptoir_example_data::{FullCostCase, ProductKind, example_data, full_cost_cases};
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    create_recipe_inner, list_full_costs_inner, list_recipe_tiles_on_channel_inner,
    read_full_cost_inner, read_margins_of_product_inner, read_margins_on_channel_inner,
    remove_kwh_price_inner, remove_target_hourly_rate_inner,
};
use comptoir_lib::contract::{
    CauseAction, ComponentOnItsPage, ErrorDto, Labour, MarginStateShown, ShownCause,
    ShownChannelOfAProduct, ShownFullCost, ShownMissing, ShownRecipeTile, TileOnAChannel,
    VenueSettingShown,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::test_database::TestDatabase;
use full_costs_support::{Answered, differences_from, id_of_example, product_of_the_case, written};
use uuid::Uuid;

/// The example data set loaded into a database of the test helper, the venue made by the core in
/// Paris, and the three contexts composed on it as the person at the station reads them, on the
/// set's today.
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

    async fn full_cost(&self, name: &str, labour: Labour) -> Result<ShownFullCost, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        read_full_cost_inner(&ports, id_of_example(name), labour).await
    }

    async fn full_costs(&self, labour: Labour) -> Vec<ShownFullCost> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        list_full_costs_inner(&ports, labour)
            .await
            .expect("every full cost")
    }

    async fn margins_of(&self, case: &FullCostCase, labour: Labour) -> Vec<ShownChannelOfAProduct> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        read_margins_of_product_inner(&ports, product_of_the_case(case), labour)
            .await
            .expect("the margins")
    }

    async fn tiles_on(&self, channel: &str, labour: Labour) -> Vec<ShownRecipeTile> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        list_recipe_tiles_on_channel_inner(&ports, id_of_example(channel), labour)
            .await
            .expect("the tiles")
    }

    async fn answered(&self, case: &FullCostCase) -> Answered {
        let recipe = case.kind == ProductKind::Recipe;
        let full_cost = |labour| async move {
            if recipe {
                Some(
                    self.full_cost(&case.product, labour)
                        .await
                        .expect("its full cost"),
                )
            } else {
                None
            }
        };
        Answered {
            with_labour: full_cost(Labour::Included).await,
            without_labour: full_cost(Labour::LeftOut).await,
            channels: self.margins_of(case, Labour::Included).await,
        }
    }
}

fn case_of(product: &str) -> FullCostCase {
    full_cost_cases()
        .into_iter()
        .find(|case| case.product == product)
        .unwrap_or_else(|| panic!("no case of {product}"))
}

const TART: &str = "Tartelette citron meringuée";
const ENTREMETS: &str = "Entremets framboise pistache";

#[tokio::test]
async fn cpt_14_12_ac1_reads_each_reference_case_of_m2_on_sqlite_its_parts_its_total_and_its_margins_as_the_file_writes_them()
 {
    let set = LoadedSet::new().await;

    for case in &full_cost_cases() {
        let differences = differences_from(case, &set.answered(case).await);
        assert!(
            differences.is_empty(),
            "{} differs from reference-cases.md in: {}",
            case.product,
            differences.join(", ")
        );
    }
    let entremets = set
        .full_cost(ENTREMETS, Labour::Included)
        .await
        .expect("the entremets");
    assert!(entremets.is_incomplete);
    assert_eq!(
        entremets.missing,
        vec![
            ShownMissing {
                name: "Purée de framboise".to_string(),
                said_shown: "aucune offre".to_string(),
            },
            ShownMissing {
                name: "Four à sole".to_string(),
                said_shown: "appareil inconnu, étape 3".to_string(),
            },
        ]
    );
}

#[tokio::test]
async fn cpt_14_12_ac1_the_tart_is_written_as_its_panel_shows_it() {
    let set = LoadedSet::new().await;

    let tart = set
        .full_cost(TART, Labour::Included)
        .await
        .expect("the tart");

    assert_eq!(tart.cost_shown, written("3,74 €"));
    assert_eq!(tart.per_shown, "par pièce");
    assert_eq!(tart.batch_shown, written("44,93 €"));
    assert_eq!(tart.yield_shown, "12 pièces");
    let details: Vec<(&str, &str)> = tart
        .parts
        .iter()
        .map(|part| (part.detail_shown.as_str(), part.value_shown.as_str()))
        .collect();
    let lines = [
        (
            written("9,60 € la fournée, au prix des offres retenues"),
            written("0,80 €"),
        ),
        (
            written("1 h 12 de travail à 20,00 € de l'heure"),
            written("2,00 €"),
        ),
        (
            "Four ventilé, Plaque à induction et Batteur mélangeur".to_string(),
            written("0,04 €"),
        ),
        (
            written("1 h 12 à 9,00 € de l'heure, le coût de l'atelier"),
            written("0,90 €"),
        ),
    ];
    assert_eq!(
        details,
        lines
            .iter()
            .map(|(detail, value)| (detail.as_str(), value.as_str()))
            .collect::<Vec<_>>()
    );
    let stack: Vec<(String, String)> = tart
        .parts
        .iter()
        .filter_map(|part| part.share.as_ref())
        .map(|share| (share.drawn_start.clone(), share.drawn_width.clone()))
        .collect();
    assert_eq!(
        stack,
        [
            ("0", "21.36"),
            ("21.36", "53.42"),
            ("74.78", "1.18"),
            ("75.96", "24.04")
        ]
        .map(|(start, width)| (start.to_string(), width.to_string()))
    );
    assert_eq!(
        tart.shares_shown,
        written("Matière 21 %, Main d'oeuvre 53 %, Énergie 1 %, Part de l'atelier 24 %")
    );
}

/// A margin read by its margin, its rate, its state and its note, each written.
type MarginRead = (String, String, MarginStateShown, String);

#[tokio::test]
async fn cpt_14_12_ac2_the_tart_answers_its_figures_its_state_and_its_note_on_every_channel_and_is_not_sold_on_evenement()
 {
    let set = LoadedSet::new().await;

    let channels = set.margins_of(&case_of(TART), Labour::Included).await;

    let read: Vec<(String, Option<MarginRead>)> = channels
        .iter()
        .map(|channel| {
            let margin = channel.margin.as_ref().map(|margin| {
                (
                    margin.margin_shown.clone().expect("a margin"),
                    margin.rate_shown.clone().expect("a rate"),
                    margin.state,
                    margin.note_shown.clone().expect("a note"),
                )
            });
            (channel.name.clone(), margin)
        })
        .collect();
    let some = |margin: &str, rate: &str, state, note: &str| {
        Some((written(margin), written(rate), state, written(note)))
    };
    assert_eq!(
        read,
        vec![
            (
                "Salon de thé".to_string(),
                some(
                    "2,53 €",
                    "40,3 %",
                    MarginStateShown::Reached,
                    "À l'objectif de 40 % dès 6,87 € TTC."
                )
            ),
            (
                "Commande".to_string(),
                some(
                    "1,19 €",
                    "22,8 %",
                    MarginStateShown::Under,
                    "Il faudrait 6,54 € TTC pour atteindre 35 %."
                )
            ),
            (
                "Marché".to_string(),
                some(
                    "0,57 €",
                    "11,9 %",
                    MarginStateShown::Under,
                    "Il faudrait 6,78 € TTC pour atteindre 35 %."
                )
            ),
            ("Événement".to_string(), None),
        ]
    );
    let targets: Vec<Option<String>> = channels.iter().map(|c| c.target_shown.clone()).collect();
    assert_eq!(
        targets,
        [
            "Objectif 40 %",
            "Objectif 35 %",
            "Objectif 35 %",
            "Objectif 40 %"
        ]
        .map(|target| Some(written(target)))
    );
    let commande = channels[1].margin.as_ref().expect("on Commande");
    assert_eq!(
        (
            commande.price_shown.as_str(),
            commande.vat_rate_shown.as_deref(),
            commande.price_excluding_tax_shown.as_deref(),
            commande.cost_before_the_channel_shown.as_str(),
            commande.packaging_shown.as_str(),
            commande.flat_amount_shown.as_str(),
            commande.full_cost_shown.as_str(),
            commande.rate_drawn.as_deref(),
            commande.target_drawn.as_deref(),
        ),
        (
            written("5,50 €").as_str(),
            Some(written("5,5 %").as_str()),
            Some(written("5,21 €").as_str()),
            written("3,74 €").as_str(),
            written("0,28 €").as_str(),
            "aucun",
            written("4,02 €").as_str(),
            Some("22.81"),
            Some("35"),
        )
    );
}

#[tokio::test]
async fn cpt_14_12_ac2_the_entremets_on_commande_is_at_most_with_the_note_of_an_incomplete_cost() {
    let set = LoadedSet::new().await;

    let channels = set.margins_of(&case_of(ENTREMETS), Labour::Included).await;

    let commande = channels
        .iter()
        .find_map(|channel| channel.margin.as_ref())
        .expect("sold on Commande");
    assert_eq!(commande.state, MarginStateShown::Incomplete);
    assert_eq!(commande.full_cost_shown, written("au moins 16,65 €"));
    assert_eq!(commande.at_most_shown.as_deref(), Some("au plus"));
    assert_eq!(
        commande.note_shown.as_deref(),
        Some("Marge au plus : le coût est incomplet.")
    );
}

#[tokio::test]
async fn cpt_14_12_ac2_the_margins_of_a_channel_come_those_to_look_at_first() {
    let set = LoadedSet::new().await;
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);

    let margins =
        read_margins_on_channel_inner(&ports, id_of_example("Commande"), Labour::Included)
            .await
            .expect("the margins on Commande");
    let unknown =
        read_margins_on_channel_inner(&ports, Uuid::from_u128(0xb9), Labour::Included).await;

    let states: Vec<MarginStateShown> = margins.iter().map(|margin| margin.state).collect();
    let first_others = states
        .iter()
        .position(|state| *state == MarginStateShown::Reached)
        .unwrap_or(states.len());
    assert!(
        states[..first_others].iter().all(|state| matches!(
            state,
            MarginStateShown::Under | MarginStateShown::Incomplete
        )),
        "{states:?}"
    );
    assert!(
        states[first_others..]
            .iter()
            .all(|state| *state == MarginStateShown::Reached),
        "{states:?}"
    );
    assert_eq!(
        states.len(),
        5,
        "the tart, the paris-brest, the entremets, the flan, the lemonade"
    );
    assert!(
        matches!(unknown, Err(ErrorDto::UnknownChannel { .. })),
        "{unknown:?}"
    );
}

#[tokio::test]
async fn cpt_14_12_ac3_on_marche_the_tart_is_under_a_recipe_not_sold_answers_its_own_cost_a_base_its_cost_per_kilogram_and_those_to_look_at_come_first()
 {
    let set = LoadedSet::new().await;

    let tiles = set.tiles_on("Marché", Labour::Included).await;
    let own_costs = set.full_costs(Labour::Included).await;

    let tile_of = |name: &str| {
        let id = id_of_example(name).to_string();
        tiles
            .iter()
            .find(|tile| tile.recipe_id == id)
            .unwrap_or_else(|| panic!("no tile of {name}"))
    };
    let own_cost_of = |name: &str| {
        let id = id_of_example(name).to_string();
        own_costs
            .iter()
            .find(|cost| cost.recipe_id == id)
            .unwrap_or_else(|| panic!("no full cost of {name}"))
            .cost_shown
            .clone()
    };
    assert_eq!(tiles.len(), example_data().recipes.len());
    let tart = tile_of(TART);
    assert_eq!(tart.on_the_channel, TileOnAChannel::Sold);
    assert_eq!(tart.cost_shown, written("4,17 €"));
    let rate = tart.rate.as_ref().expect("its rate");
    assert_eq!(
        (rate.rate_shown.clone(), rate.state),
        (written("11,9 %"), MarginStateShown::Under)
    );
    assert_eq!(
        (rate.rate_drawn.as_deref(), rate.target_drawn.as_deref()),
        (Some("11.93"), Some("35"))
    );
    let paris_brest = tile_of("Paris-brest individuel");
    assert_eq!(paris_brest.on_the_channel, TileOnAChannel::NotSold);
    assert_eq!(
        paris_brest.cost_shown,
        own_cost_of("Paris-brest individuel")
    );
    assert_eq!(paris_brest.cost_shown, written("2,88 €"));
    assert_eq!(paris_brest.foot_shown.as_deref(), Some("Pas vendue ici"));
    assert!(paris_brest.rate.is_none());
    let base = tile_of("Pâte sucrée");
    assert_eq!(base.on_the_channel, TileOnAChannel::Base);
    assert_eq!(base.unit_shown, "kg");
    assert_eq!(base.cost_shown, own_cost_of("Pâte sucrée"));
    assert!(base.rate.is_none() && base.foot_shown.is_none());
    let entremets = tile_of(ENTREMETS);
    assert!(entremets.is_incomplete);
    assert_eq!(
        entremets.foot_shown.as_deref(),
        Some("Au moins : Purée de framboise, aucune offre")
    );
    let mut to_look_at: Vec<String> = tiles
        .iter()
        .take_while(|tile| tile.is_to_look_at)
        .map(|tile| tile.recipe_id.clone())
        .collect();
    to_look_at.sort();
    let mut tart_and_entremets = vec![
        id_of_example(TART).to_string(),
        id_of_example(ENTREMETS).to_string(),
    ];
    tart_and_entremets.sort();
    assert_eq!(
        to_look_at, tart_and_entremets,
        "the tart and the entremets first"
    );
    assert!(tiles.iter().skip(2).all(|tile| !tile.is_to_look_at));
}

#[tokio::test]
async fn cpt_14_12_ac4_without_labour_the_tart_answers_1_74_a_piece_and_a_venue_without_a_target_hourly_rate_makes_no_cost_incomplete()
 {
    let set = LoadedSet::new().await;

    let tart = set
        .full_cost(TART, Labour::LeftOut)
        .await
        .expect("the tart");
    assert_eq!(tart.cost_shown, written("1,74 €"));
    assert_eq!(tart.batch_shown, written("20,93 €"));
    let labour = &tart.parts[1];
    assert!(!labour.is_counted && labour.share.is_none());
    assert_eq!(labour.detail_shown, "1 h 12 de travail, hors du coût");
    let venue = set.venue.ports().await;
    for rate in example_data().target_hourly_rates {
        remove_target_hourly_rate_inner(&venue, rate.id)
            .await
            .expect("the rate removed");
    }
    let without_labour = set.full_costs(Labour::LeftOut).await;
    let with_labour = set.full_costs(Labour::Included).await;

    let incomplete = |costs: &[ShownFullCost]| -> Vec<String> {
        costs
            .iter()
            .filter(|cost| cost.is_incomplete)
            .map(|cost| cost.recipe_id.clone())
            .collect()
    };
    assert_eq!(
        incomplete(&without_labour),
        vec![id_of_example(ENTREMETS).to_string()]
    );
    assert_eq!(incomplete(&with_labour).len(), example_data().recipes.len());
    let tart = set
        .full_cost(TART, Labour::LeftOut)
        .await
        .expect("the tart");
    assert_eq!(tart.cost_shown, written("1,74 €"));
}

#[tokio::test]
async fn cpt_14_3_ac1_the_tart_says_its_batch_its_parts_and_its_total_as_its_panel_shows_them() {
    let set = LoadedSet::new().await;

    let tart = set
        .full_cost(TART, Labour::Included)
        .await
        .expect("the tart");

    assert_eq!(tart.amount_shown, written("3,74 €"));
    assert_eq!(
        tart.batch_said,
        written("44,93 € la fournée de 12 pièces, avant les coûts de chaque canal.")
    );
    assert_eq!(tart.total_label_shown, "Par pièce");
    assert_eq!(
        tart.parts
            .iter()
            .map(|part| part.label_shown.as_str())
            .collect::<Vec<_>>(),
        ["Matière", "Main d'oeuvre", "Énergie", "Part de l'atelier"]
    );
    assert_eq!(tart.at_least_said, None);
    assert_eq!(tart.incomplete_said, None);
    assert!(tart.causes.is_empty());
}

#[tokio::test]
async fn cpt_14_3_ac3_the_entremets_names_the_puree_to_give_a_price_to_and_the_step_whose_name_to_link()
 {
    let set = LoadedSet::new().await;

    let entremets = set
        .full_cost(ENTREMETS, Labour::Included)
        .await
        .expect("the entremets");

    assert_eq!(
        entremets.at_least_said.as_deref(),
        Some(written("Au moins 16,65 € par pièce").as_str())
    );
    assert_eq!(
        entremets.incomplete_said.as_deref(),
        Some("Deux choses manquent pour un coût complet.")
    );
    assert_eq!(
        entremets.causes,
        vec![
            ShownCause {
                label_shown: "Purée de framboise".to_string(),
                detail_shown: "aucune offre, donc aucun prix".to_string(),
                action: CauseAction::GivePrice {
                    article_id: id_of_example("Purée de framboise").to_string(),
                },
            },
            ShownCause {
                label_shown: "\u{AB}\u{202F}Four à sole\u{202F}\u{BB}, étape 3".to_string(),
                detail_shown: "appareil inconnu".to_string(),
                action: CauseAction::Link {
                    name: "Four à sole".to_string(),
                },
            },
        ]
    );
    assert_eq!(entremets.total_label_shown, "Au moins, par pièce");
    assert_eq!(entremets.parts[0].label_shown, "Matière connue");
    assert_eq!(entremets.parts[0].detail_shown, "sans purée de framboise");
    assert_eq!(
        entremets.parts[2].detail_shown,
        "sans l'étape 3, dont l'appareil est inconnu"
    );
}

#[tokio::test]
async fn cpt_14_3_ac4_a_venue_without_a_price_of_the_kwh_says_it_to_type_and_what_is_already_counted()
 {
    let set = LoadedSet::new().await;
    let venue = set.venue.ports().await;
    for price in example_data().kwh_prices {
        remove_kwh_price_inner(&venue, price.id)
            .await
            .expect("the price removed");
    }

    let tart = set
        .full_cost(TART, Labour::Included)
        .await
        .expect("the tart");

    assert_eq!(
        tart.at_least_said.as_deref(),
        Some(written("Au moins 3,70 € par pièce").as_str())
    );
    assert_eq!(
        tart.incomplete_said.as_deref(),
        Some("Le prix du kWh manque : l'énergie de chaque recette n'est pas comptée.")
    );
    assert_eq!(
        tart.causes,
        vec![ShownCause {
            label_shown: "Prix du kWh".to_string(),
            detail_shown: "réglage de l'établissement, non saisi".to_string(),
            action: CauseAction::TypeSetting {
                setting: VenueSettingShown::KwhPrice,
            },
        }]
    );
    let details: Vec<(&str, &str, &str)> = tart
        .parts
        .iter()
        .map(|part| {
            (
                part.label_shown.as_str(),
                part.detail_shown.as_str(),
                part.value_shown.as_str(),
            )
        })
        .collect();
    let lines = [
        (
            "Matière",
            written("9,60 € la fournée, au prix des offres retenues"),
            written("0,80 €"),
        ),
        (
            "Main d'oeuvre",
            written("1 h 12 de travail à 20,00 € de l'heure"),
            written("2,00 €"),
        ),
        (
            "Énergie",
            "le prix du kWh manque".to_string(),
            written("0,00 €"),
        ),
        (
            "Part de l'atelier",
            written("1 h 12 à 9,00 € de l'heure"),
            written("0,90 €"),
        ),
    ];
    assert_eq!(
        details,
        lines
            .iter()
            .map(|(label, detail, value)| (*label, detail.as_str(), value.as_str()))
            .collect::<Vec<_>>()
    );
    assert_eq!(tart.total_label_shown, "Au moins, par pièce");
    assert_eq!(tart.amount_shown, written("3,70 €"));
}

#[tokio::test]
async fn cpt_14_3_a_recipe_just_created_without_a_component_nor_a_step_has_its_panel() {
    let set = LoadedSet::new().await;
    let creation = serde_json::from_value(serde_json::json!({
        "name": "Sablé exemple",
        "yield": { "value": "10", "unit": "piece" },
        "yieldNoun": "pièces",
    }))
    .expect("a creation");
    let id = create_recipe_inner(&set.recipes.ports(), creation)
        .await
        .expect("the recipe")
        .id;
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);

    let id = Uuid::parse_str(&id).expect("an identifier");
    let shown = read_full_cost_inner(&ports, id, Labour::Included).await;

    let shown = shown.expect("the full cost of a recipe just created");
    assert_eq!(shown.parts[0].label_shown, "Matière");
    assert_eq!(
        shown.parts[0].detail_shown,
        written("0,00 € la fournée, au prix des offres retenues")
    );
}

/// The value of an argument of a command, from its JSON.
fn typed<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
    serde_json::from_value(value).unwrap_or_else(|error| panic!("an argument: {error}"))
}

/// The tea of the mockup `Boisson-tasse` (CPT-14.13), made through the commands on the example
/// data set: its category, its milk and the cup of Marché, the kettle, the recipe of one cup with
/// its tea, its sugar and its milk, its two steps, and its sales on Salon de thé and Marché.
struct TeaOfTheMockup {
    recipe: Uuid,
    category: comptoir_lib::contract::Category,
    milk: Uuid,
}

impl LoadedSet {
    async fn the_tea_of_the_mockup(&self) -> TeaOfTheMockup {
        use comptoir_example_data::{article_id, channel_id, offer_id, supplier_id};
        use comptoir_lib::commands::{
            add_component_on_its_page_inner, add_purchase_price_inner, add_step_inner,
            create_appliance_inner, create_article_inner, create_category_inner,
            sell_product_inner,
        };
        use serde_json::json;
        let purchasing = self.purchasing.ports().await;
        let recipes = self.recipes.ports();
        let venue = self.venue.ports().await;
        let category = create_category_inner(
            &recipes,
            typed(json!({ "name": "Boissons", "colour": "green", "icon": "tasse-the" })),
        )
        .await
        .expect("the category");
        let article = |name: &str, r#type: &str, unit: &str, pack: (&str, &str), amount: &str| {
            json!({
                "name": name,
                "type": r#type,
                "unit": unit,
                "firstOffer": {
                    "supplierId": supplier_id::LAITERIE.to_string(),
                    "packSize": { "value": pack.0, "unit": pack.1 },
                    "amount": amount,
                },
            })
        };
        let milk = create_article_inner(
            &purchasing,
            typed(article(
                "Lait entier",
                "ingredient",
                "millilitre",
                ("1", "litre"),
                "1,00",
            )),
        )
        .await
        .expect("the milk")
        .id;
        let cup = create_article_inner(
            &purchasing,
            typed(article(
                "Gobelet à emporter",
                "packaging",
                "piece",
                ("100", "piece"),
                "12,00",
            )),
        )
        .await
        .expect("the cup")
        .id;
        // The tea and the sugar priced again today at the same price, so that no price of the cup
        // has grown old, as the mockup draws none.
        let today = example_data().today.to_string();
        for (offer, amount) in [(offer_id::THE_VERT, "38,00"), (offer_id::SUCRE, "13,50")] {
            add_purchase_price_inner(
                &purchasing,
                offer,
                typed(json!({ "date": today, "amount": amount })),
            )
            .await
            .expect("a price of today");
        }
        let kettle = create_appliance_inner(
            &venue,
            typed(json!({ "name": "Bouilloire", "power": "2 kW", "utilisation": "100 %" })),
        )
        .await
        .expect("the kettle")
        .id;
        let recipe = create_recipe_inner(
            &recipes,
            typed(json!({
                "name": "Thé vert sencha",
                "yield": { "value": "1", "unit": "piece" },
                "yieldNoun": "tasse",
                "categoryId": category.id,
                "icon": "tasse-the",
            })),
        )
        .await
        .expect("the tea")
        .id;
        let recipe = Uuid::parse_str(&recipe).expect("an identifier");
        let lines = [
            json!({ "articleId": article_id::THE_VERT.to_string(), "quantity": { "value": "4", "unit": "gram" } }),
            json!({ "articleId": article_id::SUCRE.to_string(), "quantity": { "value": "5", "unit": "gram" }, "note": "1 morceau" }),
            json!({ "articleId": milk, "quantity": { "value": "20", "unit": "millilitre" } }),
        ];
        let mut milk_line = String::new();
        for line in lines {
            milk_line = match add_component_on_its_page_inner(&recipes, recipe, typed(line))
                .await
                .expect("a component")
            {
                ComponentOnItsPage::Ingredient(line) => line.id,
                ComponentOnItsPage::Recipe(line) => line.id,
            };
        }
        for step in [
            json!({
                "text": "Chauffer l'eau à 80 °C, pas plus, pour ne pas brûler les feuilles.",
                "applianceId": kettle,
                "applianceTime": 2,
            }),
            json!({
                "text": "Infuser 3 minutes dans la théière, retirer les feuilles et servir avec le sucre à part.",
                "workingTime": 1,
                "restingTime": 3,
            }),
        ] {
            add_step_inner(&recipes, recipe, typed(step))
                .await
                .expect("a step");
        }
        let tea = json!({ "kind": "recipe", "id": recipe.to_string() });
        sell_product_inner(
            &venue,
            channel_id::SALON_DE_THE,
            typed(json!({ "product": tea, "price": "4,50", "vatRate": "10", "packaging": [] })),
        )
        .await
        .expect("sold at the tea room");
        sell_product_inner(
            &venue,
            channel_id::MARCHE,
            typed(json!({
                "product": tea,
                "price": "3,50",
                "vatRate": "10",
                "packaging": [{ "articleId": cup, "quantityPerPiece": "1" }],
            })),
        )
        .await
        .expect("sold at the market");
        TeaOfTheMockup {
            recipe,
            category,
            milk: Uuid::parse_str(&milk_line).expect("an identifier"),
        }
    }
}

/// CPT-14.13 AC1, AC5: the tea of the mockup `Boisson-tasse` costs 0,68 € a cup with its milk,
/// and 0,66 € once the milk is on demand, which its line then says with its cost of 0,02 €; the
/// tea room's card reads 83,9 % as the mockup draws it.
#[tokio::test]
async fn cpt_14_13_the_tea_of_the_mockup_costs_0_66_a_cup_its_milk_on_demand_said_with_its_0_02() {
    use comptoir_lib::commands::{
        change_component_on_its_page_inner, read_channels_of_recipe_inner,
        read_recipe_cost_on_its_page_inner, read_recipe_on_its_page_inner, read_step_costs_inner,
    };
    let set = LoadedSet::new().await;
    let tea = set.the_tea_of_the_mockup().await;
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let costs = CostsPorts::of(&purchasing, &recipes);
    let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    let read = async || {
        serde_json::json!({
            "recipe": read_recipe_on_its_page_inner(&recipes, tea.recipe).await.expect("the tea"),
            "cost": read_recipe_cost_on_its_page_inner(&costs, tea.recipe).await.expect("its cost"),
            "fullCost": read_full_cost_inner(&ports, tea.recipe, Labour::Included).await.expect("its full cost"),
            "fullCostWithoutLabour": read_full_cost_inner(&ports, tea.recipe, Labour::LeftOut).await.expect("its full cost"),
            "stepCosts": read_step_costs_inner(&ports, tea.recipe, Labour::Included).await.expect("its steps"),
            "stepCostsWithoutLabour": read_step_costs_inner(&ports, tea.recipe, Labour::LeftOut).await.expect("its steps"),
            "channels": read_channels_of_recipe_inner(&ports, tea.recipe, Vec::new(), Labour::Included).await.expect("its channels"),
        })
    };
    let counted = read().await;
    assert_eq!(counted["fullCost"]["amountShown"], written("0,68 €"));

    let changed = change_component_on_its_page_inner(
        &recipes,
        tea.recipe,
        tea.milk,
        typed(serde_json::json!({ "onDemand": true })),
    )
    .await
    .expect("the milk on demand");

    let on_demand = read().await;
    let ComponentOnItsPage::Ingredient(milk) = &changed else {
        panic!("the milk is an ingredient");
    };
    assert_eq!(
        milk.on_demand_shown.as_deref(),
        Some("sur demande, hors coût")
    );
    assert_eq!(
        on_demand["cost"]["lines"][2]["costShown"],
        written("0,02 €")
    );
    assert_eq!(on_demand["fullCost"]["amountShown"], written("0,66 €"));
    let parts: Vec<&str> = on_demand["fullCost"]["parts"]
        .as_array()
        .expect("the parts")
        .iter()
        .map(|part| part["valueShown"].as_str().expect("a value"))
        .collect();
    assert_eq!(parts, ["0,16 €", "0,33 €", "0,02 €", "0,15 €"].map(written));
    assert_eq!(
        on_demand["channels"]["channels"][0]["margin"]["rateShown"],
        written("83,9 %")
    );
    // The answers the stage shows (apps/web/src/testing/cup-of-the-mockup.ts), written to the file
    // `COMPTOIR_DUMP_THE_TEA` names when it is set, to draw that file again.
    if let Ok(path) = std::env::var("COMPTOIR_DUMP_THE_TEA") {
        let dumped = serde_json::json!({
            "category": tea.category,
            "counted": counted,
            "onDemand": on_demand,
            "changed": changed,
        });
        std::fs::write(path, serde_json::to_string_pretty(&dumped).expect("JSON"))
            .expect("written");
    }
}
