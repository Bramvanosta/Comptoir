//! The namings of the journal (`journal_to_read::OBJECT_NAMINGS`) name the entries the contexts
//! write, as they write them: the use cases of Purchasing and Recipes run in memory, their entries
//! merged in the order they were recorded, then listed (CPT-09.4 AC3; the AC3 cases of the route
//! tests of the journal). Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use std::sync::Arc;

use chrono::DateTime;
use comptoir_journal::testing::contract::example_station;
use comptoir_journal::testing::{AdvancingClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{
    Actor, ChangeEntry, ChangeRecorder, ChangesPage, ListChangesPorts, ListChangesRequest,
    ObjectName, list_changes,
};
use comptoir_kernel::TimeZone;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, IdGenerator, Quantity, Ratio, Unit};
use comptoir_lib::journal_to_read::OBJECT_NAMINGS;
use comptoir_profitability::testing::InMemoryProductsToSell;
use comptoir_profitability::testing::{InMemoryVenue, InMemoryVenueSettings};
use comptoir_profitability::{
    AddFixedChargeAmountRequest, ChangeVenuePorts, ChangeVenueRequest, ChargePeriod,
    CorrectTargetHourlyRateRequest, CreateFixedChargeRequest, FixedChargePorts,
    FixedChargeWithIdsPorts, MakeVenuePorts, MakeVenueRequest, RemoveProductionHoursRequest,
    RenameFixedChargeRequest, SetProductionHoursRequest, SetTargetHourlyRateRequest,
    TypedFixedChargeAmount, VenueChange, WorkSettingPorts, WorkSettingWithIdsPorts,
    add_fixed_charge_amount, change_the_venue, correct_target_hourly_rate, create_fixed_charge,
    make_the_venue, remove_production_hours, rename_fixed_charge, set_production_hours,
    set_target_hourly_rate,
};
use comptoir_profitability::{
    AppliancePorts, ApplianceWithIdsPorts, CreateApplianceRequest, RenameApplianceRequest,
    SetKwhPriceRequest, create_appliance, rename_appliance, set_kwh_price,
};
use comptoir_profitability::{
    ArticleToSell, ArticleTypeToSell, ChangeChannelRequest, ChannelChange, ChannelPorts,
    ChannelWithIdsPorts, CreateChannelRequest, PackagingToAdd, Product, ProductToSell,
    SellProductPorts, SellProductWithItsPackagingRequest, change_channel, create_channel,
    sell_product_with_its_packaging,
};
use comptoir_purchasing::testing::InMemoryPurchasing;
use comptoir_purchasing::testing::{InMemoryArticleSales, InMemoryArticleUses};
use comptoir_purchasing::{
    AddOfferPorts, AddOfferRequest, AddPurchasePricePorts, AddPurchasePriceRequest, ArticleChange,
    ArticleType, ChangeArticlePorts, ChangeArticleRequest, ChangeSupplierPorts,
    ChangeSupplierRequest, CreateArticlePorts, CreateArticleRequest, CreateSupplierPorts,
    CreateSupplierRequest, CreateVariantsPorts, CreateVariantsRequest, OfferDetails,
    SupplierChange, add_offer, add_purchase_price, change_article, change_supplier, create_article,
    create_supplier, create_variants,
};
use comptoir_purchasing::{
    MergeArticlesPorts, MergeArticlesRequest, MoveOfferPorts, MoveOfferRequest, merge_articles,
    move_offer,
};
use comptoir_recipes::testing::{
    InMemoryAppliances, InMemoryIngredients, InMemoryRecipeSales, InMemoryRecipes,
};
use comptoir_recipes::{
    AddComponentPorts, AddComponentRequest, AddNestedRecipePorts, AddNestedRecipeRequest,
    AddStepPorts, AddStepRequest, CategoryChange, ChangeCategoryPorts, ChangeCategoryRequest,
    ChangeRecipePorts, ChangeRecipeRequest, CreateCategoryPorts, CreateCategoryRequest,
    CreateRecipePorts, CreateRecipeRequest, DeleteRecipePorts, DeleteRecipeRequest, RecipeChange,
    StepContent, YieldDescription, add_component, add_nested_recipe, add_step, change_category,
    change_recipe, create_category, create_recipe, delete_recipe,
};
use uuid::Uuid;

/// Purchasing, Recipes and the venue in memory, each behind its unit, their entries timed by one clock and
/// identified by one generator, so that they merge in the order they were recorded.
struct Contexts {
    purchasing: InMemoryWriteUnit<InMemoryPurchasing>,
    recipes: InMemoryWriteUnit<InMemoryRecipes>,
    venue: InMemoryWriteUnit<InMemoryVenue>,
    settings: InMemoryWriteUnit<InMemoryVenueSettings>,
    ids: Arc<IdsInOrder>,
    station_time: FixedStationTime,
}

