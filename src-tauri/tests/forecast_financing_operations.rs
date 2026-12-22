//! The operations of the investments and the financing of the forecast (CPT-27.32) on the example
//! data of a fictional tea room: the investments listed with their words and the coffee machine's
//! inspector (AC1), the financing with the needs at the start and what is left (AC2), the bank
//! loan's inspector and the honour loan without its deferral (AC3), an investment and an aid
//! deleted then brought back by their banner and a loan of no month refused (AC4), and the
//! refusals of what is typed. Each on SQLite as the application composes it, then in memory, every
//! answer the same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use comptoir_example_data::forecast_id;
use comptoir_forecast::{DeletedForecastObject, FinancingId, InvestmentId};
use comptoir_lib::commands::{
    add_aid_inner, add_investment_inner, add_loan_inner, change_aid_inner, change_investment_inner,
    change_loan_inner, change_own_contribution_inner, delete_aid_inner, delete_investment_inner,
    delete_loan_inner, list_investments_inner, read_financing_inner, read_investment_inner,
    read_loan_inner, undo_forecast_deletion_inner,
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

const MACHINE_A_CAFE: Uuid = forecast_id::investment(3);
const VITRINE_SECHE: Uuid = forecast_id::investment(6);
const EMPRUNT_BANCAIRE: Uuid = forecast_id::loan(1);
const PRET_D_HONNEUR: Uuid = forecast_id::loan(2);
const AIDE_A_LA_CREATION: Uuid = forecast_id::aid(1);

/// An amount as the core writes it, its euro after a no-break space, its thousands apart.
fn euros(figure: &str) -> String {
    format!("{}\u{A0}\u{20AC}", figure.replace(' ', "\u{202F}"))
}

/// The row titled `title` of the investments.
fn row<'a>(listed: &'a Value, title: &str) -> &'a Value {
    (listed["rows"].as_array().expect("its rows").iter())
        .find(|row| row["title"] == json!(title))
        .unwrap_or_else(|| panic!("{title} listed"))
}

/// What a row of the investments says: its subtitle, its range, its value, its tone and its
/// depreciation.
fn said(row: &Value) -> (Value, Value, Value, Value, Value) {
    (
        row["subtitle"].clone(),
        row["range"].clone(),
        row["value"].clone(),
        row["valueTone"].clone(),
        row["depreciationShown"].clone(),
    )
}

/// The titles of the investments, in their order.
fn titles(listed: &Value) -> Vec<String> {
    (listed["rows"].as_array().expect("its rows").iter())
        .map(|row| row["title"].as_str().expect("a title").to_string())
        .collect()
}

/// A refusal's kind and the field it is on.
fn on_its_field(refused: &Value) -> (String, String) {
    (
        refused["kind"].as_str().expect("a kind").to_string(),
        (refused["data"]["field"].as_str())
            .expect("a field")
            .to_string(),
    )
}

/// AC1: the investments of the example data, the toolbar their sums, the section their count and
/// those to estimate, each row its category and source, its range, the amount kept and its
/// depreciation.
#[tokio::test]
async fn ac1_the_investments_are_listed_with_their_words() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let listed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_investments_inner(&ports, None).await
    )))
    .expect("the investments listed");

    assert_eq!(
        listed["toolbarSubtitle"],
        json!(format!(
            "{} retenus, entre {} et {}",
            euros("12 500"),
            euros("7 250"),
            euros("20 800")
        ))
    );
    assert_eq!(
        (listed["title"].clone(), listed["subtitle"].clone()),
        (
            json!("Ce que tu ach\u{E8}tes"),
            json!("9 postes, 1 \u{E0} estimer")
        )
    );
    assert_eq!(
        said(row(&listed, "Machine \u{E0} caf\u{E9}, d'occasion")),
        (
            json!("Mat\u{E9}riel, devis"),
            json!(format!("1\u{202F}500 \u{E0} {}", euros("4 500"))),
            json!(euros("2 400")),
            json!("plain"),
            json!("5 ans"),
        )
    );
    assert_eq!(
        said(row(&listed, "Vitrine s\u{E8}che")),
        (
            json!("Mat\u{E9}riel, \u{E0} estimer"),
            json!(format!("150 \u{E0} {}", euros("600"))),
            json!(euros("400")),
            json!("warn"),
            json!("5 ans"),
        )
    );
    assert_eq!(
        titles(&listed),
        [
            "Peinture et \u{E9}lectricit\u{E9}",
            "Comptoir et rangements",
            "Machine \u{E0} caf\u{E9}, d'occasion",
            "Vitrine r\u{E9}frig\u{E9}r\u{E9}e, d'occasion",
            "Lave-vaisselle",
            "Vitrine s\u{E8}che",
            "Vaisselle et service",
            "Caisse et imprimante",
            "Ordinateur portable",
        ]
    );
    // Not subject to VAT, nothing says a rate.
    assert_eq!(row(&listed, "Lave-vaisselle")["vatRateShown"], Value::Null);
}

