//! For tests only (feature `test-support`): the builders of an article, a supplier, an offer and a
//! purchase price, valid by default and changed by one call, the stores of the articles, the
//! suppliers, the offers and the purchase prices in memory, and what uses an article: its offers,
//! then what a test tells; the contract suites of the articles and the suppliers that every adapter
//! of their ports passes (`contract`). The time at the station a test fixes is the kernel's
//! (`comptoir_kernel::testing::FixedStationTime`), which this feature turns on.

pub mod contract;
mod in_memory;

pub use in_memory::{
    ComponentOfRecipe, InMemoryArticleMergeReading, InMemoryArticleSales, InMemoryArticleUses,
    InMemoryArticleUsesReading, InMemoryOfferMoveReading, InMemoryPurchasing, a_component,
};

use comptoir_kernel::{Amount, CalendarDay, Quantity, Unit};
use uuid::Uuid;

use crate::{
    Article, ArticleDescription, ArticleId, ArticleType, Offer, OfferDescription, OfferDetails,
    OfferId, OfferVariant, PurchasePrice, PurchasePriceDescription, PurchasePriceId, Supplier,
    SupplierDescription, SupplierId, Variant, VariantDescription, VariantId,
};

/// An example article, valid as it is: an ingredient dosed in grams, without any weight.
/// `an_article().named("Oeuf exemple").dosed_in(Unit::Piece).build()`.
pub fn an_article() -> ArticleBuilder {
    ArticleBuilder(ArticleDescription {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c1).into(),
        name: "Farine exemple T55".to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        piece_weight: None,
        litre_weight: None,
        icon: None,
    })
}

pub struct ArticleBuilder(ArticleDescription);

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

    /// The article, or a panic: a builder builds no article the domain refuses.
    pub fn build(self) -> Article {
        Article::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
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

    /// The purchase price, or a panic: a builder builds no price the domain refuses.
    pub fn build(self) -> PurchasePrice {
        PurchasePrice::define(self.0).unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }
}
