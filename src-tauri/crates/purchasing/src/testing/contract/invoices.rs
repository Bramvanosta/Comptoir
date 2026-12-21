//! The contract of the invoices: their repository, written inside a unit outside the change
//! journal, and their listing outside any unit (`InvoiceRepository`, `InvoiceListing`). An adapter
//! gives a harness of its own, since the invoices are a port of the stores that the suite of the
//! other objects of Purchasing does not ask of it. A reading by AI an invoice names is kept first
//! as the assistant keeps it, which an adapter of a database reads its cost from.

use comptoir_journal::testing::IdsInOrder;
use comptoir_journal::{
    ChangeRecorder, Entries, Outcome, RecordedEntry, WriteFailure, WriteId, WriteUnit,
};
use comptoir_kernel::{Amount, Name, Quantity, Ratio, Unit};

use super::{InMemory, an_actor, an_example_write, example_id, read, recorder};
use crate::testing::{
    a_supplier, an_arrival, an_article, an_invoice, an_invoice_file, an_invoice_line, an_offer, day,
};
use crate::{
    ArticleRepository, ArticleToCreate, ArticleType, Invoice, InvoiceFile, InvoiceFileKind,
    InvoiceId, InvoiceLineLink, InvoiceLineMatching, InvoiceLineProposal, InvoiceListing,
    InvoiceRepository, InvoiceState, LabelConfirmed, LabelLink, LeftBy, LinkedBy, ListedInvoice,
    OfferRepository, Pack, PackDescription, ProposedKind, ReadingByAi, SupplierRepository,
    VariantOfALine,
};

/// What the contract of the invoices needs of an adapter.
// Test support only, awaited where it is called: no bound on its futures is needed.
#[allow(async_fn_in_trait)]
pub trait InvoicesHarness: Sized {
    type Error: std::error::Error + Send + Sync + 'static;
    /// The stores of a unit.
    type Stores: InvoiceRepository<Error = Self::Error>
        + SupplierRepository<Error = Self::Error>
        + ArticleRepository<Error = Self::Error>
        + OfferRepository<Error = Self::Error>
        + InvoiceLineMatching<Error = Self::Error>;
    /// The write unit, which also reads outside any unit.
    type Unit: WriteUnit<Stores = Self::Stores, Error = Self::Error>
        + InvoiceListing<Error = Self::Error>;

    /// Empty stores, and the unit that writes into them, which makes its entries with `recorder`.
    async fn new(recorder: ChangeRecorder) -> Self;
    fn unit(&self) -> &Self::Unit;
    /// A failure of the adapter, which a work returns to fail its unit.
    fn a_failure(&self) -> Self::Error;
    /// Keeps the reading by AI as the assistant keeps it, before an invoice names it.
    async fn keep_reading_by_ai(&self, reading: &ReadingByAi);
    /// The entries kept, in the order of their recording numbers, read back from the store.
    async fn recorded(&self) -> Vec<RecordedEntry>;
}

impl InvoicesHarness for InMemory {
    type Error = <Self as super::PurchasingHarness>::Error;
    type Stores = <Self as super::PurchasingHarness>::Stores;
    type Unit = <Self as super::PurchasingHarness>::Unit;

    async fn new(recorder: ChangeRecorder) -> Self {
        <Self as super::PurchasingHarness>::new(recorder).await
    }

    fn unit(&self) -> &Self::Unit {
        <Self as super::PurchasingHarness>::unit(self)
    }

    fn a_failure(&self) -> Self::Error {
        <Self as super::PurchasingHarness>::a_failure(self)
    }

    /// In memory, an invoice holds the cost of its readings itself.
    async fn keep_reading_by_ai(&self, _: &ReadingByAi) {}

    async fn recorded(&self) -> Vec<RecordedEntry> {
        <Self as super::PurchasingHarness>::recorded(self).await
    }
}

async fn harness<H: InvoicesHarness>() -> H {
    H::new(recorder(IdsInOrder::default())).await
}

/// Runs a work of the stores in a unit that keeps it outside the change journal, as the use cases
/// of an invoice not recorded do, and gives what the work gave, or the failure of the unit.
async fn tried_outside_the_journal<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> Result<R, WriteFailure<H::Error>>
where
    H: InvoicesHarness,
{
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.keep_invoice_outside_the_journal();
            Ok(Outcome::Commit(value))
        },
    );
    unit.await
}

