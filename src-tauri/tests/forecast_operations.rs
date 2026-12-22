//! The operations of the forecast (CPT-27.21) on the example data of a fictional tea room, its
//! venue made not subject to VAT: what it needs before it starts and its start (AC1), its sales
//! listed with their words (AC2), the inspector of the salon and a change of its visitors (AC3),
//! the deletion of the market undone and a month of the calendar refused (AC4); the market and
//! the brunch as Ventes shows them (CPT-27.27). Each on SQLite as
//! the application composes it, then in memory: the forecast, the products of its channels, the
//! venue and what it needs copied from SQLite into the stores in memory, every answer the same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use comptoir_example_data::{forecast_id, recipe_id};
use comptoir_forecast::{DAYS_MESSAGE, DeletedForecastObject, SaleId};
use comptoir_lib::commands::{
    change_calendar_month_inner, change_forecast_sale_inner, delete_forecast_sale_inner,
    list_forecast_sales_inner, read_calendar_inner, read_forecast_inner, read_forecast_sale_inner,
    start_forecast_inner, switch_forecast_market_inner, take_last_year_spread_inner,
    undo_forecast_deletion_inner,
};
use comptoir_lib::contract::{MarketForecastKey, sentence_of};
use comptoir_lib::example_data::LoadOptions;
use forecast_support::in_memory::{as_json, given, on_both, the_same, the_two_stations};
use serde_json::{Value, json};
use uuid::Uuid;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// The set without its forecast, its venue made not subject to VAT.
const NOT_STARTED: LoadOptions = LoadOptions {
    forecast: false,
    subject_to_vat: false,
};

const SALON: Uuid = forecast_id::sale(1);
const MARCHE: Uuid = forecast_id::sale(2);
const BRUNCH: Uuid = forecast_id::sale(3);
const GOUTERS: Uuid = forecast_id::sale(4);

/// Each need as the screen lists it: its title, what it says, ready or not, and its action.
fn needs_of(forecast: &Value) -> Vec<(String, String, bool, Value)> {
    (forecast["needs"].as_array().expect("its needs").iter())
        .map(|need| {
            (
                need["title"].as_str().expect("a title").to_string(),
                need["said"].as_str().expect("what it says").to_string(),
                need["ready"].as_bool().expect("ready or not"),
                need["action"].clone(),
            )
        })
        .collect()
}

/// AC1: the example data without its forecast says it has none yet and what it needs, then
/// `start_forecast` without a month starts it in January 2027.
#[tokio::test]
async fn ac1_the_forecast_not_started_says_what_it_needs_and_starts_in_january_2027() {
    let (on_sqlite, in_memory) = the_two_stations(NOT_STARTED).await;

    let before = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_inner(&ports, None).await
    )))
    .expect("the forecast read");
    let started = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let mut started =
            as_json(start_forecast_inner(&ports, None).await).expect("the forecast started");
        // Each store gives the forecast an identifier of its own.
        started["id"] = Value::Null;
        started
    }));

    assert_eq!(before["state"], json!("not_started"));
    assert_eq!(before["title"], json!("Pas encore de pr\u{E9}visionnel"));
    assert_eq!(
        needs_of(&before),
        [
            (
                "Recettes au co\u{FB}t complet".to_string(),
                "14 sur 15".to_string(),
                false,
                json!("Voir la recette incompl\u{E8}te"),
            ),
            (
                "Canaux et prix de vente".to_string(),
                "4 canaux, 20 prix".to_string(),
                true,
                Value::Null,
            ),
            (
                "Charges fixes".to_string(),
                "1\u{202F}035\u{A0}\u{20AC} par mois".to_string(),
                true,
                Value::Null,
            ),
            (
                "Sans TVA".to_string(),
                "franchise en base, dans \u{C9}tablissement".to_string(),
                true,
                Value::Null,
            ),
            (
                "Tes cotisations et ta r\u{E9}mun\u{E9}ration".to_string(),
                "un taux et un montant net \u{E0} donner".to_string(),
                false,
                json!("Les donner"),
            ),
        ]
    );
    assert_eq!(
        (
            &started["state"],
            &started["firstMonth"],
            &started["firstMonthShown"]
        ),
        (&json!("started"), &json!("2027-01"), &json!("janvier 2027"))
    );
}

