//! The reading tools of the invoices and of the spending (CPT-29.10), the real binary driven by
//! rmcp's client on a throwaway data folder holding the example data set: each answers what the
//! operation of the command of its screen answers (CPT-29.13, CPT-29.14, CPT-29.15) in its
//! `*_with_exact_inner` form, the exact amounts beside the figures shown, never the file of an
//! invoice nor what its readings cost. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod mcp_example_support;
mod mcp_support;

use comptoir_example_data::{
    article_id, invoice_id, invoice_line_id, purchase_price_id, supplier_id,
};
use comptoir_lib::commands::{
    list_invoices_with_exact_inner, read_invoice_with_exact_inner,
    read_spending_of_supplier_with_exact_inner, read_spending_with_exact_inner,
};
use comptoir_lib::contract::{InvoiceFilter, SpendingPeriodGiven};
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_sqlite::SqliteReadingLedger;
use mcp_example_support::{Station, client_on, example_folder, rounded};
use mcp_support::{answered, called, closed, json_of, refusal_of, without_rounded};
use serde_json::{Value, json};

/// EX-2033 of Laiterie exemple, 17 November 2026: the butter at the price of 12 November, which
/// it matches, the milk, whose price it gives, and the delivery, left.
const EX_2033: u128 = 9;

/// The price of the plaque of butter of 12 November 2026, and the first price of the milk, which
/// EX-2033 gives.
const BUTTER_OF_12_NOVEMBER: u128 = 3;
const MILK_OF_EX_2033: u128 = 16;

/// The lines of an answer of `read_invoice` or of the operation, as `(title, state)`.
fn lines_of(invoice: &Value) -> Vec<(&str, &str)> {
    invoice["lines"]
        .as_array()
        .expect("the lines")
        .iter()
        .map(|line| {
            (
                line["title"].as_str().expect("a title"),
                line["state"].as_str().expect("a state"),
            )
        })
        .collect()
}