/// As `tried_outside_the_journal`, and panics when the unit fails, as the case cannot go on.
async fn outside_the_journal<H, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R
where
    H: InvoicesHarness,
{
    let unit = tried_outside_the_journal(harness, work).await;
    unit.unwrap_or_else(|e| panic!("the unit: {e}"))
}

async fn add<H: InvoicesHarness>(harness: &H, invoice: &Invoice, file: &InvoiceFile) {
    outside_the_journal(harness, async |stores: &mut H::Stores| {
        stores.add_invoice(invoice, file).await
    })
    .await;
}

async fn find<H: InvoicesHarness>(harness: &H, id: InvoiceId) -> Option<Invoice> {
    read(harness.unit().find_invoice(id).await, "the invoice")
}

async fn file_of<H: InvoicesHarness>(harness: &H, id: InvoiceId) -> Option<InvoiceFile> {
    read(harness.unit().find_invoice_file(id).await, "its file")
}

async fn listed<H: InvoicesHarness>(harness: &H) -> Vec<ListedInvoice> {
    let mut listed = read(harness.unit().list_invoices().await, "the invoices");
    listed.sort_by_key(|invoice| invoice.id.to_string());
    listed
}

fn invoice_id(last: u128) -> InvoiceId {
    example_id(last).into()
}

/// An example file of bytes of every value, so that one byte changed or dropped shows.
fn a_file_of_every_byte() -> InvoiceFile {
    let mut bytes = b"%PDF-1.4\n".to_vec();
    bytes.extend((0..=u8::MAX).cycle().take(4096));
    InvoiceFile::of("Facture exemple n°1.pdf", bytes)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The repository and the listing of the invoices.

/// CPT-29.1 AC1: an invoice added to read is found as it was kept, and its file byte for byte with
/// its name and its kind; the list shows it to read.
pub async fn keeps_an_invoice_added_with_its_file_byte_for_byte_and_lists_it<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let file = a_file_of_every_byte();
    // A time to the nanosecond, kept as it was.
    let added_at = an_arrival() + chrono::TimeDelta::nanoseconds(123_456_789);
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, added_at);

    add(&harness, &invoice, &file).await;

    assert_eq!(find(&harness, invoice.id()).await, Some(invoice.clone()));
    assert_eq!(invoice.added_at(), added_at);
    let kept = file_of(&harness, invoice.id()).await;
    assert_eq!(kept.as_ref().map(InvoiceFile::bytes), Some(file.bytes()));
    assert_eq!(kept, Some(file));
    let listed = listed(&harness).await;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, invoice.id());
    assert_eq!(listed[0].state, InvoiceState::ToRead { failure: None });
    assert_eq!(listed[0].line_count, 0);
    assert_eq!(listed[0].lines_to_link, 0);
    assert_eq!(listed[0].added_at, added_at);
    assert!(listed[0].labels.is_empty());
}

/// CPT-29.13: the list counts the lines of an invoice still to link as its page reads them: linked
/// to nothing yet, or to an offer or an article deleted since; never a line linked to an offer or
/// an article the station has, to an article to create, or left.
pub async fn lists_the_lines_still_to_link_those_whose_offer_or_article_is_gone_among_them<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let article = an_article().with_id(example_id(0x213).into()).build();
    let offer = an_offer()
        .with_id(example_id(0x301).into())
        .of_article(article.id())
        .from_supplier(supplier.id())
        .preferred()
        .build();
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            stores.add_article(&article).await?;
            stores.add_offer(&offer).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    unit.await
        .unwrap_or_else(|e| panic!("the supplier, the article and the offer: {e}"));
    let mascarpone = Name::parse("Mascarpone 40 %", "the name of an article")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let links = [
        InvoiceLineLink::ToLink,
        InvoiceLineLink::Offer {
            offer_id: offer.id(),
            by: LinkedBy::Label,
        },
        InvoiceLineLink::Offer {
            offer_id: example_id(0x3ff).into(),
            by: LinkedBy::Person,
        },
        InvoiceLineLink::Article {
            article_id: article.id(),
            pack: a_pack(Quantity::of(1, Unit::Litre), "brique"),
            variant: None,
        },
        InvoiceLineLink::Article {
            article_id: example_id(0x2ff).into(),
            pack: a_pack(Quantity::of(1, Unit::Litre), "brique"),
            variant: Some(VariantOfALine::Existing(example_id(0x4ff).into())),
        },
        InvoiceLineLink::ToCreate(ArticleToCreate {
            name: mascarpone,
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            variant: None,
            pack: a_pack(Quantity::of(500, Unit::Gram), "pot"),
            brand: None,
            range: None,
            label: None,
            note: None,
        }),
        InvoiceLineLink::Left {
            by: LeftBy::Discount,
        },
    ];
    let invoice = (1..)
        .zip(links)
        .fold(
            an_invoice()
                .with_id(invoice_id(0xa01))
                .from_supplier(supplier.id()),
            |built, (at, link)| {
                built.with_line(
                    an_invoice_line()
                        .with_id(example_id(0xb00 + at).into())
                        .linked(link)
                        .build(),
                )
            },
        )
        .build();

    add(&harness, &invoice, &an_invoice_file()).await;

    let listed = listed(&harness).await;
    assert_eq!(listed[0].line_count, 7);
    assert_eq!(listed[0].lines_to_link, 3);
}