/// AC1: a forecast started is not started again.
#[tokio::test]
async fn ac1_a_forecast_started_is_refused_a_second_start() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        start_forecast_inner(&ports, None).await
    )));

    assert_eq!(
        refused.expect_err("refused")["kind"],
        json!("forecast_already_started")
    );
}

/// AC2: the four sales of the example data listed with their words and their turnover to the
/// euro, and the toolbar their total over 2027.
#[tokio::test]
async fn ac2_the_sales_of_the_example_data_are_listed_with_their_words_and_their_total() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let listed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_forecast_sales_inner(&ports, None).await
    )))
    .expect("the sales listed");

    let rows: Vec<(&str, &str, &str, &str)> = (listed["sales"].as_array().expect("its sales"))
        .iter()
        .map(|sale| {
            let text = |field: &str| sale[field].as_str().expect("a text");
            (
                text("name"),
                text("subtitle"),
                text("tag"),
                text("turnover"),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "Salon de th\u{E9}",
                "12 clients par jour l'hiver, 18 l'\u{E9}t\u{E9}, panier de 7,95\u{A0}\u{20AC}",
                "Fr\u{E9}quentation \u{D7} panier",
                "29\u{202F}908\u{A0}\u{20AC}",
            ),
            (
                "March\u{E9} du samedi",
                "4 par mois, 114 pi\u{E8}ces par march\u{E9}",
                "Par march\u{E9}",
                "15\u{202F}356\u{A0}\u{20AC}",
            ),
            (
                "Brunch du dimanche",
                "Chaque mois, 14 l'hiver, 26 l'\u{E9}t\u{E9}, \u{E0} 25\u{A0}\u{20AC}",
                "Rendez-vous",
                "5\u{202F}350\u{A0}\u{20AC}",
            ),
            (
                "Go\u{FB}ters d'entreprise",
                "4\u{202F}000\u{A0}\u{20AC} sur l'ann\u{E9}e, surtout en juillet",
                "Montant sur l'ann\u{E9}e",
                "4\u{202F}000\u{A0}\u{20AC}",
            ),
        ]
    );
    assert_eq!(
        listed["toolbarSubtitle"],
        json!("54\u{202F}614\u{A0}\u{20AC} pr\u{E9}vus sur 2027")
    );
}

/// AC2: the sales of a forecast not started are refused, there being none.
#[tokio::test]
async fn ac2_the_sales_of_a_forecast_not_started_are_refused() {
    let (on_sqlite, in_memory) = the_two_stations(NOT_STARTED).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_forecast_sales_inner(&ports, None).await
    )));

    assert_eq!(refused.expect_err("refused")["kind"], json!("no_forecast"));
}

