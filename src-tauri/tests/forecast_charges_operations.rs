//! The operations of the charges and the staff of the forecast (CPT-27.22) on the example data of
//! a fictional tea room: the charges listed by kind with their words (AC1), "Toi" and the rent's
//! dated change removed then added again (AC2), the staff and the helper of the brunch (AC3), the
//! rates of VAT at a venue subject to it and a charge deleted then brought back by its banner
//! (AC4), and the refusals of what is typed. Each on SQLite as the application composes it, then
//! in memory, every answer the same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use comptoir_example_data::forecast_id;
use comptoir_forecast::{ChargeId, DeletedForecastObject};
use comptoir_lib::commands::{
    add_charge_change_inner, add_forecast_charge_inner, add_staff_member_inner,
    change_forecast_charge_inner, change_staff_member_inner, delete_forecast_charge_inner,
    delete_staff_member_inner, list_forecast_charges_inner, read_forecast_charge_inner,
    read_staff_member_inner, remove_charge_change_inner, undo_forecast_deletion_inner,
};
use comptoir_lib::example_data::LoadOptions;
use forecast_support::in_memory::{
    as_json, given, on_both, the_same, the_same_but_the_ids_made, the_two_stations,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// The set with its forecast, its venue made not subject to VAT, as the reference cases read it.
const WITHOUT_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: false,
};

/// The set with its forecast, its venue subject to VAT.
const WITH_VAT: LoadOptions = LoadOptions {
    forecast: true,
    subject_to_vat: true,
};

/// The set without its forecast.
const NOT_STARTED: LoadOptions = LoadOptions {
    forecast: false,
    subject_to_vat: false,
};

const LOYER: Uuid = forecast_id::charge(1);
const ELECTRICITE: Uuid = forecast_id::charge(2);
const CARTE_BANCAIRE: Uuid = forecast_id::charge(8);
const HAUSSE_DU_LOYER: Uuid = forecast_id::charge_change(1);
const RENFORT: Uuid = forecast_id::staff(1);

/// An amount as the core writes it, its euro after a no-break space, its thousands apart.
fn euros(figure: &str) -> String {
    format!("{}\u{A0}\u{20AC}", figure.replace(' ', "\u{202F}"))
}

/// The row of a section titled `title`.
fn row<'a>(listed: &'a Value, section: &str, title: &str) -> &'a Value {
    (listed[section]["rows"].as_array().expect("its rows").iter())
        .find(|row| row["title"] == json!(title))
        .unwrap_or_else(|| panic!("{title} in {section}"))
}

/// What a row says: its subtitle, its range, its value, its tone and its note.
fn said(row: &Value) -> (Value, Value, Value, Value, Value) {
    (
        row["subtitle"].clone(),
        row["range"].clone(),
        row["value"].clone(),
        row["valueTone"].clone(),
        row["note"].clone(),
    )
}

/// The titles of the rows of a section, in their order.
fn titles(listed: &Value, section: &str) -> Vec<String> {
    (listed[section]["rows"].as_array().expect("its rows").iter())
        .map(|row| row["title"].as_str().expect("a title").to_string())
        .collect()
}