fn contexts() -> Contexts {
    let now = DateTime::parse_from_rfc3339("2026-03-02T08:30:00Z")
        .expect("an example time")
        .to_utc();
    let clock = Arc::new(AdvancingClock::from(now));
    let ids = Arc::new(IdsInOrder::default());
    let recorder = ChangeRecorder::new(clock, ids.clone(), example_station());
    Contexts {
        purchasing: InMemoryWriteUnit::new(InMemoryPurchasing::default(), recorder.clone()),
        recipes: InMemoryWriteUnit::new(InMemoryRecipes::default(), recorder.clone()),
        venue: InMemoryWriteUnit::new(InMemoryVenue::default(), recorder.clone()),
        settings: InMemoryWriteUnit::new(InMemoryVenueSettings::default(), recorder),
        ids,
        station_time: FixedStationTime::at(now, 1),
    }
}

fn person() -> Actor {
    Actor::Person
}

fn done<T, R: std::fmt::Debug, E: std::fmt::Display>(result: Result<Result<T, R>, E>) -> T {
    match result {
        Ok(Ok(value)) => value,
        Ok(Err(refusal)) => panic!("refused: {refusal:?}"),
        Err(failure) => panic!("failed: {failure}"),
    }
}

fn kilogram() -> YieldDescription {
    YieldDescription {
        quantity: Quantity::of(1, Unit::Kilogram),
        noun: None,
    }
}

fn named(kind: &str, id: impl Into<Uuid>, name: &str) -> ObjectName {
    ObjectName {
        kind: kind.to_string(),
        id: id.into().to_string(),
        name: Some(name.to_string()),
    }
}

impl Contexts {
    fn ids(&self) -> &dyn IdGenerator {
        self.ids.as_ref()
    }

