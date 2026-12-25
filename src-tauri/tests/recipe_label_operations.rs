//! A recipe's allergens, values and label on the commands (CPT-26.19 AC1 to AC3): what
//! `read_recipe_allergens_inner`, `read_recipe_values_inner` and `read_recipe_label_inner` answer
//! for the tartelette of the example data, in memory, as the tests of `comptoir-labelling` hold
//! the set, and on SQLite, the set loaded through the use cases and the labelling's ports
//! fulfilled from Recipes and Purchasing; and the column of its technical sheet on SQLite. Every
//! word is written by the core; every recipe, article and figure is an example of a fictional
//! pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod labelling_support;

use comptoir_lib::commands::{
    read_recipe_allergens_inner, read_recipe_label_inner, read_recipe_values_inner,
};
use labelling_support::the_set::TheSet;
use labelling_support::{
    ExampleOnSqlite, GROUPS, TheVenue, VENUE, article_of_the_set, as_json, at_the_station,
    recipe_of_the_set,
};
use serde_json::{Value, json};
use uuid::Uuid;

const TARTELETTE: &str = "Tartelette citron meringuée";

fn tartelette() -> Uuid {
    recipe_of_the_set(TARTELETTE)
}

/// The words of each tag of a list.
fn shown(tags: &Value) -> Vec<&str> {
    (tags.as_array().expect("tags").iter())
        .map(|tag| tag["shown"].as_str().expect("the words of a tag"))
        .collect()
}

/// The words of the tag of each allergen of a list, and what brings it.
fn brought(allergens: &Value) -> Vec<(&str, &str)> {
    (allergens.as_array().expect("allergens").iter())
        .map(|one| {
            (
                one["tag"]["shown"].as_str().expect("its words"),
                one["broughtBy"].as_str().expect("what brings it"),
            )
        })
        .collect()
}

/// What "Contient" lists of the tartelette, "Gluten (blé)" first.
fn the_three_brought() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Gluten (blé)", "Crème citron, pâte sucrée, par farine T55"),
        (
            "Œufs",
            "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides",
        ),
        (
            "Lait",
            "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %",
        ),
    ]
}

/// The eleven the tartelette does not contain, in the order of Annex II.
const NOT_CONTAINED: [&str; 11] = [
    "Crustacés",
    "Poissons",
    "Arachides",
    "Soja",
    "Fruits à coque",
    "Céleri",
    "Moutarde",
    "Sésame",
    "Sulfites",
    "Lupin",
    "Mollusques",
];

/// The line "Incomplet" writes of the citron vert, its "Saisir" opening its sheet "Modifier".
fn the_citron_vert_to_type() -> Value {
    json!({
        "label": "Citron vert",
        "detail": "allergènes et valeurs pas saisis",
        "opens": { "kind": "article", "articleId": article_of_the_set("Citron vert").to_string() },
    })
}

/// CPT-26.19 AC2: the detail of the tartelette's allergens.
fn ac2_says_the_allergens_of_the_tartelette(read: &Value) {
    assert_eq!(
        read["text"],
        "Tirés des composants, à jour du 30 nov. 2026."
    );
    assert_eq!(read["containedShown"], "Contient, 3");
    assert_eq!(brought(&read["contained"]), the_three_brought());
    assert_eq!(read["tracesShown"], Value::Null);
    assert_eq!(read["notContainedShown"], "Ne contient pas, 11");
    assert_eq!(read["reservation"], "sous réserve de Citron vert");
    assert_eq!(shown(&read["notContained"]), NOT_CONTAINED);
    assert_eq!(read["componentsShown"], "Par composant, 1 à compléter");
    let components: Vec<(&str, &str, Vec<&str>)> = (read["components"].as_array())
        .expect("the components")
        .iter()
        .map(|component| {
            (
                component["name"].as_str().expect("its name"),
                component["kindShown"].as_str().expect("what it is"),
                shown(&component["contained"]),
            )
        })
        .collect();
    assert_eq!(
        components,
        [
            ("Crème citron", "Base", vec!["Gluten (blé)", "Œufs", "Lait"]),
            ("Pâte sucrée", "Base", vec!["Gluten (blé)", "Œufs", "Lait"]),
            ("Meringue italienne", "Base", vec!["Œufs"]),
            (
                "Beurre doux 82 %, pour les moules",
                "Ingrédient",
                vec!["Lait"]
            ),
            (
                "Citron vert, zestes",
                "Ingrédient, allergènes pas saisis",
                vec![]
            ),
        ]
    );
    assert_eq!(
        read["components"][4]["toType"],
        json!({ "kind": "article", "articleId": article_of_the_set("Citron vert").to_string() })
    );
    assert_eq!(read["components"][0]["toType"], Value::Null);
}