/// AC1: the charges of the example data listed by kind, with their words, their figures to the
/// euro and the toolbar their first year, start aside.
#[tokio::test]
async fn ac1_the_charges_are_listed_by_kind_with_their_words() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let listed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_forecast_charges_inner(&ports, None).await
    )))
    .expect("the charges listed");

    assert_eq!(
        listed["toolbarSubtitle"],
        json!(format!("{} par an, hors d\u{E9}marrage", euros("16 665")))
    );
    assert_eq!(
        said(row(&listed, "eachMonth", "Loyer")),
        (
            json!(format!("contrat, {} d\u{E8}s janv. 2029", euros("450"))),
            Value::Null,
            json!(euros("400")),
            json!("plain"),
            json!("Bail exemple"),
        )
    );
    assert_eq!(
        said(row(&listed, "eachMonth", "\u{C9}lectricit\u{E9} et eau")),
        (
            json!("\u{E0} estimer"),
            json!(format!("120 \u{E0} {}", euros("240"))),
            json!(euros("180")),
            json!("warn"),
            json!("D'apr\u{E8}s un local voisin"),
        )
    );
    assert_eq!(
        titles(&listed, "eachMonth"),
        [
            "Loyer",
            "\u{C9}lectricit\u{E9} et eau",
            "Assurances",
            "Comptable, caisse, banque",
            "Autres charges",
        ]
    );
    assert_eq!(
        (
            listed["eachYear"]["subtitle"].clone(),
            said(row(&listed, "eachYear", "CFE")).0
        ),
        (
            json!("pay\u{E9}es dans leur mois"),
            json!("en d\u{E9}cembre")
        )
    );
    assert_eq!(
        (
            said(row(&listed, "sharesOfSales", "Carte bancaire")).0,
            said(row(&listed, "sharesOfSales", "Carte bancaire")).2,
            said(row(&listed, "sharesOfSales", "Hygi\u{E8}ne et entretien")).0,
        ),
        (
            json!("salon de th\u{E9}, brunch du dimanche, go\u{FB}ters d'entreprise"),
            json!("1,75\u{A0}%"),
            json!("toutes les ventes"),
        )
    );
    assert_eq!(listed["start"]["subtitle"], json!("en janvier 2027"));
    assert_eq!(
        (
            said(row(&listed, "start", "D\u{E9}p\u{F4}t de garantie")).0,
            said(row(&listed, "start", "D\u{E9}p\u{F4}t de garantie")).2,
            said(row(&listed, "start", "Frais de cr\u{E9}ation")).0,
        ),
        (
            json!("tr\u{E9}sorerie seulement"),
            json!(euros("800")),
            json!("charge de l'ann\u{E9}e 1"),
        )
    );
    // Not subject to VAT, nothing says a rate.
    assert_eq!(
        row(&listed, "eachMonth", "Loyer")["vatRateShown"],
        Value::Null
    );
}

/// AC1: the rent's inspector, its estimate, its dated change and what it counts until then.
#[tokio::test]
async fn ac1_the_inspector_of_the_rent_says_its_change() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let rent = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_charge_inner(&ports, LOYER, None).await
    )))
    .expect("the rent read");

    assert_eq!(rent["subtitle"], json!("Charge de chaque mois"));
    assert_eq!(rent["kind"]["kind"], json!("each_month"));
    assert_eq!(
        rent["kind"]["changes"],
        json!([{
            "id": HAUSSE_DU_LOYER.to_string(),
            "from": "2029-01",
            "fromShown": "janv. 2029",
            "amount": "450,00",
            "amountShown": euros("450"),
        }])
    );
    assert_eq!(
        rent["kind"]["changesSaid"],
        json!(format!("{} jusque-l\u{E0}.", euros("400")))
    );
    assert_eq!(
        (rent["source"].clone(), rent["sourceShown"].clone()),
        (json!("contract"), json!("Contrat"))
    );
    assert_eq!(rent["vatRate"], Value::Null);
}

/// AC2: "Toi" says the contributions, the pay aimed for from the first month open and the hours
/// of a month.
#[tokio::test]
async fn ac2_toi_says_what_the_person_gives() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let listed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_forecast_charges_inner(&ports, None).await
    )))
    .expect("the charges listed");

    let you: Vec<(Value, Value, Value)> = (listed["you"]["rows"].as_array().expect("its rows"))
        .iter()
        .map(|row| {
            (
                row["title"].clone(),
                row["subtitle"].clone(),
                row["value"].clone(),
            )
        })
        .collect();
    assert_eq!(
        you,
        [
            (
                json!("Cotisations"),
                json!("sur le chiffre d'affaires, de toi ou de ton comptable"),
                json!("13\u{A0}%"),
            ),
            (
                json!("R\u{E9}mun\u{E9}ration vis\u{E9}e"),
                json!("net par mois, pr\u{E9}lev\u{E9}e d\u{E8}s f\u{E9}vrier 2027"),
                json!(euros("1 800")),
            ),
            (
                json!("Ton temps"),
                json!("par mois, pour lire la charge de travail"),
                json!("115 h"),
            ),
        ],
        "no rate of VAT at a venue not subject to it"
    );
}