    /// The page of the journal of both contexts, their entries in the order they were recorded.
    fn listed(&self) -> ChangesPage {
        let mut entries: Vec<ChangeEntry> = self
            .purchasing
            .recorded()
            .into_iter()
            .chain(self.recipes.recorded())
            .chain(self.venue.recorded())
            .chain(self.settings.recorded())
            .map(|recorded| recorded.entry)
            .collect();
        entries.sort_by_key(ChangeEntry::happened_at);
        let recorder = ChangeRecorder::new(
            Arc::new(AdvancingClock::from(DateTime::UNIX_EPOCH)),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let journal = InMemoryWriteUnit::new((), recorder).holding_entries(entries);
        let ports = ListChangesPorts {
            journal: &journal,
            namings: OBJECT_NAMINGS,
            station_time: &self.station_time,
        };
        at_once(list_changes(ports, ListChangesRequest::default()))
            .unwrap_or_else(|e| panic!("{e}"))
    }
}

/// The names of the entries of an object, the latest first, each read through the change of its
/// write (CPT-16.16).
fn names_of(page: &ChangesPage, id: impl Into<Uuid>) -> Vec<Vec<ObjectName>> {
    let id = id.into().to_string();
    page.changes
        .iter()
        .flat_map(|change| change.entries.iter().rev())
        .filter(|listed| listed.entry.object_id() == id)
        .map(|listed| listed.object_names.clone())
        .collect()
}

#[test]
fn ac3_names_a_category_by_its_name_then_a_component_made_of_a_nested_recipe_by_its_recipe_and_the_recipe_it_nests_and_a_step_by_its_recipe()
 {
    let c = contexts();
    let category = done(at_once(create_category(
        CreateCategoryPorts {
            categories: &c.recipes,
            writes: &c.recipes,
            ids: c.ids(),
        },
        CreateCategoryRequest {
            name: "Flans exemple".to_string(),
            colour: "gold".to_string(),
            icon: "citrus".to_string(),
            actor: person(),
        },
    )));
    let recipe = |name: &str| {
        done(at_once(create_recipe(
            CreateRecipePorts {
                recipes: &c.recipes,
                writes: &c.recipes,
                ids: c.ids(),
            },
            CreateRecipeRequest {
                name: name.to_string(),
                r#yield: kilogram(),
                category_id: None,
                icon: None,
                actor: person(),
            },
        )))
    };
    let base = recipe("Pâte exemple");
    let flan = recipe("Flan exemple");
    let component = done(at_once(add_nested_recipe(
        AddNestedRecipePorts {
            writes: &c.recipes,
            ids: c.ids(),
        },
        AddNestedRecipeRequest {
            recipe_id: flan.id(),
            nested_recipe_id: base.id(),
            quantity: Quantity::of(300, Unit::Gram),
            note: None,
            actor: person(),
        },
    )));
    let step = done(at_once(add_step(
        AddStepPorts {
            writes: &c.recipes,
            ids: c.ids(),
            appliances: &InMemoryAppliances::default(),
        },
        AddStepRequest {
            recipe_id: flan.id(),
            content: StepContent {
                text: "Cuire.".to_string(),
                working_time: None,
                appliance: None,
                appliance_id: None,
                appliance_time: None,
                resting_time: None,
            },
            actor: person(),
        },
    )));
    done(at_once(change_category(
        ChangeCategoryPorts {
            categories: &c.recipes,
            writes: &c.recipes,
        },
        ChangeCategoryRequest {
            id: category.id(),
            change: CategoryChange {
                name: Some("Flans pâtissiers exemple".to_string()),
                ..CategoryChange::default()
            },
            actor: person(),
        },
    )));
    for (id, name) in [
        (base.id(), "Pâte brisée exemple"),
        (flan.id(), "Flan nature exemple"),
    ] {
        done(at_once(change_recipe(
            ChangeRecipePorts {
                recipes: &c.recipes,
                writes: &c.recipes,
                sales: &InMemoryRecipeSales::default(),
            },
            ChangeRecipeRequest {
                id,
                change: RecipeChange {
                    name: Some(name.to_string()),
                    ..RecipeChange::default()
                },
                actor: person(),
            },
        )));
    }

    let page = c.listed();

    assert_eq!(
        names_of(&page, category.id()),
        [
            vec![named("category", category.id(), "Flans pâtissiers exemple")],
            vec![named("category", category.id(), "Flans exemple")],
        ]
    );
    assert_eq!(
        names_of(&page, component.component.id()),
        [vec![
            named("recipe", flan.id(), "Flan exemple"),
            named("recipe", base.id(), "Pâte exemple"),
        ]]
    );
    assert_eq!(
        names_of(&page, step.id()),
        [vec![named("recipe", flan.id(), "Flan exemple")]]
    );
}

#[test]
fn ac3_names_a_price_an_offer_and_a_component_by_the_names_their_article_supplier_and_recipe_had_then_after_the_article_is_renamed_and_the_recipe_deleted()
 {
    let c = contexts();
    let sugar = done(at_once(create_article(
        CreateArticlePorts {
            articles: &c.purchasing,
            writes: &c.purchasing,
            ids: c.ids(),
        },
        CreateArticleRequest {
            name: "Sucre exemple".to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            piece_weight: None,
            litre_weight: None,
            icon: None,
            actor: person(),
        },
    )));
    let mill = done(at_once(create_supplier(
        CreateSupplierPorts {
            suppliers: &c.purchasing,
            writes: &c.purchasing,
            ids: c.ids(),
        },
        CreateSupplierRequest {
            name: "Moulin exemple".to_string(),
            note: None,
            actor: person(),
        },
    )));
    let offer = done(at_once(add_offer(
        AddOfferPorts {
            writes: &c.purchasing,
            ids: c.ids(),
        },
        AddOfferRequest {
            article_id: sugar.id(),
            supplier_id: mill.id(),
            pack_size: Quantity::of(1, Unit::Kilogram),
            pack_name: None,
            actor: person(),
            details: OfferDetails::default(),
            variant_id: None,
        },
    )))
    .offer;
    let price = done(at_once(add_purchase_price(
        AddPurchasePricePorts {
            writes: &c.purchasing,
            ids: c.ids(),
            station_time: &c.station_time,
        },
        AddPurchasePriceRequest {
            offer_id: offer.id(),
            date: CalendarDay::parse("2025-11-12").unwrap_or_else(|r| panic!("{}", r.message)),
            amount: Amount::of_euros(Ratio::from(2)),
            actor: person(),
        },
    )));
    let tart = done(at_once(create_recipe(
        CreateRecipePorts {
            recipes: &c.recipes,
            writes: &c.recipes,
            ids: c.ids(),
        },
        CreateRecipeRequest {
            name: "Tarte exemple".to_string(),
            r#yield: kilogram(),
            category_id: None,
            icon: None,
            actor: person(),
        },
    )));
    let sugar_in_recipes: comptoir_recipes::ArticleId = Uuid::from(sugar.id()).into();
    let ingredients = InMemoryIngredients::default().holding_article(comptoir_recipes::Article {
        id: sugar_in_recipes,
        name: "Sucre exemple".to_string(),
        r#type: comptoir_recipes::ArticleType::Ingredient,
        unit: Unit::Gram,
        icon: sugar.icon(),
        variants: Vec::new(),
    });
    let component = done(at_once(add_component(
        AddComponentPorts {
            writes: &c.recipes,
            ingredients: &ingredients,
            ids: c.ids(),
        },
        AddComponentRequest {
            recipe_id: tart.id(),
            article_id: sugar_in_recipes,
            quantity: Quantity::of(250, Unit::Gram),
            note: None,
            loss: None,
            offer_id: None,
            variant_id: None,
            actor: person(),
        },
    )));
    done(at_once(change_article(
        ChangeArticlePorts {
            articles: &c.purchasing,
            writes: &c.purchasing,
            uses: &InMemoryArticleUses::default(),
            sales: &InMemoryArticleSales::default(),
            station_time: &c.station_time,
        },
        ChangeArticleRequest {
            id: sugar.id(),
            change: ArticleChange {
                name: Some("Sucre roux exemple".to_string()),
                ..ArticleChange::default()
            },
            actor: person(),
        },
    )));
    done(at_once(change_supplier(
        ChangeSupplierPorts {
            suppliers: &c.purchasing,
            writes: &c.purchasing,
        },
        ChangeSupplierRequest {
            id: mill.id(),
            change: SupplierChange {
                name: Some("Moulin du coin exemple".to_string()),
                ..SupplierChange::default()
            },
            actor: person(),
        },
    )));
    done(at_once(delete_recipe(
        DeleteRecipePorts {
            writes: &c.recipes,
            sales: &InMemoryRecipeSales::default(),
        },
        DeleteRecipeRequest {
            id: tart.id(),
            actor: person(),
        },
    )));

    let page = c.listed();

    let sugar_then = named("article", sugar.id(), "Sucre exemple");
    let mill_then = named("supplier", mill.id(), "Moulin exemple");
    let tart_then = named("recipe", tart.id(), "Tarte exemple");
    let sugar_renamed = named("article", sugar.id(), "Sucre roux exemple");
    assert_eq!(
        [
            names_of(&page, offer.id()),
            names_of(&page, price.id()),
            names_of(&page, component.component.id()),
            names_of(&page, tart.id()),
        ],
        [
            vec![vec![sugar_then.clone(), mill_then.clone()]],
            vec![vec![sugar_then.clone(), mill_then]],
            // Its deletion, after the article was renamed, then its addition.
            vec![
                vec![tart_then.clone(), sugar_renamed],
                vec![tart_then.clone(), sugar_then],
            ],
            vec![vec![tart_then.clone()], vec![tart_then]],
        ]
    );
}

#[test]
fn a_variant_is_named_by_the_name_its_article_had_then() {
    let c = contexts();
    let chocolate = done(at_once(create_article(
        CreateArticlePorts {
            articles: &c.purchasing,
            writes: &c.purchasing,
            ids: c.ids(),
        },
        CreateArticleRequest {
            name: "Chocolat noir exemple".to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            piece_weight: None,
            litre_weight: None,
            icon: None,
            actor: person(),
        },
    )));
    let (first, second) = done(at_once(create_variants(
        CreateVariantsPorts {
            writes: &c.purchasing,
            ids: c.ids(),
        },
        CreateVariantsRequest {
            article_id: chocolate.id(),
            first_name: "70 %".to_string(),
            name: "64 %".to_string(),
            piece_weight: None,
            litre_weight: None,
            actor: person(),
        },
    )));
    done(at_once(change_article(
        ChangeArticlePorts {
            articles: &c.purchasing,
            writes: &c.purchasing,
            uses: &InMemoryArticleUses::default(),
            sales: &InMemoryArticleSales::default(),
            station_time: &c.station_time,
        },
        ChangeArticleRequest {
            id: chocolate.id(),
            change: ArticleChange {
                name: Some("Chocolat de couverture exemple".to_string()),
                ..ArticleChange::default()
            },
            actor: person(),
        },
    )));

    let page = c.listed();

    let then = named("article", chocolate.id(), "Chocolat noir exemple");
    assert_eq!(
        [names_of(&page, first.id()), names_of(&page, second.id())],
        [vec![vec![then.clone()]], vec![vec![then]]]
    );
}

#[test]
fn names_the_venue_by_its_name_once_it_has_one_and_by_none_as_the_core_made_it() {
    let c = contexts();
    let id = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01);
    at_once(make_the_venue(
        MakeVenuePorts { writes: &c.venue },
        MakeVenueRequest {
            id: id.into(),
            time_zone: TimeZone::parse("Europe/Paris").expect("an example zone"),
            actor: Actor::System {
                name: "opening".to_string(),
            },
        },
    ))
    .unwrap_or_else(|e| panic!("{e}"));
    done(at_once(change_the_venue(
        ChangeVenuePorts { writes: &c.venue },
        ChangeVenueRequest {
            change: VenueChange {
                name: Some("Salon de thé exemple".to_string()),
                ..VenueChange::default()
            },
            actor: person(),
        },
    )));

