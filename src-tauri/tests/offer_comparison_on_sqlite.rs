//! The operations of the comparison of offers and of a price's last change on SQLite (CPT-15.9),
//! composed as the application composes them: the example data set loaded through the use cases of
//! the three contexts (`load_example_data`), the venue made by the core, read on the set's today,
//! the channel shown the first created and labour included, as a station that chose neither reads
//! them. Every figure, day, count and sentence is the one the mockups `Article-comparer-offres` and
//! `Article-hausse` write, with the figures of the reference cases of a price that changes, written
//! by the core. Examples of a fictional pastry shop.

use std::sync::Arc;

use comptoir_example_data::{article_id, channel_id, example_data, offer_id};
use comptoir_kernel::TimeZone;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    ShownOn, add_purchase_price_inner, compare_offers_of_article_inner,
    read_last_price_change_of_article_inner,
};
use comptoir_lib::contract::{
    CountedParts, ErrorDto, FigureShown, PurchasePriceAddition, ShownOfferComparison,
    ShownPriceChange, Tone, Toned,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::recipes::Recipes;
use comptoir_lib::venue::{
    MADE_AT_THE_OPENING, VenueMakingPorts, VenueSettings, venue_made_when_none,
};
use comptoir_sqlite::test_database::TestDatabase;
use uuid::Uuid;

/// What a station that chose no channel and kept labour reads the comparison on.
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

    /// The offers of an article compared, an offer selected, on the channel and with the labour a
    /// station keeps.
    async fn compared(
        &self,
        article: Uuid,
        offer: Uuid,
        shown_on: ShownOn,
    ) -> Result<ShownOfferComparison, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        compare_offers_of_article_inner(&ports, article, Some(offer), shown_on).await
    }

    async fn last_change(&self, article: Uuid) -> Result<Option<ShownPriceChange>, ErrorDto> {
        let (purchasing, recipes) = (self.purchasing.ports().await, self.recipes.ports());
        let venue = self.venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        read_last_price_change_of_article_inner(&ports, article, CountedParts::ALL).await
    }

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

/// The line of an offer: its supplier, its price, its unit, its day and its difference.
type OfferLine<'a> = (
    &'a str,
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a Toned>,
);

fn toned(shown: &str, tone: Tone) -> Toned {
    Toned {
        shown: shown.to_string(),
        tone,
    }
}

/// The line of a recipe if the carton is retained: its cost, today's and its rate.
fn line_of(comparison: &ShownOfferComparison, name: &str) -> (String, String, Toned) {
    let if_chosen = comparison
        .if_chosen
        .as_ref()
        .expect("what retaining it changes");
    let recipe = if_chosen
        .recipes
        .iter()
        .find(|recipe| recipe.name == name)
        .unwrap_or_else(|| panic!("{name} among {:?}", if_chosen.recipes));
    (
        recipe.cost_shown.clone(),
        recipe.before_shown.clone(),
        recipe.rate.clone(),
    )
}