/// AC3: the inspector of the salon, then its winter visitors changed to 14.
#[tokio::test]
async fn ac3_the_inspector_of_the_salon_gives_its_visitors_its_basket_and_its_note_and_14_in_winter_read_31_911_30()
 {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let salon = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_sale_inner(&ports, SALON, None).await
    )))
    .expect("the salon read");
    let basket: Vec<Value> = (salon["way"]["basket"].as_array().expect("its basket").iter())
        .map(|line| json!({ "id": line["id"], "product": line["product"], "quantity": line["quantity"] }))
        .collect();
    let change: Value = json!({
        "way": {
            "kind": "visitors_and_basket",
            "visitorsInWinter": "14",
            "visitorsInSummer": "18",
            "basket": basket,
        },
    });
    let changed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_forecast_sale_inner(&ports, SALON, given(change.clone())).await
    )))
    .expect("the salon changed");

    let way = &salon["way"];
    assert_eq!(
        (
            &way["visitorsInWinter"],
            &way["visitorsInSummer"],
            &way["visitorsSaid"]
        ),
        (
            &json!("12"),
            &json!("18"),
            &json!("3\u{202F}762 clients sur les 251 jours ouverts de l'ann\u{E9}e.")
        )
    );
    assert_eq!(
        way["basket"],
        json!([
            {
                "id": forecast_id::basket_line(1),
                "product": { "kind": "recipe", "id": recipe_id::THE_VERT_SENCHA },
                "quantity": "1",
                "line": { "label": "1 Th\u{E9} vert sencha", "detail": "co\u{FB}t 0,18\u{A0}\u{20AC}", "value": "4,50\u{A0}\u{20AC}" },
            },
            {
                "id": forecast_id::basket_line(2),
                "product": { "kind": "recipe", "id": recipe_id::TARTELETTE },
                "quantity": "0,5",
                "line": { "label": "0,5 Tartelette citron meringu\u{E9}e", "detail": "co\u{FB}t 0,42\u{A0}\u{20AC}", "value": "3,45\u{A0}\u{20AC}" },
            },
        ])
    );
    assert_eq!(
        way["total"],
        json!({
            "label": "Panier moyen",
            "detail": "co\u{FB}t 0,60\u{A0}\u{20AC}, 4 min de travail",
            "value": "7,95\u{A0}\u{20AC}",
        })
    );
    assert_eq!(salon["sourceShown"], json!("Sondage"));
    assert!(
        (salon["note"].as_str().expect("its note")).contains("sondage exemple"),
        "the salon keeps its note"
    );
    assert_eq!(salon["turnover"], json!("29\u{202F}907,90\u{A0}\u{20AC}"));
    assert_eq!(
        changed["sale"]["turnover"],
        json!("31\u{202F}911,30\u{A0}\u{20AC}")
    );
    assert_eq!(changed["sale"]["way"]["visitorsInWinter"], json!("14"));
}

/// AC4: the market deleted, then its deletion undone as the banner undoes it: it comes back
/// whole, its inspector as it was and the list its four sales and their total.
#[tokio::test]
async fn ac4_the_market_deleted_then_undone_comes_back_whole() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let before = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(list_forecast_sales_inner(&ports, None).await),
        as_json(read_forecast_sale_inner(&ports, MARCHE, None).await),
    )));
    let deleted = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        delete_forecast_sale_inner(&ports, MARCHE).await
    )))
    .expect("the market deleted");
    let gone = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_sale_inner(&ports, MARCHE, None).await
    )));
    the_same(on_both!(on_sqlite, in_memory, |ports| {
        undo_forecast_deletion_inner(
            ports.unit,
            ports.actor,
            DeletedForecastObject::Sale(SaleId::from(MARCHE)),
        )
        .await
        .expect("the deletion undone")
    }));
    let after = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(list_forecast_sales_inner(&ports, None).await),
        as_json(read_forecast_sale_inner(&ports, MARCHE, None).await),
    )));

    assert_eq!(
        (deleted["sales"].as_array().expect("its sales")).len(),
        3,
        "the list answers the three sales left"
    );
    assert_eq!(gone.expect_err("gone")["kind"], json!("unknown_sale"));
    assert!(before.1.is_ok(), "the market read before");
    assert_eq!(after.1, before.1, "the market comes back whole");
    // Back after the others, as the sales are listed in the order they were added (G-27.21-1).
    let by_name = |listed: &Result<Value, Value>| {
        let listed = listed.as_ref().expect("the sales listed");
        let mut sales = listed["sales"].as_array().expect("its sales").clone();
        sales.sort_by_key(|sale| sale["name"].as_str().expect("a name").to_string());
        (sales, listed["toolbarSubtitle"].clone())
    };
    assert_eq!(by_name(&after.0), by_name(&before.0));
}

/// AC4: a month of the calendar given 32 days is refused on its days with the core's sentence.
#[tokio::test]
async fn ac4_a_month_of_32_days_is_refused_invalid_days_on_days() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_calendar_month_inner(
            &ports,
            "2027-08".to_string(),
            given(json!({ "days": "32", "season": "summer" })),
        )
        .await
    )));
    let calendar = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_calendar_inner(&ports, None).await
    )))
    .expect("the calendar read");

    assert_eq!(
        refused,
        Err(json!({
            "kind": "invalid_days",
            "message": sentence_of(DAYS_MESSAGE),
            "data": { "field": "days" },
        }))
    );
    assert_eq!(
        (
            &calendar["daysSaid"],
            &calendar["closedSaid"],
            &calendar["months"][7]["daysOpen"]
        ),
        (
            &json!("251 jours"),
            &json!("janvier ferm\u{E9}"),
            &json!("26")
        )
    );
}

