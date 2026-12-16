//! The full costs and the margins at another price (CPT-15.7 AC1 to AC3), computed by the pure
//! functions of the core on the example data set and checked against the reference cases of a
//! price that changes (CPT-15.5). Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_example_data::{example_data, offer_id, recipe_id};
use comptoir_kernel::{Unit, UnitPrice, shown_percent};
use comptoir_profitability::testing::a_venue;
use comptoir_profitability::{
    ArticleId, ArticlePrice, ArticleToCost, CostsAtAnotherPrice, CostsAtAnotherPriceOutcome,
    CostsToCompare, CountedParts, MarginAtAnotherPrice, MarginChange, NoUnitPriceReason,
    OfferAtAnotherPrice, OfferId, PricesToChange, Product, RecipeId, SalesToCost,
    SideOfThePricesGiven, articles_at_another_price, costs_at_another_price, recipes_reaching,
};

use support::channel_cost_cases::{
    articles_of_the_set_to_sell, channels_of_the_set, sales_of_the_set,
};
use support::example_set::{example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set};
use support::full_cost_cases::shown;
use support::price_change_cases::{assert_costs_as_the_case_writes, price_change_case};
use support::{an_article_to_cost, conversion, euros, id, per_kilogram, unit_price};

const CARTON_MADE_PREFERRED: &str = "The butter at the unit price of Grossiste exemple's carton";
const LAST_CHANGE_AT_LAITERIE: &str = "The butter's last change at Laiterie exemple";

/// The costs of the example data set on its today, with the prices to change on the side given,
/// labour included as the file counts it.
fn costed(prices: &PricesToChange) -> CostsAtAnotherPrice {
    let set = example_data();
    let recipes = recipes_of_the_set_linked();
    let today = example_set_to_cost(None).articles;
    let at_another_price =
        articles_at_another_price(&today, prices).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let reaching = recipes_reaching(&recipes, &at_another_price.changed);
    let (settings, sales, channels) = (
        settings_of_the_set(),
        sales_of_the_set(),
        channels_of_the_set(),
    );
    let (packaging, venue) = (articles_of_the_set_to_sell(), a_venue().build());
    let inputs = CostsToCompare {
        recipes: &recipes,
        today: &today,
        at_another_price: &at_another_price,
        settings: &settings,
        day: &set.today,
        sales: Some(SalesToCost {
            sales: &sales,
            channels: &channels,
            packaging: &packaging,
            venue: &venue,
        }),
    };
    costs_at_another_price(&inputs, &reaching, CountedParts::ALL)
        .unwrap_or_else(|fault| panic!("{fault}"))
}

/// Laiterie exemple's plaque of 1 kg at the amount given, for the kilogram.
fn laiterie_at(cents: i64, side: SideOfThePricesGiven) -> PricesToChange {
    PricesToChange::OffersAtAnotherPrice {
        side,
        offers: vec![OfferAtAnotherPrice {
            offer_id: OfferId::from(offer_id::BEURRE_LAITERIE),
            price: unit_price(euros(cents, 100), &per_kilogram()),
        }],
    }
}

fn margin_of(
    costs: &CostsAtAnotherPrice,
    recipe: uuid::Uuid,
    channel: usize,
) -> &MarginAtAnotherPrice {
    let channel = channels_of_the_set()[channel].id();
    costs
        .margins
        .iter()
        .find(|margin| {
            margin.before.product() == Product::Recipe(RecipeId::from(recipe))
                && margin.before.channel_id() == channel
        })
        .unwrap_or_else(|| panic!("no margin of {recipe} on the channel"))
}

/// The rate of a margin with labour, before and after, as a screen shows it.
fn rates(margin: &MarginAtAnotherPrice) -> (String, String) {
    let rate = |side: &comptoir_profitability::Margin| {
        shown_percent(&side.total(CountedParts::ALL).expect("a VAT rate").rate)
    };
    (rate(&margin.before), rate(&margin.after))
}

/// What is told of each margin, by its recipe and its channel, those with something told.
fn told(costs: &CostsAtAnotherPrice) -> Vec<(RecipeId, usize, MarginChange)> {
    let channels = channels_of_the_set();
    costs
        .margins
        .iter()
        .filter_map(|margin| {
            let Product::Recipe(recipe) = margin.before.product() else {
                return None;
            };
            let channel = channels
                .iter()
                .position(|channel| channel.id() == margin.before.channel_id())?;
            Some((recipe, channel, margin.change?))
        })
        .collect()
}

