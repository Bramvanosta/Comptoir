//! The supplier invoices of the pastry shop of the mockups of M5: ten recorded, each line at the
//! price the set has for its offer on the invoice's day, which gives the prices it changes or
//! starts, and one to read, EX-2041, as a reading answers it. Every label, number and figure is an
//! example.

use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

use crate::day;
use crate::identifiers::{invoice_id, invoice_line_id, offer_id, purchase_price_id, supplier_id};
use crate::shapes::{
    ExampleInvoice, ExampleInvoiceAsRead, ExampleInvoiceLine, ExampleInvoiceLineLink,
    ExampleInvoiceToRead, ExampleLineAsRead, ExampleProposal, ExampleVatAtRate,
};

/// A rate of VAT in tenths of a percent: 55 is 5,5 %.
type VatRate = i64;
const REDUCED_RATE: VatRate = 55;
const STANDARD_RATE: VatRate = 200;
const TENTHS_IN_A_PERCENT: i64 = 10;
const PERCENT: i64 = 100;

fn percent(rate: VatRate) -> Ratio {
    Ratio::of(rate, TENTHS_IN_A_PERCENT)
}

/// A line as the set writes it: its label as printed, its quantity, its pack, its unit price in
/// cents, its rate and what it is linked to.
struct Line {
    label: &'static str,
    quantity: u32,
    pack_name: Option<&'static str>,
    cents: u32,
    rate: VatRate,
    link: ExampleInvoiceLineLink,
}

/// A line linked to an offer, at the reduced rate: the price of the offer on the invoice's day,
/// by its count, given by the line or matched.
fn line(
    (label, quantity, pack_name, cents): (&'static str, u32, &'static str, u32),
    (offer_id, price): (Uuid, u128),
    gives: bool,
) -> Line {
    let purchase_price_id = purchase_price_id(price);
    Line {
        label,
        quantity,
        pack_name: Some(pack_name),
        cents,
        rate: REDUCED_RATE,
        link: if gives {
            ExampleInvoiceLineLink::Gives {
                offer_id,
                purchase_price_id,
            }
        } else {
            ExampleInvoiceLineLink::Matches {
                offer_id,
                purchase_price_id,
            }
        },
    }
}

const GIVES: bool = true;

/// The delivery Laiterie exemple charges, which a line leaves.
fn delivery() -> Line {
    Line {
        label: DELIVERY,
        quantity: 1,
        pack_name: None,
        cents: 450,
        rate: REDUCED_RATE,
        link: ExampleInvoiceLineLink::Left,
    }
}

const BUTTER: &str = "BEURRE DX 82% PLQ 1KG";
const MILK: &str = "LAIT ENTIER 1L";
const DELIVERY: &str = "PARTICIPATION LIVRAISON";

/// The VAT of each rate, on the sum of the lines at it, rounded to the cent, in the order the
/// rates first come.
fn vat_of(lines: &[ExampleInvoiceLine]) -> Vec<ExampleVatAtRate> {
    let mut rates: Vec<&Ratio> = Vec::new();
    for line in lines {
        if !rates.contains(&&line.vat_rate) {
            rates.push(&line.vat_rate);
        }
    }
    rates
        .into_iter()
        .map(|rate| {
            let at_rate = lines
                .iter()
                .filter(|line| &line.vat_rate == rate)
                .fold(Amount::zero(), |sum, line| sum.plus(&line.amount));
            let share = rate.times(&Ratio::of(1, PERCENT));
            ExampleVatAtRate {
                rate: rate.clone(),
                amount: Amount::of_cents(at_rate.times(&share).rounded_to_cents()),
            }
        })
        .collect()
}

