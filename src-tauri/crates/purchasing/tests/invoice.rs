//! The invoice itself (CPT-29.1): what a reading answers read into it, every figure read as French
//! writes it or left empty, never guessed; its file, a PDF or a photo of 30 MB at most; and the
//! price a line gives at the venue. Every figure is one of the example data, fictional.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod invoices_support;

use std::cell::Cell;

use comptoir_kernel::{Amount, CalendarDay, Ratio};
use comptoir_purchasing::testing::{an_arrival, an_invoice_file, an_invoice_line, day};
use comptoir_purchasing::{
    Invoice, InvoiceAsRead, InvoiceCorrectionOutcome, InvoiceFile, InvoiceFileKind,
    InvoiceFileOutcome, InvoiceLine, InvoiceLineCorrection, InvoiceLineId, InvoiceReadingFailure,
    InvoiceState, LinePriceOutcome, MAXIMUM_INVOICE_FILE_BYTES,
};
use invoices_support::{bytes_of, the_answer_for_ex_2041, the_file_of_ex_2041};
use uuid::Uuid;

fn euros(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

/// Today at the venue of the set.
fn today() -> CalendarDay {
    day("2026-11-30")
}

/// The identifiers of the lines read, `b…01` then `b…02` and on.
fn line_ids() -> impl FnMut() -> InvoiceLineId {
    let next = Cell::new(0u128);
    move || {
        next.set(next.get() + 1);
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b00 | next.get()).into()
    }
}

/// The invoice EX-2041 to read, its file dropped.
fn ex_2041_to_read() -> Invoice {
    let (name, bytes) = the_file_of_ex_2041();
    let file =
        InvoiceFile::of(&name, bytes).unwrap_or_else(|refusal| panic!("{}", refusal.message));
    Invoice::to_read(Uuid::from_u128(0xa41).into(), &file, an_arrival())
}

fn read(answer: &InvoiceAsRead) -> Invoice {
    ex_2041_to_read().read_as(answer, &today(), line_ids())
}

/// The figures of a line: its quantity, its unit price, its amount and its rate.
fn figures(line: &InvoiceLine) -> (Option<Ratio>, Option<Amount>, Option<Amount>, Option<Ratio>) {
    (
        line.quantity().cloned(),
        line.unit_price().cloned(),
        line.amount().cloned(),
        line.vat_rate().cloned(),
    )
}

// What a reading answers, read into the invoice.

#[test]
fn cpt_29_1_ac2_the_answer_for_ex_2041_reads_into_an_invoice_to_review_with_its_four_lines() {
    let read = read(&the_answer_for_ex_2041());

    assert_eq!(read.state(), &InvoiceState::ToReview);
    assert_eq!(read.supplier_proposed(), Some("Laiterie exemple"));
    assert_eq!(read.supplier_written(), Some("LAITERIE EXEMPLE"));
    assert_eq!(read.number(), Some("EX-2041"));
    assert_eq!(
        read.date(),
        Some(&day("2026-11-28")),
        "read from 28/11/2026"
    );
    assert_eq!(read.amount_excluding_vat(), Some(&euros(12_610)));
    assert_eq!(read.vat(), Some(&euros(694)));
    assert_eq!(read.amount_including_vat(), Some(&euros(13_304)));
    assert_eq!(read.lines().len(), 4);
    let butter = &read.lines()[0];
    assert_eq!(butter.label(), "BEURRE DX 82% PLQ 1KG");
    assert_eq!(butter.pack_name(), Some("plaque"));
    assert_eq!(butter.article_proposed(), Some("Beurre doux 82 %"));
    assert_eq!(
        figures(butter),
        (
            Some(Ratio::from(10)),
            Some(euros(960)),
            Some(euros(9600)),
            Some(Ratio::of(55, 10))
        )
    );
    let labels: Vec<&str> = read.lines().iter().map(InvoiceLine::label).collect();
    assert_eq!(
        labels,
        [
            "BEURRE DX 82% PLQ 1KG",
            "LAIT ENTIER 1L",
            "MASCARPONE 500G",
            "PARTICIPATION LIVRAISON"
        ]
    );
    assert_eq!(read.lines()[2].article_proposed(), None);
    assert_eq!(read.lines()[3].pack_name(), None);
    let ids: Vec<Uuid> = read.lines().iter().map(|line| line.id().into()).collect();
    assert_eq!(
        ids[0],
        Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b01)
    );
}

