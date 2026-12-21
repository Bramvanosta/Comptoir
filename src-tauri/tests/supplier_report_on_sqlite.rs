//! The operations of the supplier report on SQLite (CPT-15.8), composed as the application
//! composes them: the example data set loaded through the use cases of the three contexts
//! (`load_example_data`), the venue made by the core, read on the set's today, the channel shown
//! the first created and labour included, as a station that chose neither reads them. Every
//! figure, day, count and sentence is the one the mockups of the report write, written by the
//! core. And the statements asked do not grow with the suppliers, the offers and the recipes,
//! counted alone in a child process of this binary. Examples of a fictional pastry shop.

use std::process::Command;
use std::sync::Arc;

use comptoir_example_data::{article_id, channel_id, example_data, offer_id, supplier_id};
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    ShownOn, add_component_inner, add_offer_inner, add_purchase_price_inner, create_article_inner,
    create_recipe_inner, create_supplier_inner, read_purchases_of_supplier_inner,
    read_supplier_report_inner,
};
use comptoir_lib::contract::{
    ArticleCreation, ArticleType, ComponentAddition, CountedParts, ErrorDto, FirstOfferCreation,
    InvalidInput, PurchasePriceAddition, RecipeCreation, ShownPurchasesOfSupplier,
    ShownSupplierReport, SupplierCreation, Tone, Toned, TypedQuantity, TypedRefusal, Unit,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_purchasing::OfferReading;
use comptoir_sqlite::test_database::TestDatabase;
use uuid::Uuid;

/// The message of a text that is no day.
const NOT_A_DAY: &str = "A day is written as French writes it, such as 30 nov. 2026, 30 novembre \
                         2026, 30/11/2026 or 30/11, or as the year, the month and the day, such \
                         as 2026-11-30.";

/// What a station that chose no channel and kept labour reads the report on.
const AS_THE_STATION_KEEPS: ShownOn = ShownOn {
    channel_id: None,
    counted_parts: CountedParts::ALL,
};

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

    async fn report(
        &self,
        since: Option<&str>,
        search: &str,
    ) -> Result<ShownSupplierReport, ErrorDto> {
        self.report_on(since, search, AS_THE_STATION_KEEPS).await
    }

    /// The report on the channel and with the labour a station keeps.
    async fn report_on(
        &self,
        since: Option<&str>,
        search: &str,
        shown_on: ShownOn,
    ) -> Result<ShownSupplierReport, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        read_supplier_report_inner(
            &ports,
            since.map(str::to_string),
            search.to_string(),
            shown_on,
        )
        .await
    }

    async fn purchases_of(
        &self,
        supplier: Uuid,
        since: Option<&str>,
    ) -> Result<ShownPurchasesOfSupplier, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        read_purchases_of_supplier_inner(
            &CostsPorts::of(&purchasing, &recipes),
            supplier,
            since.map(str::to_string),
        )
        .await
    }
}

fn plain(shown: &str) -> Toned {
    Toned {
        shown: shown.to_string(),
        tone: Tone::Plain,
    }
}

fn muted(shown: &str) -> Toned {
    Toned {
        shown: shown.to_string(),
        tone: Tone::Muted,
    }
}

impl LoadedSet {
    /// A price added to an offer, through the operation of the prices.
    async fn priced(&self, offer: Uuid, date: &str, euros: &str) {
        add_purchase_price_inner(
            &self.purchasing.ports().await,
            offer,
            PurchasePriceAddition {
                date: date.to_string(),
                amount: euros.to_string(),
            },
        )
        .await
        .expect("the price added");
    }
}

/// CPT-15.8 AC1: read without a day, the report answers since 1 September 2026, its subtitle, the
/// metas of its three sections and the twelve days "Depuis" offers, from the latest.
#[tokio::test]
async fn cpt_15_8_ac1_read_without_a_day_the_report_answers_since_1_september_with_its_subtitle_and_its_metas()
 {
    let set = LoadedSet::new().await;

    let report = set.report(None, "").await.expect("the report");

    assert_eq!(report.since, "2026-09-01");
    assert_eq!(report.since_shown, "le 1er sept. 2026");
    assert_eq!(
        report.subtitle,
        "6 fournisseurs, 4 prix chang\u{E9}s depuis le 1er sept."
    );
    assert_eq!(report.suppliers_shown, "16 offres retenues");
    assert_eq!(report.cheaper_elsewhere_shown, "1");
    assert_eq!(report.changed_prices_shown, "4, dont 4 en hausse");
    let offered: Vec<(&str, bool)> = report
        .choices
        .iter()
        .map(|choice| (choice.shown.as_str(), choice.is_default))
        .collect();
    assert_eq!(offered.len(), 12, "{offered:?}");
    assert_eq!(offered[0], ("le 1er oct. 2026", false));
    assert_eq!(offered[1], ("le 1er sept. 2026", true));
    assert_eq!(offered[11], ("le 1er nov. 2025", false));
    assert_eq!(report.choices[1].day, "2026-09-01");
}

