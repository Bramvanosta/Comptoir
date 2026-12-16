//! The full cost of a product on a channel, per piece (CPT-14.6 AC1 to AC4), computed from the
//! example data set and proven against the reference cases of M2: the tart on Marché with its box
//! and the flat amount, the lemonade resold as it is on Commande and on Marché, the tart on Salon
//! de thé without labour, and a packaging without a price named beside the causes of the recipe.
//! Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::{article_id, channel_id, example_data, recipe_id};
use comptoir_kernel::{Amount, CalendarDay, Quantity, Ratio, Unit};
use comptoir_profitability::testing::{a_packaging_id, a_sale, a_sale_id};
use comptoir_profitability::{
    ArticleId, ArticleToCost, ArticleToSell, ArticleTypeToSell, ChannelCostPart, ChannelFullCost,
    ChannelFullCostCause, ChannelId, CostBeforeTheChannel, CostFault, CountedParts, FullCostCause,
    MissingItemReason, MissingPackaging, NamedToCost, NoUnitPriceReason, Product, RecipeId, Sale,
    channel_full_costs_of, full_costs_of,
};
use support::channel_cost_cases::{
    articles_of_the_set_to_sell, assert_channel_cost_as_the_case_writes, channels_of_the_set,
    sales_of_the_set,
};
use support::example_set::{example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set};
use support::full_cost_cases::{case_of, shown};
use support::id;
use uuid::Uuid;

fn today() -> CalendarDay {
    example_data().today
}

/// The full cost on its channel of each sale given, on the set's today, the articles to sell and
/// to cost those of the set and the ones given.
fn costed_with(
    sales: &[Sale],
    more_to_sell: &[ArticleToSell],
    more_to_cost: &[ArticleToCost],
) -> Vec<ChannelFullCost> {
    let recipes = recipes_of_the_set_linked();
    let mut prices = example_set_to_cost(None).articles;
    prices.extend_from_slice(more_to_cost);
    let mut articles = articles_of_the_set_to_sell();
    articles.extend_from_slice(more_to_sell);
    let full_costs = full_costs_of(&recipes, &prices, &settings_of_the_set(), &today())
        .unwrap_or_else(|fault| panic!("{fault}"));
    channel_full_costs_of(
        sales,
        &channels_of_the_set(),
        &full_costs,
        &articles,
        &prices,
        &today(),
    )
    .unwrap_or_else(|fault| panic!("{fault}"))
}

/// The full cost on its channel of every sale of the set.
fn every_sale_costed() -> Vec<ChannelFullCost> {
    costed_with(&sales_of_the_set(), &[], &[])
}

fn cost_of(product: Product, channel: Uuid, costs: &[ChannelFullCost]) -> &ChannelFullCost {
    let channel = ChannelId::from(channel);
    costs
        .iter()
        .find(|cost| cost.product == product && cost.channel_id == channel)
        .unwrap_or_else(|| panic!("the full cost of {product:?} on {channel}"))
}

fn the_tart() -> Product {
    Product::Recipe(RecipeId::from(recipe_id::TARTELETTE))
}

fn the_lemonade() -> Product {
    Product::Article(ArticleId::from(article_id::LIMONADE))
}

/// The parts of the costs of a channel, each named by its article or as the flat amount, with
/// their costs as a screen shows them.
fn channel_parts_shown(cost: &ChannelFullCost) -> Vec<(String, String)> {
    cost.channel_costs
        .parts
        .iter()
        .map(|part| match part {
            ChannelCostPart::Packaging(packaging) => {
                (packaging.article.name.clone(), shown(part.cost()))
            }
            ChannelCostPart::FlatAmount(_) => ("flat amount".to_string(), shown(part.cost())),
        })
        .collect()
}

fn pairs(parts: &[(&str, &str)]) -> Vec<(String, String)> {
    parts
        .iter()
        .map(|(name, cost)| ((*name).to_string(), (*cost).to_string()))
        .collect()
}

#[test]
fn ac1_the_tart_at_3_74_a_piece_with_its_box_at_0_28_and_the_0_15_of_marche_costs_4_17_on_marche_with_its_parts()
 {
    let costs = every_sale_costed();
    let tart = cost_of(the_tart(), channel_id::MARCHE, &costs);

    let CostBeforeTheChannel::Recipe(full_cost) = &tart.before_the_channel else {
        panic!("the tart is a recipe: {:?}", tart.before_the_channel);
    };
    assert_eq!(
        shown(full_cost.total(CountedParts::ALL).per_unit.amount()),
        "3,74 €"
    );
    assert_eq!(
        channel_parts_shown(tart),
        pairs(&[("Boîte à tartelette", "0,28 €"), ("flat amount", "0,15 €")])
    );
    assert_eq!(tart.channel_costs.total, Amount::of_cents(43));
    assert_eq!(
        tart.total(CountedParts::ALL).per_piece,
        full_cost
            .total(CountedParts::ALL)
            .per_unit
            .amount()
            .plus(&Amount::of_cents(43))
    );
    assert_eq!(shown(&tart.total(CountedParts::ALL).per_piece), "4,17 €");
    assert!(tart.total(CountedParts::ALL).is_complete());
    assert_eq!(tart.day, today());
    let case = case_of("Tartelette citron meringuée");
    let on_the_market = case
        .channels
        .iter()
        .find(|on| on.channel == "Marché")
        .expect("the case of the tart on Marché");
    assert_channel_cost_as_the_case_writes(tart, &case, on_the_market);
}