/// CPT-29.1 AC3: an invoice is listed with the name of its supplier, its number, its date, its
/// count of lines and its amount excluding VAT; and, for the list of CPT-29.13, the name and the
/// kind of its file, its amount including VAT and the labels of its lines in their order.
pub async fn lists_an_invoice_with_the_name_of_its_supplier_its_lines_and_its_amount<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the supplier: {e}"));
    let second_line = an_invoice_line()
        .with_id(example_id(0xb02).into())
        .labelled("PARTICIPATION LIVRAISON");
    let invoice = an_invoice()
        .with_id(invoice_id(0xa01))
        .from_supplier(supplier.id())
        .numbered("EX-2041")
        .dated("2026-11-28")
        .totalling(
            Amount::of_cents(12_610),
            Amount::of_cents(694),
            Amount::of_cents(13_304),
        )
        .with_line(an_invoice_line().build())
        .with_line(second_line.build())
        .build();

    add(&harness, &invoice, &an_invoice_file()).await;

    let listed = listed(&harness).await;
    assert_eq!(listed.len(), 1);
    let listed = &listed[0];
    let supplier_named = listed
        .supplier
        .as_ref()
        .map(|(id, name)| (*id, name.value()));
    assert_eq!(supplier_named, Some((supplier.id(), "Grossiste exemple")));
    assert_eq!(listed.supplier_name(), Some("Grossiste exemple"));
    assert_eq!(listed.number.as_deref(), Some("EX-2041"));
    assert_eq!(listed.date, invoice.date().copied());
    assert_eq!(listed.line_count, 2);
    assert_eq!(listed.amount_excluding_vat, Some(Amount::of_cents(12_610)));
    assert_eq!(listed.amount_including_vat, Some(Amount::of_cents(13_304)));
    assert_eq!(listed.state, InvoiceState::ToReview);
    assert_eq!(listed.file_name, "facture-exemple.pdf");
    assert_eq!(listed.file_kind, InvoiceFileKind::Pdf);
    assert_eq!(
        listed.labels,
        ["BEURRE EXEMPLE PLQ 1KG", "PARTICIPATION LIVRAISON"]
    );
}

/// CPT-29.1 AC2: an invoice replaced keeps what was read of it, its lines and its readings by AI
/// with their cost, its file unchanged.
pub async fn replaces_an_invoice_with_its_lines_and_its_readings_by_ai_its_file_unchanged<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let file = a_file_of_every_byte();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    add(&harness, &invoice, &file).await;
    let failed = ReadingByAi {
        id: example_id(0x501),
        cost: 18_250,
    };
    let answered = ReadingByAi {
        id: example_id(0x502),
        cost: 21_400,
    };
    harness.keep_reading_by_ai(&failed).await;
    harness.keep_reading_by_ai(&answered).await;
    let without_a_rate = an_invoice_line()
        .with_id(example_id(0xb02).into())
        .labelled("PARTICIPATION LIVRAISON")
        .at_the_rate(None);
    let read = an_invoice()
        .with_id(invoice.id())
        .of_the_file(file.name())
        .with_reading(failed)
        .with_reading(answered)
        .with_line(an_invoice_line().at(Some(Amount::of_cents(950))).build())
        .with_line(without_a_rate.build())
        .build();

    let replaced = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.replace_invoice(&read).await
    })
    .await;

    assert!(replaced, "it says it replaced the invoice");
    let found = find(&harness, invoice.id()).await;
    assert_eq!(found, Some(read.clone()));
    assert_eq!(found.map(|found| found.cost()), Some(39_650));
    assert_eq!(read.lines()[0].vat_rate(), Some(&Ratio::of(55, 10)));
    assert_eq!(file_of(&harness, invoice.id()).await, Some(file));
}