/// CPT-27.11: the inspector of "Goûters d'entreprise" labels its fields by the years of the
/// forecast, "Reprendre 2026" gives it last year's spread, and the calendar labels the field of
/// each month; the salon, which has no spread of last year, is refused it.
#[tokio::test]
async fn cpt_27_11_the_gouters_take_the_spread_of_2026_and_the_months_label_their_fields() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let gouters = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_sale_inner(&ports, GOUTERS, None).await
    )))
    .expect("the gouters read");
    let taken = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        take_last_year_spread_inner(&ports, GOUTERS).await
    )))
    .expect("the spread of 2026 taken");
    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        take_last_year_spread_inner(&ports, SALON).await
    )));
    let calendar = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_calendar_inner(&ports, None).await
    )))
    .expect("the calendar read");

    let way = &gouters["way"];
    assert_eq!(
        (
            &way["yearShown"],
            &way["lastYearShown"],
            &way["takeLastYear"]
        ),
        (
            &json!("2027"),
            &json!("2026, pour m\u{E9}moire"),
            &json!("Reprendre 2026")
        )
    );
    assert_eq!(
        taken["sale"]["way"]["shares"],
        json!([
            "0", "4", "4", "5", "8", "10", "15", "13", "12", "9", "8", "12"
        ])
    );
    assert_eq!(
        taken["sale"]["way"]["sharesTotal"],
        json!("total 100\u{A0}%")
    );
    assert_eq!(
        refused.expect_err("refused")["kind"],
        json!("no_last_year_spread")
    );
    let labels: Vec<&str> = (calendar["months"].as_array().expect("its months").iter())
        .map(|month| month["label"].as_str().expect("a label"))
        .collect();
    assert_eq!(
        labels,
        [
            "janv",
            "f\u{E9}vr",
            "mars",
            "avr",
            "mai",
            "juin",
            "juil",
            "ao\u{FB}t",
            "sept",
            "oct",
            "nov",
            "d\u{E9}c"
        ]
    );
}

/// Each row of a market's pieces or a line of its cost as the inspector shows it: its label and
/// its value.
fn labels_and_values(lines: &Value) -> Vec<(String, String)> {
    (lines.as_array().expect("its lines").iter())
        .map(|line| {
            (
                line["label"].as_str().expect("a label").to_string(),
                line["value"].as_str().expect("a value").to_string(),
            )
        })
        .collect()
}