#[test]
fn ac2_the_lemonade_at_1_10_a_bottle_costs_1_10_on_commande_with_no_labour_energy_or_workshop_and_1_25_on_marche()
 {
    let costs = every_sale_costed();
    let on_commande = cost_of(the_lemonade(), channel_id::COMMANDE, &costs);
    let on_the_market = cost_of(the_lemonade(), channel_id::MARCHE, &costs);

    let CostBeforeTheChannel::Article(purchase) = &on_commande.before_the_channel else {
        panic!(
            "the lemonade is resold as it is: {:?}",
            on_commande.before_the_channel
        );
    };
    assert_eq!(purchase.article.name, "Limonade 33 cl");
    assert_eq!(purchase.quantity, Quantity::of(1, Unit::Piece));
    assert_eq!(purchase.cost(), Amount::of_cents(110));
    assert!(on_commande.channel_costs.parts.is_empty());
    assert_eq!(
        on_commande.total(CountedParts::ALL).per_piece,
        Amount::of_cents(110)
    );
    assert_eq!(
        on_commande.total(CountedParts::ALL.without_labour()),
        on_commande.total(CountedParts::ALL)
    );
    assert!(on_commande.total(CountedParts::ALL).is_complete());

    assert_eq!(
        channel_parts_shown(on_the_market),
        pairs(&[("flat amount", "0,15 €")])
    );
    assert_eq!(
        on_the_market.total(CountedParts::ALL).per_piece,
        Amount::of_cents(125)
    );
    assert_eq!(
        on_the_market.total(CountedParts::ALL.without_labour()),
        on_the_market.total(CountedParts::ALL)
    );
    let case = case_of("Limonade 33 cl");
    for (cost, on) in [on_commande, on_the_market].into_iter().zip(&case.channels) {
        assert_channel_cost_as_the_case_writes(cost, &case, on);
    }
}

#[test]
fn ac3_the_tart_on_salon_de_the_without_packaging_costs_1_74_without_labour_and_3_74_with_it() {
    let costs = every_sale_costed();
    let tart = cost_of(the_tart(), channel_id::SALON_DE_THE, &costs);

    assert!(tart.channel_costs.parts.is_empty());
    assert_eq!(
        shown(&tart.total(CountedParts::ALL.without_labour()).per_piece),
        "1,74 €"
    );
    assert_eq!(shown(&tart.total(CountedParts::ALL).per_piece), "3,74 €");
    let CostBeforeTheChannel::Recipe(full_cost) = &tart.before_the_channel else {
        panic!("the tart is a recipe");
    };
    assert_eq!(
        &tart.total(CountedParts::ALL.without_labour()).per_piece,
        full_cost
            .total(CountedParts::ALL.without_labour())
            .per_unit
            .amount()
    );
    assert!(tart.total(CountedParts::ALL.without_labour()).is_complete());
}

fn the_entremets_box_id() -> ArticleId {
    ArticleId::from(id(0xb1))
}

/// A box for the entremets, packaging bought from no supplier yet: it has no offer.
fn the_entremets_box() -> (ArticleToSell, ArticleToCost) {
    let name = "Boîte à entremets exemple".to_string();
    (
        ArticleToSell {
            id: the_entremets_box_id(),
            name: name.clone(),
            article_type: ArticleTypeToSell::Packaging,
            unit: Unit::Piece,
        },
        ArticleToCost {
            id: the_entremets_box_id(),
            name,
            price: Err(NoUnitPriceReason::NoOffer),
            priced_on: None,
            offers: Vec::new(),
            conversions: Vec::new(),
            variants: Vec::new(),
        },
    )
}

/// The entremets on Commande at 48,00 €, in its box.
fn the_entremets_in_its_box() -> Sale {
    a_sale()
        .with_id(a_sale_id(99))
        .of(Product::Recipe(RecipeId::from(recipe_id::ENTREMETS)))
        .on(ChannelId::from(channel_id::COMMANDE))
        .at(Amount::of_cents(4800))
        .packed_in(a_packaging_id(99), the_entremets_box_id(), Ratio::from(1))
        .build()
}