/// CPT-29.1 AC4: an invoice removed is gone with its file, and a second removal says it removed
/// none.
pub async fn removes_an_invoice_with_its_file_and_says_it_removed_none_the_second_time<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let file = a_file_of_every_byte();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    let other = Invoice::to_read(invoice_id(0xa02), &an_invoice_file(), an_arrival());
    add(&harness, &invoice, &file).await;
    add(&harness, &other, &an_invoice_file()).await;
    let id = invoice.id();

    let first = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.remove_invoice(id).await
    })
    .await;
    let second = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.remove_invoice(id).await
    })
    .await;

    assert_eq!((first, second), (true, false));
    assert_eq!(find(&harness, invoice.id()).await, None);
    assert_eq!(file_of(&harness, invoice.id()).await, None);
    assert_eq!(find(&harness, other.id()).await, Some(other.clone()));
    let ids: Vec<InvoiceId> = listed(&harness).await.iter().map(|i| i.id).collect();
    assert_eq!(ids, [other.id()]);
}

/// No invoice and no file is found for an identifier no invoice has, and a replacement of one says
/// it replaced none and keeps nothing.
pub async fn finds_no_invoice_for_an_identifier_no_invoice_has_and_replaces_none<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let unknown = an_invoice().with_id(invoice_id(0xa09)).build();

    let replaced = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        let read = stores.find_invoice_for_change(unknown.id()).await?;
        let replaced = stores.replace_invoice(&unknown).await?;
        Ok((read, replaced))
    })
    .await;

    assert_eq!(replaced, (None, false));
    assert_eq!(find(&harness, unknown.id()).await, None);
    assert_eq!(file_of(&harness, unknown.id()).await, None);
    assert!(listed(&harness).await.is_empty(), "no invoice is listed");
}

/// CPT-29.1 AC1: an invoice is kept outside the change journal: no entry is recorded.
pub async fn keeps_an_invoice_outside_the_change_journal<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let file = an_invoice_file();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    let reading = ReadingByAi {
        id: example_id(0x501),
        cost: 0,
    };
    harness.keep_reading_by_ai(&reading).await;

    add(&harness, &invoice, &file).await;
    outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.replace_invoice(&invoice.with_reading(reading)).await
    })
    .await;

    assert!(
        harness.recorded().await.is_empty(),
        "no entry is recorded: {:?}",
        harness.recorded().await
    );
    assert!(find(&harness, invoice.id()).await.is_some());
}

/// The unit of an invoice added under an identifier an invoice has fails, and the first is kept
/// with its file.
pub async fn fails_the_unit_of_an_invoice_added_under_an_identifier_an_invoice_has_and_keeps_the_first<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let file = a_file_of_every_byte();
    let first = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    add(&harness, &first, &file).await;
    let second = an_invoice().with_id(first.id()).build();

    let unit = tried_outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.add_invoice(&second, &an_invoice_file()).await
    })
    .await;

    assert!(
        matches!(unit, Err(WriteFailure::Failed(_))),
        "the unit fails: {unit:?}"
    );
    assert_eq!(find(&harness, first.id()).await, Some(first.clone()));
    assert_eq!(file_of(&harness, first.id()).await, Some(file));
}

/// A unit that fails after an invoice was added keeps neither the invoice nor its file.
pub async fn keeps_neither_the_invoice_nor_its_file_when_the_unit_fails_after_them<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let file = an_invoice_file();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    let failure = harness.a_failure();

    let unit = tried_outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.add_invoice(&invoice, &file).await?;
        Err::<(), _>(failure)
    })
    .await;

    assert!(
        matches!(unit, Err(WriteFailure::Failed(_))),
        "the unit fails: {unit:?}"
    );
    assert_eq!(find(&harness, invoice.id()).await, None);
    assert_eq!(file_of(&harness, invoice.id()).await, None);
}