const SALON_DE_THE: usize = 0;
const COMMANDE: usize = 1;
const MARCHE: usize = 2;

fn the_four_under_it(change: MarginChange) -> Vec<(RecipeId, usize, MarginChange)> {
    let tart = RecipeId::from(recipe_id::TARTELETTE);
    let paris_brest = RecipeId::from(recipe_id::PARIS_BREST);
    vec![
        (tart, COMMANDE, change),
        (tart, MARCHE, change),
        (paris_brest, SALON_DE_THE, change),
        (paris_brest, COMMANDE, change),
    ]
}

#[test]
fn ac1_the_carton_made_preferred_costs_the_six_recipes_and_their_margins_as_the_file_writes() {
    let case = price_change_case(CARTON_MADE_PREFERRED);
    let prices = PricesToChange::OfferMadePreferred {
        offer_id: OfferId::from(offer_id::BEURRE_GROSSISTE),
        of_the_article: true,
    };
    let today = example_set_to_cost(None).articles;

    let at_another_price = articles_at_another_price(&today, &prices).expect("an offer");
    let costs = costed(&prices);

    let butter = at_another_price
        .articles
        .iter()
        .find(|article| article.id == ArticleId::from(comptoir_example_data::article_id::BEURRE))
        .expect("the butter");
    assert_eq!(
        butter.price.as_ref(),
        Ok(&case.after.unit_price),
        "8,90 € the kg"
    );
    assert_costs_as_the_case_writes(&costs, &case, &channels_of_the_set());
    let tart = costs
        .recipes
        .iter()
        .find(|recipe| recipe.recipe_id == RecipeId::from(recipe_id::TARTELETTE))
        .expect("the tart");
    assert_eq!(tart.before.batch, euros(4_492_885, 100_000), "44,92885 €");
    assert_eq!(tart.after.batch, euros(4_475_935, 100_000), "44,75935 €");
    assert_eq!(tart.after.per_unit.unit(), Unit::Piece);
    assert_eq!(
        rates(margin_of(&costs, recipe_id::TARTELETTE, SALON_DE_THE)),
        ("40,3".to_string(), "40,5".to_string())
    );
    assert_eq!(told(&costs), [], "no margin falls below its target");
}

#[test]
fn ac2_the_butters_last_change_costs_each_recipe_and_margin_as_the_file_writes() {
    let case = price_change_case(LAST_CHANGE_AT_LAITERIE);
    assert_eq!(
        case.before.unit_price,
        unit_price(euros(910, 100), &per_kilogram())
    );

    let costs = costed(&laiterie_at(910, SideOfThePricesGiven::Before));

    assert_costs_as_the_case_writes(&costs, &case, &channels_of_the_set());
    let paris_brest = costs
        .recipes
        .iter()
        .find(|recipe| recipe.recipe_id == RecipeId::from(recipe_id::PARIS_BREST))
        .expect("the paris-brest");
    assert_eq!(
        shown(paris_brest.before.per_unit.amount()),
        "2,86 €",
        "a piece"
    );
    assert_eq!(
        rates(margin_of(&costs, recipe_id::TARTELETTE, SALON_DE_THE)),
        ("40,4".to_string(), "40,3".to_string())
    );
    assert_eq!(
        rates(margin_of(&costs, recipe_id::PARIS_BREST, SALON_DE_THE)),
        ("31,5".to_string(), "31,2".to_string())
    );
    assert_eq!(
        told(&costs),
        the_four_under_it(MarginChange::LoweredUnderItsTarget),
        "no margin falls below its target, the four under it go lower"
    );
}

#[test]
fn ac3_the_plaque_at_eleven_euros_takes_the_tart_on_salon_de_the_below_its_target() {
    let costs = costed(&laiterie_at(1100, SideOfThePricesGiven::After));

    assert_eq!(
        rates(margin_of(&costs, recipe_id::TARTELETTE, SALON_DE_THE)),
        ("40,3".to_string(), "39,6".to_string())
    );
    let mut expected = vec![(
        RecipeId::from(recipe_id::TARTELETTE),
        SALON_DE_THE,
        MarginChange::FellBelowItsTarget,
    )];
    expected.extend(the_four_under_it(MarginChange::LoweredUnderItsTarget));
    assert_eq!(
        told(&costs),
        expected,
        "the one margin that falls below its target of 40 %, beside the four already under it"
    );
}