#[test]
fn cpt_29_1_ac2_a_unit_price_written_9_6o_is_left_empty_on_its_line_and_the_others_are_read() {
    let mut answer = the_answer_for_ex_2041();
    answer.lines[0].unit_price = Some("9,6O".to_string());

    let read = read(&answer);

    assert_eq!(
        figures(&read.lines()[0]),
        (
            Some(Ratio::from(10)),
            None,
            Some(euros(9600)),
            Some(Ratio::of(55, 10))
        )
    );
    assert_eq!(read.lines()[1].unit_price(), Some(&euros(100)));
    assert_eq!(read.state(), &InvoiceState::ToReview);
}

#[test]
fn cpt_29_1_ac2_a_figure_that_is_not_one_is_left_empty_never_guessed() {
    let mut answer = the_answer_for_ex_2041();
    answer.date = Some("31/11/2026".to_string());
    answer.vat = Some("six euros".to_string());
    answer.amount_including_vat = None;
    answer.lines[1].vat_rate = Some("150".to_string());
    answer.lines[1].quantity = Some("1.250".to_string());

    let read = read(&answer);

    assert_eq!(read.date(), None, "the calendar has no 31 November");
    assert_eq!(read.vat(), None);
    assert_eq!(read.amount_including_vat(), None);
    assert_eq!(read.lines()[1].vat_rate(), None, "no rate is 150 %");
    assert_eq!(
        read.lines()[1].quantity(),
        None,
        "1.250 could be a thousand or a decimal"
    );
    assert_eq!(read.amount_excluding_vat(), Some(&euros(12_610)));
}

#[test]
fn cpt_29_1_ac2_a_day_written_without_its_year_is_of_this_year_at_the_venue() {
    let mut answer = the_answer_for_ex_2041();
    answer.date = Some("28/11".to_string());

    assert_eq!(read(&answer).date(), Some(&day("2026-11-28")));
}

#[test]
fn cpt_29_1_ac2_a_file_that_shows_no_invoice_stays_to_read_failed_not_an_invoice() {
    let answer = InvoiceAsRead {
        is_an_invoice: false,
        ..the_answer_for_ex_2041()
    };

    let read = read(&answer);

    assert_eq!(
        read.state(),
        &InvoiceState::ToRead {
            failure: Some(InvoiceReadingFailure::NotAnInvoice)
        }
    );
    assert!(read.lines().is_empty(), "nothing is read of it");
    assert_eq!(read.number(), None);
}

// The file of an invoice.

#[test]
fn cpt_29_1_ac1_the_pdf_of_ex_2041_is_a_file_of_an_invoice_kept_byte_for_byte_with_its_name() {
    let bytes = bytes_of("EX-2041.pdf");

    let file = InvoiceFile::of("EX-2041.pdf", bytes.clone());

    let file = file.unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(file.name(), "EX-2041.pdf");
    assert_eq!(file.kind(), InvoiceFileKind::Pdf);
    assert_eq!(file.bytes(), bytes.as_slice());
}

#[test]
fn cpt_29_1_ac1_a_photo_is_told_by_its_first_bytes_never_by_its_name() {
    let heic = [&[0, 0, 0, 0x18][..], b"ftypheic", &[0; 8]].concat();
    let webp = [&b"RIFF"[..], &[0x24, 0, 0, 0], b"WEBPVP8 "].concat();
    let photos: [(&str, Vec<u8>, InvoiceFileKind); 4] = [
        (
            "photo.jpg",
            vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10],
            InvoiceFileKind::Jpeg,
        ),
        (
            "photo.png",
            vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0],
            InvoiceFileKind::Png,
        ),
        ("IMG_0001.HEIC", heic, InvoiceFileKind::Heic),
        ("facture.pdf", webp, InvoiceFileKind::Webp),
    ];

    for (name, bytes, kind) in photos {
        let file = InvoiceFile::of(name, bytes).map(|file| file.kind());
        assert_eq!(file.ok(), Some(kind), "{name}");
    }
}