    let page = c.listed();

    let unnamed = ObjectName {
        kind: "venue".to_string(),
        id: id.to_string(),
        name: None,
    };
    assert_eq!(
        names_of(&page, id),
        [
            vec![named("venue", id, "Salon de thé exemple")],
            vec![unnamed]
        ]
    );
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("an example day")
}

/// CPT-12.8 AC4: a fixed charge is named by its name, an amount by its charge, as each was then,
/// and a dated value of the target hourly rate or of the production hours by its day, a removed
/// one too.
#[test]
fn cpt_12_8_ac4_names_a_charge_by_its_name_an_amount_by_its_charge_and_a_dated_value_by_its_day() {
    let c = contexts();
    let charge = done(at_once(create_fixed_charge(
        FixedChargeWithIdsPorts {
            writes: &c.settings,
            ids: c.ids(),
        },
        CreateFixedChargeRequest {
            name: "Loyer exemple".to_string(),
            first_amount: TypedFixedChargeAmount {
                date: day("2026-09-01"),
                amount: Amount::of_cents(68000),
                period: ChargePeriod::Month,
            },
            actor: person(),
        },
    )));
    let first_amount = charge.amounts()[0].id();
    done(at_once(rename_fixed_charge(
        FixedChargePorts {
            writes: &c.settings,
        },
        RenameFixedChargeRequest {
            id: charge.id(),
            name: "Loyer du laboratoire".to_string(),
            actor: person(),
        },
    )));
    let raised = done(at_once(add_fixed_charge_amount(
        FixedChargeWithIdsPorts {
            writes: &c.settings,
            ids: c.ids(),
        },
        AddFixedChargeAmountRequest {
            charge_id: charge.id(),
            amount: TypedFixedChargeAmount {
                date: day("2026-11-01"),
                amount: Amount::of_cents(71450),
                period: ChargePeriod::Month,
            },
            actor: person(),
        },
    )));
    let rate = done(at_once(set_target_hourly_rate(
        WorkSettingWithIdsPorts {
            writes: &c.settings,
            ids: c.ids(),
        },
        SetTargetHourlyRateRequest {
            date: day("2026-11-01"),
            amount: Amount::of_cents(2000),
            actor: person(),
        },
    )));
    done(at_once(correct_target_hourly_rate(
        WorkSettingPorts {
            writes: &c.settings,
        },
        CorrectTargetHourlyRateRequest {
            id: rate.id(),
            amount: Amount::of_cents(2100),
            actor: person(),
        },
    )));
    let hours = done(at_once(set_production_hours(
        WorkSettingWithIdsPorts {
            writes: &c.settings,
            ids: c.ids(),
        },
        SetProductionHoursRequest {
            date: day("2026-09-01"),
            hours_per_week: Ratio::of(30, 1),
            weeks_per_year: 46,
            actor: person(),
        },
    )));
    done(at_once(remove_production_hours(
        WorkSettingPorts {
            writes: &c.settings,
        },
        RemoveProductionHoursRequest {
            id: hours.id(),
            actor: person(),
        },
    )));

    let page = c.listed();

    assert_eq!(
        names_of(&page, charge.id()),
        [
            vec![named("fixed-charge", charge.id(), "Loyer du laboratoire")],
            vec![named("fixed-charge", charge.id(), "Loyer exemple")],
        ]
    );
    assert_eq!(
        names_of(&page, first_amount),
        [vec![named("fixed-charge", charge.id(), "Loyer exemple")]]
    );
    assert_eq!(
        names_of(&page, raised.id()),
        [vec![named(
            "fixed-charge",
            charge.id(),
            "Loyer du laboratoire"
        )]]
    );
    assert_eq!(
        names_of(&page, rate.id()),
        [
            vec![named("target-hourly-rate", rate.id(), "2026-11-01")],
            vec![named("target-hourly-rate", rate.id(), "2026-11-01")],
        ]
    );
    assert_eq!(
        names_of(&page, hours.id()),
        [
            vec![named("production-hours", hours.id(), "2026-09-01")],
            vec![named("production-hours", hours.id(), "2026-09-01")],
        ]
    );
}