/// CPT-15.8 AC1: a day asked is read as typed or as the wire writes it; one after today is
/// refused as `report_day_after_today`, and a text that is no day on `since`.
#[tokio::test]
async fn cpt_15_8_ac1_a_day_asked_is_read_and_one_after_today_or_no_day_is_refused() {
    let set = LoadedSet::new().await;

    let since_november = set.report(Some("1er nov."), "").await.expect("the report");
    let after_today = set.report(Some("2026-12-01"), "").await;
    let no_day = set.report(Some("Exemple"), "").await;

    assert_eq!(since_november.since, "2026-11-01");
    assert_eq!(
        since_november.subtitle,
        "6 fournisseurs, 3 prix chang\u{E9}s depuis le 1er nov."
    );
    assert_eq!(
        after_today.map(|report| report.since),
        Err(ErrorDto::ReportDayAfterToday {
            message: "The report is read since 2026-11-30 at the latest, today at the venue: no \
                      price after it counts yet."
                .to_string(),
        })
    );
    assert_eq!(
        no_day.map(|report| report.since),
        Err(ErrorDto::InvalidInput {
            message: NOT_A_DAY.to_string(),
            data: InvalidInput {
                field: "since".to_string(),
                reason: Some(TypedRefusal::NotADay),
            },
        })
    );
}

/// CPT-15.8 AC2: the suppliers in the order of the mockup, the most preferred offers first, then
/// the latest price, then the name; and the butter cheaper at Grossiste exemple.
#[tokio::test]
async fn cpt_15_8_ac2_the_suppliers_come_in_the_order_of_the_mockup_and_the_butter_is_cheaper_elsewhere()
 {
    let set = LoadedSet::new().await;

    let report = set.report(None, "").await.expect("the report");

    let names: Vec<&str> = report
        .suppliers
        .iter()
        .map(|one| one.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Grossiste exemple",
            "Emballages exemple",
            "Laiterie exemple",
            "Primeur exemple",
            "Chocolatier exemple",
            "Minoterie exemple",
        ]
    );
    let grossiste = &report.suppliers[0];
    assert_eq!(grossiste.preferred_offers_shown, "6");
    assert_eq!(grossiste.other_offers, plain("1"));
    assert_eq!(grossiste.changed_prices, plain("1"));
    assert_eq!(grossiste.latest_price, muted("le 3 nov."));
    assert_eq!(grossiste.note_shown, "Livraison le mardi et le vendredi");
    let minoterie = &report.suppliers[5];
    assert_eq!(minoterie.preferred_offers_shown, "1");
    assert_eq!(minoterie.other_offers, muted("aucune"));
    assert_eq!(minoterie.changed_prices, muted("aucun"));
    assert_eq!(minoterie.latest_price, muted("le 3 nov."));
    assert_eq!(minoterie.note_shown, "Sans note");
    assert_eq!(report.cheaper_elsewhere.len(), 1);
    assert_eq!(report.cheaper_elsewhere[0].name, "Beurre doux 82 %");
    // CPT-15.1: the carton, which "Comparer les offres" selects.
    assert_eq!(
        report.cheaper_elsewhere[0].offer_id,
        offer_id::BEURRE_GROSSISTE.to_string()
    );
    assert_eq!(
        report.cheaper_elsewhere[0].said,
        "Grossiste exemple, carton de 10 kg : 8,90\u{A0}\u{20AC} / kg, 5,3\u{A0}% de moins que \
         l'offre retenue"
    );
}