/// An invoice by its count, its supplier, its number, its day and its lines; its totals are those
/// it prints, computed from its lines.
fn invoice(
    count: u128,
    (supplier_id, number, date): (Uuid, &'static str, &str),
    lines: Vec<Line>,
    file_name: &'static str,
) -> ExampleInvoice {
    let lines: Vec<ExampleInvoiceLine> = (1..)
        .zip(lines)
        .map(|(position, line)| {
            let unit_price = Amount::of_cents(line.cents);
            ExampleInvoiceLine {
                id: invoice_line_id(count, position),
                label: line.label,
                quantity: line.quantity,
                pack_name: line.pack_name,
                amount: unit_price.times(&Ratio::from(i64::from(line.quantity))),
                unit_price,
                vat_rate: percent(line.rate),
                link: line.link,
            }
        })
        .collect();
    let amount_excluding_vat = lines
        .iter()
        .fold(Amount::zero(), |sum, line| sum.plus(&line.amount));
    let vat = vat_of(&lines);
    let amount_including_vat = vat
        .iter()
        .fold(amount_excluding_vat.clone(), |sum, at_rate| {
            sum.plus(&at_rate.amount)
        });
    ExampleInvoice {
        id: invoice_id(count),
        supplier_id,
        number,
        date: day(date),
        file_name,
        lines,
        amount_excluding_vat,
        vat,
        amount_including_vat,
    }
}

/// The invoices recorded, by their day, then by their supplier's place in the set: each line's
/// price is that of its offer on the day (`purchases.rs`, the count of the price beside it).
pub(crate) fn invoices() -> Vec<ExampleInvoice> {
    use offer_id as offer;
    use supplier_id as supplier;
    vec![
        invoice(
            1,
            (supplier::LAITERIE, "EX-2001", "2026-09-04"),
            vec![line(
                (BUTTER, 20, "plaque", 895),
                (offer::BEURRE_LAITERIE, 1),
                GIVES,
            )],
            "EX-2001.pdf",
        ),
        invoice(
            2,
            (supplier::LAITERIE, "EX-2012", "2026-10-02"),
            vec![line(
                (BUTTER, 20, "plaque", 910),
                (offer::BEURRE_LAITERIE, 2),
                GIVES,
            )],
            "EX-2012.pdf",
        ),
        invoice(
            3,
            (supplier::CHOCOLATIER, "CH-331", "2026-10-02"),
            vec![line(
                ("CHOCOLAT NOIR 64% SAC 5KG", 1, "sac", 7400),
                (offer::CHOCOLAT, 10),
                GIVES,
            )],
            "CH-331.pdf",
        ),
        invoice(
            4,
            (supplier::GROSSISTE, "GR-54870", "2026-10-20"),
            vec![
                line(
                    ("OEUF ENTIER LIQUIDE BIDON 2KG", 5, "bidon", 920),
                    (offer::OEUFS, 8),
                    GIVES,
                ),
                line(
                    ("BEURRE DOUX 82% CARTON 10KG", 1, "carton", 8900),
                    (offer::BEURRE_GROSSISTE, 4),
                    GIVES,
                ),
            ],
            "GR-54870.pdf",
        ),
        invoice(
            5,
            (supplier::GROSSISTE, "GR-55102", "2026-11-03"),
            vec![
                line(
                    ("SUCRE SEMOULE SAC 10KG", 2, "sac", 1350),
                    (offer::SUCRE, 7),
                    GIVES,
                ),
                line(
                    ("LIMONADE 33CL PACK 24", 2, "pack", 2640),
                    (offer::LIMONADE, 15),
                    GIVES,
                ),
                line(
                    ("CAFE GRAINS SACHET 1KG", 2, "sachet", 2500),
                    (offer::CAFE, 18),
                    GIVES,
                ),
                line(
                    ("THE MATCHA BOITE 100G", 1, "boîte", 1300),
                    (offer::MATCHA, 20),
                    GIVES,
                ),
            ],
            "GR-55102.pdf",
        ),
        invoice(
            6,
            (supplier::MINOTERIE, "MX-7702", "2026-11-03"),
            vec![line(
                ("FARINE T55 SAC 25KG", 2, "sac", 2300),
                (offer::FARINE, 6),
                GIVES,
            )],
            "MX-7702.pdf",
        ),
        invoice(
            7,
            (supplier::EMBALLAGES, "EM-1201", "2026-11-03"),
            vec![Line {
                rate: STANDARD_RATE,
                ..line(
                    ("GOBELET A EMPORTER LOT 100", 2, "lot", 1200),
                    (offer::GOBELET, 17),
                    GIVES,
                )
            }],
            "EM-1201.pdf",
        ),
        invoice(
            8,
            (supplier::LAITERIE, "EX-2026", "2026-11-12"),
            vec![line(
                (BUTTER, 20, "plaque", 940),
                (offer::BEURRE_LAITERIE, 3),
                GIVES,
            )],
            "EX-2026.pdf",
        ),
        // The butter at the price of 12 November 2026, which it matches: it gives none.
        invoice(
            9,
            (supplier::LAITERIE, "EX-2033", "2026-11-17"),
            vec![
                line(
                    (BUTTER, 10, "plaque", 940),
                    (offer::BEURRE_LAITERIE, 3),
                    !GIVES,
                ),
                line((MILK, 24, "brique", 100), (offer::LAIT_ENTIER, 16), GIVES),
                delivery(),
            ],
            "EX-2033.pdf",
        ),
        invoice(
            10,
            (supplier::PRIMEUR, "PR-0898", "2026-11-17"),
            vec![
                line(
                    ("CITRON JAUNE CAGETTE 5KG", 2, "cagette", 1600),
                    (offer::CITRON_JAUNE, 9),
                    GIVES,
                ),
                line(
                    ("CITRON VERT FILET 1KG", 3, "filet", 200),
                    (offer::CITRON_VERT, 13),
                    GIVES,
                ),
            ],
            "PR-0898.pdf",
        ),
    ]
}

/// A line of EX-2041 as its reading answers it, at the reduced rate.
fn as_read(
    (label, quantity, pack_name): (&'static str, &'static str, Option<&'static str>),
    (unit_price, amount): (&'static str, &'static str),
    article_proposed: Option<&'static str>,
    proposal: ExampleProposal,
) -> ExampleLineAsRead {
    ExampleLineAsRead {
        label,
        quantity,
        pack_name,
        unit_price,
        amount,
        vat_rate: "5,5",
        article_proposed,
        proposal,
    }
}

/// An ingredient a reading proposes, named, dosed and packed as its line prints it: a container
/// of `size` of a unit.
const fn ingredient(
    name: &'static str,
    dosed_in: &'static str,
    (pack_size, pack_unit, pack_name): (&'static str, &'static str, &'static str),
) -> ExampleProposal {
    ExampleProposal {
        kind: "article",
        name,
        article_type: "ingredient",
        dosed_in,
        pack_count: "",
        pack_size,
        pack_unit,
        pack_name,
        reference: "",
    }
}

/// EX-2041 of Laiterie exemple, 28 November 2026, to read: the butter at 9,60 € the plaque, above
/// its 9,40 € of 12 November 2026, the milk at its price, a mascarpone the set has no article for
/// and the delivery.
pub(crate) fn invoice_to_read() -> ExampleInvoiceToRead {
    ExampleInvoiceToRead {
        file_name: "EX-2041.pdf",
        as_read: ExampleInvoiceAsRead {
            is_an_invoice: true,
            supplier_written: "LAITERIE EXEMPLE",
            supplier_proposed: Some("Laiterie exemple"),
            number: "EX-2041",
            date: "28/11/2026",
            amount_excluding_vat: "126,10",
            vat: "6,94",
            amount_including_vat: "133,04",
            lines: vec![
                as_read(
                    (BUTTER, "10", Some("plaque")),
                    ("9,60", "96,00"),
                    Some("Beurre doux 82 %"),
                    ingredient("Beurre doux 82 %", "gram", ("1", "kg", "plaque")),
                ),
                as_read(
                    (MILK, "12", Some("brique")),
                    ("1,00", "12,00"),
                    Some("Lait entier"),
                    ingredient("Lait entier", "litre", ("1", "l", "brique")),
                ),
                as_read(
                    ("MASCARPONE 500G", "4", Some("pot")),
                    ("3,40", "13,60"),
                    None,
                    ingredient("Mascarpone", "gram", ("500", "g", "pot")),
                ),
                as_read(
                    (DELIVERY, "1", None),
                    ("4,50", "4,50"),
                    None,
                    ExampleProposal {
                        kind: "charge",
                        article_type: "",
                        ..ingredient("", "", ("", "", ""))
                    },
                ),
            ],
        },
    }
}