/// CPT-15.9 AC1: the butter's two offers on SQLite, Laiterie exemple's plaque first and retained,
/// the carton 5,3 % less per kg, and what retaining it would change.
#[tokio::test]
async fn cpt_15_9_ac1_the_butters_offers_compared_with_the_carton_selected() {
    let set = LoadedSet::new().await;

    let comparison = set
        .compared(
            article_id::BEURRE,
            offer_id::BEURRE_GROSSISTE,
            AS_THE_STATION_KEEPS,
        )
        .await
        .expect("the comparison");

    assert_eq!(comparison.subtitle, "Comparer les offres, 2 offres");
    let shown: Vec<OfferLine> = comparison
        .offers
        .iter()
        .map(|offer| {
            (
                offer.supplier_name.as_str(),
                offer.price.as_deref(),
                offer.per.as_deref(),
                offer.price_since.as_deref(),
                offer.difference.as_ref(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (
                "Laiterie exemple",
                Some("9,40\u{A0}\u{20AC}"),
                Some("/ kg"),
                Some("depuis le 12 nov."),
                Some(&toned("Retenue", Tone::Good)),
            ),
            (
                "Grossiste exemple",
                Some("8,90\u{A0}\u{20AC}"),
                Some("/ kg"),
                Some("depuis le 20 oct."),
                Some(&toned("-5,3\u{A0}%", Tone::Good)),
            ),
        ]
    );
    let if_chosen = comparison
        .if_chosen
        .as_ref()
        .expect("what retaining it changes");
    assert_eq!(
        if_chosen.figure,
        Some(FigureShown {
            value: "0,50\u{A0}\u{20AC}".to_string(),
            unit: "de moins par kg".to_string(),
        })
    );
    assert_eq!(
        if_chosen.said,
        "7 recettes moins ch\u{E8}res, aucune ne passe sous son objectif."
    );
}

/// CPT-15.9 AC2: on Salon de thé, the seven recipes, the tart at its target, the financier not sold
/// there, the bases said so, each in its category as Recipes keeps it.
#[tokio::test]
async fn cpt_15_9_ac2_the_recipes_if_the_carton_is_retained_on_salon_de_the() {
    let set = LoadedSet::new().await;

    let comparison = set
        .compared(
            article_id::BEURRE,
            offer_id::BEURRE_GROSSISTE,
            AS_THE_STATION_KEEPS,
        )
        .await
        .expect("the comparison");

    let if_chosen = comparison
        .if_chosen
        .as_ref()
        .expect("what retaining it changes");
    assert_eq!(if_chosen.title, "Si tu retiens Grossiste exemple");
    assert_eq!(if_chosen.recipes_shown, "7 recettes");
    assert_eq!(
        line_of(&comparison, "Tartelette citron meringu\u{E9}e"),
        (
            "3,73\u{A0}\u{20AC} / pi\u{E8}ce".to_string(),
            "3,74\u{A0}\u{20AC} avant".to_string(),
            toned("40,5\u{A0}%", Tone::Good)
        )
    );
    assert_eq!(
        line_of(&comparison, "Financier noisette"),
        (
            "0,70\u{A0}\u{20AC} / pi\u{E8}ce".to_string(),
            "0,71\u{A0}\u{20AC} avant".to_string(),
            toned("Pas vendue ici", Tone::Muted)
        )
    );
    for base in ["P\u{E2}te sucr\u{E9}e", "Cr\u{E8}me citron"] {
        assert_eq!(
            line_of(&comparison, base).2,
            toned("base", Tone::Muted),
            "{base}"
        );
    }
    let tart = if_chosen
        .recipes
        .iter()
        .find(|recipe| recipe.name == "Tartelette citron meringu\u{E9}e")
        .expect("the tart");
    assert_eq!(tart.icon, "tartelette");
    assert!(tart.category.is_some(), "the tart is in a category");
}

/// CPT-15.9 AC2: on Marché, which a station chose, the tart's rate is the one of Marché.
#[tokio::test]
async fn cpt_15_9_ac2_on_marche_the_rates_are_those_of_marche() {
    let set = LoadedSet::new().await;

    let comparison = set
        .compared(
            article_id::BEURRE,
            offer_id::BEURRE_GROSSISTE,
            ShownOn {
                channel_id: Some(channel_id::MARCHE),
                counted_parts: CountedParts::ALL,
            },
        )
        .await
        .expect("the comparison");

    assert_eq!(
        line_of(&comparison, "Tartelette citron meringu\u{E9}e").2,
        toned("12,2\u{A0}%", Tone::Bad)
    );
}

/// CPT-15.9 AC3: the butter's last change on SQLite, its seven recipes and its four sentences.
#[tokio::test]
async fn cpt_15_9_ac3_the_butters_last_change_says_its_seven_recipes_and_four_margins() {
    let set = LoadedSet::new().await;

    let change = set
        .last_change(article_id::BEURRE)
        .await
        .expect("the last change")
        .expect("a change");

    assert_eq!(change.title, "Ce que la hausse a chang\u{E9}");
    assert_eq!(change.recipes_shown, "7 recettes");
    let line = |name: &str| {
        change
            .recipes
            .iter()
            .find(|recipe| recipe.name == name)
            .map(|recipe| {
                (
                    recipe.detail.as_str(),
                    recipe.before.as_str(),
                    recipe.after.as_str(),
                )
            })
    };
    assert_eq!(
        line("Tartelette citron meringu\u{E9}e"),
        Some(("par pi\u{E8}ce", "3,74\u{A0}\u{20AC}", "3,74\u{A0}\u{20AC}"))
    );
    assert_eq!(
        line("Paris-brest individuel"),
        Some(("par pi\u{E8}ce", "2,86\u{A0}\u{20AC}", "2,88\u{A0}\u{20AC}"))
    );
    assert_eq!(
        change.said,
        [
            "Tartelette citron meringu\u{E9}e passe de 23,0\u{A0}% \u{E0} 22,8\u{A0}% sur \
             Commande, sous l'objectif de 35\u{A0}%.",
            "Tartelette citron meringu\u{E9}e passe de 12,1\u{A0}% \u{E0} 11,9\u{A0}% sur \
             March\u{E9}, sous l'objectif de 35\u{A0}%.",
            "Paris-brest individuel passe de 31,5\u{A0}% \u{E0} 31,2\u{A0}% sur Salon de th\u{E9}, \
             sous l'objectif de 40\u{A0}%.",
            "Paris-brest individuel passe de 30,9\u{A0}% \u{E0} 30,6\u{A0}% sur Commande, sous \
             l'objectif de 35\u{A0}%.",
        ]
    );
}

/// CPT-15.9 AC4: 11,00 € the plaque added on the set's today, five sentences, the tart on Salon de
/// thé fallen below its target; the flour, whose preferred offer has one price, has no change.
#[tokio::test]
async fn cpt_15_9_ac4_the_plaque_at_eleven_euros_takes_the_tart_below_its_target_and_one_price_is_no_change()
 {
    let set = LoadedSet::new().await;
    set.priced(offer_id::BEURRE_LAITERIE, "2026-11-30", "11,00")
        .await;

    let change = set
        .last_change(article_id::BEURRE)
        .await
        .expect("the last change")
        .expect("a change");
    let flour = set.last_change(article_id::FARINE).await;

    assert_eq!(change.said.len(), 5, "{:?}", change.said);
    assert_eq!(
        change.said[0],
        "Tartelette citron meringu\u{E9}e passe de 40,3\u{A0}% \u{E0} 39,6\u{A0}% sur Salon de \
         th\u{E9}, sous l'objectif de 40\u{A0}%."
    );
    assert_eq!(flour, Ok(None));
}

/// CPT-15.9: an unknown article and an offer of another article are refused with their messages.
#[tokio::test]
async fn cpt_15_9_an_unknown_article_and_an_offer_of_another_article_are_refused() {
    let set = LoadedSet::new().await;
    let unknown = Uuid::from_u128(0xe8);

    let unknown_article = set
        .compared(unknown, offer_id::BEURRE_LAITERIE, AS_THE_STATION_KEEPS)
        .await;
    let of_another_article = set
        .compared(article_id::BEURRE, offer_id::FARINE, AS_THE_STATION_KEEPS)
        .await;

    assert_eq!(
        unknown_article,
        Err(ErrorDto::UnknownArticle {
            message: "No article has the identifier 00000000-0000-0000-0000-0000000000e8."
                .to_string(),
        })
    );
    assert_eq!(
        of_another_article,
        Err(ErrorDto::UnknownOffer {
            message: format!(
                "The article has no offer with the identifier {}.",
                offer_id::FARINE
            ),
        })
    );
}

/// CPT-15.2: the butter's last change lists the recipes sold by the piece first, then the bases,
/// each in Profitability's order, as the recipes if an offer is retained are listed.
#[tokio::test]
async fn cpt_15_2_the_butters_last_change_lists_the_pieces_then_the_bases() {
    let set = LoadedSet::new().await;

    let change = set
        .last_change(article_id::BEURRE)
        .await
        .expect("the last change")
        .expect("a change");

    let names: Vec<&str> = change
        .recipes
        .iter()
        .map(|recipe| recipe.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Tartelette citron meringu\u{E9}e",
            "Cookie chocolat noisette",
            "Financier noisette",
            "Paris-brest individuel",
            "Formule brunch",
            "P\u{E2}te sucr\u{E9}e",
            "Cr\u{E8}me citron",
        ]
    );
}

/// CPT-15.2 AC4: the dark chocolate's last change reaches the cookie and the entremets, whose cost
/// is incomplete and whose detail says so before its unit, with the comma of the mockup
/// (`au moins, par pièce`); the noun stays "pièce", the mockup's "entremets" being open (G-15.2-1).
#[tokio::test]
async fn cpt_15_2_ac4_the_dark_chocolates_last_change_says_the_entremets_at_least() {
    let set = LoadedSet::new().await;

    let change = set
        .last_change(article_id::CHOCOLAT)
        .await
        .expect("the last change")
        .expect("a change");

    assert_eq!(change.recipes_shown, "2 recettes");
    let details: Vec<(&str, &str)> = change
        .recipes
        .iter()
        .map(|recipe| (recipe.name.as_str(), recipe.detail.as_str()))
        .collect();
    assert_eq!(
        details,
        [
            ("Cookie chocolat noisette", "par pi\u{E8}ce"),
            ("Entremets framboise pistache", "au moins, par pi\u{E8}ce"),
        ]
    );
}
