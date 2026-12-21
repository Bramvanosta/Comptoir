//! The full costs and the margins at another price read through the use case (CPT-15.7 AC1 to
//! AC5), on the example data set and on sets made for a test, kept in memory, with the reads
//! asked of the stores counted. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::cell::Cell;
use std::sync::Arc;

use comptoir_example_data::{article_id, channel_id, offer_id, recipe_id};
use comptoir_journal::ChangeRecorder;
use comptoir_journal::testing::InMemoryFailure;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Quantity, Ratio, Refusal, Sign, Unit};
use comptoir_profitability::testing::{
    InMemoryChannels, InMemoryCostsToRead, InMemoryFixedCharges, InMemoryKwhPrices, InMemoryVenue,
    InMemoryVenueSettings, InMemoryWorkSettings, a_packaging_id, a_sale, a_sale_id, a_venue,
};
use comptoir_profitability::{
    ArticleId, ArticleToCost, ArticlesToCost, Channel, ChannelFullCostPorts, ChannelId,
    ChannelReading, CostReadFailure, CostsAtAnotherPrice, CostsAtAnotherPriceOutcome,
    CostsAtAnotherPriceRequest, CountedParts, FixedCharge, FixedChargeReading, FullCostPorts,
    History, KwhPrice, KwhPriceReading, MarginChange, MarginPorts, OfferAtAnotherPrice, OfferId,
    PricesToChange, Product, ProductToSell, ProductToSellReading, ProductionHours, RecipeId,
    RecipeToCost, RecipesToCost, Sale, SaleReading, SideOfThePricesGiven, TargetHourlyRate, Venue,
    VenueReading, WorkSettingReading, read_costs_at_another_price, unknown_offer_to_cost_message,
};
use uuid::Uuid;

use support::channel_cost_cases::{
    channels_of_the_set, products_of_the_set_to_sell, sales_of_the_set,
};
use support::example_set::{example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set};
use support::price_change_cases::{assert_costs_as_the_case_writes, price_change_case};
use support::{
    a_recipe_to_cost, an_article_to_cost, an_ingredient, euros, id, per_kilogram, unit_price,
};

type TheVenue = InMemoryWriteUnit<InMemoryVenueSettings>;

/// The venue in Paris on the set's today, 30 November 2026.
fn on_the_sets_today() -> FixedStationTime {
    FixedStationTime::at(time("2026-11-30T10:00:00Z"), 1)
}

/// The venue given, or none, with the settings and the channels of the set and the sales given.
fn a_station_selling(venue: Option<Venue>, sales: &[Sale]) -> TheVenue {
    let settings = settings_of_the_set();
    let stores = InMemoryVenueSettings {
        venue: venue.map(InMemoryVenue::holding).unwrap_or_default(),
        charges: InMemoryFixedCharges::holding(&settings.fixed_charges),
        work: InMemoryWorkSettings::holding(
            settings.target_hourly_rate.values(),
            settings.production_hours.values(),
        ),
        kwh_prices: InMemoryKwhPrices::holding(settings.kwh_price.values()),
        channels: InMemoryChannels::holding(&channels_of_the_set()).selling(sales),
        ..InMemoryVenueSettings::default()
    };
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-11-30T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    InMemoryWriteUnit::new(stores, recorder)
}

/// The venue of the set, subject to VAT, selling what the set sells.
fn the_venue_of_the_set() -> TheVenue {
    a_station_selling(Some(a_venue().build()), &sales_of_the_set())
}

fn the_costs_of_the_set() -> InMemoryCostsToRead {
    InMemoryCostsToRead::holding(
        recipes_of_the_set_linked(),
        example_set_to_cost(None).articles,
    )
}

fn request(prices: PricesToChange) -> CostsAtAnotherPriceRequest {
    CostsAtAnotherPriceRequest {
        prices,
        counted: CountedParts::ALL,
    }
}