/// CPT-15.8 AC3: the prices changed, the largest rise first, each with its unit price, the price
/// before, its change and the recipes that reach its article, those under their target on Salon de
/// thé told; the search keeps the butter's rows alone.
#[tokio::test]
async fn cpt_15_8_ac3_the_prices_changed_the_largest_rise_first_with_the_recipes_under_their_target_and_the_search_keeps_the_butter()
 {
    let set = LoadedSet::new().await;

    let report = set.report(None, "").await.expect("the report");
    let searched = set.report(None, "BEUR").await.expect("the report searched");

    let changed = &report.changed_prices;
    assert_eq!(changed.len(), 4);
    let citron = &changed[0];
    assert_eq!(citron.name, "Citron jaune");
    assert_eq!(citron.supplier_name, "Primeur exemple");
    assert_eq!(citron.pack, "cagette de 5 kg");
    assert_eq!(citron.price, "3,20\u{A0}\u{20AC}");
    assert_eq!(citron.per.as_deref(), Some("/ kg"));
    assert_eq!(citron.before, "2,80\u{A0}\u{20AC} avant le 17 nov.");
    assert_eq!(citron.change, plain("+14,3\u{A0}%"));
    assert_eq!(citron.recipes, plain("3"));
    let butter = changed
        .iter()
        .find(|one| one.name == "Beurre doux 82 %")
        .expect("the butter");
    assert_eq!(butter.supplier_name, "Laiterie exemple");
    assert_eq!(butter.change, plain("+5,0\u{A0}%"));
    assert_eq!(
        butter.recipes,
        Toned {
            shown: "7, dont 1 sous l'objectif".to_string(),
            tone: Tone::Bad,
        }
    );
    assert_eq!(changed[3].name, "Sucre semoule");
    assert_eq!(changed[3].change, plain("+4,7\u{A0}%"));
    let kept: Vec<&str> = searched
        .changed_prices
        .iter()
        .map(|one| one.name.as_str())
        .chain(
            searched
                .cheaper_elsewhere
                .iter()
                .map(|one| one.name.as_str()),
        )
        .collect();
    assert_eq!(kept, ["Beurre doux 82 %", "Beurre doux 82 %"]);
    assert_eq!(searched.changed_prices_shown, "1, dont 1 en hausse");
    assert_eq!(
        searched.suppliers.len(),
        6,
        "the search keeps every supplier"
    );
}

/// CPT-15.8 AC4: Laiterie exemple, its butter with its curve of three points and its milk
/// unchanged without one; Emballages exemple, no price changed, one price per offer since
/// 8 September 2026.
#[tokio::test]
async fn cpt_15_8_ac4_laiterie_has_the_butter_with_its_curve_and_the_milk_unchanged_and_emballages_no_price_changed()
 {
    let set = LoadedSet::new().await;

    let laiterie = set
        .purchases_of(supplier_id::LAITERIE, None)
        .await
        .expect("Laiterie exemple");
    let emballages = set
        .purchases_of(supplier_id::EMBALLAGES, None)
        .await
        .expect("Emballages exemple");

    assert_eq!(
        laiterie.subtitle,
        "Minimum de commande : 60 \u{20AC}, 2 offres retenues"
    );
    assert_eq!(laiterie.offers_shown, "2 offres");
    assert_eq!(laiterie.since_shown, "le 1er sept.");
    let butter = &laiterie.offers[0];
    assert_eq!(butter.name, "Beurre doux 82 %");
    assert_eq!(butter.subtitle, "Ingr\u{E9}dient, 2 offres");
    assert_eq!(butter.pack, "Plaque de 1 kg");
    assert_eq!(
        butter.detail,
        "retenue, plaque de 1 kg \u{E0} 9,40\u{A0}\u{20AC}"
    );
    assert_eq!(butter.price.as_deref(), Some("9,40\u{A0}\u{20AC}"));
    assert_eq!(butter.price_since.as_deref(), Some("depuis le 12 nov."));
    assert_eq!(butter.change, plain("+5,0\u{A0}%"));
    assert_eq!(butter.recipes_shown, "7");
    let milk = &laiterie.offers[1];
    assert_eq!(milk.name, "Lait entier");
    assert_eq!(milk.change, muted("inchang\u{E9}"));
    assert_eq!(laiterie.curves.len(), 1, "the butter's curve alone");
    let curve = &laiterie.curves[0];
    assert_eq!(curve.name, "Beurre doux 82 %");
    let points: Vec<&str> = curve
        .prices
        .prices
        .iter()
        .map(|point| point.shown.as_str())
        .collect();
    assert_eq!(
        points,
        [
            "8,95\u{A0}\u{20AC}",
            "9,10\u{A0}\u{20AC}",
            "9,40\u{A0}\u{20AC}"
        ]
    );
    assert_eq!(curve.prices.per.as_deref(), Some("kg"));
    assert_eq!(laiterie.unchanged, None);
    let cup = emballages
        .offers
        .iter()
        .find(|offer| offer.name == "Gobelet \u{E0} emporter")
        .expect("the cup");
    assert_eq!(
        cup.pack, "Lot de 100 pi\u{E8}ces",
        "the pack as the offers say it"
    );
    assert!(emballages.curves.is_empty());
    let unchanged = emballages.unchanged.expect("no price changed");
    assert_eq!(unchanged.title, "Aucun prix n'a chang\u{E9}");
    assert_eq!(
        unchanged.text,
        "Un seul prix par offre, depuis le 8 sept. 2026."
    );
}