const GROSSES: u128 = 0x51;
const PETITES: u128 = 0x52;
const GROSSES_AT_ONE: u128 = 0x61;
const GROSSES_AT_ANOTHER: u128 = 0x62;
const PETITES_AT_ONE: u128 = 0x63;
const PETITES_AT_ANOTHER: u128 = 0x64;

fn per_kg(cents: i64) -> UnitPrice {
    unit_price(euros(cents, 100), &per_kilogram())
}

/// An example article of two variants, grosses the variant for the article, each with two offers,
/// the first its preferred one: 3,00 € and 2,80 € the kg for grosses, 4,00 € and 3,60 € for
/// petites.
fn an_article_of_two_variants() -> ArticleToCost {
    let mut article = an_article_to_cost()
        .with_price(Ok(per_kg(300)))
        .with_variant(id(GROSSES), "grosses", Ok(per_kg(300)), [])
        .with_variant(id(PETITES), "petites", Ok(per_kg(400)), [])
        .with_offer_of_variant(id(GROSSES_AT_ONE), id(GROSSES), Ok(per_kg(300)))
        .with_offer_of_variant(id(GROSSES_AT_ANOTHER), id(GROSSES), Ok(per_kg(280)))
        .with_offer_of_variant(id(PETITES_AT_ONE), id(PETITES), Ok(per_kg(400)))
        .with_offer_of_variant(id(PETITES_AT_ANOTHER), id(PETITES), Ok(per_kg(360)))
        .build();
    let first_ones = [GROSSES_AT_ONE, PETITES_AT_ONE].map(|last| OfferId::from(id(last)));
    for offer in &mut article.offers {
        offer.is_preferred_in_variant = first_ones.contains(&offer.id);
        offer.is_preferred = offer.id == OfferId::from(id(GROSSES_AT_ONE));
    }
    article
}

/// The article of two variants with the prices changed.
fn changed(prices: &PricesToChange) -> ArticleToCost {
    let at_another_price = articles_at_another_price(&[an_article_of_two_variants()], prices)
        .expect("an offer of the article");
    let [article] = at_another_price.articles.as_slice() else {
        panic!("one article");
    };
    article.clone()
}

/// The price of the article, then of its variants in their order.
fn prices_of(article: &ArticleToCost) -> (ArticlePrice, Vec<ArticlePrice>) {
    let variants = article.variants.iter().map(|variant| variant.price.clone());
    (article.price.clone(), variants.collect())
}

/// The offer given made preferred, of the article or of its variant alone, as Purchasing says.
fn made_preferred(offer: u128, of_the_article: bool) -> PricesToChange {
    PricesToChange::OfferMadePreferred {
        offer_id: OfferId::from(id(offer)),
        of_the_article,
    }
}

#[test]
fn an_offer_made_preferred_of_the_article_prices_its_variant_and_the_article() {
    // Petites is not the variant for the article: whether the article takes the offer is
    // Purchasing's to say, not Profitability's to judge.
    let made = made_preferred(PETITES_AT_ANOTHER, true);

    assert_eq!(
        prices_of(&changed(&made)),
        (Ok(per_kg(360)), vec![Ok(per_kg(300)), Ok(per_kg(360))])
    );
}

#[test]
fn an_offer_made_preferred_of_its_variant_alone_prices_its_variant_alone() {
    // Grosses is the variant for the article: Purchasing said the article keeps its offer.
    let made = made_preferred(GROSSES_AT_ANOTHER, false);

    assert_eq!(
        prices_of(&changed(&made)),
        (Ok(per_kg(300)), vec![Ok(per_kg(280)), Ok(per_kg(400))])
    );
}

#[test]
fn the_preferred_offer_of_a_variant_at_another_price_prices_its_variant_and_not_the_article() {
    let at_another_price = PricesToChange::OffersAtAnotherPrice {
        side: SideOfThePricesGiven::After,
        offers: vec![OfferAtAnotherPrice {
            offer_id: OfferId::from(id(PETITES_AT_ONE)),
            price: per_kg(450),
        }],
    };

    assert_eq!(
        prices_of(&changed(&at_another_price)),
        (Ok(per_kg(300)), vec![Ok(per_kg(300)), Ok(per_kg(450))])
    );
}