#[test]
fn ac4_a_product_whose_packaging_has_no_price_is_incomplete_naming_the_packaging_beside_the_causes_of_the_recipe()
 {
    let (to_sell, to_cost) = the_entremets_box();

    let costs = costed_with(&[the_entremets_in_its_box()], &[to_sell], &[to_cost]);

    let entremets = &costs[0];
    for labour in [CountedParts::ALL, CountedParts::ALL.without_labour()] {
        let total = entremets.total(labour);
        assert!(!total.is_complete(), "{labour:?}");
        let (of_the_recipe, of_the_channel) = total.missing.split_at(2);
        assert!(
            matches!(
                of_the_recipe,
                [
                    ChannelFullCostCause::Recipe(FullCostCause::Article(puree)),
                    ChannelFullCostCause::Recipe(FullCostCause::NameWithoutAnAppliance { step, .. }),
                ] if puree.article.name == "Purée de framboise" && step.name == "Four à sole"
            ),
            "{of_the_recipe:?}"
        );
        assert_eq!(
            of_the_channel,
            [ChannelFullCostCause::Packaging(MissingPackaging {
                article: NamedToCost {
                    id: the_entremets_box_id(),
                    name: "Boîte à entremets exemple".to_string(),
                },
                reason: MissingItemReason::NoOffer,
            })]
        );
    }
    assert!(entremets.channel_costs.parts.is_empty());
    assert_eq!(
        shown(&entremets.total(CountedParts::ALL).per_piece),
        "16,65 €"
    );
    assert_eq!(
        shown(
            &entremets
                .total(CountedParts::ALL.without_labour())
                .per_piece
        ),
        "11,65 €"
    );
}

#[test]
fn an_article_resold_without_a_price_is_incomplete_naming_its_purchase_price() {
    let mut prices = example_set_to_cost(None).articles;
    let lemonade = prices
        .iter_mut()
        .find(|article| article.id == ArticleId::from(article_id::LIMONADE))
        .expect("the lemonade");
    lemonade.price = Err(NoUnitPriceReason::NoPrice);
    let sales: Vec<Sale> = sales_of_the_set()
        .into_iter()
        .filter(|sale| sale.product() == the_lemonade())
        .collect();

    let costs = channel_full_costs_of(
        &sales,
        &channels_of_the_set(),
        &[],
        &articles_of_the_set_to_sell(),
        &prices,
        &today(),
    )
    .unwrap_or_else(|fault| panic!("{fault}"));

    let on_the_market = cost_of(the_lemonade(), channel_id::MARCHE, &costs);
    assert_eq!(
        on_the_market.total(CountedParts::ALL).per_piece,
        Amount::of_cents(15)
    );
    assert_eq!(
        on_the_market.total(CountedParts::ALL).missing,
        [ChannelFullCostCause::PurchasePrice {
            article: NamedToCost {
                id: ArticleId::from(article_id::LIMONADE),
                name: "Limonade 33 cl".to_string(),
            },
            reason: MissingItemReason::NoPrice,
        }]
    );
}

#[test]
fn every_channel_case_of_m2_is_computed_as_the_file_writes_it() {
    let costs = every_sale_costed();
    let set = example_data();

    let mut checked = 0;
    for case in support::full_cost_cases::cases_of_recipes()
        .into_iter()
        .chain([case_of("Limonade 33 cl")])
    {
        for on in &case.channels {
            let channel = set
                .channels
                .iter()
                .find(|channel| channel.name == on.channel)
                .unwrap_or_else(|| panic!("the channel {}", on.channel));
            let cost = costs
                .iter()
                .find(|cost| {
                    cost.channel_id == ChannelId::from(channel.id)
                        && match cost.product {
                            Product::Recipe(id) => set.recipes.iter().any(|recipe| {
                                RecipeId::from(recipe.id) == id && recipe.name == case.product
                            }),
                            Product::Article(id) => set.articles.iter().any(|article| {
                                ArticleId::from(article.id) == id && article.name == case.product
                            }),
                        }
                })
                .unwrap_or_else(|| panic!("{} on {}", case.product, on.channel));
            assert_channel_cost_as_the_case_writes(cost, &case, on);
            checked += 1;
        }
    }
    assert_eq!(
        checked, 8,
        "the tart on three channels, the entremets on one, the lemonade and the tea on two"
    );
}

#[test]
fn a_sold_product_not_given_is_a_fault_naming_the_sale() {
    let sale = sales_of_the_set()
        .into_iter()
        .find(|sale| sale.product() == the_tart())
        .expect("the tart is sold");

    let fault = channel_full_costs_of(
        std::slice::from_ref(&sale),
        &channels_of_the_set(),
        &[],
        &articles_of_the_set_to_sell(),
        &example_set_to_cost(None).articles,
        &today(),
    );

    assert_eq!(
        fault,
        Err(CostFault::SoldProductNotGiven { sale: sale.id() })
    );
}