/// AC2: the rent's change removed then added again, each answer says what the rent's row and its
/// inspector say next.
#[tokio::test]
async fn ac2_the_rents_change_removed_then_added_again() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let removed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        remove_charge_change_inner(&ports, LOYER, HAUSSE_DU_LOYER).await
    )))
    .expect("the change removed");
    let added = the_same_but_the_ids_made(on_both!(on_sqlite, in_memory, |ports| {
        let change = given(json!({ "from": "2029-01", "amount": "450" }));
        as_json(add_charge_change_inner(&ports, LOYER, change).await)
    }))
    .expect("the change added");

    assert_eq!(
        said(row(&removed["charges"], "eachMonth", "Loyer")).0,
        json!("contrat")
    );
    assert_eq!(removed["charge"]["kind"]["changes"], json!([]));
    assert_eq!(removed["charge"]["kind"]["changesSaid"], Value::Null);
    assert_eq!(
        said(row(&added["charges"], "eachMonth", "Loyer")).0,
        json!(format!("contrat, {} d\u{E8}s janv. 2029", euros("450")))
    );
    assert_eq!(
        added["charges"]["toolbarSubtitle"],
        json!(format!("{} par an, hors d\u{E9}marrage", euros("16 665")))
    );
}

/// AC2: a change on a month already changed is refused on its month, and the rent given its kind
/// again keeps its dated change.
#[tokio::test]
async fn ac2_a_month_changed_twice_is_refused_and_a_kind_given_again_keeps_the_changes() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let change = given(json!({ "from": "2029-01", "amount": "480" }));
        as_json(add_charge_change_inner(&ports, LOYER, change).await)
    }))
    .expect_err("refused");
    let changed = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let change = given(json!({
            "kind": { "kind": "each_month", "low": "400", "kept": "420", "high": "450" }
        }));
        as_json(change_forecast_charge_inner(&ports, LOYER, change).await)
    }))
    .expect("the rent changed");

    assert_eq!(
        (refused["kind"].clone(), refused["data"]["field"].clone()),
        (json!("month_already_changed"), json!("from"))
    );
    assert_eq!(
        said(row(&changed["charges"], "eachMonth", "Loyer")),
        (
            json!(format!("contrat, {} d\u{E8}s janv. 2029", euros("450"))),
            json!(format!("400 \u{E0} {}", euros("450"))),
            json!(euros("420")),
            json!("plain"),
            json!("Bail exemple"),
        )
    );
}