/// CPT-11.8: an appliance is named by its name as it was then, and a dated price of the kWh by its
/// day.
#[test]
fn cpt_11_8_names_an_appliance_by_its_name_and_a_price_of_the_kwh_by_its_day() {
    let c = contexts();
    let appliance = done(at_once(create_appliance(
        ApplianceWithIdsPorts {
            writes: &c.settings,
            ids: c.ids(),
        },
        CreateApplianceRequest {
            name: "Four ventil\u{E9}".to_string(),
            power: Ratio::of(6, 1),
            utilisation: Some(Ratio::of(60, 1)),
            actor: person(),
        },
    )));
    done(at_once(rename_appliance(
        AppliancePorts {
            writes: &c.settings,
        },
        RenameApplianceRequest {
            id: appliance.id(),
            name: "Four mixte".to_string(),
            actor: person(),
        },
    )));
    let price = done(at_once(set_kwh_price(
        WorkSettingWithIdsPorts {
            writes: &c.settings,
            ids: c.ids(),
        },
        SetKwhPriceRequest {
            date: day("2026-08-01"),
            amount: Amount::of_cents(25),
            actor: person(),
        },
    )));

    let page = c.listed();

    assert_eq!(
        names_of(&page, appliance.id()),
        [
            vec![named("appliance", appliance.id(), "Four mixte")],
            vec![named("appliance", appliance.id(), "Four ventil\u{E9}")],
        ]
    );
    assert_eq!(
        names_of(&page, price.id()),
        [vec![named("kwh-price", price.id(), "2026-08-01")]]
    );
}