/// CPT-15.8 AC4: an identifier no supplier has is refused as `unknown_supplier`, and a day after
/// today as `report_day_after_today`.
#[tokio::test]
async fn cpt_15_8_ac4_an_unknown_supplier_and_a_day_after_today_are_refused() {
    let set = LoadedSet::new().await;

    let unknown = set.purchases_of(Uuid::from_u128(0xe8), None).await;
    let after_today = set
        .purchases_of(supplier_id::LAITERIE, Some("2026-12-01"))
        .await;

    assert_eq!(
        unknown.map(|purchases| purchases.name),
        Err(ErrorDto::UnknownSupplier {
            message: "No supplier has the identifier 00000000-0000-0000-0000-0000000000e8."
                .to_string(),
        })
    );
    assert_eq!(
        after_today.map(|purchases| purchases.name),
        Err(ErrorDto::ReportDayAfterToday {
            message: "The report is read since 2026-11-30 at the latest, today at the venue: no \
                      price after it counts yet."
                .to_string(),
        })
    );
}

/// CPT-15.8, an offer whose price went back to its amount since the day: it has no change, said
/// `inchangé`, and its curve shows the prices it had; its supplier is not said to have one price
/// per offer.
#[tokio::test]
async fn cpt_15_8_an_offer_whose_price_went_back_to_its_amount_is_unchanged_with_its_curve() {
    let set = LoadedSet::new().await;
    set.priced(offer_id::GOBELET, "2026-10-01", "12,50").await;
    set.priced(offer_id::GOBELET, "2026-09-10", "12,00").await;

    let emballages = set
        .purchases_of(supplier_id::EMBALLAGES, None)
        .await
        .expect("Emballages exemple");
    let report = set.report(None, "").await.expect("the report");

    let cup = emballages
        .offers
        .iter()
        .find(|offer| offer.name == "Gobelet \u{E0} emporter")
        .expect("the cup");
    assert_eq!(cup.change, muted("inchang\u{E9}"));
    assert_eq!(emballages.curves.len(), 1);
    assert_eq!(emballages.curves[0].prices.prices.len(), 3);
    assert_eq!(emballages.unchanged, None);
    let in_the_report = report
        .suppliers
        .iter()
        .find(|one| one.name == "Emballages exemple")
        .expect("Emballages exemple");
    assert_eq!(in_the_report.changed_prices, muted("aucun"));
}

/// The environment variable that tells the child process of the count it is the one to run it.
const COUNTING_CHILD: &str = "COMPTOIR_SUPPLIER_REPORT_STATEMENTS_CHILD";

/// A quantity typed.
fn typed(value: &str, unit: Unit) -> TypedQuantity {
    TypedQuantity {
        value: value.to_string(),
        unit,
    }
}

