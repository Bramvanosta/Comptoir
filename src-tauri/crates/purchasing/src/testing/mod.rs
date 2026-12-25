//! For tests only (feature `test-support`): the builders of an article, a supplier, an offer, a
//! purchase price and an invoice, valid by default and changed by one call, the stores of the
//! articles, the suppliers, the offers, the purchase prices and the invoices in memory, whether the
//! venue is subject to VAT, a reading of the file of an invoice that answers as it is told, and
//! what uses an article: its offers,
//! then what a test tells; the contract suites of the articles and the suppliers that every adapter
//! of their ports passes (`contract`). The time at the station a test fixes is the kernel's
//! (`comptoir_kernel::testing::FixedStationTime`), which this feature turns on.

pub mod contract;
mod in_memory;
mod invoice_reading;

pub use invoice_reading::ScriptedInvoiceReading;

pub use in_memory::{
    ComponentOfRecipe, InMemoryArticleDoseReading, InMemoryArticleMergeReading,
    InMemoryArticleSales, InMemoryArticleUses, InMemoryArticleUsesReading, InMemoryDoseFollowers,
    InMemoryOfferMoveReading, InMemoryPurchasing, InMemoryVenueVat, a_component,
};

use comptoir_journal::WriteId;
use comptoir_kernel::{Amount, CalendarDay, Quantity, Ratio, Unit};
use uuid::Uuid;

use crate::{
    Allergens, Article, ArticleDescription, ArticleId, ArticleType, Invoice, InvoiceDescription,
    InvoiceFile, InvoiceFileKind, InvoiceId, InvoiceLineDescription, InvoiceLineId,
    InvoiceLineLink, InvoiceState, LabelName, Offer, OfferDescription, OfferDetails, OfferId,
    OfferVariant, PurchasePrice, PurchasePriceDescription, PurchasePriceId, ReadingByAi,
    SourcedValues, Supplier, SupplierDescription, SupplierId, Variant, VariantDescription,
    VariantId,
};

/// An example article, valid as it is: an ingredient dosed in grams, without any weight.
/// `an_article().named("Oeuf exemple").dosed_in(Unit::Piece).build()`.
pub fn an_article() -> ArticleBuilder {
    ArticleBuilder(
        ArticleDescription {
            id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c1).into(),
            name: "Farine exemple T55".to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            piece_weight: None,
            litre_weight: None,
            icon: None,
        },
        Allergens::NotTyped,
        None,
        None,
    )
}

pub struct ArticleBuilder(
    ArticleDescription,
    Allergens,
    Option<SourcedValues>,
    Option<String>,
);