/// CPT-26.19 AC2: the detail of the tartelette's values.
fn ac2_says_the_values_of_the_tartelette(read: &Value) {
    assert_eq!(read["state"], "drawn");
    assert_eq!(read["text"], "Tirées des composants, cuisson comprise.");
    assert_eq!(read["table"], the_table_of_the_tartelette());
    assert_eq!(read["componentsShown"], "Par composant, une fournée");
    let components: Vec<(&str, &str, &str, Value)> = (read["components"].as_array())
        .expect("the components")
        .iter()
        .map(|component| {
            (
                component["name"].as_str().expect("its name"),
                component["quantityShown"].as_str().expect("its quantity"),
                component["tone"].as_str().expect("its tone"),
                component["energyShown"].clone(),
            )
        })
        .collect();
    assert_eq!(
        components,
        [
            (
                "Crème citron",
                "600 g",
                "plain",
                json!(format!("2{GROUPS}623 kcal"))
            ),
            (
                "Pâte sucrée",
                "360 g",
                "plain",
                json!(format!("1{GROUPS}889 kcal"))
            ),
            (
                "Meringue italienne",
                "300 g",
                "plain",
                json!(format!("1{GROUPS}265 kcal"))
            ),
            (
                "Beurre doux 82 %, pour les moules",
                "20 g",
                "plain",
                json!("149 kcal")
            ),
            ("Citron vert, zestes", "1 pièce", "warn", Value::Null),
        ]
    );
    assert_eq!(read["components"][4]["whyShown"], "valeurs pas saisies");
    assert_eq!(
        read["components"][4]["toType"],
        json!({ "kind": "article", "articleId": article_of_the_set("Citron vert").to_string() })
    );
}

/// The seven rows of the tartelette, for 100 g and for a piece of 100 g: the energy in kcal and
/// "dont saturées", as the screens write them (AL, choices 18 and 19).
fn the_table_of_the_tartelette() -> Value {
    let row = |label: &str, value: &str, muted: bool| json!({ "label": label, "values": [value, value], "muted": muted });
    json!({
        "columns": ["Pour 100 g", "Une pièce"],
        "rows": [
            row("Énergie", "494 kcal", false),
            row("Matières grasses", "27 g", false),
            row("dont saturées", "16 g", true),
            row("Glucides", "57 g", false),
            row("dont sucres", "47 g", true),
            row("Protéines", "6,3 g", false),
            row("Sel", "0,13 g", false),
        ],
    })
}

/// The list of CPT-26.8 as its runs write it, the bold words apart.
fn written(runs: &Value) -> String {
    (runs.as_array().expect("the runs").iter())
        .map(|run| {
            let text = run["text"].as_str().expect("its words");
            if run["bold"] == true {
                format!("**{text}**")
            } else {
                text.to_string()
            }
        })
        .collect()
}

/// CPT-26.19 AC3: the tab Étiquette of the tartelette, its product label as it prints.
fn ac3_says_the_label_of_the_tartelette(read: &Value) {
    assert_eq!(read["allergensShown"], "3 sur 14, tirés des composants");
    assert_eq!(brought(&read["allergens"]), the_three_brought());
    assert_eq!(read["tracesShown"], Value::Null);
    assert_eq!(
        read["values"],
        json!({
            "state": "drawn",
            "shown": "tirées des composants, cuisson comprise",
            "table": the_table_of_the_tartelette(),
        })
    );
    let label = &read["label"];
    assert_eq!(label["sizeShown"], "70 × 42,3 mm");
    assert_eq!(label["name"], TARTELETTE);
    assert_eq!(
        written(&label["list"]),
        "**Ingrédients : **crème citron (jus de citron, **beurre**, sucre, crème pâtissière \
         vanille (**œufs**, sucre, farine de **blé**), **œufs**), pâte sucrée (farine de **blé**, \
         **beurre**, sucre, **œufs**), meringue italienne (sucre, **œufs**), citron vert, \
         **beurre**."
    );
    assert_eq!(label["traces"], Value::Null);
    assert_eq!(
        label["declaration"],
        format!(
            "Pour 100 g : énergie 2{GROUPS}065 kJ / 494 kcal ; matières grasses 27 g, dont acides \
             gras saturés 16 g ; glucides 57 g, dont sucres 47 g ; protéines 6,3 g ; sel 0,13 g."
        )
    );
    assert_eq!(label["foot"], format!("{VENUE}, fait le 30 nov. 2026"));
    assert_eq!(read["toType"], json!([the_citron_vert_to_type()]));
    assert_eq!(read["notContainedShown"], "11, sous réserve de Citron vert");
    assert_eq!(shown(&read["notContained"]), NOT_CONTAINED);
}