/// CPT-13.8 AC3: a channel is named by its name, a sale by its channel then its product, an
/// article here, as its kind tells, and a packaging by its sale's two then its article, as they
/// were named then: after the channel is renamed, the entries before keep its name of then.
#[test]
fn cpt_13_8_ac3_names_a_channel_by_its_name_a_sale_by_its_channel_and_its_product_and_a_packaging_by_both_and_its_article()
 {
    let c = contexts();
    let article = |name: &str, article_type| {
        done(at_once(create_article(
            CreateArticlePorts {
                articles: &c.purchasing,
                writes: &c.purchasing,
                ids: c.ids(),
            },
            CreateArticleRequest {
                name: name.to_string(),
                article_type,
                unit: Unit::Piece,
                piece_weight: None,
                litre_weight: None,
                icon: None,
                actor: person(),
            },
        )))
    };
    let lemonade = article("Limonade exemple", ArticleType::ResoldAsItIs);
    let cup = article("Gobelet exemple", ArticleType::Packaging);
    let to_sell = |id: Uuid, name: &str, article_type| {
        ProductToSell::Article(ArticleToSell {
            id: id.into(),
            name: name.to_string(),
            article_type,
            unit: Unit::Piece,
        })
    };
    let products = InMemoryProductsToSell::default()
        .holding(to_sell(
            lemonade.id().into(),
            "Limonade exemple",
            ArticleTypeToSell::ResoldAsItIs,
        ))
        .holding(to_sell(
            cup.id().into(),
            "Gobelet exemple",
            ArticleTypeToSell::Packaging,
        ));
    let channel = done(at_once(create_channel(
        ChannelWithIdsPorts {
            writes: &c.settings,
            ids: c.ids(),
        },
        CreateChannelRequest {
            name: "Commande".to_string(),
            actor: person(),
        },
    )));
    let sale = done(at_once(sell_product_with_its_packaging(
        SellProductPorts {
            writes: &c.settings,
            products: &products,
            ids: c.ids(),
        },
        SellProductWithItsPackagingRequest {
            channel_id: channel.id(),
            product: Product::Article(Uuid::from(lemonade.id()).into()),
            price: Amount::of_cents(350),
            vat_rate: None,
            packaging: vec![PackagingToAdd {
                article_id: Uuid::from(cup.id()).into(),
                quantity_per_piece: Ratio::of(1, 1),
            }],
            actor: person(),
        },
    )));
    done(at_once(change_channel(
        ChannelPorts {
            writes: &c.settings,
        },
        ChangeChannelRequest {
            id: channel.id(),
            change: ChannelChange {
                name: Some("Commande en ligne".to_string()),
                ..ChannelChange::default()
            },
            actor: person(),
        },
    )));

    let page = c.listed();

    let commande = named("channel", channel.id(), "Commande");
    let the_lemonade = named("article", lemonade.id(), "Limonade exemple");
    assert_eq!(
        names_of(&page, channel.id()),
        [
            vec![named("channel", channel.id(), "Commande en ligne")],
            vec![commande.clone()],
        ]
    );
    assert_eq!(
        names_of(&page, sale.id()),
        [vec![commande.clone(), the_lemonade.clone()]]
    );
    assert_eq!(
        names_of(&page, sale.packaging()[0].id),
        [vec![
            commande,
            the_lemonade,
            named("article", cup.id(), "Gobelet exemple"),
        ]]
    );
}