impl ArticleBuilder {
    pub fn with_id(mut self, id: ArticleId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn of_type(mut self, article_type: ArticleType) -> Self {
        self.0.article_type = article_type;
        self
    }

    pub fn dosed_in(mut self, unit: Unit) -> Self {
        self.0.unit = unit;
        self
    }

    pub fn with_piece_weight(mut self, weight: Quantity) -> Self {
        self.0.piece_weight = Some(weight);
        self
    }

    pub fn with_litre_weight(mut self, weight: Quantity) -> Self {
        self.0.litre_weight = Some(weight);
        self
    }

    pub fn with_icon(mut self, key: &str) -> Self {
        self.0.icon = Some(key.to_string());
        self
    }

    /// Its allergens, typed or not: `Allergens::typed(...)`.
    pub fn with_allergens(mut self, allergens: Allergens) -> Self {
        self.1 = allergens;
        self
    }

    /// Its values per 100 g, with their source, their day and their offer.
    pub fn with_values(mut self, values: SourcedValues) -> Self {
        self.2 = Some(values);
        self
    }

    /// Its name on the label as typed: `with_label_name("farine de *blé*")`.
    pub fn with_label_name(mut self, typed: &str) -> Self {
        self.3 = Some(typed.to_string());
        self
    }

    /// The article, or a panic: a builder builds no article the domain refuses.
    pub fn build(self) -> Article {
        let label_name = self.3.map(|typed| {
            LabelName::parse(&typed).unwrap_or_else(|refusal| panic!("{}", refusal.message))
        });
        Article::define(self.0)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
            .with_allergens(self.1)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
            .with_values(self.2)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
            .with_label_name(label_name.flatten())
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// An example supplier, valid as it is: a name and no note.
/// `a_supplier().named("Moulin exemple").noted("Livre le mardi.").build()`.
pub fn a_supplier() -> SupplierBuilder {
    SupplierBuilder(SupplierDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00f1).into(),
        name: "Grossiste exemple".to_string(),
        note: None,
    })
}

pub struct SupplierBuilder(SupplierDescription);

impl SupplierBuilder {
    pub fn with_id(mut self, id: SupplierId) -> Self {
        self.0.id = id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn noted(mut self, note: &str) -> Self {
        self.0.note = Some(note.to_string());
        self
    }

    /// The supplier, or a panic: a builder builds no supplier the domain refuses.
    pub fn build(self) -> Supplier {
        Supplier::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// An example offer, valid as it is: the example article from the example supplier, in a pack of
/// 1 kg without a name, not the preferred one.
/// `an_offer().packed_by(Quantity::of(500, Unit::Gram)).in_a_pack_named("sachet").preferred().build()`.
pub fn an_offer() -> OfferBuilder {
    OfferBuilder(OfferDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b1).into(),
        article_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c1).into(),
        supplier_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00f1).into(),
        pack_size: Quantity::of(1, Unit::Kilogram),
        pack_name: None,
        is_preferred: false,
        details: OfferDetails::default(),
        variant: None,
    })
}

pub struct OfferBuilder(OfferDescription);

impl OfferBuilder {
    pub fn with_id(mut self, id: OfferId) -> Self {
        self.0.id = id;
        self
    }

    pub fn of_article(mut self, article_id: ArticleId) -> Self {
        self.0.article_id = article_id;
        self
    }

    pub fn from_supplier(mut self, supplier_id: SupplierId) -> Self {
        self.0.supplier_id = supplier_id;
        self
    }

    pub fn packed_by(mut self, pack_size: Quantity) -> Self {
        self.0.pack_size = pack_size;
        self
    }

    pub fn in_a_pack_named(mut self, pack_name: &str) -> Self {
        self.0.pack_name = Some(pack_name.to_string());
        self
    }

    /// With these details: `detailed(OfferDetails { brand: Some("Marque exemple".into()), ..Default::default() })`.
    pub fn detailed(mut self, details: OfferDetails) -> Self {
        self.0.details = details;
        self
    }

    pub fn preferred(mut self) -> Self {
        self.0.is_preferred = true;
        self
    }

    /// An offer of the variant, its preferred offer or not.
    pub fn of_variant(mut self, id: VariantId, is_preferred: bool) -> Self {
        self.0.variant = Some(OfferVariant { id, is_preferred });
        self
    }

    /// The offer, or a panic: a builder builds no offer the domain refuses.
    pub fn build(self) -> Offer {
        Offer::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// An example variant, valid as it is: "70 %" of the example article, weighing as its article.
/// `a_variant().with_id(id).named("64 %").build()`.
pub fn a_variant() -> VariantBuilder {
    VariantBuilder(VariantDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e1).into(),
        article_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c1).into(),
        name: "70 %".to_string(),
        piece_weight: None,
        litre_weight: None,
    })
}

pub struct VariantBuilder(VariantDescription);

impl VariantBuilder {
    pub fn with_id(mut self, id: VariantId) -> Self {
        self.0.id = id;
        self
    }

    pub fn of_article(mut self, article_id: ArticleId) -> Self {
        self.0.article_id = article_id;
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn weighing_a_litre(mut self, weight: Quantity) -> Self {
        self.0.litre_weight = Some(weight);
        self
    }

    pub fn weighing_a_piece(mut self, weight: Quantity) -> Self {
        self.0.piece_weight = Some(weight);
        self
    }

    /// The variant, or a panic: a builder builds no variant the domain refuses.
    pub fn build(self) -> Variant {
        Variant::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// The calendar day an example writes, such as `day("2025-11-12")`.
pub fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// An example purchase price, valid as it is: 89,00 € for the pack of the example offer, dated
/// 12 November 2025. `a_purchase_price().dated("2025-10-02").of(Amount::of_cents(8450)).build()`.
pub fn a_purchase_price() -> PurchasePriceBuilder {
    PurchasePriceBuilder(PurchasePriceDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00d1).into(),
        offer_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b1).into(),
        date: day("2025-11-12"),
        amount: Amount::of_cents(8900),
        invoice_id: None,
    })
}

