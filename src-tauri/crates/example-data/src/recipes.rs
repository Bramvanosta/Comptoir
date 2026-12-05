//! The recipes of the pastry shop of the mockups (mockups/m1.html, Recettes, and the Prune A
//! mockups of M2): ten recipes in five categories. What the mockups show is kept as they show it:
//! the names, the categories, the yields, the components and the steps of the tart, the appliances
//! of its bases and the steps of the entremets. The rest is an example written so that each cost is
//! the one the mockups show; reference-cases.md, beside this crate's sources, writes them out.

use comptoir_kernel::{Quantity, Ratio, Unit};
use uuid::Uuid;

use crate::identifiers::{article_id, category_id, component_id, recipe_id, step_id};
use crate::shapes::{
    ExampleCategory, ExampleCategoryColour, ExampleCategoryIcon, ExampleComponent,
    ExampleIngredient, ExampleNestedRecipe, ExampleRecipe, ExampleStep, ExampleYield,
};

pub(crate) fn categories() -> Vec<ExampleCategory> {
    let category = |id, name, colour, icon| ExampleCategory {
        id,
        name,
        colour,
        icon,
    };
    vec![
        category(
            category_id::TARTES_ET_FLANS,
            "Tartes et flans",
            ExampleCategoryColour::Gold,
            ExampleCategoryIcon::Citrus,
        ),
        category(
            category_id::BISCUITS,
            "Biscuits",
            ExampleCategoryColour::Amber,
            ExampleCategoryIcon::Cookie,
        ),
        category(
            category_id::CHOUX,
            "Choux",
            ExampleCategoryColour::Copper,
            ExampleCategoryIcon::Croissant,
        ),
        category(
            category_id::ENTREMETS,
            "Entremets",
            ExampleCategoryColour::Rose,
            ExampleCategoryIcon::CakeSlice,
        ),
        category(
            category_id::BASES,
            "Bases",
            ExampleCategoryColour::Lavender,
            ExampleCategoryIcon::Layers,
        ),
    ]
}

/// A component before its identifier, which its place in its recipe gives.
enum Part {
    Ingredient {
        article_id: Uuid,
        quantity: Quantity,
        note: Option<&'static str>,
        loss: Option<Ratio>,
    },
    Nested {
        recipe_id: Uuid,
        quantity: Quantity,
    },
}

fn ingredient(article_id: Uuid, quantity: Quantity) -> Part {
    Part::Ingredient {
        article_id,
        quantity,
        note: None,
        loss: None,
    }
}

fn noted(article_id: Uuid, quantity: Quantity, note: &'static str, loss: Option<u32>) -> Part {
    Part::Ingredient {
        article_id,
        quantity,
        note: Some(note),
        loss: loss.map(Ratio::from),
    }
}

fn nested(recipe_id: Uuid, quantity: Quantity) -> Part {
    Part::Nested {
        recipe_id,
        quantity,
    }
}

/// A step before its identifier: its text and its times, none unless given.
#[derive(Default)]
struct StepOf {
    text: &'static str,
    working_time: Option<i64>,
    appliance: Option<&'static str>,
    appliance_time: Option<i64>,
    resting_time: Option<i64>,
}

fn working(text: &'static str, minutes: i64) -> StepOf {
    StepOf {
        text,
        working_time: Some(minutes),
        ..StepOf::default()
    }
}

/// A step that uses an appliance, named as the step names it, for its time.
fn using(step: StepOf, appliance: &'static str, minutes: i64) -> StepOf {
    StepOf {
        appliance: Some(appliance),
        appliance_time: Some(minutes),
        ..step
    }
}

const FOUR_VENTILE: &str = "Four ventilé";
const PLAQUE_A_INDUCTION: &str = "Plaque à induction";
const BATTEUR_MELANGEUR: &str = "Batteur mélangeur";
/// A name no appliance of the venue has: the step's energy is left out.
const FOUR_A_SOLE: &str = "Four à sole";

/// A recipe before the identifiers of its components and its steps.
struct RecipeOf {
    /// The count of the recipe in its identifier, which numbers its components and its steps.
    count: u128,
    id: Uuid,
    name: &'static str,
    category_id: Uuid,
    r#yield: ExampleYield,
    components: Vec<Part>,
    steps: Vec<StepOf>,
}