/// CPT-15.11 AC1 and AC3: an offer moved is named by the article it goes to, its supplier and the
/// article it left; merged back, by the article kept, its supplier and the article merged, whose
/// deletion is named by its name.
#[test]
fn cpt_15_11_names_an_offer_moved_by_the_article_it_went_to_and_the_one_it_left_and_the_article_merged_by_its_name()
 {
    let c = contexts();
    let article = |name: &str| {
        done(at_once(create_article(
            CreateArticlePorts {
                articles: &c.purchasing,
                writes: &c.purchasing,
                ids: c.ids(),
            },
            CreateArticleRequest {
                name: name.to_string(),
                article_type: ArticleType::Ingredient,
                unit: Unit::Gram,
                piece_weight: None,
                litre_weight: None,
                icon: None,
                actor: person(),
            },
        )))
        .id()
    };
    let supplier = |name: &str| {
        done(at_once(create_supplier(
            CreateSupplierPorts {
                suppliers: &c.purchasing,
                writes: &c.purchasing,
                ids: c.ids(),
            },
            CreateSupplierRequest {
                name: name.to_string(),
                note: None,
                actor: person(),
            },
        )))
        .id()
    };
    let offer = |article_id, supplier_id| {
        done(at_once(add_offer(
            AddOfferPorts {
                writes: &c.purchasing,
                ids: c.ids(),
            },
            AddOfferRequest {
                article_id,
                supplier_id,
                pack_size: Quantity::of(10, Unit::Kilogram),
                pack_name: None,
                actor: person(),
                details: OfferDetails::default(),
                variant_id: None,
            },
        )))
        .offer
        .id()
    };
    let butter_82 = article("Beurre doux 82 % exemple");
    let butter = article("Beurre doux exemple");
    let dairy = supplier("Laiterie exemple");
    let wholesaler = supplier("Grossiste exemple");
    offer(butter_82, dairy);
    let carton = offer(butter_82, wholesaler);
    let uses = InMemoryArticleUses::default();
    done(at_once(move_offer(
        MoveOfferPorts {
            writes: &c.purchasing,
            pins: &uses,
        },
        MoveOfferRequest {
            offer_id: carton,
            article_id: butter,
            variant_id: None,
            actor: person(),
        },
    )));
    done(at_once(merge_articles(
        MergeArticlesPorts {
            writes: &c.purchasing,
            uses: &uses,
            sales: &InMemoryArticleSales::default(),
        },
        MergeArticlesRequest {
            kept_article_id: butter_82,
            merged_article_id: butter,
            preferred_offer_id: None,
            actor: person(),
        },
    )));

    let page = c.listed();

    let butter_82_named = named("article", butter_82, "Beurre doux 82 % exemple");
    let butter_named = named("article", butter, "Beurre doux exemple");
    let wholesaler = named("supplier", wholesaler, "Grossiste exemple");
    assert_eq!(
        [names_of(&page, carton), names_of(&page, butter)],
        [
            // Merged back, then moved, then added.
            vec![
                vec![
                    butter_82_named.clone(),
                    wholesaler.clone(),
                    butter_named.clone(),
                ],
                vec![
                    butter_named.clone(),
                    wholesaler.clone(),
                    butter_82_named.clone(),
                ],
                vec![butter_82_named, wholesaler],
            ],
            // Deleted by the merge, then created.
            vec![vec![butter_named.clone()], vec![butter_named]],
        ]
    );
}

/// CPT-16.9 AC2: the assistant's price of the butter undone by the person at the station, the
/// journal names the undo by this station, of a price of Beurre doux 82 % at Laiterie exemple,
/// the write it undoes given, and that write marked undone by it.
#[tokio::test]
async fn cpt_16_9_ac2_an_undo_is_named_as_the_change_it_undoes() {
    let set = undo_support::UndoOnSqlite::new().await;
    let write = set.butter_at_9_70_by_the_assistant().await;
    set.undone(write).await.expect("the write undone");

    let changes = set.changes_as_json().await;

    let (undo, undone) = (&changes[0], &changes[1]);
    assert_eq!(undo["actor"]["nameShown"], "Ce poste");
    assert_eq!(undo["said"], "purchasePrice");
    assert_eq!(undo["action"], "deleted");
    assert_eq!(undo["namesShown"]["article"], "Beurre doux 82 %");
    assert_eq!(undo["namesShown"]["supplier"], "Laiterie exemple");
    assert_eq!(undo["undoes"], write.to_string());
    assert_eq!(undo["undoneBy"], serde_json::Value::Null);
    // Its detail, by the core: the price it took away, as the change it undoes said it.
    assert_eq!(
        undo["detailShown"],
        "Laiterie exemple\u{202F}: 9,70\u{A0}\u{20AC}, \u{E0} partir du 30 nov. 2026."
    );
    assert_eq!(undone["actor"]["nameShown"], undo_support::ASSISTANT);
    assert_eq!(undone["undoneBy"], undo["write"]);
}