#[test]
fn cpt_29_1_ac1_bytes_that_are_no_pdf_and_no_image_or_more_than_30_mb_are_refused_file_unreadable()
{
    let mut too_large = b"%PDF-1.4\n".to_vec();
    too_large.resize(MAXIMUM_INVOICE_FILE_BYTES + 1, b' ');
    let mut at_the_limit = too_large.clone();
    at_the_limit.truncate(MAXIMUM_INVOICE_FILE_BYTES);
    let refused: [(&str, Vec<u8>); 4] = [
        (
            "facture.pdf",
            b"Ceci n'est pas une facture exemple.".to_vec(),
        ),
        ("facture.pdf", Vec::new()),
        ("facture.pdf", too_large),
        ("   ", an_invoice_file().bytes().to_vec()),
    ];

    for (name, bytes) in refused {
        let outcome = InvoiceFile::of(name, bytes).map_err(|refusal| refusal.outcome);
        assert_eq!(outcome.err(), Some(InvoiceFileOutcome::FileUnreadable));
    }
    assert!(
        InvoiceFile::of("facture.pdf", at_the_limit).is_ok(),
        "30 MB is kept"
    );
}

// The price a line gives.

#[test]
fn cpt_29_1_ac5_the_butter_at_9_60_gives_9_60_at_a_venue_subject_to_vat_and_10_13_at_one_that_is_not()
 {
    let read = read(&the_answer_for_ex_2041());
    let butter = &read.lines()[0];

    assert_eq!(butter.price_given(true), Ok(euros(960)));
    assert_eq!(
        butter.price_given(false),
        Ok(euros(1013)),
        "9,60 € times 1,055 is 10,128 €"
    );
}

#[test]
fn cpt_29_1_ac5_a_line_without_a_rate_gives_no_price_at_a_venue_not_subject_to_vat_until_corrected()
{
    let without_a_rate = an_invoice_line().at_the_rate(None).build();
    let invoice = comptoir_purchasing::testing::an_invoice()
        .with_line(without_a_rate)
        .build();
    let line = &invoice.lines()[0];

    let outcome = line.price_given(false).map_err(|refusal| refusal.outcome);
    assert_eq!(outcome, Err(LinePriceOutcome::VatRateMissing));
    assert_eq!(LinePriceOutcome::VatRateMissing.word(), "vat_rate_missing");
    assert_eq!(
        line.price_given(true),
        Ok(euros(960)),
        "the rate is not asked"
    );

    let correction = InvoiceLineCorrection {
        vat_rate: Some("5,5".to_string()),
        ..InvoiceLineCorrection::default()
    };
    let corrected = invoice.line_corrected(line.id(), &correction);
    let corrected = corrected
        .and_then(Result::ok)
        .unwrap_or_else(|| panic!("the rate is corrected"));
    assert_eq!(corrected.lines()[0].price_given(false), Ok(euros(1013)));
}

#[test]
fn cpt_29_1_ac5_a_line_without_a_unit_price_gives_no_price_line_price_missing() {
    let invoice = comptoir_purchasing::testing::an_invoice()
        .with_line(an_invoice_line().at(None).build())
        .build();

    for subject_to_vat in [true, false] {
        let outcome = invoice.lines()[0]
            .price_given(subject_to_vat)
            .map_err(|refusal| refusal.outcome);
        assert_eq!(outcome, Err(LinePriceOutcome::LinePriceMissing));
    }
}