fn recipe(recipe: RecipeOf) -> ExampleRecipe {
    let count = recipe.count;
    let components = (1..)
        .zip(recipe.components)
        .map(|(position, part)| {
            let id = component_id(count, position);
            match part {
                Part::Ingredient {
                    article_id,
                    quantity,
                    note,
                    loss,
                } => ExampleComponent::Ingredient(ExampleIngredient {
                    id,
                    article_id,
                    quantity,
                    note,
                    loss,
                }),
                Part::Nested {
                    recipe_id,
                    quantity,
                } => ExampleComponent::Recipe(ExampleNestedRecipe {
                    id,
                    nested_recipe_id: recipe_id,
                    quantity,
                }),
            }
        })
        .collect();
    let steps = (1..)
        .zip(recipe.steps)
        .map(|(position, step)| ExampleStep {
            id: step_id(count, position),
            text: step.text,
            working_time: step.working_time,
            appliance: step.appliance,
            appliance_time: step.appliance_time,
            resting_time: step.resting_time,
        })
        .collect();
    ExampleRecipe {
        id: recipe.id,
        name: recipe.name,
        category_id: recipe.category_id,
        r#yield: recipe.r#yield,
        components,
        steps,
    }
}

fn grams(value: u32) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn pieces(value: u32) -> Quantity {
    Quantity::of(value, Unit::Piece)
}

const TENTHS: u32 = 10;

fn kilograms(tenths: u32) -> Quantity {
    Quantity::of(Ratio::of(tenths, TENTHS), Unit::Kilogram)
}

fn of_mass(quantity: Quantity) -> ExampleYield {
    ExampleYield {
        quantity,
        noun: None,
    }
}

fn of_pieces(count: u32, noun: &'static str) -> ExampleYield {
    ExampleYield {
        quantity: pieces(count),
        noun: Some(noun),
    }
}

const MINUTES_IN_AN_HOUR: i64 = 60;
const TWO_HOURS: i64 = 2 * MINUTES_IN_AN_HOUR;
const FOUR_HOURS: i64 = 4 * MINUTES_IN_AN_HOUR;

fn creme_patissiere() -> ExampleRecipe {
    use article_id::{FARINE, OEUFS, SUCRE};
    recipe(RecipeOf {
        count: 1,
        id: recipe_id::CREME_PATISSIERE,
        name: "Crème pâtissière vanille",
        category_id: category_id::BASES,
        r#yield: of_mass(kilograms(18)),
        components: vec![
            ingredient(OEUFS, grams(1400)),
            ingredient(SUCRE, grams(560)),
            ingredient(FARINE, grams(200)),
        ],
        steps: vec![
            working(
                "Blanchir les oeufs avec le sucre, puis ajouter la farine tamisée.",
                10,
            ),
            working(
                "Cuire en fouettant sans arrêt jusqu'à ébullition, puis une minute de plus.",
                10,
            ),
            working("Débarrasser, filmer au contact et refroidir rapidement.", 5),
        ],
    })
}

fn pate_sucree() -> ExampleRecipe {
    use article_id::{BEURRE, FARINE, OEUFS, SUCRE};
    recipe(RecipeOf {
        count: 2,
        id: recipe_id::PATE_SUCREE,
        name: "Pâte sucrée",
        category_id: category_id::BASES,
        r#yield: of_mass(kilograms(12)),
        components: vec![
            ingredient(BEURRE, grams(450)),
            ingredient(SUCRE, grams(300)),
            ingredient(OEUFS, grams(100)),
            ingredient(FARINE, grams(475)),
        ],
        steps: vec![
            working(
                "Crémer le beurre avec le sucre, ajouter les oeufs, puis la farine sans trop travailler.",
                15,
            ),
            StepOf {
                resting_time: Some(TWO_HOURS),
                ..working(
                    "Fraser la pâte, la filmer et la laisser reposer au froid.",
                    5,
                )
            },
        ],
    })
}

fn creme_citron() -> ExampleRecipe {
    use article_id::{BEURRE, CITRON_JAUNE, OEUFS, SUCRE};
    recipe(RecipeOf {
        count: 3,
        id: recipe_id::CREME_CITRON,
        name: "Crème citron",
        category_id: category_id::BASES,
        r#yield: of_mass(kilograms(15)),
        components: vec![
            noted(CITRON_JAUNE, pieces(10), "jus et zestes", Some(50)),
            nested(recipe_id::CREME_PATISSIERE, grams(360)),
            ingredient(BEURRE, grams(460)),
            ingredient(SUCRE, grams(400)),
            ingredient(OEUFS, grams(225)),
        ],
        steps: vec![
            working("Zester et presser les citrons.", 10),
            using(
                working(
                    "Cuire le jus avec le sucre et les oeufs jusqu'à ce que la crème nappe, puis lisser la crème pâtissière dedans.",
                    10,
                ),
                PLAQUE_A_INDUCTION,
                10,
            ),
            StepOf {
                resting_time: Some(TWO_HOURS),
                ..working(
                    "Incorporer le beurre en morceaux au mixeur, filmer au contact et réserver au froid.",
                    5,
                )
            },
        ],
    })
}

