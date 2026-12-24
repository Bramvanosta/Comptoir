//! The printing of a document the core wrote (CPT-26.20), on the fake printers: no test reaches a
//! printer of the system. The printers listed, the default one first (AC1); a document printed
//! with its copies on a printer listed, refused on one the system no longer lists, on copies
//! outside 1 to 99 and when the core does not hold it (AC2).

use std::sync::Arc;

use comptoir_journal::testing::IdsInOrder;
use comptoir_lib::commands::{list_printers_inner, print_document_inner};
use comptoir_lib::contract::{ErrorDto, PrinterShown};
use comptoir_lib::printing::testing::{FakePrinters, Printed};
use comptoir_lib::printing::{DOCUMENTS_HELD, WrittenDocument, WrittenDocuments};
use serde_json::{Map, json};
use uuid::Uuid;

/// A one-page PDF written by the core's engine, as the poster is (an example).
fn a_pdf_the_core_wrote() -> Vec<u8> {
    let date = comptoir_typeset::Date::new(2026, 11, 30).expect("a date");
    comptoir_typeset::typeset("= Affiche exemple", &Map::new(), &[], date)
        .expect("the example is typeset")
}

fn documents() -> WrittenDocuments {
    WrittenDocuments::new(Arc::new(IdsInOrder::default()))
}

fn the_poster(documents: &WrittenDocuments, pdf: &[u8]) -> Uuid {
    documents.hold(WrittenDocument {
        file_name: "Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf".to_string(),
        pdf: pdf.to_vec(),
    })
}

/// Three printers, the second the default: the default one is neither the first nor the last the
/// system lists.
fn three_printers() -> FakePrinters {
    FakePrinters::listing(
        &[
            "Imprimante de la cuisine",
            "Imprimante du bureau",
            "Imprimante du salon",
        ],
        Some(1),
    )
}

#[tokio::test]
async fn ac1_the_default_printer_comes_first_the_others_in_the_order_of_the_system() {
    let listed = list_printers_inner(&three_printers())
        .await
        .expect("the printers");

    assert_eq!(
        listed,
        [
            PrinterShown {
                name: "Imprimante du bureau".to_string(),
                is_default: true
            },
            PrinterShown {
                name: "Imprimante de la cuisine".to_string(),
                is_default: false
            },
            PrinterShown {
                name: "Imprimante du salon".to_string(),
                is_default: false
            },
        ]
    );
}

#[tokio::test]
async fn ac1_without_a_default_printer_the_order_of_the_system_is_kept() {
    let printers = FakePrinters::listing(&["Imprimante A", "Imprimante B"], None);

    let listed = list_printers_inner(&printers).await.expect("the printers");

    assert_eq!(
        listed
            .iter()
            .map(|one| one.name.as_str())
            .collect::<Vec<_>>(),
        ["Imprimante A", "Imprimante B"]
    );
    assert!(listed.iter().all(|one| !one.is_default));
}

#[tokio::test]
async fn ac2_the_printer_receives_the_bytes_the_core_wrote_and_the_copies() {
    let documents = documents();
    let pdf = a_pdf_the_core_wrote();
    let poster = the_poster(&documents, &pdf);
    let printers = three_printers();

    print_document_inner(&documents, &printers, poster, "Imprimante du salon", 2)
        .await
        .expect("the poster is printed");

    assert_eq!(
        printers.printed(),
        [Printed {
            printer: "Imprimante du salon".to_string(),
            name: "Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf".to_string(),
            pdf,
            copies: 2,
        }]
    );
}

#[tokio::test]
async fn ac2_a_printer_the_system_no_longer_lists_is_refused_with_the_core_s_sentence() {
    let documents = documents();
    let poster = the_poster(&documents, &a_pdf_the_core_wrote());
    let printers = three_printers();

    let refused =
        print_document_inner(&documents, &printers, poster, "Imprimante du grenier", 1).await;

    assert_eq!(
        serde_json::to_value(refused.expect_err("refused")).expect("the wire form"),
        json!({
            "kind": "unknown_printer",
            "message": "L'imprimante \u{AB}\u{A0}Imprimante du grenier\u{A0}\u{BB} n'est plus disponible\u{A0}: choisis-en une autre.",
            "data": { "field": "printer" },
        })
    );
    assert!(printers.printed().is_empty());
}

#[tokio::test]
async fn ac2_copies_outside_one_to_ninety_nine_are_refused_and_nothing_is_printed() {
    let documents = documents();
    let poster = the_poster(&documents, &a_pdf_the_core_wrote());
    let printers = three_printers();

    for copies in [0, 100] {
        let refused = print_document_inner(
            &documents,
            &printers,
            poster,
            "Imprimante du bureau",
            copies,
        )
        .await;
        assert!(
            matches!(&refused, Err(ErrorDto::InvalidInput { data, .. }) if data.field == "copies"),
            "{copies}: {refused:?}"
        );
    }
    for copies in [1, 99] {
        print_document_inner(
            &documents,
            &printers,
            poster,
            "Imprimante du bureau",
            copies,
        )
        .await
        .expect("printed");
    }
    assert_eq!(
        printers
            .printed()
            .iter()
            .map(|one| one.copies)
            .collect::<Vec<_>>(),
        [1, 99]
    );
}

#[tokio::test]
async fn ac2_a_document_the_core_does_not_hold_is_refused_and_nothing_is_printed() {
    let documents = documents();
    let pdf = a_pdf_the_core_wrote();
    let first = the_poster(&documents, &pdf);
    for _ in 0..DOCUMENTS_HELD {
        the_poster(&documents, &pdf);
    }
    let printers = three_printers();

    for unknown in [Uuid::from_u128(999), first] {
        let refused =
            print_document_inner(&documents, &printers, unknown, "Imprimante du bureau", 1).await;
        assert!(
            matches!(&refused, Err(ErrorDto::UnknownDocument { .. })),
            "{refused:?}"
        );
    }
    assert!(printers.printed().is_empty());
}
