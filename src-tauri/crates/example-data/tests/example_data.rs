//! The example data set holds what the TypeScript set held and what the mockups show, and its
//! reference cases are written from it; every rule of the domain the loading command meets accepts
//! it. The cases of `example-data.test.ts` and `domain-rules.test.ts`, one test each.

use comptoir_example_data::{
    ExampleArticle, ExampleComponent, ExampleData, ExampleOffer, ExamplePurchasePrice,
    ExampleRecipe, ReferenceCase, ReferenceLine, example_data, reference_cases,
};
use comptoir_kernel::{
    Amount, BigInt, CalendarDay, Duration, Quantity, Ratio, Sign, Unit, UnitPrice,
};
use uuid::Uuid;

/// The TypeScript set as it was when it was removed (CPT-08.6), written one object a line in the
/// order of the set: every identifier, name and figure, a ratio as `numerator/denominator`, `-` for
/// none.
const THE_TYPESCRIPT_SET: &str = r#"
venue | Pâtisserie exemple | Europe/Paris
today | 2026-11-30
supplier | 10000000-0000-4000-8000-000000000001 | Grossiste exemple | Livraison le mardi et le vendredi
supplier | 10000000-0000-4000-8000-000000000002 | Laiterie exemple | Minimum de commande : 60 €
supplier | 10000000-0000-4000-8000-000000000003 | Minoterie exemple | -
supplier | 10000000-0000-4000-8000-000000000004 | Primeur exemple | Au marché, le jeudi
supplier | 10000000-0000-4000-8000-000000000005 | Chocolatier exemple | -
supplier | 10000000-0000-4000-8000-000000000006 | Emballages exemple | -
article | 20000000-0000-4000-8000-000000000001 | Citron vert | ingredient | gram | 80 gram
article | 20000000-0000-4000-8000-000000000002 | Beurre doux 82 % | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000003 | Farine T55 | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000004 | Sucre semoule | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000005 | Oeufs entiers liquides | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000006 | Citron jaune | ingredient | gram | 125 gram
article | 20000000-0000-4000-8000-000000000007 | Chocolat noir 64 % | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000008 | Boîte à tartelette | packaging | piece | -
article | 20000000-0000-4000-8000-000000000009 | Thé vert en vrac | resold_as_it_is | gram | -
offer | 30000000-0000-4000-8000-000000000001 | 20000000-0000-4000-8000-000000000002 | 10000000-0000-4000-8000-000000000002 | 1 kilogram | plaque | preferred
offer | 30000000-0000-4000-8000-000000000002 | 20000000-0000-4000-8000-000000000002 | 10000000-0000-4000-8000-000000000001 | 10 kilogram | carton | not preferred
offer | 30000000-0000-4000-8000-000000000003 | 20000000-0000-4000-8000-000000000003 | 10000000-0000-4000-8000-000000000003 | 25 kilogram | sac | preferred
offer | 30000000-0000-4000-8000-000000000004 | 20000000-0000-4000-8000-000000000004 | 10000000-0000-4000-8000-000000000001 | 10 kilogram | sac | preferred
offer | 30000000-0000-4000-8000-000000000005 | 20000000-0000-4000-8000-000000000005 | 10000000-0000-4000-8000-000000000001 | 2 kilogram | bidon | preferred
offer | 30000000-0000-4000-8000-000000000006 | 20000000-0000-4000-8000-000000000006 | 10000000-0000-4000-8000-000000000004 | 5 kilogram | cagette | preferred
offer | 30000000-0000-4000-8000-000000000007 | 20000000-0000-4000-8000-000000000007 | 10000000-0000-4000-8000-000000000005 | 5 kilogram | sac | preferred
offer | 30000000-0000-4000-8000-000000000008 | 20000000-0000-4000-8000-000000000008 | 10000000-0000-4000-8000-000000000006 | 100 piece | lot | preferred
offer | 30000000-0000-4000-8000-000000000009 | 20000000-0000-4000-8000-000000000009 | 10000000-0000-4000-8000-000000000001 | 1 kilogram | sachet | preferred
purchase price | 40000000-0000-4000-8000-000000000001 | 30000000-0000-4000-8000-000000000001 | 2026-09-04 | 179/20 €
purchase price | 40000000-0000-4000-8000-000000000002 | 30000000-0000-4000-8000-000000000001 | 2026-10-02 | 91/10 €
purchase price | 40000000-0000-4000-8000-000000000003 | 30000000-0000-4000-8000-000000000001 | 2026-11-12 | 47/5 €
purchase price | 40000000-0000-4000-8000-000000000004 | 30000000-0000-4000-8000-000000000002 | 2026-10-20 | 89 €
purchase price | 40000000-0000-4000-8000-000000000005 | 30000000-0000-4000-8000-000000000002 | 2026-12-01 | 91 €
purchase price | 40000000-0000-4000-8000-000000000006 | 30000000-0000-4000-8000-000000000003 | 2026-11-03 | 23 €
purchase price | 40000000-0000-4000-8000-000000000007 | 30000000-0000-4000-8000-000000000004 | 2026-11-03 | 27/2 €
purchase price | 40000000-0000-4000-8000-000000000008 | 30000000-0000-4000-8000-000000000005 | 2026-10-20 | 46/5 €
purchase price | 40000000-0000-4000-8000-000000000009 | 30000000-0000-4000-8000-000000000006 | 2026-11-17 | 16 €
purchase price | 40000000-0000-4000-8000-000000000010 | 30000000-0000-4000-8000-000000000007 | 2026-10-02 | 74 €
purchase price | 40000000-0000-4000-8000-000000000011 | 30000000-0000-4000-8000-000000000008 | 2026-09-08 | 28 €
purchase price | 40000000-0000-4000-8000-000000000012 | 30000000-0000-4000-8000-000000000009 | 2026-09-08 | 38 €
category | 50000000-0000-4000-8000-000000000001 | Tartes et flans | gold | citrus
category | 50000000-0000-4000-8000-000000000002 | Biscuits | amber | cookie
category | 50000000-0000-4000-8000-000000000003 | Choux | copper | croissant
category | 50000000-0000-4000-8000-000000000004 | Entremets | rose | cake-slice
category | 50000000-0000-4000-8000-000000000005 | Bases | lavender | layers
recipe | 60000000-0000-4000-8000-000000000001 | Crème pâtissière vanille | 50000000-0000-4000-8000-000000000005 | 9/5 kilogram | -
ingredient | 70000000-0000-4000-8000-000000000101 | 20000000-0000-4000-8000-000000000005 | 1400 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000102 | 20000000-0000-4000-8000-000000000004 | 560 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000103 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
step | 80000000-0000-4000-8000-000000000101 | Blanchir les oeufs avec le sucre, puis ajouter la farine tamisée. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000102 | Cuire en fouettant sans arrêt jusqu'à ébullition, puis une minute de plus. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000103 | Débarrasser, filmer au contact et refroidir rapidement. | 5 | - | - | -
recipe | 60000000-0000-4000-8000-000000000002 | Pâte sucrée | 50000000-0000-4000-8000-000000000005 | 6/5 kilogram | -
ingredient | 70000000-0000-4000-8000-000000000201 | 20000000-0000-4000-8000-000000000002 | 450 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000202 | 20000000-0000-4000-8000-000000000004 | 300 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000203 | 20000000-0000-4000-8000-000000000005 | 100 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000204 | 20000000-0000-4000-8000-000000000003 | 475 gram | - | -
step | 80000000-0000-4000-8000-000000000201 | Crémer le beurre avec le sucre, ajouter les oeufs, puis la farine sans trop travailler. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000202 | Fraser la pâte, la filmer et la laisser reposer au froid. | 5 | - | - | 120
recipe | 60000000-0000-4000-8000-000000000003 | Crème citron | 50000000-0000-4000-8000-000000000005 | 3/2 kilogram | -
ingredient | 70000000-0000-4000-8000-000000000301 | 20000000-0000-4000-8000-000000000006 | 10 piece | jus et zestes | 50
nested recipe | 70000000-0000-4000-8000-000000000302 | 60000000-0000-4000-8000-000000000001 | 360 gram
ingredient | 70000000-0000-4000-8000-000000000303 | 20000000-0000-4000-8000-000000000002 | 460 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000304 | 20000000-0000-4000-8000-000000000004 | 400 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000305 | 20000000-0000-4000-8000-000000000005 | 225 gram | - | -
step | 80000000-0000-4000-8000-000000000301 | Zester et presser les citrons. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000302 | Cuire le jus avec le sucre et les oeufs jusqu'à ce que la crème nappe, puis lisser la crème pâtissière dedans. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000303 | Incorporer le beurre en morceaux au mixeur, filmer au contact et réserver au froid. | 5 | - | - | 120
recipe | 60000000-0000-4000-8000-000000000004 | Meringue italienne | 50000000-0000-4000-8000-000000000005 | 600 gram | -
ingredient | 70000000-0000-4000-8000-000000000401 | 20000000-0000-4000-8000-000000000004 | 500 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000402 | 20000000-0000-4000-8000-000000000005 | 375 gram | - | -
step | 80000000-0000-4000-8000-000000000401 | Cuire le sucre avec un peu d'eau jusqu'à 118 °C. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000402 | Verser le sucre cuit en filet sur les blancs montés, puis fouetter jusqu'à ce qu'elle tiédisse. | 18 | - | - | -
recipe | 60000000-0000-4000-8000-000000000005 | Tartelette citron meringuée | 50000000-0000-4000-8000-000000000001 | 12 piece | pièces
nested recipe | 70000000-0000-4000-8000-000000000501 | 60000000-0000-4000-8000-000000000003 | 600 gram
nested recipe | 70000000-0000-4000-8000-000000000502 | 60000000-0000-4000-8000-000000000002 | 360 gram
nested recipe | 70000000-0000-4000-8000-000000000503 | 60000000-0000-4000-8000-000000000004 | 300 gram
ingredient | 70000000-0000-4000-8000-000000000504 | 20000000-0000-4000-8000-000000000002 | 20 gram | pour les moules | -
ingredient | 70000000-0000-4000-8000-000000000505 | 20000000-0000-4000-8000-000000000001 | 1 piece | zestes | 60
step | 80000000-0000-4000-8000-000000000501 | Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm en chassant l'air dans les angles, puis araser le bord au couteau. Piquer le fond. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000502 | Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler à la sortie du four et laisser refroidir sur grille. | - | Four ventilé | 25 | -
step | 80000000-0000-4000-8000-000000000503 | Détendre la crème citron au fouet pour la lisser. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000504 | Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement. | - | - | - | 120
step | 80000000-0000-4000-8000-000000000505 | Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau en gardant la flamme en mouvement. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000506 | Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette. | - | - | - | -
recipe | 60000000-0000-4000-8000-000000000006 | Flan vanille | 50000000-0000-4000-8000-000000000001 | 8 piece | parts
nested recipe | 70000000-0000-4000-8000-000000000601 | 60000000-0000-4000-8000-000000000001 | 720 gram
ingredient | 70000000-0000-4000-8000-000000000602 | 20000000-0000-4000-8000-000000000005 | 410 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000603 | 20000000-0000-4000-8000-000000000004 | 100 gram | - | -
recipe | 60000000-0000-4000-8000-000000000007 | Cookie chocolat noisette | 50000000-0000-4000-8000-000000000002 | 24 piece | pièces
ingredient | 70000000-0000-4000-8000-000000000701 | 20000000-0000-4000-8000-000000000002 | 330 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000702 | 20000000-0000-4000-8000-000000000004 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000703 | 20000000-0000-4000-8000-000000000003 | 400 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000704 | 20000000-0000-4000-8000-000000000005 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000705 | 20000000-0000-4000-8000-000000000007 | 350 gram | - | -
recipe | 60000000-0000-4000-8000-000000000008 | Financier noisette | 50000000-0000-4000-8000-000000000002 | 30 piece | pièces
ingredient | 70000000-0000-4000-8000-000000000801 | 20000000-0000-4000-8000-000000000002 | 500 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000802 | 20000000-0000-4000-8000-000000000004 | 560 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000803 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000804 | 20000000-0000-4000-8000-000000000005 | 600 gram | - | -
recipe | 60000000-0000-4000-8000-000000000009 | Paris-brest individuel | 50000000-0000-4000-8000-000000000003 | 10 piece | pièces
nested recipe | 70000000-0000-4000-8000-000000000901 | 60000000-0000-4000-8000-000000000001 | 360 gram
ingredient | 70000000-0000-4000-8000-000000000902 | 20000000-0000-4000-8000-000000000002 | 450 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000903 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000904 | 20000000-0000-4000-8000-000000000005 | 850 gram | - | -
recipe | 60000000-0000-4000-8000-000000000010 | Entremets framboise pistache | 50000000-0000-4000-8000-000000000004 | 2 piece | entremets
ingredient | 70000000-0000-4000-8000-000000001001 | 20000000-0000-4000-8000-000000000007 | 980 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001002 | 20000000-0000-4000-8000-000000000004 | 320 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001003 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001004 | 20000000-0000-4000-8000-000000000005 | 800 gram | - | -
"#;