/// A request asked by the assistant, on the example set on SQLite: its identifier.
async fn request_asked(set: &undo_support::UndoOnSqlite, asks: serde_json::Value) -> Uuid {
    let asked = comptoir_lib::commands::ask_request_inner(
        &set.assistant.ports().await,
        support::arguments(asks),
    )
    .await
    .expect("the request asked");
    support::id_of(&asked)
}

/// CPT-16.11 AC2 and AC3: a request is named by what it asks of, as it was then: the removal of a
/// component by its recipe, the prices by their supplier, in the line of its refusal said by the
/// person at the station. An asking is no line of the day: `À valider` shows it while it waits.
#[tokio::test]
async fn cpt_16_11_ac2_ac3_a_request_is_named_by_what_it_asks_of() {
    let set = undo_support::UndoOnSqlite::new().await;
    let component = comptoir_example_data::component_id(5, 1);
    let removal = serde_json::json!({
        "asks": "deletion",
        "objectKind": "recipe-component",
        "objectId": component,
    });
    let prices = serde_json::json!({
        "asks": "supplierPrices",
        "supplierId": comptoir_example_data::supplier_id::GROSSISTE,
        "day": "2026-12-01",
        "prices": [{ "offerId": comptoir_example_data::offer_id::SUCRE, "amount": "14,10" }],
    });
    let removal = request_asked(&set, removal).await;
    let prices = request_asked(&set, prices).await;
    let tart: String = sqlx::query_scalar("SELECT name FROM recipe WHERE id = ?")
        .bind(comptoir_example_data::recipe_id::TARTELETTE.to_string())
        .fetch_one(set.database.pool())
        .await
        .expect("the tart's name");

    let asked = set.changes_as_json().await;
    for request in [removal, prices] {
        comptoir_lib::commands::refuse_request_inner(&set.purchasing.ports().await, request)
            .await
            .expect("the request refused");
    }
    let refused = set.changes_as_json().await;

    let said = |change: &serde_json::Value| {
        (
            change["actor"]["nameShown"]
                .as_str()
                .expect("an actor")
                .to_string(),
            change["verbShown"].as_str().expect("a verb").to_string(),
            change["namesShown"]["name"]
                .as_str()
                .expect("a name")
                .to_string(),
        )
    };
    let owned = |(actor, verb, name): (&str, &str, &str)| {
        (actor.to_string(), verb.to_string(), name.to_string())
    };
    assert!(asked.iter().all(|change| change["said"] != "request"));
    assert_eq!(
        [said(&refused[0]), said(&refused[1])],
        [
            owned((
                "Ce poste",
                "a refus\u{E9} de changer 1 prix de",
                "Grossiste exemple"
            )),
            owned((
                "Ce poste",
                "a refus\u{E9} de retirer un composant de",
                &tart
            )),
        ]
    );
    let requests = refused
        .iter()
        .filter(|change| change["said"] == "request")
        .count();
    assert_eq!(requests, 2);
}

/// CPT-29.17 AC3: EX-2041 recorded, the journal's first change is the recording by this station,
/// named by the invoice's number, `Depuis une facture.` opening its detail, which counts what it
/// wrote; the screen says it `a enregistré la facture EX-2041` (`activity.said.invoice`).
#[tokio::test]
async fn cpt_29_17_ac3_the_journal_says_a_recording_by_its_invoice() {
    let set = undo_support::UndoOnSqlite::new().await;
    let write = set.ex_2041_recorded().await;

    let changes = set.changes_as_json().await;

    let recording = &changes[0];
    assert_eq!(recording["write"], write.to_string());
    assert_eq!(recording["actor"]["nameShown"], "Ce poste");
    assert_eq!(recording["said"], "invoice");
    assert_eq!(recording["action"], "changed");
    assert_eq!(recording["namesShown"]["name"], "EX-2041");
    assert_eq!(
        recording["detailShown"],
        "Depuis une facture. 2 prix, 1 article, 1 offre, 1 libell\u{E9}."
    );
}

/// CPT-29.17: an invoice recorded without a number is named `sans numéro` in the journal, as the
/// banner and the source of a price name it, not `sans nom`.
#[tokio::test]
async fn cpt_29_17_an_invoice_without_a_number_is_said_sans_numero() {
    let set = undo_support::UndoOnSqlite::new().await;
    let write = set.ex_2041_recorded_without_its_number().await;

    let changes = set.changes_as_json().await;

    let recording = &changes[0];
    assert_eq!(recording["write"], write.to_string());
    assert_eq!(recording["said"], "invoice");
    assert_eq!(recording["namesShown"]["name"], "sans num\u{E9}ro");
}