#[test]
fn an_offer_preferred_nowhere_at_another_price_changes_its_offer_alone() {
    let at_another_price = PricesToChange::OffersAtAnotherPrice {
        side: SideOfThePricesGiven::After,
        offers: vec![OfferAtAnotherPrice {
            offer_id: OfferId::from(id(GROSSES_AT_ANOTHER)),
            price: per_kg(100),
        }],
    };

    let article = changed(&at_another_price);

    assert_eq!(
        prices_of(&article),
        (Ok(per_kg(300)), vec![Ok(per_kg(300)), Ok(per_kg(400))])
    );
    let offer = article
        .offers
        .iter()
        .find(|offer| offer.id == OfferId::from(id(GROSSES_AT_ANOTHER)))
        .expect("the offer");
    assert_eq!(
        offer.price,
        Ok(per_kg(100)),
        "what a line pinned on it costs"
    );
}

/// CPT-15.11: an offer moved to an article without offers, its preferred offer there, prices it;
/// the article it leaves, of which it was the only offer, has none left.
#[test]
fn an_offer_moved_prices_the_article_it_goes_to_and_leaves_the_one_it_leaves_without_it() {
    let (from, to, offer) = (id(0x71), id(0x72), id(0x73));
    let price = per_kg(890);
    let mut leaving = an_article_to_cost()
        .with_id(from)
        .named("Beurre exemple")
        .priced_at(price.clone())
        .with_offer(offer, Ok(price))
        .build();
    leaving.offers[0].is_preferred = true;
    let gaining = an_article_to_cost()
        .with_id(to)
        .named("Beurre doux")
        .not_priced(NoUnitPriceReason::NoOffer)
        .build();
    let mut moved = leaving.offers[0].clone();
    moved.price = Ok(per_kg(445));
    let prices = PricesToChange::OfferMoved {
        offer: moved.clone(),
        to: ArticleId::from(to),
    };

    let at_another_price = articles_at_another_price(&[leaving, gaining], &prices)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));

    let [left, gained] = at_another_price.articles.as_slice() else {
        panic!("two articles");
    };
    assert_eq!(left.price, Err(NoUnitPriceReason::NoOffer));
    assert_eq!(left.offers, []);
    assert_eq!(gained.price, Ok(per_kg(445)));
    assert_eq!(gained.offers, [moved]);
    assert_eq!(
        at_another_price.changed,
        [ArticleId::from(from), ArticleId::from(to)]
    );
    assert_eq!(at_another_price.side, SideOfThePricesGiven::After);
}

/// CPT-15.11: an offer of a variant, the preferred offer of its article and of its variant, moved
/// to the variant of an article without offers: the variant it leaves and its article have no
/// price left; the variant it goes to and its article are priced at it, the article converting as
/// that variant does, with its own weight of a piece.
#[test]
fn an_offer_moved_onto_a_variant_prices_it_and_its_article_which_converts_as_the_variant() {
    use comptoir_kernel::Quantity;
    let (from, to, offer) = (id(0x81), id(0x82), id(0x83));
    let (white, large) = (id(0x84), id(0x85));
    let price = per_kg(900);
    let mut leaving = an_article_to_cost()
        .with_id(from)
        .named("Sucre exemple")
        .priced_at(price.clone())
        .with_variant(white, "Blanc", Ok(price.clone()), [])
        .with_offer_of_variant(offer, white, Ok(price))
        .build();
    leaving.offers[0].is_preferred = true;
    leaving.offers[0].is_preferred_in_variant = true;
    let a_piece = conversion(Quantity::of(1, Unit::Piece), Quantity::of(60, Unit::Gram));
    let gaining = an_article_to_cost()
        .with_id(to)
        .named("\u{152}uf exemple")
        .not_priced(NoUnitPriceReason::NoOffer)
        .with_variant(
            large,
            "Calibre L",
            Err(NoUnitPriceReason::NoOffer),
            [a_piece.clone()],
        )
        .build();
    let mut moved = leaving.offers[0].clone();
    moved.variant_id = Some(large.into());
    let prices = PricesToChange::OfferMoved {
        offer: moved.clone(),
        to: ArticleId::from(to),
    };

    let at_another_price = articles_at_another_price(&[leaving, gaining], &prices)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));

    let [left, gained] = at_another_price.articles.as_slice() else {
        panic!("two articles");
    };
    assert_eq!(
        (&left.price, &left.variants[0].price),
        (
            &Err(NoUnitPriceReason::NoOffer),
            &Err(NoUnitPriceReason::NoOffer)
        )
    );
    assert_eq!(
        (
            &gained.price,
            &gained.variants[0].price,
            &gained.conversions
        ),
        (&moved.price, &moved.price, &vec![a_piece])
    );
}