/// The set written as `THE_TYPESCRIPT_SET` writes it.
fn written(data: &ExampleData) -> Vec<String> {
    fn or_none<T: ToString>(value: Option<T>) -> String {
        value.map_or_else(|| "-".to_string(), |value| value.to_string())
    }
    let quantity = |q: &Quantity| format!("{} {}", q.value(), q.unit().name());
    let mut lines = vec![
        format!("venue | {} | {}", data.venue.name, data.venue.time_zone),
        format!("today | {}", data.today),
    ];
    for supplier in &data.suppliers {
        lines.push(format!(
            "supplier | {} | {} | {}",
            supplier.id,
            supplier.name,
            or_none(supplier.note)
        ));
    }
    for article in &data.articles {
        lines.push(format!(
            "article | {} | {} | {} | {} | {}",
            article.id,
            article.name,
            article.r#type.key(),
            article.unit.name(),
            or_none(article.piece_weight.as_ref().map(quantity))
        ));
    }
    for offer in &data.offers {
        lines.push(format!(
            "offer | {} | {} | {} | {} | {} | {}",
            offer.id,
            offer.article_id,
            offer.supplier_id,
            quantity(&offer.pack_size),
            offer.pack_name,
            if offer.is_preferred {
                "preferred"
            } else {
                "not preferred"
            }
        ));
    }
    for price in &data.purchase_prices {
        lines.push(format!(
            "purchase price | {} | {} | {} | {} €",
            price.id,
            price.offer_id,
            price.date,
            price.amount.euros()
        ));
    }
    for category in &data.categories {
        lines.push(format!(
            "category | {} | {} | {} | {}",
            category.id,
            category.name,
            category.colour.key(),
            category.icon.key()
        ));
    }
    for recipe in &data.recipes {
        lines.push(format!(
            "recipe | {} | {} | {} | {} | {}",
            recipe.id,
            recipe.name,
            recipe.category_id,
            quantity(&recipe.r#yield.quantity),
            or_none(recipe.r#yield.noun)
        ));
        for component in &recipe.components {
            lines.push(match component {
                ExampleComponent::Ingredient(ingredient) => format!(
                    "ingredient | {} | {} | {} | {} | {}",
                    ingredient.id,
                    ingredient.article_id,
                    quantity(&ingredient.quantity),
                    or_none(ingredient.note),
                    or_none(ingredient.loss.as_ref())
                ),
                ExampleComponent::Recipe(nested) => format!(
                    "nested recipe | {} | {} | {}",
                    nested.id,
                    nested.nested_recipe_id,
                    quantity(&nested.quantity)
                ),
            });
        }
        for step in &recipe.steps {
            lines.push(format!(
                "step | {} | {} | {} | {} | {} | {}",
                step.id,
                step.text,
                or_none(step.working_time),
                or_none(step.appliance),
                or_none(step.appliance_time),
                or_none(step.resting_time)
            ));
        }
    }
    lines
}

#[test]
fn the_set_holds_what_the_typescript_set_holds_the_same_identifiers_names_and_figures() {
    let expected: Vec<&str> = THE_TYPESCRIPT_SET.trim().lines().collect();

    assert_eq!(written(&example_data()), expected);
}

// How the tests read the set: what a person reads of it on a screen, found by name.

const CENTS_IN_A_EURO: i32 = 100;

/// An amount as a French screen shows it, such as `0,77 €`.
fn shown(amount: &Amount) -> String {
    let cents = amount.rounded_to_cents();
    let hundred = BigInt::from(CENTS_IN_A_EURO);
    format!(
        "{},{:0>2} €",
        &cents / &hundred,
        (&cents % &hundred).to_string()
    )
}

/// The ratio an example writes, such as `ratio("1,2")`.
fn ratio(text: &str) -> Ratio {
    Ratio::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn found<'set, T>(value: Option<&'set T>, what: &str) -> &'set T {
    value.unwrap_or_else(|| panic!("the example data has no {what}"))
}

fn article_named<'set>(data: &'set ExampleData, name: &str) -> &'set ExampleArticle {
    found(
        data.articles.iter().find(|article| article.name == name),
        &format!("article {name}"),
    )
}