// The matching of the lines (CPT-29.3).

fn a_variant_name(name: &str) -> Name {
    Name::parse(name, "the name of a variant")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn a_pack(size: Quantity, name: &str) -> Pack {
    Pack::define(PackDescription {
        size,
        name: Some(name.to_string()),
    })
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// CPT-29.3: an invoice replaced keeps what each of its lines is linked to: an offer and how, an
/// article to gain an offer in a pack, an article to create with its first offer, left and why,
/// or nothing.
pub async fn replaces_an_invoice_with_what_each_of_its_lines_is_linked_to<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let article = an_article().with_id(example_id(0x213).into()).build();
    let offer = an_offer()
        .with_id(example_id(0x301).into())
        .of_article(article.id())
        .from_supplier(supplier.id())
        .preferred()
        .build();
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            stores.add_article(&article).await?;
            stores.add_offer(&offer).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    unit.await
        .unwrap_or_else(|e| panic!("the supplier, the article and the offer: {e}"));
    let file = an_invoice_file();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    add(&harness, &invoice, &file).await;
    let mascarpone = Name::parse("Mascarpone 40 %", "the name of an article")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let links = [
        InvoiceLineLink::Offer {
            offer_id: offer.id(),
            by: LinkedBy::Label,
        },
        InvoiceLineLink::Article {
            article_id: article.id(),
            pack: a_pack(Quantity::of(1, Unit::Litre), "brique"),
            variant: None,
        },
        // CPT-20 of the acceptance of 0.3.0-rc.2: the variant of a line linked to an article, one
        // it has, a new one or its first variants, and the variant and the details of the offer of
        // an article to create, are kept.
        InvoiceLineLink::Article {
            article_id: article.id(),
            pack: a_pack(Quantity::of(2, Unit::Litre), "brique"),
            variant: Some(VariantOfALine::Existing(example_id(0x4ff).into())),
        },
        InvoiceLineLink::Article {
            article_id: article.id(),
            pack: a_pack(Quantity::of(3, Unit::Litre), "brique"),
            variant: Some(VariantOfALine::New(a_variant_name("T65"))),
        },
        InvoiceLineLink::Article {
            article_id: article.id(),
            pack: a_pack(Quantity::of(4, Unit::Litre), "brique"),
            variant: Some(VariantOfALine::FirstVariants {
                of_its_offers: a_variant_name("64 %"),
                of_the_line: a_variant_name("70 %"),
            }),
        },
        InvoiceLineLink::ToCreate(ArticleToCreate {
            name: mascarpone.clone(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            variant: None,
            pack: a_pack(Quantity::of(500, Unit::Gram), "pot"),
            brand: None,
            range: None,
            label: None,
            note: Some("R\u{E9}f. EX-500".to_string()),
        }),
        InvoiceLineLink::ToCreate(ArticleToCreate {
            name: mascarpone,
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            variant: Some(a_variant_name("18 x 8 cm")),
            pack: a_pack(Quantity::of(250, Unit::Gram), "pot"),
            brand: Some("Marque exemple".to_string()),
            range: Some("Gamme exemple".to_string()),
            label: Some("bio".to_string()),
            note: None,
        }),
        InvoiceLineLink::Left {
            by: LeftBy::Discount,
        },
        InvoiceLineLink::ToLink,
    ];
    let read = (1..)
        .zip(links.iter().cloned())
        .fold(an_invoice().with_id(invoice.id()), |built, (at, link)| {
            built.with_line(
                an_invoice_line()
                    .with_id(example_id(0xb00 + at).into())
                    .linked(link)
                    .build(),
            )
        })
        .build();

    outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.replace_invoice(&read).await
    })
    .await;

    let found = find(&harness, invoice.id()).await.expect("the invoice");
    let kept: Vec<InvoiceLineLink> = found.lines().iter().map(|l| l.link().clone()).collect();
    assert_eq!(kept, links);
}