fn meringue() -> ExampleRecipe {
    use article_id::{OEUFS, SUCRE};
    recipe(RecipeOf {
        count: 4,
        id: recipe_id::MERINGUE,
        name: "Meringue italienne",
        category_id: category_id::BASES,
        r#yield: of_mass(grams(600)),
        components: vec![ingredient(SUCRE, grams(500)), ingredient(OEUFS, grams(375))],
        steps: vec![
            using(
                working("Cuire le sucre avec un peu d'eau jusqu'à 118 °C.", 10),
                PLAQUE_A_INDUCTION,
                10,
            ),
            using(
                working(
                    "Verser le sucre cuit en filet sur les blancs montés, puis fouetter jusqu'à ce qu'elle tiédisse.",
                    18,
                ),
                BATTEUR_MELANGEUR,
                15,
            ),
        ],
    })
}

/// The tart of the mockups, as its page shows it in editing and as its technical sheet.
fn tartelette() -> ExampleRecipe {
    use article_id::{BEURRE, CITRON_VERT};
    recipe(RecipeOf {
        count: 5,
        id: recipe_id::TARTELETTE,
        name: "Tartelette citron meringuée",
        category_id: category_id::TARTES_ET_FLANS,
        r#yield: of_pieces(12, "pièces"),
        components: vec![
            nested(recipe_id::CREME_CITRON, grams(600)),
            nested(recipe_id::PATE_SUCREE, grams(360)),
            nested(recipe_id::MERINGUE, grams(300)),
            noted(BEURRE, grams(20), "pour les moules", None),
            noted(CITRON_VERT, pieces(1), "zestes", Some(60)),
        ],
        steps: vec![
            working(
                "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm en chassant l'air dans les angles, puis araser le bord au couteau. Piquer le fond.",
                15,
            ),
            StepOf {
                text: "Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler à la sortie du four et laisser refroidir sur grille.",
                appliance: Some(FOUR_VENTILE),
                appliance_time: Some(25),
                ..StepOf::default()
            },
            working(
                "Détendre la crème citron au fouet pour la lisser. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.",
                10,
            ),
            StepOf {
                text: "Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement.",
                resting_time: Some(TWO_HOURS),
                ..StepOf::default()
            },
            working(
                "Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau en gardant la flamme en mouvement.",
                15,
            ),
            StepOf {
                text: "Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.",
                ..StepOf::default()
            },
        ],
    })
}

fn flan() -> ExampleRecipe {
    use article_id::{OEUFS, SUCRE};
    recipe(RecipeOf {
        count: 6,
        id: recipe_id::FLAN,
        name: "Flan vanille",
        category_id: category_id::TARTES_ET_FLANS,
        r#yield: of_pieces(8, "parts"),
        components: vec![
            nested(recipe_id::CREME_PATISSIERE, grams(720)),
            ingredient(OEUFS, grams(410)),
            ingredient(SUCRE, grams(100)),
        ],
        steps: vec![
            working(
                "Détendre la crème pâtissière au fouet avec les oeufs et le sucre, puis garnir le cercle chemisé.",
                10,
            ),
            using(
                StepOf {
                    text: "Cuire à 170 °C, four ventilé, jusqu'à ce que le dessus soit bien coloré.",
                    ..StepOf::default()
                },
                FOUR_VENTILE,
                50,
            ),
            StepOf {
                text: "Laisser refroidir, puis réserver au froid avant de découper.",
                resting_time: Some(FOUR_HOURS),
                ..StepOf::default()
            },
        ],
    })
}