/// CPT-27.27: the market gives the price of a piece of each of its products and the lines of a
/// market with the typographic minus; switched to one amount, 349,00 € with the exact rate of its
/// pieces, its field showing 25 and its variable costs 86,44 €, the row "4 par mois, 349,00 € par
/// marché"; switched back, its pieces as they were. The brunch says what its helper is and where it
/// is counted.
#[tokio::test]
async fn cpt_27_27_the_market_gives_the_price_of_a_piece_and_switches_to_one_amount() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let market = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_sale_inner(&ports, MARCHE, None).await
    )))
    .expect("the market read");
    let one_amount = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        switch_forecast_market_inner(&ports, MARCHE, MarketForecastKey::OneAmount).await
    )))
    .expect("the market as one amount");
    let pieces = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        switch_forecast_market_inner(&ports, MARCHE, MarketForecastKey::ProductByProduct).await
    )))
    .expect("the market by its pieces");
    let brunch = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_sale_inner(&ports, BRUNCH, None).await
    )))
    .expect("the brunch read");

    let line = |label: &str, value: &str| (label.to_string(), value.to_string());
    let piece_prices: Vec<(String, String)> = (market["way"]["pieces"]
        .as_array()
        .expect("its pieces")
        .iter())
    .map(|piece| {
        line(
            piece["quantity"].as_str().expect("its pieces"),
            piece["line"]["value"].as_str().expect("a price"),
        )
    })
    .collect();
    assert_eq!(
        piece_prices,
        [
            line("24", "5,00\u{A0}\u{20AC}"),
            line("40", "1,60\u{A0}\u{20AC}"),
            line("30", "3,50\u{A0}\u{20AC}"),
            line("20", "3,00\u{A0}\u{20AC}"),
        ]
    );
    assert_eq!(
        labels_and_values(&market["way"]["lines"]),
        [
            line("Ventes", "349,00\u{A0}\u{20AC}"),
            line(
                "Co\u{FB}t des recettes",
                "\u{2212}\u{A0}69,34\u{A0}\u{20AC}"
            ),
            line("Emplacement", "\u{2212}\u{A0}30,00\u{A0}\u{20AC}"),
        ]
    );
    let way = &one_amount["sale"]["way"];
    assert_eq!(
        (&way["asOneAmount"], &way["oneAmount"], &way["costRate"]),
        (&json!(true), &json!("349,00"), &json!("25"))
    );
    assert_eq!(
        labels_and_values(&way["lines"]),
        [
            line("Ventes", "349,00\u{A0}\u{20AC}"),
            line("Co\u{FB}ts variables", "\u{2212}\u{A0}86,44\u{A0}\u{20AC}"),
            line("Emplacement", "\u{2212}\u{A0}30,00\u{A0}\u{20AC}"),
        ]
    );
    assert_eq!(
        one_amount["sales"]["sales"][1]["subtitle"],
        json!("4 par mois, 349,00\u{A0}\u{20AC} par march\u{E9}")
    );
    assert_eq!(pieces["sale"], market, "back to its pieces as they were");
    assert_eq!(
        brunch["way"]["helperSaid"],
        json!("une personne en salle, 5 h. Compt\u{E9} dans le personnel.")
    );
}

/// The market as one amount, its pieces, placement and markets given back as the screen holds them,
/// with the amount and the rate given.
fn one_amount_given(way: &Value, amount: &str, cost_rate: Option<&str>) -> Value {
    let pieces: Vec<Value> = (way["pieces"].as_array().expect("its pieces").iter())
        .map(|line| json!({ "id": line["id"], "product": line["product"], "quantity": line["quantity"] }))
        .collect();
    json!({
        "way": {
            "kind": "by_market",
            "pieces": pieces,
            "oneAmount": { "amount": amount, "costRate": cost_rate },
            "placement": way["placement"],
            "markets": way["markets"],
        },
    })
}

/// The variable costs of a market as the inspector shows them.
fn variable_costs(written: &Value) -> Value {
    written["sale"]["way"]["lines"][1]["value"].clone()
}

/// CPT-27.27: the market as one amount, its amount changed alone keeps the exact rate of its
/// pieces, 24,77 % and not the 25 its field shows: 400,00 € cost 99,07 €, not 100,00 €; a rate
/// typed is the rate written, 30 % of 400,00 € is 120,00 €.
#[tokio::test]
async fn cpt_27_27_the_amount_of_a_market_changed_alone_keeps_its_exact_rate() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let one_amount = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        switch_forecast_market_inner(&ports, MARCHE, MarketForecastKey::OneAmount).await
    )))
    .expect("the market as one amount");
    let way = one_amount["sale"]["way"].clone();
    let amount_alone = one_amount_given(&way, "400", None);
    let changed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_forecast_sale_inner(&ports, MARCHE, given(amount_alone.clone())).await
    )))
    .expect("the amount changed");
    let rate_typed = one_amount_given(&way, "400", Some("30"));
    let typed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_forecast_sale_inner(&ports, MARCHE, given(rate_typed.clone())).await
    )))
    .expect("the rate typed");

    assert_eq!(changed["sale"]["way"]["costRate"], json!("25"));
    assert_eq!(
        variable_costs(&changed),
        json!("\u{2212}\u{A0}99,07\u{A0}\u{20AC}")
    );
    assert_eq!(typed["sale"]["way"]["costRate"], json!("30"));
    assert_eq!(
        variable_costs(&typed),
        json!("\u{2212}\u{A0}120,00\u{A0}\u{20AC}")
    );
}