/// AC1: the coffee machine's inspector, its estimate as its fields hold it, what it depreciates a
/// year and its note.
#[tokio::test]
async fn ac1_the_inspector_of_the_coffee_machine_says_its_year() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let machine = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_investment_inner(&ports, MACHINE_A_CAFE, None).await
    )))
    .expect("the machine read");

    assert_eq!(
        (
            machine["category"].clone(),
            machine["low"].clone(),
            machine["high"].clone(),
            machine["kept"].clone(),
            machine["sourceShown"].clone(),
            machine["depreciationYears"].clone(),
        ),
        (
            json!("Mat\u{E9}riel"),
            json!("1\u{202F}500,00"),
            json!("4\u{202F}500,00"),
            json!("2\u{202F}400,00"),
            json!("Devis"),
            json!(5),
        )
    );
    assert_eq!(
        machine["perYear"],
        json!({ "label": "Par an", "detail": null, "value": euros("480") })
    );
    assert_eq!(
        machine["note"],
        json!("Moulin int\u{E9}gr\u{E9}, devis exemple du 12 nov.")
    );
    assert_eq!(machine["vatRate"], Value::Null);
}

/// An investment added in a category used, whatever the case of its letters, then changed, not
/// depreciated, and deleted, each answer the list that follows.
#[tokio::test]
async fn an_investment_added_changed_and_deleted() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let addition = json!({
        "name": "Batteur exemple",
        "category": "mat\u{E9}riel",
        "low": "300",
        "kept": "450",
        "high": "600",
        "source": "to_estimate",
        "note": null,
        "depreciationYears": 1,
        "vatRate": null,
    });

    let (added_on_sqlite, added_in_memory) = on_both!(on_sqlite, in_memory, |ports| as_json(
        add_investment_inner(&ports, given(addition.clone())).await
    ));
    // Each store made its own identifier for the investment: each is asked by its own.
    let id_of = |added: &Result<Value, Value>| -> Uuid {
        let added = added.as_ref().expect("the investment added");
        (added["investment"]["id"].as_str().expect("an id"))
            .parse()
            .expect("a UUID")
    };
    let (on_sqlite_id, in_memory_id) = (id_of(&added_on_sqlite), id_of(&added_in_memory));
    let added = the_same_but_the_ids_made((added_on_sqlite, added_in_memory))
        .expect("the investment added");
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
        let change = given(json!({ "kept": "500", "source": "quote", "depreciationYears": null }));
        as_json(change_investment_inner(&ports, id, change).await)
    })
    .expect("the investment changed");
    let deleted = on_each!(|ports, id| as_json(delete_investment_inner(&ports, id).await))
        .expect("the investment deleted");
    let gone = on_each!(|ports, id| as_json(read_investment_inner(&ports, id, None).await))
        .expect_err("gone");

    assert_eq!(
        said(row(&added["investments"], "Batteur exemple")),
        (
            json!("Mat\u{E9}riel, \u{E0} estimer"),
            json!(format!("300 \u{E0} {}", euros("600"))),
            json!(euros("450")),
            json!("warn"),
            json!("1 an"),
        )
    );
    assert_eq!(
        added["investments"]["subtitle"],
        json!("10 postes, 2 \u{E0} estimer")
    );
    assert_eq!(
        titles(&added["investments"])[6],
        "Batteur exemple",
        "last of its category"
    );
    assert_eq!(
        said(row(&changed["investments"], "Batteur exemple")),
        (
            json!("Mat\u{E9}riel, devis"),
            json!(format!("300 \u{E0} {}", euros("600"))),
            json!(euros("500")),
            json!("plain"),
            json!("non amorti"),
        )
    );
    assert_eq!(changed["investment"]["perYear"], Value::Null);
    assert_eq!(
        changed["investments"]["toolbarSubtitle"],
        json!(format!(
            "{} retenus, entre {} et {}",
            euros("13 000"),
            euros("7 550"),
            euros("21 400")
        ))
    );
    assert_eq!(titles(&deleted).len(), 9);
    assert_eq!(gone["kind"], json!("unknown_investment"));
}