/// CPT-29.3: inside a unit, the supplier and the article of a name are found whatever the case of
/// its letters, none for a name none has; a supplier without an invoice recorded has no label
/// confirmed.
pub async fn finds_a_supplier_and_an_article_by_their_names_whatever_the_case<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let article = an_article().with_id(example_id(0xf2).into()).build();
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            stores.add_article(&article).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    unit.await
        .unwrap_or_else(|e| panic!("the supplier and the article: {e}"));
    let named = |text: &str| {
        Name::parse(text, "a name").unwrap_or_else(|refusal| panic!("{}", refusal.message))
    };
    let (supplier_name, article_name) = (
        named(&supplier.name().value().to_uppercase()),
        named(&article.name().value().to_lowercase()),
    );
    let unknown = named("Fournisseur inconnu");

    let found = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.supplier_by_name(&supplier_name).await?,
            stores.article_by_name(&article_name).await?,
            stores.supplier_by_name(&unknown).await?,
            stores.article_by_name(&unknown).await?,
            stores.labels_confirmed_for(supplier.id()).await?,
        ))
    })
    .await;

    assert_eq!(found.0, Some(supplier.clone()));
    assert_eq!(found.1, Some(article.clone()));
    assert_eq!((found.2, found.3), (None, None));
    assert!(found.4.is_empty(), "no label is confirmed: {:?}", found.4);
}

/// CPT-29.4: the recorded invoice of a supplier is found by its number, character for character;
/// none of another number, of another supplier, or not recorded.
pub async fn finds_the_recorded_invoice_of_a_supplier_by_its_number<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let other = a_supplier()
        .with_id(example_id(0xf2).into())
        .named("Grossiste exemple")
        .build();
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            stores.add_supplier(&other).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the suppliers: {e}"));
    let file = an_invoice_file();
    let recorded = an_invoice()
        .with_id(invoice_id(0xa01))
        .from_supplier(supplier.id())
        .numbered("EX-9001")
        .dated("2026-11-28")
        .recorded_by(WriteId::new(example_id(0xe01)))
        .build();
    let to_review = an_invoice()
        .with_id(invoice_id(0xa02))
        .from_supplier(supplier.id())
        .numbered("EX-9002")
        .build();
    add(&harness, &recorded, &file).await;
    add(&harness, &to_review, &file).await;

    let found = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores
                .find_recorded_invoice(supplier.id(), "EX-9001")
                .await?,
            stores
                .find_recorded_invoice(supplier.id(), "ex-9001")
                .await?,
            stores.find_recorded_invoice(other.id(), "EX-9001").await?,
            stores
                .find_recorded_invoice(supplier.id(), "EX-9002")
                .await?,
        ))
    })
    .await;

    assert_eq!(found.0, Some(recorded));
    assert_eq!((found.1, found.2, found.3), (None, None, None));
}

/// CPT-29.4: a label confirmed is kept, found by its identifier and listed for its supplier; kept
/// again under its identifier, it takes the place of the first; removed, it is gone, and removing
/// it again removes none.
pub async fn keeps_a_label_confirmed_in_the_place_of_its_identifier_and_removes_it<
    H: InvoicesHarness,
>() {
    let harness = harness::<H>().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let article = an_article().with_id(example_id(0x213).into()).build();
    let offer = an_offer()
        .with_id(example_id(0x301).into())
        .of_article(article.id())
        .from_supplier(supplier.id())
        .preferred()
        .build();
    let label = LabelConfirmed {
        id: example_id(0xc01).into(),
        supplier_id: supplier.id(),
        label: "MASCARPONE 500G".to_string(),
        link: LabelLink::Offer(offer.id()),
    };
    let left = LabelConfirmed {
        link: LabelLink::Left,
        ..label.clone()
    };
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            stores.add_article(&article).await?;
            stores.add_offer(&offer).await?;
            stores.keep_label_confirmed(&label).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the label: {e}"));

    // A label confirmed is journaled with the recording that writes it.
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let first = stores.find_label_confirmed_for_change(label.id).await?;
            stores.keep_label_confirmed(&left).await?;
            let listed = stores.labels_confirmed_for(supplier.id()).await?;
            let removed = stores.remove_label_confirmed(label.id).await?;
            let again = stores.remove_label_confirmed(label.id).await?;
            let gone = stores.find_label_confirmed_for_change(label.id).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit((first, listed, removed, again, gone)))
        },
    );
    let kept = unit
        .await
        .unwrap_or_else(|e| panic!("the label kept again: {e}"));

    assert_eq!(kept.0, Some(label.clone()));
    assert_eq!(kept.1, [left]);
    assert_eq!((kept.2, kept.3), (true, false));
    assert_eq!(kept.4, None);
}