/// Adds suppliers to the set, each with an article of its own, its offer from that supplier at
/// 2,00 € today after 1,80 € on 4 September 2026, and a recipe of 100 g of it; the last supplier.
async fn suppliers_with_their_offers(set: &LoadedSet, numbers: std::ops::Range<u32>) -> Uuid {
    let mut last = Uuid::nil();
    for number in numbers {
        let purchasing = set.purchasing.ports().await;
        let supplier = create_supplier_inner(
            &purchasing,
            SupplierCreation {
                name: format!("Fournisseur exemple {number:03}"),
                note: None,
            },
        )
        .await
        .expect("the supplier");
        let supplier = Uuid::parse_str(&supplier.id).expect("an identifier");
        let article = create_article_inner(
            &purchasing,
            ArticleCreation {
                name: format!("Article exemple {number:03}"),
                article_type: ArticleType::Ingredient,
                unit: Unit::Gram,
                piece_weight: None,
                litre_weight: None,
                icon: None,
                first_offer: Some(FirstOfferCreation {
                    supplier_id: supplier,
                    pack_size: typed("1", Unit::Kilogram),
                    pack_name: Some("sac".to_string()),
                    amount: Some("2,00".to_string()),
                }),
            },
        )
        .await
        .expect("the article");
        let article = Uuid::parse_str(&article.id).expect("an identifier");
        let today = purchasing.station_time.today();
        let offers = purchasing
            .unit
            .offers_of_article(article.into(), &today)
            .await
            .expect("its offers");
        set.priced(Uuid::from(offers[0].offer.id()), "2026-09-04", "1,80")
            .await;
        let recipe = create_recipe_inner(
            &set.recipes.ports(),
            RecipeCreation {
                name: format!("Recette exemple {number:03}"),
                r#yield: typed("1", Unit::Kilogram),
                yield_noun: None,
                category_id: None,
                icon: None,
            },
        )
        .await
        .expect("the recipe");
        add_component_inner(
            &set.recipes.ports(),
            Uuid::parse_str(&recipe.id).expect("an identifier"),
            ComponentAddition {
                article_id: Some(article),
                recipe_id: None,
                quantity: typed("100", Unit::Gram),
                note: None,
                loss: None,
                offer_id: None,
                variant_id: None,
            },
        )
        .await
        .expect("the component");
        last = supplier;
    }
    last
}

/// The statements asked by the report and by the purchases of a supplier, after a first read of
/// each, and how many prices changed and offers of the supplier each answered.
async fn statements_reading(set: &LoadedSet, supplier: Uuid) -> ([usize; 2], [usize; 2]) {
    let report = async || set.report(None, "").await.expect("the report");
    let purchases = async || {
        set.purchases_of(supplier, None)
            .await
            .expect("the purchases")
    };
    report().await;
    purchases().await;
    let (report, report_asked) = comptoir_sqlite::testing::statements::counted(report).await;
    let (purchases, purchases_asked) =
        comptoir_sqlite::testing::statements::counted(purchases).await;
    (
        [report_asked, purchases_asked],
        [report.changed_prices.len(), purchases.offers.len()],
    )
}

/// CPT-15.8 AC5, the count itself: alone in a child process of this binary, since the statements
/// are counted for the whole process.
#[tokio::test]
#[ignore = "run alone in a child process by cpt_15_8_ac5_ten_and_a_hundred_suppliers_and_offers_on_sqlite_take_the_same_number_of_statements"]
async fn counts_the_statements_of_the_report_with_ten_suppliers_then_a_hundred() {
    assert!(
        std::env::var_os(COUNTING_CHILD).is_some(),
        "run by its parent test alone in its process"
    );
    let set = LoadedSet::new().await;
    let last = suppliers_with_their_offers(&set, 0..10).await;
    let (with_ten, answered_with_ten) = statements_reading(&set, last).await;
    let last = suppliers_with_their_offers(&set, 10..100).await;
    let (with_a_hundred, answered_with_a_hundred) = statements_reading(&set, last).await;

    assert_eq!(answered_with_ten, [4 + 10, 1]);
    assert_eq!(answered_with_a_hundred, [4 + 100, 1]);
    assert!(
        with_ten.iter().all(|&asked| asked > 0),
        "no statement was counted"
    );
    assert_eq!(with_a_hundred, with_ten, "the statements asked");
}