/// What an investment is refused on its field: a name taken, a range upside down, a depreciation
/// of no year, an amount not typed as one and an empty category.
#[tokio::test]
async fn what_is_refused_of_an_investment_on_its_field() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let addition = |name: &str, category: &str, low: &str, years: u32| {
        json!({
            "name": name, "category": category, "low": low, "kept": "450", "high": "600",
            "source": "quote", "note": null, "depreciationYears": years, "vatRate": null,
        })
    };

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let mut refused = Vec::new();
        for given_addition in [
            addition("Lave-vaisselle", "Mat\u{E9}riel", "300", 5),
            addition("Autre exemple", "Mat\u{E9}riel", "700", 5),
            addition("Autre exemple", "Mat\u{E9}riel", "300", 0),
            addition("Autre exemple", "Mat\u{E9}riel", "peu", 5),
            addition("Autre exemple", " ", "300", 5),
        ] {
            let answer = as_json(add_investment_inner(&ports, given(given_addition)).await);
            refused.push(on_its_field(&answer.expect_err("refused")));
        }
        refused
    }));

    assert_eq!(
        refused,
        [
            ("name_taken".to_string(), "name".to_string()),
            ("invalid_range".to_string(), "low".to_string()),
            (
                "invalid_depreciation".to_string(),
                "depreciationYears".to_string()
            ),
            ("invalid_input".to_string(), "low".to_string()),
            ("invalid_input".to_string(), "category".to_string()),
        ]
    );
}

/// At a venue subject to VAT, each investment says its rate, 20 % by default, changed and refused
/// above a hundred on its field.
#[tokio::test]
async fn at_a_venue_subject_to_vat_each_investment_has_its_rate() {
    let (on_sqlite, in_memory) = the_two_stations(WITH_VAT).await;

    let listed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_investments_inner(&ports, None).await
    )))
    .expect("the investments listed");
    let changed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_investment_inner(&ports, VITRINE_SECHE, given(json!({ "vatRate": "5,5" }))).await
    )))
    .expect("the rate changed");
    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_investment_inner(&ports, VITRINE_SECHE, given(json!({ "vatRate": "150" }))).await
    )))
    .expect_err("refused");

    for row in listed["rows"].as_array().expect("its rows") {
        assert_eq!(
            row["vatRateShown"],
            json!("20\u{A0}%"),
            "{} has its rate",
            row["title"]
        );
    }
    assert_eq!(
        (
            changed["investment"]["vatRate"].clone(),
            changed["investment"]["vatRateShown"].clone()
        ),
        (json!("5,5"), json!("5,5\u{A0}%"))
    );
    assert_eq!(
        on_its_field(&refused),
        ("invalid_vat_rate".to_string(), "vatRate".to_string())
    );
}

/// The investments of a forecast not started are refused, there being none.
#[tokio::test]
async fn the_investments_of_a_forecast_not_started_are_refused() {
    let (on_sqlite, in_memory) = the_two_stations(NOT_STARTED).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        list_investments_inner(&ports, None).await
    )));

    assert_eq!(refused.expect_err("refused")["kind"], json!("no_forecast"));
}

/// What the rows of the financing say: each title, subtitle and value.
fn rows_of(financing: &Value) -> Vec<(Value, Value, Value)> {
    (financing["whatPays"]["rows"]
        .as_array()
        .expect("its rows")
        .iter())
    .map(|row| {
        (
            row["title"].clone(),
            row["subtitle"].clone(),
            row["value"].clone(),
        )
    })
    .collect()
}