/// CPT-15.11: an offer moved to an article the articles to cost do not hold is refused as
/// `UnknownArticle`, naming it.
#[test]
fn an_offer_moved_to_an_article_not_given_is_refused_as_unknown() {
    let (from, to, offer) = (id(0x91), id(0x92), id(0x93));
    let leaving = an_article_to_cost()
        .with_id(from)
        .named("Beurre exemple")
        .priced_at(per_kg(890))
        .with_offer(offer, Ok(per_kg(890)))
        .build();
    let prices = PricesToChange::OfferMoved {
        offer: leaving.offers[0].clone(),
        to: ArticleId::from(to),
    };

    let refused = articles_at_another_price(&[leaving], &prices).expect_err("refused");

    assert_eq!(
        (refused.outcome, refused.message),
        (
            CostsAtAnotherPriceOutcome::UnknownArticle,
            comptoir_profitability::unknown_article_to_cost_message(ArticleId::from(to)),
        )
    );
}

/// CPT-15.11: an article merged into the one kept costs as the article kept, which takes its
/// offers beside its own and is priced at the offer chosen; none chosen, neither has a price.
#[test]
fn an_article_merged_costs_as_the_article_kept_priced_at_the_offer_chosen() {
    let (merged, kept, of_the_merged, of_the_kept) = (id(0xa1), id(0xa2), id(0xa3), id(0xa4));
    let mut merging = an_article_to_cost()
        .with_id(merged)
        .named("Beurre doux")
        .priced_at(per_kg(445))
        .with_offer(of_the_merged, Ok(per_kg(445)))
        .build();
    merging.offers[0].is_preferred = true;
    let mut keeping = an_article_to_cost()
        .with_id(kept)
        .named("Beurre doux 82 %")
        .priced_at(per_kg(890))
        .with_offer(of_the_kept, Ok(per_kg(890)))
        .build();
    keeping.offers[0].is_preferred = true;
    let merge = |preferred_offer: Option<uuid::Uuid>| PricesToChange::ArticlesMerged {
        merged: ArticleId::from(merged),
        kept: ArticleId::from(kept),
        preferred_offer: preferred_offer.map(OfferId::from),
    };
    let articles = [merging, keeping];

    let chosen = articles_at_another_price(&articles, &merge(Some(of_the_merged)))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let none = articles_at_another_price(&articles, &merge(None))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let unknown = PricesToChange::ArticlesMerged {
        merged: ArticleId::from(id(0xa5)),
        kept: ArticleId::from(kept),
        preferred_offer: None,
    };

    let [as_kept, kept_after] = chosen.articles.as_slice() else {
        panic!("two articles");
    };
    assert_eq!(
        (as_kept.id, &as_kept.name, &as_kept.price, &kept_after.price),
        (
            ArticleId::from(merged),
            &"Beurre doux 82 %".to_string(),
            &Ok(per_kg(445)),
            &Ok(per_kg(445))
        )
    );
    let preferred: Vec<(OfferId, bool)> = kept_after
        .offers
        .iter()
        .map(|offer| (offer.id, offer.is_preferred))
        .collect();
    assert_eq!(
        preferred,
        [
            (OfferId::from(of_the_kept), false),
            (OfferId::from(of_the_merged), true)
        ]
    );
    assert_eq!(as_kept.offers, kept_after.offers);
    assert_eq!(
        chosen.changed,
        [ArticleId::from(merged), ArticleId::from(kept)]
    );
    assert!(
        none.articles
            .iter()
            .all(|article| article.price == Err(NoUnitPriceReason::NoOffer))
    );
    assert_eq!(
        articles_at_another_price(&articles, &unknown).map_err(|refusal| refusal.outcome),
        Err(CostsAtAnotherPriceOutcome::UnknownArticle)
    );
}