/// AC2: a charge added of each year, then refused a name taken and a range upside down, each
/// refusal on its field.
#[tokio::test]
async fn ac2_a_charge_added_and_what_is_refused_on_its_field() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let of_each_year = |name: &str, low: &str| {
        json!({
            "name": name,
            "kind": {
                "kind": "each_year", "low": low, "kept": "90", "high": "120",
                "month": 6, "isATax": false
            },
            "source": "quote",
            "note": null,
        })
    };

    let added = the_same_but_the_ids_made(on_both!(on_sqlite, in_memory, |ports| as_json(
        add_forecast_charge_inner(&ports, given(of_each_year("Ramonage exemple", "80"))).await
    )))
    .expect("the charge added");
    let taken = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        add_forecast_charge_inner(&ports, given(of_each_year("Loyer", "80"))).await
    )))
    .expect_err("a name taken");
    let upside_down = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        add_forecast_charge_inner(&ports, given(of_each_year("Autre exemple", "150"))).await
    )))
    .expect_err("a range upside down");
    let not_a_number = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        add_forecast_charge_inner(&ports, given(of_each_year("Autre exemple", "beaucoup"))).await
    )))
    .expect_err("not a number");

    assert_eq!(
        (
            added["charge"]["name"].clone(),
            added["charge"]["subtitle"].clone(),
            added["charge"]["kind"]["monthShown"].clone(),
        ),
        (
            json!("Ramonage exemple"),
            json!("Charge de chaque ann\u{E9}e"),
            json!("juin")
        )
    );
    assert_eq!(
        said(row(&added["charges"], "eachYear", "Ramonage exemple")).0,
        json!("en juin")
    );
    let on_its_field = |refused: &Value| {
        (
            refused["kind"].as_str().expect("a kind").to_string(),
            refused["data"]["field"]
                .as_str()
                .expect("a field")
                .to_string(),
        )
    };
    assert_eq!(
        [
            on_its_field(&taken),
            on_its_field(&upside_down),
            on_its_field(&not_a_number)
        ],
        [
            ("name_taken".to_string(), "name".to_string()),
            ("invalid_range".to_string(), "low".to_string()),
            ("invalid_input".to_string(), "low".to_string()),
        ]
    );
}

/// AC3: the staff paid by the hour, then the helper of the brunch, with their words, and the
/// inspector of the summer help its year.
#[tokio::test]
async fn ac3_the_staff_and_the_helper_with_their_words() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let (listed, member) = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(list_forecast_charges_inner(&ports, None).await),
        as_json(read_staff_member_inner(&ports, RENFORT, None).await),
    )));
    let (listed, member) = (listed.expect("the charges"), member.expect("the member"));

    assert_eq!(listed["staff"]["subtitle"], json!("cotisations comprises"));
    let rows: Vec<(Value, Value, Value, Value)> =
        (listed["staff"]["rows"].as_array().expect("its rows"))
            .iter()
            .map(|row| {
                (
                    row["of"].clone(),
                    row["title"].clone(),
                    row["subtitle"].clone(),
                    row["value"].clone(),
                )
            })
            .collect();
    assert_eq!(
        rows,
        [
            (
                json!("staff_member"),
                json!("Renfort d'\u{E9}t\u{E9}"),
                json!("un saisonnier, 15 h par semaine, juillet et ao\u{FB}t"),
                json!(format!("{} de l'heure", euros("17,50"))),
            ),
            (
                json!("helper"),
                json!("Extra du brunch"),
                json!("une personne en salle, 5 h, \u{E0} chaque date"),
                json!(format!("{} par date", euros("70"))),
            ),
        ]
    );
    assert_eq!(
        (
            member["subtitle"].clone(),
            member["hourlyCost"].clone(),
            member["year"].clone()
        ),
        (
            json!("Personnel, \u{E0} l'heure"),
            json!("17,50"),
            json!({ "label": "Sur l'ann\u{E9}e", "detail": "130 h", "value": euros("2 275") }),
        )
    );
}