pub struct PurchasePriceBuilder(PurchasePriceDescription);

impl PurchasePriceBuilder {
    pub fn with_id(mut self, id: PurchasePriceId) -> Self {
        self.0.id = id;
        self
    }

    pub fn of_offer(mut self, offer_id: OfferId) -> Self {
        self.0.offer_id = offer_id;
        self
    }

    /// The date, written as it travels: `2025-10-02`.
    pub fn dated(mut self, date: &str) -> Self {
        self.0.date = day(date);
        self
    }

    pub fn of(mut self, amount: Amount) -> Self {
        self.0.amount = amount;
        self
    }

    /// Written or corrected by the recording of the invoice, its source.
    pub fn from_invoice(mut self, invoice_id: InvoiceId) -> Self {
        self.0.invoice_id = Some(invoice_id);
        self
    }

    /// The purchase price, or a panic: a builder builds no price the domain refuses.
    pub fn build(self) -> PurchasePrice {
        PurchasePrice::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}

/// An example file of an invoice, valid as it is: a few bytes that start as a PDF does, named
/// `facture-exemple.pdf`.
pub fn an_invoice_file() -> InvoiceFile {
    InvoiceFile::of(
        "facture-exemple.pdf",
        b"%PDF-1.4\n% Facture exemple\n".to_vec(),
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// An example line of an invoice, valid as it is: 10 plaques of an example butter at 9,60 €, 96,00
/// €, at 5,5 %, no article proposed. `an_invoice_line().at(Some(Amount::of_cents(950))).build()`.
pub fn an_invoice_line() -> InvoiceLineBuilder {
    InvoiceLineBuilder(InvoiceLineDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0b01).into(),
        label: "BEURRE EXEMPLE PLQ 1KG".to_string(),
        quantity: Some(Ratio::from(10)),
        pack_name: Some("plaque".to_string()),
        unit_price: Some(Amount::of_cents(960)),
        amount: Some(Amount::of_cents(9600)),
        vat_rate: Some(Ratio::of(55, 10)),
        article_proposed: None,
        proposal: None,
        link: InvoiceLineLink::ToLink,
    })
}

pub struct InvoiceLineBuilder(InvoiceLineDescription);

impl InvoiceLineBuilder {
    pub fn with_id(mut self, id: InvoiceLineId) -> Self {
        self.0.id = id;
        self
    }

    pub fn labelled(mut self, label: &str) -> Self {
        self.0.label = label.to_string();
        self
    }

    /// At this unit price, or none.
    pub fn at(mut self, unit_price: Option<Amount>) -> Self {
        self.0.unit_price = unit_price;
        self
    }

    /// Of this count of packs, or none.
    pub fn of_packs(mut self, quantity: Option<Ratio>) -> Self {
        self.0.quantity = quantity;
        self
    }

    /// Of this amount as printed, or none.
    pub fn amounting_to(mut self, amount: Option<Amount>) -> Self {
        self.0.amount = amount;
        self
    }

    /// At this VAT rate in percent, or none.
    pub fn at_the_rate(mut self, rate: Option<Ratio>) -> Self {
        self.0.vat_rate = rate;
        self
    }

    /// In this pack as printed, or none.
    pub fn in_the_pack(mut self, pack_name: Option<&str>) -> Self {
        self.0.pack_name = pack_name.map(str::to_string);
        self
    }

    /// Proposing the article of this name.
    pub fn proposing(mut self, article: &str) -> Self {
        self.0.article_proposed = Some(article.to_string());
        self
    }