/// AC2: the financing of the example data, the toolbar the needs at the start, the own
/// contribution, each loan and the aid with their words, and the start with what is left.
#[tokio::test]
async fn ac2_the_financing_says_the_needs_and_what_pays_them() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let financing = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_financing_inner(&ports, None).await
    )))
    .expect("the financing read");

    assert_eq!(
        financing["toolbarSubtitle"],
        json!(format!("{} de besoins au d\u{E9}part", euros("14 150")))
    );
    assert_eq!(
        (
            financing["whatPays"]["title"].clone(),
            financing["whatPays"]["subtitle"].clone()
        ),
        (
            json!("Ce qui le paie"),
            json!("apport, pr\u{EA}ts et aides")
        )
    );
    assert_eq!(
        rows_of(&financing),
        [
            (json!("Apport"), json!("le tien"), json!(euros("8 000"))),
            (
                json!("Emprunt bancaire"),
                json!(format!("4\u{A0}% sur 5 ans, {} par mois", euros("184"))),
                json!(euros("10 000")),
            ),
            (
                json!("Pr\u{EA}t d'honneur"),
                json!(format!(
                    "sans int\u{E9}r\u{EA}t sur 4 ans, {} par mois d\u{E8}s ao\u{FB}t 2027",
                    euros("83")
                )),
                json!(euros("4 000")),
            ),
            (
                json!("Aide \u{E0} la cr\u{E9}ation"),
                json!("vers\u{E9}e en avril, rien \u{E0} rembourser"),
                json!(euros("1 500")),
            ),
        ]
    );
    assert_eq!(
        financing["start"],
        json!({
            "title": "Au d\u{E9}part",
            "lines": [
                { "label": "Apport et pr\u{EA}ts", "detail": null, "value": euros("22 000") },
                { "label": "Investissements", "detail": "ceux retenus", "value": format!("\u{2212}\u{A0}{}", euros("12 500")) },
                {
                    "label": "D\u{E9}marrage",
                    "detail": "d\u{E9}p\u{F4}t de garantie, stock de d\u{E9}part, frais de cr\u{E9}ation",
                    "value": format!("\u{2212}\u{A0}{}", euros("1 650")),
                },
            ],
            "left": { "label": "Reste sur le compte au d\u{E9}part", "detail": null, "value": euros("7 850") },
            "leftBelowZero": false,
            "aids": [
                { "label": "Aide \u{E0} la cr\u{E9}ation", "detail": "vers\u{E9}e en avril", "value": format!("+\u{A0}{}", euros("1 500")) },
            ],
        })
    );
}

/// AC2: the own contribution changed, then below what the start needs, what is left said below
/// zero; and refused below zero on its field.
#[tokio::test]
async fn ac2_the_own_contribution_changed_and_refused() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let changed = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_own_contribution_inner(&ports, "0".to_string()).await
    )))
    .expect("the contribution changed");
    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_own_contribution_inner(&ports, "-1".to_string()).await
    )))
    .expect_err("refused");

    assert_eq!(rows_of(&changed)[0].2, json!(euros("0")));
    assert_eq!(
        (
            changed["start"]["left"]["value"].clone(),
            changed["start"]["leftBelowZero"].clone()
        ),
        (json!(euros("-150")), json!(true))
    );
    assert_eq!(
        on_its_field(&refused),
        ("invalid_amount".to_string(), "ownContribution".to_string())
    );
}

/// AC3: the bank loan's inspector says its payment from the month after the first and its
/// interest over its life; the honour loan without its deferral pays from February 2027.
#[tokio::test]
async fn ac3_a_loan_says_what_it_costs() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let bank = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_loan_inner(&ports, EMPRUNT_BANCAIRE, None).await
    )))
    .expect("the bank loan read");
    let honour = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_loan_inner(&ports, PRET_D_HONNEUR, None).await
    )))
    .expect("the honour loan read");
    let without_deferral = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_loan_inner(&ports, PRET_D_HONNEUR, given(json!({ "deferral": 0 }))).await
    )))
    .expect("the deferral changed");

    assert_eq!(
        (
            bank["subtitle"].clone(),
            bank["amount"].clone(),
            bank["yearlyRate"].clone(),
            bank["months"].clone(),
            bank["deferral"].clone(),
        ),
        (
            json!("Pr\u{EA}t avec int\u{E9}r\u{EA}ts"),
            json!("10\u{202F}000,00"),
            json!("4"),
            json!(60),
            json!(0),
        )
    );
    assert_eq!(
        (bank["payment"].clone(), bank["interest"].clone()),
        (
            json!({ "label": "Par mois", "detail": "d\u{E8}s f\u{E9}vrier 2027", "value": euros("184,17") }),
            json!({ "label": "Int\u{E9}r\u{EA}ts sur la dur\u{E9}e", "detail": null, "value": euros("1 050") }),
        )
    );
    assert_eq!(
        (
            honour["subtitle"].clone(),
            honour["payment"]["detail"].clone()
        ),
        (
            json!("Pr\u{EA}t sans int\u{E9}r\u{EA}t"),
            json!("d\u{E8}s ao\u{FB}t 2027")
        )
    );
    assert_eq!(
        without_deferral["loan"]["payment"]["detail"],
        json!("d\u{E8}s f\u{E9}vrier 2027")
    );
    assert_eq!(
        rows_of(&without_deferral["financing"])[2].1,
        json!(format!(
            "sans int\u{E9}r\u{EA}t sur 4 ans, {} par mois",
            euros("83")
        ))
    );
}