#[test]
fn cpt_15_8_ac5_ten_and_a_hundred_suppliers_and_offers_on_sqlite_take_the_same_number_of_statements()
 {
    let binary = std::env::current_exe().expect("the test binary");
    let output = Command::new(binary)
        .args([
            "counts_the_statements_of_the_report_with_ten_suppliers_then_a_hundred",
            "--exact",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(COUNTING_CHILD, "1")
        .output()
        .expect("the child process");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(
        output.status.success() && said.contains("1 passed"),
        "the count in its child process:\n{said}"
    );
}

/// The recipes of each price changed, as the report on `shown_on` writes them.
async fn recipes_of_the_changed_prices(set: &LoadedSet, shown_on: ShownOn) -> Vec<String> {
    set.report_on(None, "", shown_on)
        .await
        .expect("the report")
        .changed_prices
        .into_iter()
        .map(|changed| changed.recipes.shown)
        .collect()
}

/// CPT-15.8 AC3: the recipes under their target are those of the channel the station keeps, not
/// those of the first channel, and with the labour it keeps: labour left out, none of the example
/// recipes is under its target on Salon de thé. The prices changed in their order: the citron
/// jaune, the chocolat noir, the butter and the sucre semoule.
#[tokio::test]
async fn cpt_15_8_ac3_the_recipes_under_their_target_are_counted_on_the_channel_and_with_the_labour_the_station_keeps()
 {
    let set = LoadedSet::new().await;
    let on = |channel: Uuid, counted_parts: CountedParts| ShownOn {
        channel_id: Some(channel),
        counted_parts,
    };

    let salon =
        recipes_of_the_changed_prices(&set, on(channel_id::SALON_DE_THE, CountedParts::ALL)).await;
    let commande =
        recipes_of_the_changed_prices(&set, on(channel_id::COMMANDE, CountedParts::ALL)).await;
    let marche =
        recipes_of_the_changed_prices(&set, on(channel_id::MARCHE, CountedParts::ALL)).await;
    let without_labour = recipes_of_the_changed_prices(
        &set,
        on(
            channel_id::SALON_DE_THE,
            CountedParts {
                labour: false,
                ..CountedParts::ALL
            },
        ),
    )
    .await;

    assert_eq!(
        salon,
        [
            "3",
            "2",
            "7, dont 1 sous l'objectif",
            "12, dont 1 sous l'objectif"
        ]
    );
    assert_eq!(
        commande,
        [
            "3, dont 1 sous l'objectif",
            "2",
            "7, dont 2 sous l'objectif",
            "12, dont 2 sous l'objectif"
        ]
    );
    assert_eq!(
        marche,
        [
            "3, dont 1 sous l'objectif",
            "2",
            "7, dont 1 sous l'objectif",
            "12, dont 1 sous l'objectif"
        ]
    );
    assert_eq!(without_labour, ["3", "2", "7", "12"]);
}

/// CPT-15.8, the words of none: a supplier with an offer of the flour and no price says "aucun
/// prix" in the report; its page says "aucune offre retenue", its offer "sans prix" and
/// "Aucune offre n'a de prix."; and a report since a day no price changed after says "aucun prix
/// changé".
#[tokio::test]
async fn cpt_15_8_a_supplier_without_a_price_and_a_report_without_a_change_say_none() {
    let set = LoadedSet::new().await;
    let purchasing = set.purchasing.ports().await;
    let supplier = create_supplier_inner(
        &purchasing,
        SupplierCreation {
            name: "Fournisseur exemple".to_string(),
            note: None,
        },
    )
    .await
    .expect("the supplier");
    let supplier = Uuid::parse_str(&supplier.id).expect("an identifier");
    add_offer_inner(
        &purchasing,
        article_id::FARINE,
        serde_json::from_value(serde_json::json!({
            "supplierId": supplier,
            "packSize": { "value": "25", "unit": "kilogram" },
            "packName": "sac",
        }))
        .expect("an addition"),
    )
    .await
    .expect("the offer");

    let report = set.report(None, "").await.expect("the report");
    let purchases = set
        .purchases_of(supplier, None)
        .await
        .expect("its purchases");
    let unchanged = set
        .report(Some("29 nov."), "")
        .await
        .expect("the report since 29 November");

    let in_the_report = report
        .suppliers
        .iter()
        .find(|one| one.name == "Fournisseur exemple")
        .expect("the supplier in the report");
    assert_eq!(in_the_report.preferred_offers_shown, "0");
    assert_eq!(in_the_report.latest_price, muted("aucun prix"));
    assert_eq!(purchases.subtitle, "Sans note, aucune offre retenue");
    let flour = &purchases.offers[0];
    assert_eq!(flour.detail, "sans prix");
    assert_eq!(
        (flour.price.as_deref(), flour.price_since.as_deref()),
        (None, None)
    );
    assert_eq!(flour.change, muted("inchang\u{E9}"));
    assert!(purchases.curves.is_empty());
    assert_eq!(
        purchases.unchanged.map(|none| (none.title, none.text)),
        Some((
            "Aucun prix n'a chang\u{E9}".to_string(),
            "Aucune offre n'a de prix.".to_string()
        ))
    );
    assert_eq!(
        unchanged.subtitle,
        "7 fournisseurs, aucun prix chang\u{E9} depuis le 29 nov."
    );
    assert_eq!(unchanged.changed_prices_shown, "0");
    assert!(unchanged.changed_prices.is_empty());
}