// The real spending (CPT-29.5).

/// CPT-29.5 AC1: the invoices recorded dated from one day to the other, both included, are read
/// with their lines, whatever their supplier; neither one recorded the day before or the day
/// after, nor one to review dated between them.
pub async fn reads_the_invoices_recorded_between_two_days_with_their_lines<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let other = a_supplier()
        .with_id(example_id(0xf2).into())
        .named("Grossiste exemple")
        .build();
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            stores.add_supplier(&other).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the suppliers: {e}"));
    let recorded = |last: u128, supplier_id, date: &str, lines: usize| {
        let built = an_invoice()
            .with_id(invoice_id(last))
            .from_supplier(supplier_id)
            .numbered(&format!("EX-{last:x}"))
            .dated(date)
            .recorded_by(WriteId::new(example_id(0xe00 + last)));
        (0..lines)
            .fold(built, |built, at| {
                built.with_line(
                    an_invoice_line()
                        .with_id(example_id((last << 4) + at as u128).into())
                        .linked(InvoiceLineLink::Left { by: LeftBy::Person })
                        .build(),
                )
            })
            .build()
    };
    let before = recorded(0xa01, supplier.id(), "2026-10-31", 1);
    let first_day = recorded(0xa02, supplier.id(), "2026-11-01", 2);
    let between = recorded(0xa03, other.id(), "2026-11-17", 3);
    let last_day = recorded(0xa04, other.id(), "2026-11-30", 1);
    let after = recorded(0xa05, supplier.id(), "2026-12-01", 1);
    let to_review = an_invoice()
        .with_id(invoice_id(0xa06))
        .from_supplier(supplier.id())
        .numbered("EX-a06")
        .dated("2026-11-20")
        .build();
    let file = an_invoice_file();
    for invoice in [&before, &first_day, &between, &last_day, &after, &to_review] {
        add(&harness, invoice, &file).await;
    }

    let mut found = read(
        harness
            .unit()
            .recorded_invoices_between(&day("2026-11-01"), &day("2026-11-30"))
            .await,
        "the invoices recorded between two days",
    );

    found.sort_by_key(|invoice| invoice.id().to_string());
    assert_eq!(found, [first_day, between, last_day]);
    assert_eq!(found[1].lines().len(), 3, "each with its lines");
}

/// After the review of PR #182: a line read without a label keeps an empty one, which the store
/// keeps and gives back as it was, a line the person links or leaves.
pub async fn keeps_a_line_without_a_label<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let file = an_invoice_file();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    add(&harness, &invoice, &file).await;
    let read = an_invoice()
        .with_id(invoice.id())
        .with_line(
            an_invoice_line()
                .with_id(example_id(0xb01).into())
                .labelled("")
                .build(),
        )
        .build();

    let replaced = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.replace_invoice(&read).await
    })
    .await;

    assert!(replaced, "it says it replaced the invoice");
    let found = find(&harness, invoice.id()).await.expect("the invoice");
    assert_eq!(found.lines()[0].label(), "");
    assert_eq!(found, read);
}

/// After the review of PR #182: a rate of VAT just under a hundred percent, which the domain
/// accepts, is kept and given back exactly, however close to a hundred.
pub async fn keeps_a_rate_of_vat_just_under_a_hundred_exactly<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let file = an_invoice_file();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    add(&harness, &invoice, &file).await;
    // 99,999999999999999999 %: a float of 64 bits reads it as 100.
    let just_under = Ratio::of(
        99_999_999_999_999_999_999_u128,
        1_000_000_000_000_000_000_u128,
    );
    let read = an_invoice()
        .with_id(invoice.id())
        .with_line(
            an_invoice_line()
                .with_id(example_id(0xb01).into())
                .at_the_rate(Some(just_under.clone()))
                .build(),
        )
        .build();

    let replaced = outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.replace_invoice(&read).await
    })
    .await;

    assert!(replaced, "it says it replaced the invoice");
    let found = find(&harness, invoice.id()).await.expect("the invoice");
    assert_eq!(found.lines()[0].vat_rate(), Some(&just_under));
    assert_eq!(found, read);
}