/// AC4: a loan of no month refused `invalid_loan` on its months with the core's sentence, and
/// what else a loan and an aid are refused on their fields.
#[tokio::test]
async fn ac4_a_loan_of_no_month_is_refused_on_its_months() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let loan = |name: &str, months: u32, deferral: u32| {
        json!({
            "name": name, "amount": "5000", "yearlyRate": "3", "months": months,
            "deferral": deferral, "source": "quote", "note": null,
        })
    };

    let no_month = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        add_loan_inner(&ports, given(loan("Autre exemple", 0, 0))).await
    )))
    .expect_err("refused");
    let others = the_same(on_both!(on_sqlite, in_memory, |ports| {
        let mut refused = Vec::new();
        for answer in [
            as_json(add_loan_inner(&ports, given(loan("Autre exemple", 60, 25))).await),
            as_json(
                add_loan_inner(&ports, given(loan("Aide \u{E0} la cr\u{E9}ation", 60, 0))).await,
            ),
            as_json(
                add_aid_inner(
                    &ports,
                    given(json!({
                        "name": "Autre exemple", "amount": "500", "month": "2030-01",
                        "source": "estimated", "note": null,
                    })),
                )
                .await,
            ),
            as_json(
                change_loan_inner(
                    &ports,
                    EMPRUNT_BANCAIRE,
                    given(json!({ "yearlyRate": "-1" })),
                )
                .await,
            ),
        ] {
            refused.push(on_its_field(&answer.expect_err("refused")));
        }
        refused
    }));
    let an_aid_as_a_loan = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_loan_inner(&ports, AIDE_A_LA_CREATION, None).await
    )))
    .expect_err("an aid is no loan");

    assert_eq!(
        on_its_field(&no_month),
        ("invalid_loan".to_string(), "months".to_string())
    );
    assert_eq!(
        no_month["message"],
        json!(
            "A loan runs from 1 to 360 months after a deferral of 0 to 24 months, at a yearly rate of 0 % or more, such as 60 months at 4 %."
        )
    );
    assert_eq!(
        others,
        [
            ("invalid_loan".to_string(), "deferral".to_string()),
            ("name_taken".to_string(), "name".to_string()),
            ("invalid_month".to_string(), "month".to_string()),
            ("invalid_loan".to_string(), "yearlyRate".to_string()),
        ]
    );
    assert_eq!(an_aid_as_a_loan["kind"], json!("unknown_financing"));
}