/// AC3: a person added, changed, then deleted, each answer the list that follows; an hourly cost
/// not typed as an amount refused on its field.
#[tokio::test]
async fn ac3_a_person_added_changed_and_deleted() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let addition = json!({
        "name": "Aide du samedi exemple",
        "description": "une personne au comptoir",
        "hourlyCost": "16",
        "hours": ["0", "8", "8", "8", "8", "8", "8", "8", "8", "8", "8", "8"],
        "source": "estimated",
        "note": null,
    });

    let (added_on_sqlite, added_in_memory) = on_both!(on_sqlite, in_memory, |ports| as_json(
        add_staff_member_inner(&ports, given(addition.clone())).await
    ));
    // Each store made its own identifier for the person: each is asked by its own.
    let id_of = |added: &Result<Value, Value>| -> Uuid {
        let added = added.as_ref().expect("the person added");
        (added["member"]["id"].as_str().expect("an id"))
            .parse()
            .expect("a UUID")
    };
    let (on_sqlite_id, in_memory_id) = (id_of(&added_on_sqlite), id_of(&added_in_memory));
    let added =
        the_same_but_the_ids_made((added_on_sqlite, added_in_memory)).expect("the person added");
    macro_rules! on_each {
        (|$ports:ident, $id:ident| $body:expr) => {
            the_same_but_the_ids_made((
                comptoir_lib::forecast_ports!(
                    on_sqlite.purchasing,
                    on_sqlite.recipes,
                    on_sqlite.venue,
                    on_sqlite.forecast,
                    |$ports| {
                        let $id = on_sqlite_id;
                        $body
                    }
                ),
                {
                    let ($ports, $id) = (in_memory.ports(), in_memory_id);
                    $body
                },
            ))
        };
    }
    let changed = on_each!(|ports, id| {
        let change = given(json!({ "hourlyCost": "17" }));
        as_json(change_staff_member_inner(&ports, id, change).await)
    })
    .expect("the person changed");
    let refused = on_each!(|ports, id| {
        let change = given(json!({ "hourlyCost": "cher" }));
        as_json(change_staff_member_inner(&ports, id, change).await)
    })
    .expect_err("refused");
    let deleted = on_each!(|ports, id| as_json(delete_staff_member_inner(&ports, id).await))
        .expect("the person deleted");

    assert_eq!(
        said(row(&added["charges"], "staff", "Aide du samedi exemple")).0,
        json!("une personne au comptoir, de f\u{E9}vrier \u{E0} d\u{E9}cembre")
    );
    assert_eq!(
        said(row(&changed["charges"], "staff", "Aide du samedi exemple")).2,
        json!(format!("{} de l'heure", euros("17,00")))
    );
    assert_eq!(
        (refused["kind"].clone(), refused["data"]["field"].clone()),
        (json!("invalid_input"), json!("hourlyCost"))
    );
    assert_eq!(
        titles(&deleted, "staff"),
        ["Renfort d'\u{E9}t\u{E9}", "Extra du brunch"]
    );
}

/// AC4: at a venue subject to VAT, each charge says its rate, 20 % by default, and "Toi" the rate
/// of the purchases and its payment each month.
#[tokio::test]
async fn ac4_at_a_venue_subject_to_vat_each_charge_has_its_rate() {
    let (on_sqlite, in_memory) = the_two_stations(WITH_VAT).await;

    let (listed, card) = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(list_forecast_charges_inner(&ports, None).await),
        as_json(read_forecast_charge_inner(&ports, CARTE_BANCAIRE, None).await),
    )));
    let (listed, card) = (listed.expect("the charges"), card.expect("the card"));

    for section in ["eachMonth", "eachYear", "sharesOfSales", "start"] {
        for row in listed[section]["rows"].as_array().expect("its rows") {
            assert_eq!(
                row["vatRateShown"],
                json!("20\u{A0}%"),
                "{} has its rate",
                row["title"]
            );
        }
    }
    assert_eq!(
        (card["vatRate"].clone(), card["vatRateShown"].clone()),
        (json!("20"), json!("20\u{A0}%"))
    );
    let you: Vec<(Value, Value)> = (listed["you"]["rows"].as_array().expect("its rows"))
        .iter()
        .skip(3)
        .map(|row| (row["title"].clone(), row["value"].clone()))
        .collect();
    assert_eq!(
        you,
        [
            (json!("TVA des achats"), json!("5,5\u{A0}%")),
            (json!("Paiement de la TVA"), json!("chaque mois")),
        ]
    );
}

/// AC4: a charge's rate of VAT changed, and refused above a hundred, on its field.
#[tokio::test]
async fn ac4_a_charges_rate_of_vat_changed_and_refused() {
    let (on_sqlite, in_memory) = the_two_stations(WITH_VAT).await;

    let changed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_forecast_charge_inner(&ports, ELECTRICITE, given(json!({ "vatRate": "5,5" }))).await
    )))
    .expect("the rate changed");
    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_forecast_charge_inner(&ports, ELECTRICITE, given(json!({ "vatRate": "150" }))).await
    )))
    .expect_err("refused");

    assert_eq!(changed["charge"]["vatRateShown"], json!("5,5\u{A0}%"));
    assert_eq!(refused["data"]["field"], json!("vatRate"));
}