fn recipe_named<'set>(data: &'set ExampleData, name: &str) -> &'set ExampleRecipe {
    found(
        data.recipes.iter().find(|recipe| recipe.name == name),
        &format!("recipe {name}"),
    )
}

fn name_of(data: &ExampleData, id: Uuid) -> &'static str {
    let names = data
        .suppliers
        .iter()
        .map(|s| (s.id, s.name))
        .chain(data.articles.iter().map(|a| (a.id, a.name)))
        .chain(data.recipes.iter().map(|r| (r.id, r.name)))
        .chain(data.categories.iter().map(|c| (c.id, c.name)));
    names
        .into_iter()
        .find_map(|(object, name)| (object == id).then_some(name))
        .unwrap_or_else(|| panic!("the example data has no object {id}"))
}

/// The name of what a component is a quantity of: its article or its nested recipe.
fn component_name(data: &ExampleData, component: &ExampleComponent) -> &'static str {
    match component {
        ExampleComponent::Ingredient(ingredient) => name_of(data, ingredient.article_id),
        ExampleComponent::Recipe(nested) => name_of(data, nested.nested_recipe_id),
    }
}

fn offers_of(data: &ExampleData, article_id: Uuid) -> Vec<&ExampleOffer> {
    data.offers
        .iter()
        .filter(|offer| offer.article_id == article_id)
        .collect()
}

