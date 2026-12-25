//! What the tests of Purchasing share: the stores holding the example data set. Every name and
//! figure is an example of a fictional pastry shop.

use comptoir_example_data::{
    ExampleAllergens, ExampleArticleType, ExampleData, ExampleNutrition, example_data,
};
use comptoir_purchasing::testing::{
    InMemoryPurchasing, a_purchase_price, a_supplier, an_article, an_offer,
};
use comptoir_purchasing::{
    Allergen, Allergens, ArticleType, Cereal, Nut, NutritionChange, NutritionValues, SourcedValues,
    ValuesSource,
};

/// The stores of Purchasing holding the example data set, its suppliers, articles with their
/// allergens, their values and their names on the label, offers and prices, as the loading command
/// keeps them.
pub fn the_example_data() -> InMemoryPurchasing {
    holding(&example_data())
}

fn holding(set: &ExampleData) -> InMemoryPurchasing {
    let mut stores = InMemoryPurchasing::default();
    for supplier in &set.suppliers {
        let built = a_supplier()
            .with_id(supplier.id.into())
            .named(supplier.name);
        let built = match supplier.note {
            Some(note) => built.noted(note),
            None => built,
        };
        stores = stores.holding_supplier(built.build());
    }
    for article in &set.articles {
        let article_type = match article.r#type {
            ExampleArticleType::Ingredient => ArticleType::Ingredient,
            ExampleArticleType::Packaging => ArticleType::Packaging,
            ExampleArticleType::ResoldAsItIs => ArticleType::ResoldAsItIs,
        };
        let built = an_article()
            .with_id(article.id.into())
            .named(article.name)
            .of_type(article_type)
            .dosed_in(article.unit);
        let built = match &article.piece_weight {
            Some(weight) => built.with_piece_weight(weight.clone()),
            None => built,
        };
        let built = match &article.allergens {
            Some(allergens) => built.with_allergens(allergens_of(allergens)),
            None => built,
        };
        let built = match &article.nutrition {
            Some(nutrition) => built.with_values(values_of(nutrition)),
            None => built,
        };
        let built = match article.label_name {
            Some(typed) => built.with_label_name(typed),
            None => built,
        };
        stores = stores.holding_article(built.build());
    }
    for offer in &set.offers {
        let built = an_offer()
            .with_id(offer.id.into())
            .of_article(offer.article_id.into())
            .from_supplier(offer.supplier_id.into())
            .packed_by(offer.pack_size.clone())
            .in_a_pack_named(offer.pack_name);
        let built = if offer.is_preferred {
            built.preferred()
        } else {
            built
        };
        stores = stores.holding_offer(built.build());
    }
    for price in &set.purchase_prices {
        let built = a_purchase_price()
            .with_id(price.id.into())
            .of_offer(price.offer_id.into())
            .dated(&price.date.to_string())
            .of(price.amount.clone());
        stores = stores.holding_purchase_price(built.build());
    }
    stores
}

/// The allergens of an article of the set, read by their keys.
fn allergens_of(allergens: &ExampleAllergens) -> Allergens {
    let allergen = |key: &str| Allergen::of_key(key).expect("an allergen of the set");
    Allergens::typed(
        allergens.contained.iter().map(|a| allergen(a.key())),
        allergens
            .cereals
            .iter()
            .map(|c| Cereal::of_key(c.key()).expect("a cereal of the set")),
        allergens
            .nuts
            .iter()
            .map(|n| Nut::of_key(n.key()).expect("a nut of the set")),
        allergens.traces.iter().map(|a| allergen(a.key())),
    )
    .unwrap_or_else(|refusal| panic!("the allergens of the set: {}", refusal.message))
}

/// The values of an article of the set, with their source, their day and their offer.
fn values_of(nutrition: &ExampleNutrition) -> SourcedValues {
    let change = NutritionChange {
        energy: Some(nutrition.energy.clone()),
        fat: Some(nutrition.fat.clone()),
        saturates: Some(nutrition.saturates.clone()),
        carbohydrate: Some(nutrition.carbohydrate.clone()),
        sugars: Some(nutrition.sugars.clone()),
        protein: Some(nutrition.protein.clone()),
        salt: Some(nutrition.salt.clone()),
    };
    let values = NutritionValues::typed(&change)
        .unwrap_or_else(|refusal| panic!("the values of the set: {}", refusal.message))
        .expect("seven values");
    let source = ValuesSource::of_key(nutrition.source.key()).expect("a source of the set");
    SourcedValues::of(
        values,
        source,
        nutrition.date,
        nutrition.offer_id.map(Into::into),
    )
}