/// CPT-2 of the acceptance of 0.3.0-rc.1: each line keeps what its reading proposed to create of
/// it, every value, a charge its kind alone, and none for a line without a proposal.
pub async fn keeps_what_the_reading_proposed_of_each_line<H: InvoicesHarness>() {
    let harness = harness::<H>().await;
    let file = an_invoice_file();
    let invoice = Invoice::to_read(invoice_id(0xa01), &file, an_arrival());
    add(&harness, &invoice, &file).await;
    let boxes = InvoiceLineProposal {
        kind: ProposedKind::Article,
        name: Some(
            Name::parse("Bo\u{EE}te exemple 20x20x8 cm", "the name of an article")
                .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
        ),
        // CPT-20 of the acceptance of 0.3.0-rc.2: the variant, the details of the offer, the
        // variant of the offers of an article without variants and the article it resembles.
        variant: Some(a_variant_name("20 x 20 x 8 cm")),
        brand: Some("Marque exemple".to_string()),
        range: Some("Gamme exemple".to_string()),
        label: Some("bio".to_string()),
        details: Some("blanche".to_string()),
        variant_of_its_offers: Some(a_variant_name("18 x 18 x 8 cm")),
        resembles: Some(
            Name::parse("Bo\u{EE}te carr\u{E9}e exemple", "the name of an article")
                .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
        ),
        article_type: Some(ArticleType::Packaging),
        unit: Some(Unit::Piece),
        pack_size: Some(Quantity::of(Ratio::of(101, 2), Unit::Piece)),
        pack_name: Some("paquet".to_string()),
        reference: Some("REF-EX-1".to_string()),
    };
    let charge = InvoiceLineProposal {
        kind: ProposedKind::Charge,
        name: None,
        variant: None,
        brand: None,
        range: None,
        label: None,
        details: None,
        variant_of_its_offers: None,
        resembles: None,
        article_type: None,
        unit: None,
        pack_size: None,
        pack_name: None,
        reference: None,
    };
    let read = [Some(boxes), Some(charge), None]
        .into_iter()
        .zip(1..)
        .fold(
            an_invoice().with_id(invoice.id()),
            |built, (proposal, at)| {
                let line = an_invoice_line().with_id(example_id(0xb00 + at).into());
                built.with_line(match proposal {
                    Some(proposal) => line.with_proposal(proposal).build(),
                    None => line.build(),
                })
            },
        )
        .build();

    outside_the_journal(&harness, async |stores: &mut H::Stores| {
        stores.replace_invoice(&read).await
    })
    .await;

    let found = find(&harness, invoice.id()).await.expect("the invoice");
    assert_eq!(found, read);
}

/// The tests of the contract of the invoices for a harness, in one of the two forms of
/// `__purchasing_contract_tests`.
#[macro_export]
macro_rules! invoices_contract {
    ($($form:tt)*) => {
        $crate::__purchasing_contract_tests!(invoices; [$($form)*];
            keeps_an_invoice_added_with_its_file_byte_for_byte_and_lists_it,
            lists_an_invoice_with_the_name_of_its_supplier_its_lines_and_its_amount,
            lists_the_lines_still_to_link_those_whose_offer_or_article_is_gone_among_them,
            replaces_an_invoice_with_its_lines_and_its_readings_by_ai_its_file_unchanged,
            removes_an_invoice_with_its_file_and_says_it_removed_none_the_second_time,
            finds_no_invoice_for_an_identifier_no_invoice_has_and_replaces_none,
            keeps_an_invoice_outside_the_change_journal,
            fails_the_unit_of_an_invoice_added_under_an_identifier_an_invoice_has_and_keeps_the_first,
            keeps_neither_the_invoice_nor_its_file_when_the_unit_fails_after_them,
            replaces_an_invoice_with_what_each_of_its_lines_is_linked_to,
            finds_a_supplier_and_an_article_by_their_names_whatever_the_case,
            finds_the_recorded_invoice_of_a_supplier_by_its_number,
            keeps_a_label_confirmed_in_the_place_of_its_identifier_and_removes_it,
            reads_the_invoices_recorded_between_two_days_with_their_lines,
            keeps_a_line_without_a_label,
            keeps_a_rate_of_vat_just_under_a_hundred_exactly,
            keeps_what_the_reading_proposed_of_each_line,
        );
    };
}