    /// With what its reading proposed to create of it.
    pub fn with_proposal(mut self, proposal: crate::InvoiceLineProposal) -> Self {
        self.0.proposal = Some(proposal);
        self
    }

    /// Linked so.
    pub fn linked(mut self, link: InvoiceLineLink) -> Self {
        self.0.link = link;
        self
    }

    /// The description of the line, which an invoice built defines.
    pub fn build(self) -> InvoiceLineDescription {
        self.0
    }
}

/// When the file of an example invoice came: 28 November 2026 at 8:47 UTC, 9:47 at the example
/// venue.
pub fn an_arrival() -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp(1_795_855_620, 0).unwrap_or_else(|| panic!("an example time"))
}

/// An example invoice, valid as it is: `facture-exemple.pdf` to review, come on 28 November 2026
/// (`an_arrival`), numbered `EX-0001` and dated that day, without a supplier, a total or a line.
/// `an_invoice().with_line(an_invoice_line().build()).recorded_by(write).build()`.
pub fn an_invoice() -> InvoiceBuilder {
    InvoiceBuilder(InvoiceDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0a01).into(),
        file_name: "facture-exemple.pdf".to_string(),
        file_kind: InvoiceFileKind::Pdf,
        added_at: an_arrival(),
        state: InvoiceState::ToReview,
        readings: Vec::new(),
        supplier_id: None,
        supplier_written: None,
        supplier_proposed: None,
        number: Some("EX-0001".to_string()),
        date: Some(day("2026-11-28")),
        amount_excluding_vat: None,
        vat: None,
        amount_including_vat: None,
        lines: Vec::new(),
    })
}

pub struct InvoiceBuilder(InvoiceDescription);

impl InvoiceBuilder {
    pub fn with_id(mut self, id: InvoiceId) -> Self {
        self.0.id = id;
        self
    }

    /// Come at this time.
    pub fn added_at(mut self, at: chrono::DateTime<chrono::Utc>) -> Self {
        self.0.added_at = at;
        self
    }

    /// Its file under this name.
    pub fn of_the_file(mut self, name: &str) -> Self {
        self.0.file_name = name.to_string();
        self
    }

    pub fn from_supplier(mut self, supplier_id: SupplierId) -> Self {
        self.0.supplier_id = Some(supplier_id);
        self
    }

    pub fn numbered(mut self, number: &str) -> Self {
        self.0.number = Some(number.to_string());
        self
    }

    /// The date, written as it travels: `2026-11-28`.
    pub fn dated(mut self, date: &str) -> Self {
        self.0.date = Some(day(date));
        self
    }

    /// Its three totals: excluding VAT, the VAT and including VAT.
    pub fn totalling(mut self, excluding_vat: Amount, vat: Amount, including_vat: Amount) -> Self {
        self.0.amount_excluding_vat = Some(excluding_vat);
        self.0.vat = Some(vat);
        self.0.amount_including_vat = Some(including_vat);
        self
    }

    /// With the line after those it has.
    pub fn with_line(mut self, line: InvoiceLineDescription) -> Self {
        self.0.lines.push(line);
        self
    }

    /// With the reading by AI after those it took.
    pub fn with_reading(mut self, reading: ReadingByAi) -> Self {
        self.0.readings.push(reading);
        self
    }

    /// In this state.
    pub fn in_the_state(mut self, state: InvoiceState) -> Self {
        self.0.state = state;
        self
    }

    /// Recorded by the write, at 10:00 at the venue on the day it is dated, or on 30 November 2026
    /// without a date: the example venue is one hour ahead of UTC in winter.
    pub fn recorded_by(self, write: WriteId) -> Self {
        let day = self.0.date.unwrap_or_else(|| day("2026-11-30"));
        let at = chrono::DateTime::from_timestamp(
            i64::from(day.days_since_1970()) * 86_400 + 9 * 3_600,
            0,
        )
        .unwrap_or_else(|| panic!("an example time on {day}"));
        self.in_the_state(InvoiceState::Recorded { write, at })
    }

    /// The invoice, or a panic: a builder builds no invoice the domain refuses.
    pub fn build(self) -> Invoice {
        Invoice::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}