fn read_on(
    costs: &InMemoryCostsToRead,
    venue: &TheVenue,
    request: CostsAtAnotherPriceRequest,
) -> Result<CostsAtAnotherPrice, Refusal<CostsAtAnotherPriceOutcome>> {
    let today = on_the_sets_today();
    let products = products_of_the_set_to_sell();
    let ports = costs.margin_ports(venue, &products, &today);
    match at_once(read_costs_at_another_price(ports, request)) {
        Ok(read) => read,
        Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
        Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
    }
}

/// Read on the example data set and the venue that sells what it sells.
fn read(prices: PricesToChange) -> CostsAtAnotherPrice {
    read_on(
        &the_costs_of_the_set(),
        &the_venue_of_the_set(),
        request(prices),
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn the_carton_made_preferred() -> PricesToChange {
    PricesToChange::OfferMadePreferred {
        offer_id: OfferId::from(offer_id::BEURRE_GROSSISTE),
        of_the_article: true,
    }
}

/// An offer of the set at another price, in cents for the kilogram.
fn at(offer: Uuid, cents: i64) -> OfferAtAnotherPrice {
    OfferAtAnotherPrice {
        offer_id: OfferId::from(offer),
        price: unit_price(euros(cents, 100), &per_kilogram()),
    }
}

/// The offers given at another price, after today's.
fn after(offers: Vec<OfferAtAnotherPrice>) -> PricesToChange {
    PricesToChange::OffersAtAnotherPrice {
        offers,
        side: SideOfThePricesGiven::After,
    }
}

fn laiterie_at(cents: i64, side: SideOfThePricesGiven) -> PricesToChange {
    PricesToChange::OffersAtAnotherPrice {
        offers: vec![at(offer_id::BEURRE_LAITERIE, cents)],
        side,
    }
}

/// What is told of each margin, by its recipe and its channel, those with something told.
fn told(costs: &CostsAtAnotherPrice) -> Vec<(Product, ChannelId, MarginChange)> {
    costs
        .margins
        .iter()
        .filter_map(|margin| {
            Some((
                margin.before.product(),
                margin.before.channel_id(),
                margin.change?,
            ))
        })
        .collect()
}

fn recipe(id: Uuid) -> Product {
    Product::Recipe(RecipeId::from(id))
}

fn channel(id: Uuid) -> ChannelId {
    ChannelId::from(id)
}

fn the_four_under_it() -> Vec<(Product, ChannelId, MarginChange)> {
    let lowered = MarginChange::LoweredUnderItsTarget;
    vec![
        (
            recipe(recipe_id::TARTELETTE),
            channel(channel_id::COMMANDE),
            lowered,
        ),
        (
            recipe(recipe_id::TARTELETTE),
            channel(channel_id::MARCHE),
            lowered,
        ),
        (
            recipe(recipe_id::PARIS_BREST),
            channel(channel_id::SALON_DE_THE),
            lowered,
        ),
        (
            recipe(recipe_id::PARIS_BREST),
            channel(channel_id::COMMANDE),
            lowered,
        ),
    ]
}

#[test]
fn ac1_the_carton_made_preferred_reads_the_six_recipes_and_their_margins_as_the_file_writes() {
    let costs = read(the_carton_made_preferred());

    assert_costs_as_the_case_writes(
        &costs,
        &price_change_case("The butter at the unit price of Grossiste exemple's carton"),
        &channels_of_the_set(),
    );
    assert_eq!(told(&costs), [], "no margin falls below its target");
}

#[test]
fn ac2_the_butters_last_change_reads_each_recipe_and_margin_as_the_file_writes() {
    let costs = read(laiterie_at(910, SideOfThePricesGiven::Before));

    assert_costs_as_the_case_writes(
        &costs,
        &price_change_case("The butter's last change at Laiterie exemple"),
        &channels_of_the_set(),
    );
    assert_eq!(told(&costs), the_four_under_it());
}

#[test]
fn ac3_the_plaque_at_eleven_euros_tells_the_tart_on_salon_de_the_fallen_below_its_target() {
    let costs = read(laiterie_at(1100, SideOfThePricesGiven::After));

    let mut expected = vec![(
        recipe(recipe_id::TARTELETTE),
        channel(channel_id::SALON_DE_THE),
        MarginChange::FellBelowItsTarget,
    )];
    expected.extend(the_four_under_it());
    assert_eq!(told(&costs), expected);
}

#[test]
fn a_margin_back_at_its_target_is_told_raised_to_it() {
    // The way back from AC3: the plaque at 11,00 € before, today's 9,40 € after.
    let costs = read(laiterie_at(1100, SideOfThePricesGiven::Before));

    let raised: Vec<_> = told(&costs)
        .into_iter()
        .filter(|(_, _, change)| *change == MarginChange::RaisedToItsTarget)
        .collect();
    assert_eq!(
        raised,
        [(
            recipe(recipe_id::TARTELETTE),
            channel(channel_id::SALON_DE_THE),
            MarginChange::RaisedToItsTarget
        )]
    );
}

#[test]
fn labour_left_out_costs_each_recipe_without_it() {
    let request = CostsAtAnotherPriceRequest {
        counted: CountedParts::ALL.without_labour(),
        ..request(laiterie_at(1100, SideOfThePricesGiven::After))
    };

    let costs =
        read_on(&the_costs_of_the_set(), &the_venue_of_the_set(), request).expect("a venue");

    let with_labour = read(laiterie_at(1100, SideOfThePricesGiven::After));
    assert_eq!(costs.counted, CountedParts::ALL.without_labour());
    for (without, with) in costs.recipes.iter().zip(&with_labour.recipes) {
        assert!(
            without.before.batch.minus(&with.before.batch).sign() == Sign::Negative,
            "{}: labour left out costs less",
            without.name
        );
        assert_eq!(
            without.after.batch.minus(&without.before.batch),
            with.after.batch.minus(&with.before.batch),
            "{}: the change is that of the butter alone",
            without.name
        );
    }
}

/// Each recipe and the change of its batch, by its identifier.
fn changes(costs: &CostsAtAnotherPrice) -> Vec<(RecipeId, Amount)> {
    costs
        .recipes
        .iter()
        .map(|recipe| {
            (
                recipe.recipe_id,
                recipe.after.batch.minus(&recipe.before.batch),
            )
        })
        .collect()
}

#[test]
fn ac4_two_offers_of_two_articles_costed_together_give_each_recipe_once_holding_both_prices() {
    let sugar = at(offer_id::SUCRE, 250);
    let eggs = at(offer_id::OEUFS, 900);
    let together = after(vec![sugar.clone(), eggs.clone()]);

    let both = read(together);

    let sugar_alone = changes(&read(after(vec![sugar])));
    let eggs_alone = changes(&read(after(vec![eggs])));
    let mut reaching: Vec<RecipeId> = sugar_alone
        .iter()
        .chain(&eggs_alone)
        .map(|(id, _)| *id)
        .collect();
    reaching.sort_by_key(|id| Uuid::from(*id));
    reaching.dedup();
    let mut came: Vec<RecipeId> = both.recipes.iter().map(|recipe| recipe.recipe_id).collect();
    came.sort_by_key(|id| Uuid::from(*id));
    assert_eq!(
        came, reaching,
        "every recipe that reaches either article, each once"
    );
    for (id, change) in changes(&both) {
        let of = |alone: &[(RecipeId, Amount)]| {
            alone
                .iter()
                .find(|(reached, _)| *reached == id)
                .map_or_else(Amount::zero, |(_, change)| change.clone())
        };
        assert_eq!(
            change,
            of(&sugar_alone).plus(&of(&eggs_alone)),
            "the cost after of {id} holds both prices"
        );
        assert!(!change.is_zero(), "{id} changes");
    }
}

/// The recipes of the set with the butter of the tart itself, 20 g, pinned on Laiterie exemple's
/// plaque.
fn the_tart_pinned_on_laiterie() -> InMemoryCostsToRead {
    let mut recipes = recipes_of_the_set_linked();
    let tart = recipes
        .iter_mut()
        .find(|recipe| recipe.id == RecipeId::from(recipe_id::TARTELETTE))
        .expect("the tart");
    for component in &mut tart.components {
        if let comptoir_profitability::ComponentToCost::Ingredient(ingredient) = component
            && ingredient.article_id == ArticleId::from(article_id::BEURRE)
        {
            ingredient.offer_id = Some(OfferId::from(offer_id::BEURRE_LAITERIE));
        }
    }
    InMemoryCostsToRead::holding(recipes, example_set_to_cost(None).articles)
}

#[test]
fn ac4_a_component_pinned_on_laiterie_keeps_its_cost_when_the_carton_is_made_preferred() {
    let request = request(the_carton_made_preferred());

    let costs = read_on(
        &the_tart_pinned_on_laiterie(),
        &the_venue_of_the_set(),
        request,
    )
    .expect("a venue");

    let tart = costs
        .recipes
        .iter()
        .find(|recipe| recipe.recipe_id == RecipeId::from(recipe_id::TARTELETTE))
        .expect("the tart reaches the butter still");
    // 319 g through the crème citron and the pâte sucrée at 0,50 € less the kg; the 20 g of its
    // own pinned line keep 9,40 €, where the file, unpinned, writes 0,1695 € less.
    assert_eq!(
        tart.after.batch.minus(&tart.before.batch),
        euros(-1595, 10_000)
    );
}

#[test]
fn a_component_pinned_on_an_offer_costs_at_its_other_price() {
    let request = request(laiterie_at(1100, SideOfThePricesGiven::After));

    let pinned = read_on(
        &the_tart_pinned_on_laiterie(),
        &the_venue_of_the_set(),
        request.clone(),
    )
    .expect("a venue");
    let unpinned =
        read_on(&the_costs_of_the_set(), &the_venue_of_the_set(), request).expect("a venue");

    assert_eq!(
        changes(&pinned),
        changes(&unpinned),
        "Laiterie's plaque is the preferred one"
    );
}

#[test]
fn ac5_an_article_no_recipe_reaches_brings_no_recipe() {
    let prices = after(vec![OfferAtAnotherPrice {
        offer_id: OfferId::from(offer_id::LIMONADE),
        price: unit_price(euros(90, 100), &Quantity::of(1, Unit::Piece)),
    }]);

    let costs = read(prices);

    assert_eq!(costs, CostsAtAnotherPrice::none(CountedParts::ALL));
}

#[test]
fn an_offer_no_article_has_is_refused() {
    let unknown = OfferId::from(id(0x99));
    let prices = after(vec![OfferAtAnotherPrice {
        offer_id: unknown,
        price: unit_price(euros(1, 1), &per_kilogram()),
    }]);

    let read = read_on(
        &the_costs_of_the_set(),
        &the_venue_of_the_set(),
        request(prices),
    );

    assert_eq!(
        read,
        Err(Refusal {
            outcome: CostsAtAnotherPriceOutcome::UnknownOffer,
            message: unknown_offer_to_cost_message(unknown),
        })
    );
}

#[test]
fn a_station_without_a_venue_is_refused_when_a_recipe_costed_is_sold() {
    let without_a_venue = a_station_selling(None, &sales_of_the_set());

    let read = read_on(
        &the_costs_of_the_set(),
        &without_a_venue,
        request(laiterie_at(910, SideOfThePricesGiven::Before)),
    );

    assert_eq!(
        read,
        Err(Refusal {
            outcome: CostsAtAnotherPriceOutcome::NoVenue,
            message: "the station has no venue yet".to_string(),
        })
    );
}

#[test]
fn recipes_sold_nowhere_are_costed_without_their_margins_and_without_reading_the_venue() {
    let without_a_venue_nor_a_sale = a_station_selling(None, &[]);
    let (costs, products, today) = (
        the_costs_of_the_set(),
        products_of_the_set_to_sell(),
        on_the_sets_today(),
    );
    let venue_reads = Cell::new(0);
    let venue = Counted {
        store: &without_a_venue_nor_a_sale,
        reads: &venue_reads,
    };
    let ports = MarginPorts {
        full_costs: costs.channel_full_cost_ports(&without_a_venue_nor_a_sale, &products, &today),
        venue: &venue,
    };

    let read = at_once(read_costs_at_another_price(
        ports,
        request(laiterie_at(910, SideOfThePricesGiven::Before)),
    ));

    let costs = match read {
        Ok(Ok(costs)) => costs,
        Ok(Err(refusal)) => panic!("{}", refusal.message),
        Err(failure) => panic!("{failure}"),
    };
    let case = price_change_case("The butter's last change at Laiterie exemple");
    let names: Vec<&str> = costs
        .recipes
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    let written: Vec<&str> = case
        .recipes
        .iter()
        .map(|line| line.recipe.as_str())
        .collect();
    assert_eq!(names, written, "the seven recipes that hold the butter");
    assert_eq!(costs.margins, [], "sold nowhere");
    assert_eq!(venue_reads.get(), 0, "the venue is not read");
}

/// A store whose reads are counted.
struct Counted<'a, T> {
    store: &'a T,
    reads: &'a Cell<usize>,
}

impl<T> Counted<'_, T> {
    fn read(&self) -> &T {
        self.reads.set(self.reads.get() + 1);
        self.store
    }
}