#[tokio::test]
async fn cpt_26_19_ac2_the_details_of_the_tartelette_in_memory_say_its_allergens_and_values() {
    let set = TheSet::new();

    let allergens = as_json(read_recipe_allergens_inner(set.ports(), tartelette()).await);
    let values = as_json(read_recipe_values_inner(set.ports(), tartelette()).await);

    ac2_says_the_allergens_of_the_tartelette(&allergens.expect("the allergens"));
    ac2_says_the_values_of_the_tartelette(&values.expect("the values"));
}

#[tokio::test]
async fn cpt_26_19_ac3_the_tab_of_the_tartelette_in_memory_says_its_label_as_it_prints() {
    let set = TheSet::new();

    let read = read_recipe_label_inner(
        set.ports(),
        &TheVenue::named(VENUE),
        &at_the_station(),
        tartelette(),
    )
    .await;

    ac3_says_the_label_of_the_tartelette(&as_json(read).expect("the label"));
}

#[tokio::test]
async fn cpt_26_19_ac1_to_ac3_the_tartelette_on_sqlite_says_its_column_details_and_label() {
    let on = ExampleOnSqlite::loaded().await;

    let sheet = on.sheet(tartelette()).await;
    let allergens = on.allergens(tartelette()).await;
    let values = on.values(tartelette()).await;
    let label = on.label(tartelette()).await;

    assert_eq!(sheet["allergens"]["countShown"], "3 sur 14");
    assert_eq!(
        shown(&sheet["allergens"]["contained"]),
        ["Gluten (blé)", "Œufs", "Lait"]
    );
    assert_eq!(sheet["values"]["givenFor"], "une pièce de 100 g");
    ac2_says_the_allergens_of_the_tartelette(&allergens.expect("the allergens"));
    ac2_says_the_values_of_the_tartelette(&values.expect("the values"));
    ac3_says_the_label_of_the_tartelette(&label.expect("the label"));
}

#[tokio::test]
async fn cpt_26_19_the_tab_of_the_paris_brest_says_its_weight_after_baking_to_type() {
    let on = ExampleOnSqlite::loaded().await;
    let paris_brest = recipe_of_the_set("Paris-brest individuel");

    let label = on.label(paris_brest).await.expect("the label");

    assert_eq!(
        label["toType"],
        json!([{
            "label": "Poids après cuisson à saisir",
            "detail": "les valeurs pour 100 g l'attendent, l'étiquette les imprime sans",
            "opens": { "kind": "yield" },
        }])
    );
    assert_eq!(
        label["values"]["shown"],
        "tirées des composants, cuisson comprise ; pour 100 g, le poids après cuisson manque"
    );
    assert_eq!(label["values"]["table"]["columns"], json!(["Une pièce"]));
    assert_eq!(label["label"]["declaration"], Value::Null);
    assert_eq!(label["notContainedShown"], "11");
}

#[tokio::test]
async fn cpt_26_19_a_recipe_the_station_does_not_have_is_refused_by_each_command() {
    let on = ExampleOnSqlite::loaded().await;
    let unknown = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b9);
    let refused = json!({
        "kind": "unknown_recipe",
        "message": format!("No recipe has the identifier {unknown}."),
    });

    assert_eq!(on.allergens(unknown).await, Err(refused.clone()));
    assert_eq!(on.values(unknown).await, Err(refused.clone()));
    assert_eq!(on.label(unknown).await, Err(refused));
}