fn cookie() -> ExampleRecipe {
    use article_id::{BEURRE, CHOCOLAT, FARINE, OEUFS, SUCRE};
    recipe(RecipeOf {
        count: 7,
        id: recipe_id::COOKIE,
        name: "Cookie chocolat noisette",
        category_id: category_id::BISCUITS,
        r#yield: of_pieces(24, "pièces"),
        components: vec![
            ingredient(BEURRE, grams(330)),
            ingredient(SUCRE, grams(200)),
            ingredient(FARINE, grams(400)),
            ingredient(OEUFS, grams(200)),
            ingredient(CHOCOLAT, grams(350)),
        ],
        steps: vec![
            working(
                "Crémer le beurre avec le sucre, ajouter les oeufs, la farine, puis le chocolat concassé.",
                15,
            ),
            working("Bouler la pâte en pièces de 75 g sur les plaques.", 12),
            using(
                StepOf {
                    text: "Cuire à 175 °C, four ventilé, en gardant le coeur moelleux.",
                    ..StepOf::default()
                },
                FOUR_VENTILE,
                12,
            ),
        ],
    })
}

fn financier() -> ExampleRecipe {
    use article_id::{BEURRE, FARINE, OEUFS, SUCRE};
    recipe(RecipeOf {
        count: 8,
        id: recipe_id::FINANCIER,
        name: "Financier noisette",
        category_id: category_id::BISCUITS,
        r#yield: of_pieces(30, "pièces"),
        components: vec![
            ingredient(BEURRE, grams(500)),
            ingredient(SUCRE, grams(560)),
            ingredient(FARINE, grams(200)),
            ingredient(OEUFS, grams(600)),
        ],
        steps: vec![
            working(
                "Cuire le beurre noisette, puis le verser tiède sur le sucre, la farine et les oeufs mélangés.",
                12,
            ),
            working("Garnir les moules à la poche.", 14),
            using(
                StepOf {
                    text: "Cuire à 180 °C, four ventilé, jusqu'à ce que les bords dorent.",
                    ..StepOf::default()
                },
                FOUR_VENTILE,
                15,
            ),
        ],
    })
}

fn paris_brest() -> ExampleRecipe {
    use article_id::{BEURRE, FARINE, OEUFS};
    recipe(RecipeOf {
        count: 9,
        id: recipe_id::PARIS_BREST,
        name: "Paris-brest individuel",
        category_id: category_id::CHOUX,
        r#yield: of_pieces(10, "pièces"),
        components: vec![
            nested(recipe_id::CREME_PATISSIERE, grams(360)),
            ingredient(BEURRE, grams(450)),
            ingredient(FARINE, grams(200)),
            ingredient(OEUFS, grams(850)),
        ],
        steps: vec![
            working(
                "Porter le beurre à ébullition avec l'eau, dessécher la farine, puis incorporer les oeufs.",
                15,
            ),
            using(
                working(
                    "Pocher dix couronnes et les cuire à 170 °C, four ventilé, sans ouvrir la porte.",
                    10,
                ),
                FOUR_VENTILE,
                40,
            ),
            working(
                "Couper les couronnes refroidies et les garnir de crème pâtissière.",
                8,
            ),
        ],
    })
}

/// The entremets of the mockups whose cost is incomplete: its purée de framboise has no offer and
/// its third step names "Four à sole", which no appliance of the venue is.
fn entremets() -> ExampleRecipe {
    use article_id::{CHOCOLAT, FARINE, OEUFS, PUREE_DE_FRAMBOISE, SUCRE};
    recipe(RecipeOf {
        count: 10,
        id: recipe_id::ENTREMETS,
        name: "Entremets framboise pistache",
        category_id: category_id::ENTREMETS,
        r#yield: of_pieces(2, "entremets"),
        components: vec![
            ingredient(CHOCOLAT, grams(980)),
            ingredient(SUCRE, grams(320)),
            ingredient(FARINE, grams(200)),
            ingredient(OEUFS, grams(800)),
            ingredient(PUREE_DE_FRAMBOISE, grams(400)),
        ],
        steps: vec![
            working(
                "Mixer la purée de framboise avec le sucre, chauffer à 40 °C et incorporer la gélatine.",
                15,
            ),
            working(
                "Monter les oeufs avec le sucre, puis incorporer la farine et le chocolat fondu.",
                15,
            ),
            using(
                StepOf {
                    text: "Cuire le biscuit au four à sole, 35 min à 170 °C.",
                    ..StepOf::default()
                },
                FOUR_A_SOLE,
                35,
            ),
        ],
    })
}

pub(crate) fn recipes() -> Vec<ExampleRecipe> {
    vec![
        creme_patissiere(),
        pate_sucree(),
        creme_citron(),
        meringue(),
        tartelette(),
        flan(),
        cookie(),
        financier(),
        paris_brest(),
        entremets(),
    ]
}