/// A loan and an aid added, changed and deleted, each answer what the financing shows next.
#[tokio::test]
async fn a_loan_and_an_aid_added_changed_and_deleted() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;
    let loan = json!({
        "name": "Cr\u{E9}dit exemple", "amount": "6000", "yearlyRate": "3,5", "months": 18,
        "deferral": 0, "source": "quote", "note": null,
    });
    let aid = json!({
        "name": "Aide exemple", "amount": "700", "month": "2028-03",
        "source": "estimated", "note": "Aide exemple de la ville",
    });

    let (added_on_sqlite, added_in_memory) = on_both!(on_sqlite, in_memory, |ports| as_json(
        add_loan_inner(&ports, given(loan.clone())).await
    ));
    let id_of = |added: &Result<Value, Value>| -> Uuid {
        let added = added.as_ref().expect("the loan added");
        (added["loan"]["id"].as_str().expect("an id"))
            .parse()
            .expect("a UUID")
    };
    let (on_sqlite_id, in_memory_id) = (id_of(&added_on_sqlite), id_of(&added_in_memory));
    let added =
        the_same_but_the_ids_made((added_on_sqlite, added_in_memory)).expect("the loan added");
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
        let change = given(json!({ "amount": "8000", "note": "Proposition exemple" }));
        as_json(change_loan_inner(&ports, id, change).await)
    })
    .expect("the loan changed");
    let aid_added = the_same_but_the_ids_made(on_both!(on_sqlite, in_memory, |ports| as_json(
        add_aid_inner(&ports, given(aid.clone())).await
    )))
    .expect("the aid added");
    let aid_changed = the_same_but_the_ids_made(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_aid_inner(
            &ports,
            AIDE_A_LA_CREATION,
            given(json!({ "month": "2027-05" }))
        )
        .await
    )))
    .expect("the aid changed");
    let deleted = on_each!(|ports, id| as_json(delete_loan_inner(&ports, id).await))
        .expect("the loan deleted");
    let not_an_aid = the_same_but_the_ids_made(on_both!(on_sqlite, in_memory, |ports| as_json(
        delete_aid_inner(&ports, EMPRUNT_BANCAIRE).await
    )))
    .expect_err("a loan is no aid");

    assert_eq!(
        rows_of(&added["financing"])[3],
        (
            json!("Cr\u{E9}dit exemple"),
            json!(format!("3,5\u{A0}% sur 18 mois, {} par mois", euros("343"))),
            json!(euros("6 000")),
        ),
        "the loans before the aids"
    );
    assert_eq!(
        added["financing"]["start"]["left"]["value"],
        json!(euros("13 850"))
    );
    assert_eq!(
        (
            changed["loan"]["amount"].clone(),
            changed["loan"]["months"].clone(),
            changed["loan"]["note"].clone()
        ),
        (
            json!("8\u{202F}000,00"),
            json!(18),
            json!("Proposition exemple")
        )
    );
    assert_eq!(
        rows_of(&aid_added).last().expect("the aid").1,
        json!("vers\u{E9}e en mars 2028, rien \u{E0} rembourser")
    );
    assert_eq!(
        (
            rows_of(&aid_changed)[4].0.clone(),
            rows_of(&aid_changed)[4].1.clone()
        ),
        (
            json!("Aide \u{E0} la cr\u{E9}ation"),
            json!("vers\u{E9}e en mai, rien \u{E0} rembourser")
        )
    );
    assert_eq!(rows_of(&deleted).len(), 5);
    assert_eq!(not_an_aid["kind"], json!("unknown_financing"));
}

/// AC4: an investment and an aid deleted, then each brought back as it was by its banner's
/// "Annuler".
#[tokio::test]
async fn ac4_an_investment_and_an_aid_deleted_come_back_by_their_banner() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let before = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(read_investment_inner(&ports, MACHINE_A_CAFE, None).await),
        as_json(list_investments_inner(&ports, None).await),
        as_json(read_financing_inner(&ports, None).await),
    )));
    let (investments, financing) = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(delete_investment_inner(&ports, MACHINE_A_CAFE).await),
        as_json(delete_aid_inner(&ports, AIDE_A_LA_CREATION).await),
    )));
    the_same(on_both!(on_sqlite, in_memory, |ports| {
        for object in [
            DeletedForecastObject::Investment(InvestmentId::from(MACHINE_A_CAFE)),
            DeletedForecastObject::Financing(FinancingId::from(AIDE_A_LA_CREATION)),
        ] {
            undo_forecast_deletion_inner(ports.unit, ports.actor, object)
                .await
                .expect("the deletion undone");
        }
    }));
    let after = the_same(on_both!(on_sqlite, in_memory, |ports| (
        as_json(read_investment_inner(&ports, MACHINE_A_CAFE, None).await),
        as_json(list_investments_inner(&ports, None).await),
        as_json(read_financing_inner(&ports, None).await),
    )));

    let investments = investments.expect("the machine deleted");
    let financing = financing.expect("the aid deleted");
    assert!(!titles(&investments).contains(&"Machine \u{E0} caf\u{E9}, d'occasion".to_string()));
    assert_eq!(rows_of(&financing).len(), 3);
    assert_eq!(financing["start"]["aids"], json!([]));
    assert_eq!(after.0, before.0, "the machine comes back as it was");
    assert_eq!(after.2, before.2, "the aid comes back as it was");
    assert_eq!(
        titles(after.1.as_ref().expect("listed"))[5],
        "Machine \u{E0} caf\u{E9}, d'occasion",
        "last of its category, the category keeping its place"
    );
    assert_ne!(after.1, before.1, "it comes back last of its category");
}