/// AC4: the rent deleted, then brought back whole by the banner's "Annuler", its change with it.
#[tokio::test]
async fn ac4_a_charge_deleted_comes_back_with_its_changes() {
    let (on_sqlite, in_memory) = the_two_stations(WITH_VAT).await;

    let before = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_charge_inner(&ports, LOYER, None).await
    )));
    let deleted = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        delete_forecast_charge_inner(&ports, LOYER).await
    )))
    .expect("the rent deleted");
    let gone = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_charge_inner(&ports, LOYER, None).await
    )));
    the_same(on_both!(on_sqlite, in_memory, |ports| {
        undo_forecast_deletion_inner(
            ports.unit,
            ports.actor,
            DeletedForecastObject::Charge(ChargeId::from(LOYER)),
        )
        .await
        .expect("the deletion undone")
    }));
    let after = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_charge_inner(&ports, LOYER, None).await
    )));

    assert!(!titles(&deleted, "eachMonth").contains(&"Loyer".to_string()));
    assert_eq!(gone.expect_err("gone")["kind"], json!("unknown_charge"));
    assert!(before.is_ok(), "the rent read before");
    assert_eq!(after, before, "the rent comes back with its change");
}

/// The charges of a forecast not started are refused, there being none.
#[tokio::test]
async fn the_charges_of_a_forecast_not_started_are_refused() {
    let (on_sqlite, in_memory) = the_two_stations(NOT_STARTED).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_forecast_charges_inner(&ports, None).await
    )));

    assert_eq!(refused.expect_err("refused")["kind"], json!("no_forecast"));
}

/// CPT-27.28: what the screen of the charges needs beside its fields: an amount kept outside its
/// range said, the months a dated change may count from with the one proposed, and the sales a
/// share of sales may be taken on.
#[tokio::test]
async fn cpt_27_28_the_inspector_says_a_kept_amount_outside_its_range_and_its_choices() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let rent = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_charge_inner(&ports, LOYER, None).await
    )))
    .expect("the rent read");
    let outside = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let change = given(json!({
            "kind": { "kind": "each_month", "low": "120", "kept": "300", "high": "240" }
        }));
        as_json(change_forecast_charge_inner(&ports, ELECTRICITE, change).await)
    }))
    .expect("the electricity changed");
    let card = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_forecast_charge_inner(&ports, CARTE_BANCAIRE, None).await
    )))
    .expect("the card read");

    assert_eq!(rent["kind"]["keptSaid"], Value::Null);
    let choices = rent["kind"]["fromChoices"].as_array().expect("its months");
    assert_eq!(choices.len(), 36);
    assert_eq!(
        (choices.first().cloned(), choices.last().cloned()),
        (
            Some(json!({ "month": "2027-01", "shown": "janv. 2027" })),
            Some(json!({ "month": "2029-12", "shown": "d\u{E9}c. 2029" })),
        )
    );
    assert_eq!(rent["kind"]["fromProposed"], json!("2028-01"));
    assert_eq!(
        outside["charge"]["kind"]["keptSaid"],
        json!(format!(
            "Hors de la fourchette, 120 \u{E0} {}.",
            euros("240")
        ))
    );
    let names: Vec<Value> = (card["kind"]["saleChoices"]
        .as_array()
        .expect("the sales")
        .iter())
    .map(|sale| sale["name"].clone())
    .collect();
    assert_eq!(
        names,
        [
            json!("Salon de th\u{E9}"),
            json!("March\u{E9} du samedi"),
            json!("Brunch du dimanche"),
            json!("Go\u{FB}ters d'entreprise"),
        ]
    );
}