#[test]
fn cpt_29_1_ac5_a_price_of_half_a_cent_is_rounded_away_from_zero() {
    // 1,00 € at 5,5 % is 1,055 €, at 20 % 1,20 €.
    let at = |cents, rate| {
        let line = an_invoice_line()
            .at(Some(euros(cents)))
            .at_the_rate(Some(rate))
            .build();
        let invoice = comptoir_purchasing::testing::an_invoice()
            .with_line(line)
            .build();
        invoice.lines()[0].price_given(false)
    };

    assert_eq!(at(100, Ratio::of(55, 10)), Ok(euros(106)));
    assert_eq!(at(100, Ratio::from(20)), Ok(euros(120)));
    assert_eq!(at(1200, Ratio::zero()), Ok(euros(1200)));
}

#[test]
fn cpt_29_1_ac4_a_line_amount_is_checked_against_its_quantity_and_its_unit_price() {
    let invoice = read(&the_answer_for_ex_2041());
    let butter = &invoice.lines()[0];
    assert_eq!(
        butter.amount_agrees(),
        Some(true),
        "10 at 9,60 € is 96,00 €"
    );

    let correction = InvoiceLineCorrection {
        unit_price: Some("9,50".to_string()),
        ..InvoiceLineCorrection::default()
    };
    let corrected = invoice
        .line_corrected(butter.id(), &correction)
        .and_then(Result::ok)
        .unwrap_or_else(|| panic!("the price is corrected"));
    assert_eq!(corrected.lines()[0].amount_agrees(), Some(false));
    assert_eq!(
        corrected.lines()[0].amount(),
        Some(&euros(9600)),
        "as printed"
    );
}

#[test]
fn cpt_29_1_ac4_an_amount_agrees_with_its_quantity_times_its_unit_price_to_the_cent() {
    // 3 at 1,2345 € is 3,7035 €, printed 3,70 €.
    let line = an_invoice_line()
        .of_packs(Some(Ratio::from(3)))
        .at(Some(Amount::of_euros(Ratio::of(12_345, 10_000))))
        .amounting_to(Some(euros(370)))
        .build();
    let invoice = comptoir_purchasing::testing::an_invoice()
        .with_line(line)
        .build();

    assert_eq!(invoice.lines()[0].amount_agrees(), Some(true));
}

#[test]
fn cpt_29_1_ac4_a_discount_line_takes_a_negative_unit_price_and_its_quantity_stays_above_zero() {
    // A discount line, as printed: 1 at -5,00 €, -5,00 €.
    let discount = an_invoice_line()
        .labelled("REMISE EXEMPLE")
        .of_packs(Some(Ratio::from(1)))
        .at(None)
        .amounting_to(Some(euros(-500)))
        .build();
    let invoice = comptoir_purchasing::testing::an_invoice()
        .with_line(discount)
        .build();
    let line = invoice.lines()[0].id();

    let typed = |correction: InvoiceLineCorrection| {
        invoice
            .line_corrected(line, &correction)
            .unwrap_or_else(|| panic!("the line exists"))
    };
    let corrected = typed(InvoiceLineCorrection {
        unit_price: Some("-5,00".to_string()),
        ..InvoiceLineCorrection::default()
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(corrected.lines()[0].unit_price(), Some(&euros(-500)));
    assert_eq!(corrected.lines()[0].amount_agrees(), Some(true));

    for quantity in ["-1", "0"] {
        let refused = typed(InvoiceLineCorrection {
            quantity: Some(quantity.to_string()),
            ..InvoiceLineCorrection::default()
        });
        assert_eq!(
            refused.map(|_| ()).map_err(|refusal| refusal.outcome),
            Err(InvoiceCorrectionOutcome::InvalidQuantity),
            "{quantity}"
        );
    }
}

#[test]
fn cpt_29_1_ac5_a_negative_price_of_half_a_cent_is_rounded_away_from_zero() {
    // -5,00 € at 5,5 % is -5,275 €.
    let discount = an_invoice_line()
        .at(Some(euros(-500)))
        .at_the_rate(Some(Ratio::of(55, 10)))
        .build();
    let invoice = comptoir_purchasing::testing::an_invoice()
        .with_line(discount)
        .build();

    assert_eq!(invoice.lines()[0].price_given(false), Ok(euros(-528)));
    assert_eq!(invoice.lines()[0].price_given(true), Ok(euros(-500)));
}