/// The financing of a forecast not started is refused, there being none.
#[tokio::test]
async fn the_financing_of_a_forecast_not_started_is_refused() {
    let (on_sqlite, in_memory) = the_two_stations(NOT_STARTED).await;

    let refused = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_financing_inner(&ports, None).await
    )));

    assert_eq!(refused.expect_err("refused")["kind"], json!("no_forecast"));
}

/// CPT-27.13: the start written as the mockup writes it, "− 12 500 €" and "+ 1 500 €" (gap
/// G-27.32-2); and what the screen of the financing needs beside its rows: the own contribution
/// as its field holds it, the loan without interest told apart, each aid's inspector and the 36
/// months an aid may be paid in (gap G-27.32-1).
#[tokio::test]
async fn cpt_27_13_the_financing_gives_its_aids_and_signs_its_start_as_the_mockup() {
    let (on_sqlite, in_memory) = the_two_stations(WITHOUT_VAT).await;

    let financing = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        read_financing_inner(&ports, None).await
    )))
    .expect("the financing read");
    let in_june = the_same(on_both!(on_sqlite, in_memory, |ports| as_json(
        change_aid_inner(
            &ports,
            AIDE_A_LA_CREATION,
            given(json!({ "amount": "1000", "month": "2027-06" }))
        )
        .await
    )))
    .expect("the aid changed");

    let values: Vec<Value> = (financing["start"]["lines"]
        .as_array()
        .expect("its lines")
        .iter())
    .map(|line| line["value"].clone())
    .collect();
    assert_eq!(
        values,
        [
            json!(euros("22 000")),
            json!(format!("\u{2212}\u{A0}{}", euros("12 500"))),
            json!(format!("\u{2212}\u{A0}{}", euros("1 650"))),
        ]
    );
    assert_eq!(
        financing["start"]["aids"][0]["value"],
        json!(format!("+\u{A0}{}", euros("1 500")))
    );
    assert_eq!(financing["ownContribution"], json!("8\u{202F}000,00"));
    let interest_free: Vec<Value> = (financing["whatPays"]["rows"].as_array().expect("its rows"))
        .iter()
        .map(|row| row["interestFree"].clone())
        .collect();
    assert_eq!(
        interest_free,
        [json!(false), json!(false), json!(true), json!(false)]
    );
    assert_eq!(
        financing["aids"],
        json!([{
            "id": AIDE_A_LA_CREATION.to_string(),
            "name": "Aide \u{E0} la cr\u{E9}ation",
            "subtitle": "Aide, rien \u{E0} rembourser",
            "amount": "1\u{202F}500,00",
            "month": "2027-04",
            "monthShown": "avr. 2027",
            "source": financing["aids"][0]["source"].clone(),
            "sourceShown": financing["aids"][0]["sourceShown"].clone(),
            "note": "Aide r\u{E9}gionale exemple",
        }])
    );
    let choices = financing["monthChoices"].as_array().expect("its months");
    assert_eq!(choices.len(), 36);
    assert_eq!(
        (choices.first().cloned(), choices.last().cloned()),
        (
            Some(json!({ "month": "2027-01", "shown": "janv. 2027" })),
            Some(json!({ "month": "2029-12", "shown": "d\u{E9}c. 2029" })),
        )
    );
    assert_eq!(
        (
            in_june["aids"][0]["amount"].clone(),
            in_june["aids"][0]["monthShown"].clone(),
            rows_of(&in_june)[3].1.clone(),
        ),
        (
            json!("1\u{202F}000,00"),
            json!("juin 2027"),
            json!("vers\u{E9}e en juin, rien \u{E0} rembourser"),
        )
    );
}