impl<T: RecipesToCost<Error = InMemoryFailure>> RecipesToCost for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn every_recipe_to_cost(&self) -> Result<Vec<RecipeToCost>, InMemoryFailure> {
        self.read().every_recipe_to_cost().await
    }

    async fn recipe_to_cost_with_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Option<Vec<RecipeToCost>>, InMemoryFailure> {
        self.read().recipe_to_cost_with_every_recipe_below(id).await
    }
}

impl<T: ArticlesToCost<Error = InMemoryFailure>> ArticlesToCost for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn every_article_to_cost(&self) -> Result<Vec<ArticleToCost>, InMemoryFailure> {
        self.read().every_article_to_cost().await
    }
}

impl<T: FixedChargeReading<Error = InMemoryFailure>> FixedChargeReading for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn list_fixed_charges(&self) -> Result<Vec<FixedCharge>, InMemoryFailure> {
        self.read().list_fixed_charges().await
    }
}

impl<T: WorkSettingReading<Error = InMemoryFailure>> WorkSettingReading for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn target_hourly_rate_history(
        &self,
    ) -> Result<History<TargetHourlyRate>, InMemoryFailure> {
        self.read().target_hourly_rate_history().await
    }

    async fn production_hours_history(&self) -> Result<History<ProductionHours>, InMemoryFailure> {
        self.read().production_hours_history().await
    }
}