/// AC2: the assistant lists the invoices of the example data, ten, the latest first, as
/// `list_invoices_with_exact_inner` lists them, each amount exact beside; reads EX-2033 as
/// `read_invoice_with_exact_inner` reads it, its three lines with the butter's price it matched,
/// the milk's it wrote and the delivery left, without what its readings cost; and reads the
/// spending of November, 561,30 € with Laiterie exemple first at 310,50 €, as
/// `read_spending_with_exact_inner` and `read_spending_of_supplier_with_exact_inner` read it, each
/// figure's exact value beside it.
#[tokio::test]
async fn ac2_the_assistant_lists_the_invoices_reads_ex_2033_and_the_spending_of_the_month_as_the_commands()
 {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;

    let list = answered(&client, "list_invoices", json!({})).await;
    let of_laiterie = answered(
        &client,
        "list_invoices",
        json!({ "supplierId": supplier_id::LAITERIE, "search": "lait" }),
    )
    .await;
    let ex_2033 = answered(
        &client,
        "read_invoice",
        json!({ "id": invoice_id(EX_2033) }),
    )
    .await;
    let spending = answered(&client, "read_spending", json!({})).await;
    let with_laiterie = answered(
        &client,
        "read_spending",
        json!({ "month": "2026-11", "period": "month", "supplierId": supplier_id::LAITERIE }),
    )
    .await;
    closed(client).await;
    let station = Station::opened(folder.path()).await;
    let ports = station.purchasing.ports().await;
    let venue = VatOfTheVenue(ports.unit);
    let every = InvoiceFilter {
        supplier_id: None,
        search: String::new(),
    };
    let listed = list_invoices_with_exact_inner(ports.unit, &venue, ports.station_time, every)
        .await
        .expect("the invoices");
    let read = read_invoice_with_exact_inner(
        ports.unit,
        &venue,
        &SqliteReadingLedger::on(&station.database),
        ports.station_time,
        invoice_id(EX_2033),
    )
    .await
    .expect("EX-2033");
    let month = SpendingPeriodGiven::Month;
    let spent = read_spending_with_exact_inner(ports.unit, &venue, ports.station_time, None, month)
        .await
        .expect("the spending")
        .expect("invoices recorded");
    let laiterie = read_spending_of_supplier_with_exact_inner(
        ports.unit,
        &venue,
        ports.station_time,
        supplier_id::LAITERIE,
        Some("2026-11".to_string()),
        month,
    )
    .await
    .expect("the spending of Laiterie exemple")
    .expect("invoices recorded");
    drop(ports);
    station.closed().await;

    // The list, ten invoices, the latest first, each amount exact beside.
    let listed = json_of(listed);
    let invoices = list["invoices"].as_array().expect("the invoices");
    assert_eq!(invoices.len(), 10, "{list}");
    assert_eq!(list["invoices"], listed["invoices"]);
    assert_eq!(
        without_rounded(list["exact"].clone()),
        listed["exact"],
        "{list}"
    );
    assert_eq!(
        (&list["subtitle"], &list["amountHeading"], &list["next"]),
        (&listed["subtitle"], &listed["amountHeading"], &Value::Null)
    );
    let dates: Vec<&str> = invoices
        .iter()
        .map(|invoice| invoice["dateShown"].as_str().expect("a date"))
        .collect();
    assert_eq!(dates.first(), Some(&"17 nov. 2026"), "{dates:?}");
    assert_eq!(dates.last(), Some(&"4 sept. 2026"), "{dates:?}");
    let first = &list["exact"]["invoices"][0];
    assert_eq!(first["invoiceId"], invoices[0]["id"]);
    assert_eq!(
        rounded(&first["amount"]),
        invoices[0]["amountShown"]
            .as_str()
            .expect("an amount")
            .trim_end_matches("\u{A0}\u{20AC}")
    );
    let numbers: Vec<&str> = of_laiterie["invoices"]
        .as_array()
        .expect("the invoices of Laiterie exemple")
        .iter()
        .map(|invoice| invoice["title"].as_str().expect("a title"))
        .collect();
    assert_eq!(numbers, ["EX-2033", "EX-2026", "EX-2012", "EX-2001"]);

    // EX-2033, its three lines, the butter's price matched, the milk's written, the delivery left,
    // without what its readings cost.
    let mut expected = json_of(read);
    expected["file"]
        .as_object_mut()
        .expect("the file")
        .remove("costShown");
    assert_eq!(without_rounded(ex_2033.clone()), expected);
    assert_eq!(ex_2033["state"], "recorded");
    assert_eq!(ex_2033["title"], "Facture EX-2033");
    assert_eq!(
        lines_of(&ex_2033),
        [
            ("Beurre doux 82 %", "linked"),
            ("Lait entier", "linked"),
            ("Participation livraison", "left"),
        ]
    );
    assert_eq!(ex_2033["lines"][0]["articleId"], json!(article_id::BEURRE));
    assert_eq!(
        ex_2033["lines"][1]["articleId"],
        json!(article_id::LAIT_ENTIER)
    );
    assert!(ex_2033["file"].get("costShown").is_none(), "{ex_2033}");
    assert!(!ex_2033.to_string().contains("base64"), "{ex_2033}");
    let lines = ex_2033["exact"]["lines"].as_array().expect("the lines");
    let butter = &lines[0];
    assert_eq!(butter["lineId"], json!(invoice_line_id(EX_2033, 1)));
    assert_eq!(rounded(&butter["price"]["amount"]), "9,40");
    assert_eq!(butter["price"]["wrote"], Value::Null);
    assert_eq!(
        butter["price"]["matched"]["purchasePriceId"],
        json!(purchase_price_id(BUTTER_OF_12_NOVEMBER))
    );
    assert_eq!(butter["price"]["matched"]["day"], "2026-11-12");
    assert_eq!(rounded(&butter["price"]["matched"]["amount"]), "9,40");
    let milk = &lines[1];
    assert_eq!(milk["price"]["matched"], Value::Null);
    assert_eq!(
        milk["price"]["wrote"]["purchasePriceId"],
        json!(purchase_price_id(MILK_OF_EX_2033))
    );
    assert_eq!(milk["price"]["wrote"]["day"], "2026-11-17");
    assert_eq!(rounded(&milk["price"]["wrote"]["amount"]), "1,00");
    let delivery = &lines[2];
    assert_eq!(delivery["price"], Value::Null);
    assert_eq!(rounded(&delivery["amount"]), "4,50");
    for priced in [butter, milk] {
        assert_eq!(priced["price"]["toWrite"], false, "recorded: {priced}");
    }
    assert_eq!(
        rounded(&ex_2033["exact"]["amount"]),
        rounded(&ex_2033["exact"]["linesTotal"])
    );

    // The spending of November, Laiterie exemple first, each figure exact beside.
    assert_eq!(
        without_rounded(spending.clone())["spending"],
        json_of(&spent)
    );
    assert_eq!(spending["supplier"], Value::Null);
    assert_eq!(spending["spending"]["totalShown"], "561,30\u{A0}\u{20AC}");
    assert_eq!(rounded(&spending["spending"]["exact"]["total"]), "561,30");
    assert_eq!(
        spending["spending"]["suppliers"][0]["name"],
        "Laiterie exemple"
    );
    assert_eq!(
        spending["spending"]["suppliers"][0]["amountShown"],
        "310,50\u{A0}\u{20AC}"
    );
    let first_supplier = &spending["spending"]["exact"]["suppliers"][0];
    assert_eq!(first_supplier["supplierId"], json!(supplier_id::LAITERIE));
    assert_eq!(rounded(&first_supplier["amount"]), "310,50");
    assert_eq!(rounded(&first_supplier["sharePercent"]), "55,32");
    assert_eq!(
        without_rounded(with_laiterie.clone()),
        json!({ "spending": json_of(&spent), "supplier": json_of(&laiterie) })
    );
    let of_the_supplier = &with_laiterie["supplier"]["exact"];
    assert_eq!(rounded(&of_the_supplier["amount"]), "310,50");
    assert_eq!(rounded(&of_the_supplier["monthsTotal"]), "671,50");
    assert_eq!(of_the_supplier["months"][0]["month"], "2026-11");
    assert_eq!(rounded(&of_the_supplier["rest"]), "4,50");
    assert_eq!(of_the_supplier["linesGone"], Value::Null);
    assert_eq!(
        of_the_supplier["boughtMost"][0]["articleId"],
        json!(article_id::BEURRE)
    );
}

