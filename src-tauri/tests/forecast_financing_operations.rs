//! The operations of the investments and the financing of the forecast (CPT-27.32) on the example
//! data of a fictional tea room: the investments listed with their words and the coffee machine's
//! inspector (AC1), and the refusals of what is typed. Each on SQLite as the application composes
//! it, then in memory, every answer the same.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod forecast_support;

use comptoir_example_data::forecast_id;
use comptoir_lib::commands::{
    add_investment_inner, change_investment_inner, delete_investment_inner, list_investments_inner,
    read_investment_inner,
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
        list_investments_inner(&ports).await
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
        read_investment_inner(&ports, MACHINE_A_CAFE).await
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
    let gone =
        on_each!(|ports, id| as_json(read_investment_inner(&ports, id).await)).expect_err("gone");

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
        list_investments_inner(&ports).await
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
        list_investments_inner(&ports).await
    )));

    assert_eq!(refused.expect_err("refused")["kind"], json!("no_forecast"));
}