impl<T: KwhPriceReading<Error = InMemoryFailure>> KwhPriceReading for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn kwh_price_history(&self) -> Result<History<KwhPrice>, InMemoryFailure> {
        self.read().kwh_price_history().await
    }
}

impl<T: ChannelReading<Error = InMemoryFailure>> ChannelReading for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn list_channels(&self) -> Result<Vec<Channel>, InMemoryFailure> {
        self.read().list_channels().await
    }
}

impl<T: SaleReading<Error = InMemoryFailure>> SaleReading for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn sales_on_channel(&self, channel_id: ChannelId) -> Result<Vec<Sale>, InMemoryFailure> {
        self.read().sales_on_channel(channel_id).await
    }

    async fn sales_of_product(&self, product: Product) -> Result<Vec<Sale>, InMemoryFailure> {
        self.read().sales_of_product(product).await
    }

    async fn vat_rates_of_their_own(&self) -> Result<Vec<Ratio>, InMemoryFailure> {
        self.read().vat_rates_of_their_own().await
    }
}

impl<T: VenueReading<Error = InMemoryFailure>> VenueReading for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn find_venue(&self) -> Result<Option<Venue>, InMemoryFailure> {
        self.read().find_venue().await
    }
}

impl<T: ProductToSellReading<Error = InMemoryFailure>> ProductToSellReading for Counted<'_, T> {
    type Error = InMemoryFailure;

    async fn products_to_sell(
        &self,
        products: &[Product],
    ) -> Result<Vec<ProductToSell>, InMemoryFailure> {
        self.read().products_to_sell(products).await
    }
}