/// An unknown invoice is refused `unknown_invoice`, a month not written as a month on `month`, an
/// unknown supplier `unknown_supplier`, and a mark no page gave on `after`.
#[tokio::test]
async fn an_unknown_invoice_a_month_miswritten_an_unknown_supplier_and_a_mark_are_refused() {
    let folder = example_folder().await;
    let client = client_on(folder.path()).await;
    let unknown = "00000000-0000-4000-8000-0000000c0de0";

    let invoice = called(&client, "read_invoice", json!({ "id": unknown })).await;
    let month = called(&client, "read_spending", json!({ "month": "novembre" })).await;
    let supplier = called(&client, "read_spending", json!({ "supplierId": unknown })).await;
    let mark = called(&client, "list_invoices", json!({ "after": "abc" })).await;
    closed(client).await;

    let kinds: Vec<(Value, Value)> = [invoice, month, supplier, mark]
        .iter()
        .map(|answer| {
            let (refusal, _) = refusal_of(answer);
            (refusal["kind"].clone(), refusal["data"]["field"].clone())
        })
        .collect();
    assert_eq!(
        kinds,
        [
            (json!("unknown_invoice"), Value::Null),
            (json!("invalid_input"), json!("month")),
            (json!("unknown_supplier"), Value::Null),
            (json!("invalid_input"), json!("after")),
        ]
    );
}
