//! What the tests of Purchasing share: the stores holding the example data set. Every name and
//! figure is an example of a fictional pastry shop.

use comptoir_example_data::{ExampleArticleType, ExampleData, example_data};
use comptoir_purchasing::ArticleType;
use comptoir_purchasing::testing::{
    InMemoryPurchasing, a_purchase_price, a_supplier, an_article, an_offer,
};

/// The stores of Purchasing holding the example data set, its suppliers, articles, offers and
/// prices, as the loading command keeps them.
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