fn prices_of(data: &ExampleData, offer_id: Uuid) -> Vec<&ExamplePurchasePrice> {
    data.purchase_prices
        .iter()
        .filter(|price| price.offer_id == offer_id)
        .collect()
}

/// The current price of an offer: the latest dated on the set's today or before.
fn current_price_of<'set>(
    data: &'set ExampleData,
    offer: &ExampleOffer,
) -> Option<&'set ExamplePurchasePrice> {
    prices_of(data, offer.id)
        .into_iter()
        .filter(|price| price.date.compare(&data.today) != Sign::Positive)
        .max_by(|first, second| first.date.compare(&second.date).into())
}

fn preferred_offer_of(data: &ExampleData, article_id: Uuid) -> Option<&ExampleOffer> {
    offers_of(data, article_id)
        .into_iter()
        .find(|offer| offer.is_preferred)
}

/// What one unit costs at the current price of an offer.
fn unit_price_of(data: &ExampleData, offer: &ExampleOffer) -> Option<UnitPrice> {
    let price = current_price_of(data, offer)?;
    Some(
        UnitPrice::of(&price.amount, &offer.pack_size)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
    )
}

fn is_mass(unit: Unit) -> bool {
    matches!(unit, Unit::Gram | Unit::Kilogram)
}

/// The amount of one of a unit price's unit as a screen gives it: per kilogram for a mass.
fn per_unit_shown(unit_price: &UnitPrice) -> Amount {
    let unit = if is_mass(unit_price.unit()) {
        Unit::Kilogram
    } else {
        unit_price.unit()
    };
    unit_price
        .amount_for(&Quantity::of(1, unit), None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// A unit price, per kilogram for a mass, as a screen of Achats shows it: `9,40 € / kg`.
fn shown_per_unit(unit_price: &UnitPrice) -> String {
    let unit = if is_mass(unit_price.unit()) {
        "kg"
    } else {
        "pièce"
    };
    format!("{} / {unit}", shown(&per_unit_shown(unit_price)))
}

fn case_of<'cases>(cases: &'cases [ReferenceCase], recipe: &str) -> &'cases ReferenceCase {
    found(
        cases.iter().find(|case| case.recipe == recipe),
        &format!("reference case of {recipe}"),
    )
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The figures of the mockups of M1 (mockups/m1.html), copied by hand.

/// Achats, Articles: name, type, then the supplier, the pack, the unit price and the day it
/// counts from of the preferred offer.
type ArticleOfTheMockup = (
    &'static str,
    &'static str,
    Option<(&'static str, &'static str, &'static str, &'static str)>,
);
const ARTICLES_OF_THE_MOCKUP: [ArticleOfTheMockup; 9] = [
    ("Citron vert", "ingredient", None),
    (
        "Beurre doux 82 %",
        "ingredient",
        Some(("Laiterie exemple", "plaque", "9,40 € / kg", "2026-11-12")),
    ),
    (
        "Farine T55",
        "ingredient",
        Some(("Minoterie exemple", "sac", "0,92 € / kg", "2026-11-03")),
    ),
    (
        "Sucre semoule",
        "ingredient",
        Some(("Grossiste exemple", "sac", "1,35 € / kg", "2026-11-03")),
    ),
    (
        "Oeufs entiers liquides",
        "ingredient",
        Some(("Grossiste exemple", "bidon", "4,60 € / kg", "2026-10-20")),
    ),
    (
        "Citron jaune",
        "ingredient",
        Some(("Primeur exemple", "cagette", "3,20 € / kg", "2026-11-17")),
    ),
    (
        "Chocolat noir 64 %",
        "ingredient",
        Some(("Chocolatier exemple", "sac", "14,80 € / kg", "2026-10-02")),
    ),
    (
        "Boîte à tartelette",
        "packaging",
        Some(("Emballages exemple", "lot", "0,28 € / pièce", "2026-09-08")),
    ),
    (
        "Thé vert en vrac",
        "resold_as_it_is",
        Some(("Grossiste exemple", "sachet", "38,00 € / kg", "2026-09-08")),
    ),
];

/// Achats, Fournisseurs: name, note and number of offers.
const SUPPLIERS_OF_THE_MOCKUP: [(&str, Option<&str>, usize); 6] = [
    (
        "Grossiste exemple",
        Some("Livraison le mardi et le vendredi"),
        4,
    ),
    ("Laiterie exemple", Some("Minimum de commande : 60 €"), 1),
    ("Minoterie exemple", None, 1),
    ("Primeur exemple", Some("Au marché, le jeudi"), 1),
    ("Chocolatier exemple", None, 1),
    ("Emballages exemple", None, 1),
];

/// Recettes: the categories in their order, with their colour and their icon.
const CATEGORIES_OF_THE_MOCKUP: [(&str, &str, &str); 5] = [
    ("Tartes et flans", "gold", "citrus"),
    ("Biscuits", "amber", "cookie"),
    ("Choux", "copper", "croissant"),
    ("Entremets", "rose", "cake-slice"),
    ("Bases", "lavender", "layers"),
];

/// Recettes: name, category, yield, noun of a piece, material cost per unit as a tile shows it.
type RecipeOfTheMockup = (
    &'static str,
    &'static str,
    &'static str,
    Unit,
    Option<&'static str>,
    &'static str,
);
const RECIPES_OF_THE_MOCKUP: [RecipeOfTheMockup; 10] = [
    (
        "Tartelette citron meringuée",
        "Tartes et flans",
        "12",
        Unit::Piece,
        Some("pièces"),
        "0,77 €",
    ),
    (
        "Flan vanille",
        "Tartes et flans",
        "8",
        Unit::Piece,
        Some("parts"),
        "0,62 €",
    ),
    (
        "Cookie chocolat noisette",
        "Biscuits",
        "24",
        Unit::Piece,
        Some("pièces"),
        "0,41 €",
    ),
    (
        "Financier noisette",
        "Biscuits",
        "30",
        Unit::Piece,
        Some("pièces"),
        "0,28 €",
    ),
    (
        "Paris-brest individuel",
        "Choux",
        "10",
        Unit::Piece,
        Some("pièces"),
        "0,98 €",
    ),
    (
        "Entremets framboise pistache",
        "Entremets",
        "2",
        Unit::Piece,
        Some("entremets"),
        "9,40 €",
    ),
    (
        "Pâte sucrée",
        "Bases",
        "1,2",
        Unit::Kilogram,
        None,
        "4,61 €",
    ),
    (
        "Crème citron",
        "Bases",
        "1,5",
        Unit::Kilogram,
        None,
        "10,25 €",
    ),
    (
        "Meringue italienne",
        "Bases",
        "600",
        Unit::Gram,
        None,
        "4,00 €",
    ),
    (
        "Crème pâtissière vanille",
        "Bases",
        "1,8",
        Unit::Kilogram,
        None,
        "4,10 €",
    ),
];

/// The tart in editing and on its technical sheet: its components (name, quantity and unit, note,
/// loss), then the times of its steps (working, appliance, appliance time, resting).
type ComponentOfTheTart = (&'static str, u32, Unit, Option<&'static str>, Option<u32>);
const COMPONENTS_OF_THE_TART: [ComponentOfTheTart; 5] = [
    ("Crème citron", 600, Unit::Gram, None, None),
    ("Pâte sucrée", 360, Unit::Gram, None, None),
    ("Meringue italienne", 300, Unit::Gram, None, None),
    (
        "Beurre doux 82 %",
        20,
        Unit::Gram,
        Some("pour les moules"),
        None,
    ),
    ("Citron vert", 1, Unit::Piece, Some("zestes"), Some(60)),
];
type TimesOfAStep = (Option<i64>, Option<&'static str>, Option<i64>, Option<i64>);
const TIMES_OF_THE_TART_STEPS: [TimesOfAStep; 6] = [
    (Some(15), None, None, None),
    (None, Some("Four ventilé"), Some(25), None),
    (Some(10), None, None, None),
    (None, None, None, Some(120)),
    (Some(15), None, None, None),
    (None, None, None, None),
];

// CPT-05.5 AC1: the set holds the recipes, articles and suppliers of the mockups.

#[test]
fn holds_the_nine_articles_each_with_its_preferred_offer_and_its_current_price() {
    let data = example_data();
    let read: Vec<Vec<String>> = data
        .articles
        .iter()
        .map(|article| {
            let offer_read = preferred_offer_of(&data, article.id).and_then(|offer| {
                Some(vec![
                    name_of(&data, offer.supplier_id).to_string(),
                    offer.pack_name.to_string(),
                    shown_per_unit(&unit_price_of(&data, offer)?),
                    current_price_of(&data, offer)?.date.to_string(),
                ])
            });
            [article.name.to_string(), article.r#type.key().to_string()]
                .into_iter()
                .chain(offer_read.unwrap_or_default())
                .collect()
        })
        .collect();
    let expected: Vec<Vec<String>> = ARTICLES_OF_THE_MOCKUP
        .iter()
        .map(|(name, r#type, offer)| {
            [*name, *r#type]
                .into_iter()
                .chain(
                    offer
                        .map(|(supplier, pack, price, day)| [supplier, pack, price, day])
                        .into_iter()
                        .flatten(),
                )
                .map(str::to_string)
                .collect()
        })
        .collect();

    assert_eq!(read, expected);
}

#[test]
fn holds_the_six_suppliers_with_their_notes_and_their_offers() {
    let data = example_data();
    let read: Vec<(&str, Option<&str>, usize)> = data
        .suppliers
        .iter()
        .map(|supplier| {
            let offers = data
                .offers
                .iter()
                .filter(|offer| offer.supplier_id == supplier.id)
                .count();
            (supplier.name, supplier.note, offers)
        })
        .collect();

    assert_eq!(read, SUPPLIERS_OF_THE_MOCKUP);
}

#[test]
fn holds_the_butter_of_the_mockup_two_offers_three_dated_prices_six_recipes() {
    let data = example_data();
    let butter = article_named(&data, "Beurre doux 82 %");
    let offers = offers_of(&data, butter.id);
    let using_it = data
        .recipes
        .iter()
        .filter(|recipe| {
            recipe.components.iter().any(|component| {
                matches!(component, ExampleComponent::Ingredient(ingredient) if ingredient.article_id == butter.id)
            })
        })
        .count();
    let [laiterie, grossiste] = offers.as_slice() else {
        panic!("the butter has {} offers, not two", offers.len());
    };
    let prices: Vec<(String, String)> = prices_of(&data, laiterie.id)
        .iter()
        .map(|price| (price.date.to_string(), shown(&price.amount)))
        .collect();

    assert_eq!(
        prices,
        [
            ("2026-09-04", "8,95 €"),
            ("2026-10-02", "9,10 €"),
            ("2026-11-12", "9,40 €"),
        ]
        .map(|(date, amount)| (date.to_string(), amount.to_string()))
    );
    assert_eq!(
        unit_price_of(&data, grossiste).map(|unit_price| shown_per_unit(&unit_price)),
        Some("8,90 € / kg".to_string())
    );
    assert_eq!(using_it, 6);
}

#[test]
fn holds_a_price_that_waits_dated_after_the_sets_today_which_no_current_price_takes() {
    let data = example_data();
    let waiting: Vec<&ExamplePurchasePrice> = data
        .purchase_prices
        .iter()
        .filter(|price| price.date.compare(&data.today) == Sign::Positive)
        .collect();
    let current: Vec<&ExamplePurchasePrice> = data
        .offers
        .iter()
        .filter_map(|offer| current_price_of(&data, offer))
        .collect();

    assert!(!waiting.is_empty(), "no price waits");
    assert_eq!(
        current
            .iter()
            .filter(|price| waiting.contains(price))
            .collect::<Vec<_>>(),
        Vec::<&&ExamplePurchasePrice>::new()
    );
}

#[test]
fn holds_the_five_categories_in_the_order_of_the_list_of_recipes() {
    let read: Vec<(&str, &str, &str)> = example_data()
        .categories
        .iter()
        .map(|category| (category.name, category.colour.key(), category.icon.key()))
        .collect();

    assert_eq!(read, CATEGORIES_OF_THE_MOCKUP);
}

#[test]
fn holds_each_recipe_of_the_mockup_in_its_category_of_the_yield_and_the_material_cost_of_its_tile()
{
    let data = example_data();
    let cases = reference_cases();
    for (name, category, quantity, unit, noun, cost) in RECIPES_OF_THE_MOCKUP {
        let recipe = recipe_named(&data, name);
        let reference = case_of(&cases, name);

        assert_eq!(
            (
                name_of(&data, recipe.category_id),
                &recipe.r#yield.quantity,
                recipe.r#yield.noun
            ),
            (category, &Quantity::of(ratio(quantity), unit), noun),
            "{name}"
        );
        assert_eq!(shown(&reference.per_unit.amount), cost, "{name}");
    }
}

#[test]
fn holds_ten_recipes_and_no_other() {
    let mut names: Vec<&str> = example_data().recipes.iter().map(|r| r.name).collect();
    let mut expected: Vec<&str> = RECIPES_OF_THE_MOCKUP.iter().map(|r| r.0).collect();
    names.sort_unstable();
    expected.sort_unstable();

    assert_eq!(names, expected);
}

#[test]
fn holds_the_tart_as_its_page_shows_it_9_20_euros_the_batch() {
    let data = example_data();
    let tart = recipe_named(&data, "Tartelette citron meringuée");
    let components: Vec<(&str, Quantity, Option<&str>, Option<Ratio>)> = tart
        .components
        .iter()
        .map(|component| {
            let (note, loss) = match component {
                ExampleComponent::Ingredient(ingredient) => {
                    (ingredient.note, ingredient.loss.clone())
                }
                ExampleComponent::Recipe(_) => (None, None),
            };
            (
                component_name(&data, component),
                component.quantity().clone(),
                note,
                loss,
            )
        })
        .collect();
    let times: Vec<TimesOfAStep> = tart
        .steps
        .iter()
        .map(|step| {
            (
                step.working_time,
                step.appliance,
                step.appliance_time,
                step.resting_time,
            )
        })
        .collect();
    let expected: Vec<(&str, Quantity, Option<&str>, Option<Ratio>)> = COMPONENTS_OF_THE_TART
        .iter()
        .map(|&(name, value, unit, note, loss)| {
            (name, Quantity::of(value, unit), note, loss.map(Ratio::from))
        })
        .collect();

    assert_eq!(components, expected);
    assert_eq!(times, TIMES_OF_THE_TART_STEPS);
    assert_eq!(
        shown(&case_of(&reference_cases(), tart.name).total),
        "9,20 €"
    );
}

// CPT-05.5 AC2: the reference cases give their recipe, lines and total, from the set.

/// A unit price as the file writes it: per kilogram for a mass, per piece for pieces.
fn as_written(unit_price: &UnitPrice) -> UnitPrice {
    let one = Quantity::of(
        1,
        if is_mass(unit_price.unit()) {
            Unit::Kilogram
        } else {
            unit_price.unit()
        },
    );
    UnitPrice::of(&per_unit_shown(unit_price), &one)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// What the set says a line costs per unit: its article's current price, or its nested recipe's
/// cost.
fn unit_price_in_the_set(
    data: &ExampleData,
    cases: &[ReferenceCase],
    component: &ExampleComponent,
) -> Option<UnitPrice> {
    match component {
        ExampleComponent::Recipe(nested) => {
            let case = case_of(cases, name_of(data, nested.nested_recipe_id));
            let unit_price = UnitPrice::of(&case.total, &case.r#yield)
                .unwrap_or_else(|refusal| panic!("{}", refusal.message));
            Some(as_written(&unit_price))
        }
        ExampleComponent::Ingredient(ingredient) => {
            let offer = preferred_offer_of(data, ingredient.article_id)?;
            unit_price_of(data, offer).map(|unit_price| as_written(&unit_price))
        }
    }
}

const HUNDRED: i32 = 100;

/// The line as the set gives it: the component, its quantity and its loss, what is bought, its
/// unit price; its cost is left for `cost_of`.
fn line_of_the_set(
    data: &ExampleData,
    cases: &[ReferenceCase],
    component: &ExampleComponent,
) -> ReferenceLine {
    let loss = match component {
        ExampleComponent::Ingredient(ingredient) => ingredient.loss.clone(),
        ExampleComponent::Recipe(_) => None,
    };
    let hundred = Ratio::from(HUNDRED);
    let kept = hundred.minus(loss.as_ref().unwrap_or(&Ratio::zero()));
    let bought = component.quantity().times(
        &hundred
            .divided_by(&kept)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
    );
    let piece_weight = match component {
        ExampleComponent::Ingredient(_) => article_named(data, component_name(data, component))
            .piece_weight
            .clone(),
        ExampleComponent::Recipe(_) => None,
    };
    let converted = piece_weight
        .filter(|_| bought.unit() == Unit::Piece)
        .map(|weight| weight.times(bought.value()));
    ReferenceLine {
        component: component_name(data, component).to_string(),
        quantity: component.quantity().clone(),
        loss,
        bought,
        converted,
        unit_price: unit_price_in_the_set(data, cases, component),
        cost: None,
    }
}

fn cost_of(line: &ReferenceLine) -> Option<Amount> {
    let unit_price = line.unit_price.as_ref()?;
    let quantity = line.converted.as_ref().unwrap_or(&line.bought);
    Some(
        unit_price
            .amount_for(quantity, None)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
    )
}

#[test]
fn writes_one_case_per_recipe_of_the_set_each_naming_a_recipe_of_the_set() {
    let mut named: Vec<String> = reference_cases().into_iter().map(|c| c.recipe).collect();
    let mut recipes: Vec<String> = example_data()
        .recipes
        .iter()
        .map(|recipe| recipe.name.to_string())
        .collect();
    named.sort_unstable();
    recipes.sort_unstable();

    assert_eq!(named, recipes);
}

#[test]
fn writes_the_case_of_each_recipe_line_by_line_from_the_set() {
    let data = example_data();
    let cases = reference_cases();
    for recipe in &data.recipes {
        let reference = case_of(&cases, recipe.name);
        let written: Vec<ReferenceLine> = reference
            .lines
            .iter()
            .map(|line| ReferenceLine {
                cost: None,
                ..line.clone()
            })
            .collect();
        let from_the_set: Vec<ReferenceLine> = recipe
            .components
            .iter()
            .map(|component| line_of_the_set(&data, &cases, component))
            .collect();
        let costs: Vec<Option<Amount>> = reference.lines.iter().map(|l| l.cost.clone()).collect();
        let costs_of_the_lines: Vec<Option<Amount>> = reference.lines.iter().map(cost_of).collect();

        assert_eq!(
            reference.r#yield, recipe.r#yield.quantity,
            "{}",
            recipe.name
        );
        assert_eq!(written, from_the_set, "{}", recipe.name);
        assert_eq!(costs, costs_of_the_lines, "{}", recipe.name);
    }
}

#[test]
fn adds_the_lines_of_each_recipe_into_its_total_and_its_cost_per_unit() {
    let data = example_data();
    let cases = reference_cases();
    for recipe in &data.recipes {
        let reference = case_of(&cases, recipe.name);
        let total = reference
            .lines
            .iter()
            .filter_map(|line| line.cost.as_ref())
            .fold(Amount::zero(), |sum, cost| sum.plus(cost));
        let units = reference
            .r#yield
            .in_unit(reference.per_unit.unit, None)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        let per_unit = total
            .divided_by(units.value())
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));

        assert_eq!(reference.total, total, "{}", recipe.name);
        assert_eq!(
            reference.per_unit.amount,
            Amount::of_cents(per_unit.rounded_to_cents()),
            "{}",
            recipe.name
        );
    }
}

// CPT-05.5 AC1: every rule of the domain the loading command meets accepts the set
// (`domain-rules.test.ts`), checked with the kernel alone, so that a set the use cases would
// refuse fails here first.

fn nested_in(recipe: &ExampleRecipe) -> Vec<Uuid> {
    recipe
        .components
        .iter()
        .filter_map(|component| match component {
            ExampleComponent::Recipe(nested) => Some(nested.nested_recipe_id),
            ExampleComponent::Ingredient(_) => None,
        })
        .collect()
}

#[test]
fn lists_a_recipe_after_every_recipe_it_nests() {
    let data = example_data();
    let listed_before: Vec<String> = data
        .recipes
        .iter()
        .enumerate()
        .flat_map(|(place, recipe)| {
            let before: Vec<Uuid> = data.recipes[..place].iter().map(|r| r.id).collect();
            nested_in(recipe)
                .into_iter()
                .filter(move |nested| !before.contains(nested))
                .map(|nested| format!("{} before {}", recipe.name, name_of(&data, nested)))
                .collect::<Vec<_>>()
        })
        .collect();

    assert_eq!(listed_before, Vec::<String>::new());
}

#[test]
fn gives_every_time_of_a_step_in_whole_minutes_from_1_to_43_200() {
    let refused: Vec<String> = example_data()
        .recipes
        .iter()
        .flat_map(|recipe| {
            recipe.steps.iter().flat_map(move |step| {
                [step.working_time, step.appliance_time, step.resting_time]
                    .into_iter()
                    .flatten()
                    .filter(|&minutes| Duration::of_minutes(minutes, "a time").is_err())
                    .map(move |minutes| format!("{}: {minutes} minutes", recipe.name))
            })
        })
        .collect();

    assert_eq!(refused, Vec::<String>::new());
}

#[test]
fn dates_every_price_the_day_after_the_sets_today_at_the_latest() {
    let data = example_data();
    let latest = data.today.next();
    let later: Vec<&ExamplePurchasePrice> = data
        .purchase_prices
        .iter()
        .filter(|price| price.date.compare(&latest) == Sign::Positive)
        .collect();

    assert_eq!(latest, day("2026-12-01"));
    assert_eq!(later, Vec::<&ExamplePurchasePrice>::new());
}

#[test]
fn gives_every_loss_at_least_0_and_below_100() {
    let hundred = Ratio::from(HUNDRED);
    let refused: Vec<Ratio> = example_data()
        .recipes
        .iter()
        .flat_map(|recipe| recipe.components.iter())
        .filter_map(|component| match component {
            ExampleComponent::Ingredient(ingredient) => ingredient.loss.clone(),
            ExampleComponent::Recipe(_) => None,
        })
        .filter(|loss| loss.sign() == Sign::Negative || loss.compare(&hundred) != Sign::Negative)
        .collect();

    assert_eq!(refused, Vec::<Ratio>::new());
}

#[test]
fn gives_every_quantity_above_zero_yields_components_packs_and_weights_of_a_piece() {
    let data = example_data();
    let quantities: Vec<&Quantity> = data
        .recipes
        .iter()
        .flat_map(|recipe| {
            std::iter::once(&recipe.r#yield.quantity)
                .chain(recipe.components.iter().map(ExampleComponent::quantity))
        })
        .chain(data.offers.iter().map(|offer| &offer.pack_size))
        .chain(
            data.articles
                .iter()
                .filter_map(|article| article.piece_weight.as_ref()),
        )
        .collect();

    assert_eq!(
        quantities
            .into_iter()
            .filter(|quantity| quantity.value().sign() != Sign::Positive)
            .collect::<Vec<_>>(),
        Vec::<&Quantity>::new()
    );
}