/// A set of as many recipes as given, each of 8 pieces holding 250 g of an article of its own,
/// whose one offer is preferred, sold on Salon de thé in the box of the tart, and the offers of
/// those articles each at 2,00 € the kg; with the articles of the example data set, whose box
/// packs them.
fn a_set_of(count: u128) -> (InMemoryCostsToRead, Vec<Sale>, PricesToChange) {
    let mut recipes = Vec::new();
    let mut articles = example_set_to_cost(None).articles;
    let mut sales = Vec::new();
    let mut prices = Vec::new();
    for number in 1..=count {
        let small = u16::try_from(number).expect("a small number");
        let (article, offer, made) = (
            id(0x1_0000 + number),
            id(0x2_0000 + number),
            id(0x3_0000 + number),
        );
        let mut to_cost = an_article_to_cost()
            .with_id(article)
            .with_offer(offer, Ok(unit_price(euros(135, 100), &per_kilogram())))
            .build();
        to_cost.offers[0].is_preferred = true;
        articles.push(to_cost);
        recipes.push(
            a_recipe_to_cost()
                .with_id(made)
                .with(an_ingredient().of(article))
                .working(Some(10))
                .build(),
        );
        sales.push(
            a_sale()
                .with_id(a_sale_id(small))
                .of(recipe(made))
                .on(channel(channel_id::SALON_DE_THE))
                .at(Amount::of_cents(400))
                .packed_in(
                    a_packaging_id(small),
                    ArticleId::from(article_id::BOITE_A_TARTELETTE),
                    Ratio::from(1),
                )
                .build(),
        );
        prices.push(OfferAtAnotherPrice {
            offer_id: OfferId::from(offer),
            price: unit_price(euros(200, 100), &per_kilogram()),
        });
    }
    (
        InMemoryCostsToRead::holding(recipes, articles),
        sales,
        after(prices),
    )
}

/// The reads asked of the stores to cost the set of as many recipes as given at another price,
/// and the number of recipes and margins answered.
fn reads_for(count: u128) -> (usize, usize, usize) {
    let (costs, sales, prices) = a_set_of(count);
    let venue = a_station_selling(Some(a_venue().build()), &sales);
    let products = products_of_the_set_to_sell();
    let today = on_the_sets_today();
    let reads = Cell::new(0);
    let (costs, venue, products) = (
        Counted {
            store: &costs,
            reads: &reads,
        },
        Counted {
            store: &venue,
            reads: &reads,
        },
        Counted {
            store: &products,
            reads: &reads,
        },
    );
    let ports = MarginPorts {
        full_costs: ChannelFullCostPorts {
            costs: FullCostPorts {
                recipes: &costs,
                articles: &costs,
                charges: &venue,
                settings: &venue,
                kwh_prices: &venue,
                station_time: &today,
            },
            channels: &venue,
            sales: &venue,
            products: &products,
        },
        venue: &venue,
    };
    let read = at_once(read_costs_at_another_price(ports, request(prices)));
    let costs = match read {
        Ok(Ok(costs)) => costs,
        Ok(Err(refusal)) => panic!("{}", refusal.message),
        Err(failure) => panic!("{failure}"),
    };
    (reads.get(), costs.recipes.len(), costs.margins.len())
}

#[test]
fn ac5_ten_then_a_hundred_recipes_articles_and_offers_changed_ask_the_same_number_of_reads() {
    let (ten, recipes_of_ten, margins_of_ten) = reads_for(10);
    let (a_hundred, recipes_of_a_hundred, margins_of_a_hundred) = reads_for(100);

    assert_eq!((recipes_of_ten, margins_of_ten), (10, 10));
    assert_eq!((recipes_of_a_hundred, margins_of_a_hundred), (100, 100));
    assert_eq!(ten, a_hundred, "the reads do not grow with what is changed");
}
