use std::collections::HashMap;
use std::marker::PhantomData;

use comptoir_journal::testing::{InMemoryFailure, InMemoryJournal, InMemoryWriteUnit};
use comptoir_journal::{
    ChangeAction, DeletionReading, Entries, FieldChange, ObjectChange, OwnedBy, UnitOfADeletion,
    WriteId, WriteToUndo, WriteToUndoReading, journaled_quantity, journaled_ratio,
};
use comptoir_kernel::{CalendarDay, Conversion, Name, Quantity, Ratio, Sign, Unit};
use serde_json::json;
use uuid::Uuid;

use crate::{
    Article, ArticleAddition, ArticleComponents, ArticleId, ArticleMergeReading, ArticleReading,
    ArticleReplacement, ArticleRepository, ArticleSales, ArticleUse, ArticleUses,
    ArticleUsesReading, ArticlesByIdentifier, ArticlesKeptFromDeletion, ArticlesToMerge,
    EveryPurchasePrice, Invoice, InvoiceFile, InvoiceId, InvoiceLineLink, InvoiceLineMatching,
    InvoiceListing, InvoiceRepository, InvoiceState, LabelConfirmed, LabelConfirmedId,
    ListedInvoice, NamedChannel, Offer, OfferCounts, OfferFault, OfferId, OfferMoveReading,
    OfferOfArticle, OfferOfSupplier, OfferReading, OfferRepository, OfferToMove,
    PreferredOfferOfArticle, PurchasePrice, PurchasePriceAddition, PurchasePriceDescription,
    PurchasePriceFault, PurchasePriceId, PurchasePriceReading, PurchasePriceRepository,
    QuantityNotConverting, RecipeId, Supplier, SupplierAddition, SupplierId, SupplierReading,
    SupplierReplacement, SupplierRepository, SupplierUses, Variant, VariantId, VenueVat,
    current_price_among, in_the_order_named, in_the_order_of_their_names, read_articles_to_merge,
    read_offer_to_move,
};
use crate::{
    ArticleDoseReading, ArticleToDose, ComponentId, ComponentToDose, PackagingId, PackagingToDose,
    WhatFollowsADose, read_article_to_dose,
};

/// The stores of Purchasing in memory, as the stores of the database will be: the articles, the
/// suppliers, the offers and the purchase prices, each in the order they were kept, behind one
/// in-memory write unit of the journal, which reads them outside a unit too. They implement every
/// port of the stores. What a test keeps before the unit is composed is given to the builders
/// below: once the unit holds them, they are written only through a unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemoryPurchasing {
    articles: Vec<Article>,
    suppliers: Vec<Supplier>,
    offers: Vec<Offer>,
    variants: Vec<Variant>,
    purchase_prices: Vec<PurchasePrice>,
    /// The components of recipes that name an article, standing for those Recipes keeps in the
    /// same database, which the app crate composes with Purchasing.
    components: Vec<ComponentOfRecipe>,
    /// The packaging of products on channels that an article is, standing for those Profitability
    /// keeps in the same database.
    packaging: Vec<PackagingToDose>,
    /// The article each packaging is, as Profitability keeps it.
    packaging_articles: Vec<ArticleId>,
    /// The offers these stores answer they neither replaced nor removed, as stores at fault would.
    offers_written_nothing_of: Vec<OfferId>,
    /// Whether these stores answer they neither replaced nor removed any purchase price, as stores
    /// at fault would.
    write_nothing_of_purchase_prices: bool,
    /// The journal of the unit, read inside a unit by the undo of a deletion and of a write.
    journal: InMemoryJournal,
    /// The invoices, each with its file, in the order they were kept.
    invoices: Vec<(Invoice, InvoiceFile)>,
    /// The labels confirmed of each supplier, one per label.
    labels_confirmed: Vec<LabelConfirmed>,
    /// Whether these stores fail to keep a label confirmed, as stores at fault would.
    fail_to_keep_labels: bool,
}

impl InMemoryPurchasing {
    /// These stores with the article kept, as if it had been created.
    pub fn holding_article(mut self, article: Article) -> Self {
        self.articles.push(article);
        self
    }

    /// These stores with the supplier kept, as if it had been created.
    pub fn holding_supplier(mut self, supplier: Supplier) -> Self {
        self.suppliers.push(supplier);
        self
    }

    /// These stores with the offer kept: its article is among them.
    pub fn holding_offer(mut self, offer: Offer) -> Self {
        self.offers.push(offer);
        self
    }

    /// These stores with the variant kept: its article is among them.
    pub fn holding_variant(mut self, variant: Variant) -> Self {
        self.variants.push(variant);
        self
    }

    /// These stores with the purchase price kept: its offer is among them.
    pub fn holding_purchase_price(mut self, price: PurchasePrice) -> Self {
        self.purchase_prices.push(price);
        self
    }

    /// These stores with the price they keep written by the recording of the invoice, its source,
    /// as that recording wrote it.
    pub fn with_the_price_from_the_invoice(
        mut self,
        price_id: PurchasePriceId,
        invoice_id: InvoiceId,
    ) -> Self {
        let kept = self.purchase_prices.iter_mut().find(|p| p.id() == price_id);
        let kept =
            kept.unwrap_or_else(|| panic!("no purchase price has the identifier {price_id}"));
        *kept = PurchasePrice::define(PurchasePriceDescription {
            id: kept.id(),
            offer_id: kept.offer_id(),
            date: *kept.date(),
            amount: kept.amount().clone(),
            invoice_id: Some(invoice_id),
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        self
    }

    /// These stores with the invoice kept with its file, as if it had been added and read.
    pub fn holding_invoice(mut self, invoice: Invoice, file: InvoiceFile) -> Self {
        self.invoices.push((invoice, file));
        self
    }

    /// These stores with the label confirmed for its supplier, in the place of the one of the same
    /// label, as if an invoice of that supplier had been recorded.
    pub fn holding_label_confirmed(mut self, label: LabelConfirmed) -> Self {
        self.labels_confirmed.retain(|kept| {
            (kept.supplier_id, kept.label.as_str()) != (label.supplier_id, label.label.as_str())
        });
        self.labels_confirmed.push(label);
        self
    }

    /// These stores with their invoices masked: what the unit compares when its work keeps an
    /// invoice outside the journal, so that any other write without its entry still fails
    /// (`InMemoryWriteUnit::keeping_invoices_outside_the_journal`).
    pub fn without_invoices(&self) -> Self {
        Self {
            invoices: Vec::new(),
            ..self.clone()
        }
    }

    /// These stores, which fail to keep a label confirmed, as stores at fault would: for a test of
    /// what a unit keeps of a recording that meets a fault after its prices.
    pub fn failing_to_keep_labels(mut self) -> Self {
        self.fail_to_keep_labels = true;
        self
    }

    /// The labels confirmed these stores keep, in the order they were kept.
    pub fn labels_confirmed(&self) -> &[LabelConfirmed] {
        &self.labels_confirmed
    }

    /// These stores with the component of a recipe kept: its article is among them.
    pub fn holding_component(mut self, component: ComponentOfRecipe) -> Self {
        self.components.push(component);
        self
    }

    /// These stores with the packaging of a product on a channel kept, the article given packing it.
    pub fn holding_packaging(mut self, article_id: ArticleId, packaging: PackagingToDose) -> Self {
        self.packaging.push(packaging);
        self.packaging_articles.push(article_id);
        self
    }

    /// The packaging of products on channels these stores keep, in the order they were kept.
    pub fn packaging(&self) -> &[PackagingToDose] {
        &self.packaging
    }

    /// These stores, reading the journal of the unit composed on it (`InMemoryWriteUnit::on`),
    /// as the undo of a deletion and of a write read it inside a unit.
    pub fn reading(mut self, journal: InMemoryJournal) -> Self {
        self.journal = journal;
        self
    }

    /// The components of recipes these stores keep, in the order they were kept.
    pub fn components(&self) -> &[ComponentOfRecipe] {
        &self.components
    }

    /// These stores, which answer that they neither replaced nor removed the offer, although they
    /// keep it: stores at fault, for a test of what a unit does then.
    pub fn writing_nothing_of_offer(mut self, offer_id: OfferId) -> Self {
        self.offers_written_nothing_of.push(offer_id);
        self
    }

    /// These stores, which answer that they neither replaced nor removed any purchase price,
    /// although they keep it: stores at fault, for a test of what a unit does then.
    pub fn writing_nothing_of_purchase_prices(mut self) -> Self {
        self.write_nothing_of_purchase_prices = true;
        self
    }

    fn article_named(&self, name: &Name) -> Option<&Article> {
        self.articles.iter().find(|a| a.name().is_same_as(name))
    }

    fn supplier_named(&self, name: &Name) -> Option<&Supplier> {
        self.suppliers.iter().find(|s| s.name().is_same_as(name))
    }

    /// An offer as a supplier's offers name it, with the name of its article.
    fn of_supplier(&self, offer: &Offer) -> Result<OfferOfSupplier, InMemoryFailure> {
        let Some(article) = self.articles.iter().find(|a| a.id() == offer.article_id()) else {
            let id = offer.id();
            return Err(InMemoryFailure(format!(
                "the offer {id} is kept in memory without its article"
            )));
        };
        Ok(OfferOfSupplier {
            offer_id: offer.id(),
            article_id: offer.article_id(),
            article_name: article.name().value().to_string(),
            pack: offer.pack().clone(),
        })
    }

    /// The name of the supplier of an offer.
    fn supplier_name_of(&self, offer: &Offer) -> Result<&Name, InMemoryFailure> {
        let supplier = self
            .suppliers
            .iter()
            .find(|s| s.id() == offer.supplier_id());
        let fault = || failure_of(OfferFault::KeptWithoutItsSupplier(offer.id()));
        supplier.map(Supplier::name).ok_or_else(fault)
    }

    /// An offer with the name of its supplier and its current price on the day given.
    fn of_article(
        &self,
        offer: &Offer,
        today: &CalendarDay,
    ) -> Result<OfferOfArticle, InMemoryFailure> {
        let prices: Vec<PurchasePrice> = self.prices_of(offer.id()).cloned().collect();
        Ok(OfferOfArticle {
            offer: offer.clone(),
            supplier_name: self.supplier_name_of(offer)?.clone(),
            current_price: current_price_among(&prices, today).cloned(),
        })
    }

    fn prices_of(&self, offer_id: OfferId) -> impl Iterator<Item = &PurchasePrice> {
        self.purchase_prices
            .iter()
            .filter(move |p| p.offer_id() == offer_id)
    }

    fn offers_of(&self, article_id: ArticleId) -> impl Iterator<Item = &Offer> {
        self.offers
            .iter()
            .filter(move |o| o.article_id() == article_id)
    }

    fn variants_of(&self, article_id: ArticleId) -> impl Iterator<Item = &Variant> {
        self.variants
            .iter()
            .filter(move |v| v.article_id() == article_id)
    }

    fn writes_nothing_of(&self, offer_id: OfferId) -> bool {
        self.offers_written_nothing_of.contains(&offer_id)
    }
}

/// The journal of the unit, read inside it.
impl DeletionReading for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn unit_of_the_deletion_of(
        &mut self,
        object_kind: &str,
        object_id: &str,
    ) -> Result<Option<UnitOfADeletion>, InMemoryFailure> {
        self.journal
            .unit_of_the_deletion_of(object_kind, object_id)
            .await
    }
}

/// The journal of the unit, read inside it.
impl WriteToUndoReading for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn write_to_undo(
        &mut self,
        write: WriteId,
        owned: &[OwnedBy],
    ) -> Result<Option<WriteToUndo>, InMemoryFailure> {
        self.journal.write_to_undo(write, owned).await
    }
}

/// A fault of a write of an offer or of a purchase price, as the stores in memory fail with it.
fn failure_of(fault: impl ToString) -> InMemoryFailure {
    InMemoryFailure(fault.to_string())
}

/// In memory the units run one after the other: reading inside one is reading alone.
impl ArticleRepository for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn find_article_for_change(
        &mut self,
        id: ArticleId,
    ) -> Result<Option<Article>, InMemoryFailure> {
        Ok(self.articles.iter().find(|a| a.id() == id).cloned())
    }

    async fn add_article(&mut self, article: &Article) -> Result<ArticleAddition, InMemoryFailure> {
        if self.articles.iter().any(|a| a.id() == article.id()) {
            let id = article.id();
            return Err(InMemoryFailure(format!(
                "an article has the identifier {id} already"
            )));
        }
        if self.article_named(article.name()).is_some() {
            return Ok(ArticleAddition::NameAlreadyUsed);
        }
        self.articles.push(article.clone());
        Ok(ArticleAddition::Added)
    }

    async fn replace_article(
        &mut self,
        article: &Article,
    ) -> Result<ArticleReplacement, InMemoryFailure> {
        let Some(at) = self.articles.iter().position(|a| a.id() == article.id()) else {
            return Ok(ArticleReplacement::UnknownArticle);
        };
        let named = self.article_named(article.name());
        if named.is_some_and(|same_name| same_name.id() != article.id()) {
            return Ok(ArticleReplacement::NameAlreadyUsed);
        }
        self.articles[at] = article.clone();
        Ok(ArticleReplacement::Replaced)
    }

    async fn remove_article(&mut self, id: ArticleId) -> Result<bool, InMemoryFailure> {
        let before = self.articles.len();
        self.articles.retain(|article| article.id() != id);
        Ok(self.articles.len() != before)
    }
}

/// In memory the units run one after the other: reading inside one is reading alone.
impl ArticlesKeptFromDeletion for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn find_article_kept_from_deletion(
        &mut self,
        id: ArticleId,
    ) -> Result<Option<Article>, InMemoryFailure> {
        Ok(self.articles.iter().find(|a| a.id() == id).cloned())
    }

    async fn find_articles_kept_from_deletion(
        &mut self,
        ids: &[ArticleId],
    ) -> Result<Vec<Article>, InMemoryFailure> {
        Ok(self
            .articles
            .iter()
            .filter(|article| ids.contains(&article.id()))
            .cloned()
            .collect())
    }

    async fn find_variants_of_articles_kept_from_deletion(
        &mut self,
        ids: &[ArticleId],
    ) -> Result<Vec<Variant>, InMemoryFailure> {
        Ok(self
            .variants
            .iter()
            .filter(|variant| ids.contains(&variant.article_id()))
            .cloned()
            .collect())
    }

    async fn is_offer_of_article_kept_from_deletion(
        &mut self,
        article_id: ArticleId,
        offer_id: OfferId,
    ) -> Result<bool, InMemoryFailure> {
        Ok(self
            .offers
            .iter()
            .any(|offer| offer.id() == offer_id && offer.article_id() == article_id))
    }

    async fn is_variant_of_article_kept_from_deletion(
        &mut self,
        article_id: ArticleId,
        variant_id: VariantId,
    ) -> Result<bool, InMemoryFailure> {
        Ok(self
            .variants
            .iter()
            .any(|variant| variant.id() == variant_id && variant.article_id() == article_id))
    }
}

/// In memory the units run one after the other: reading inside one is reading alone.
impl SupplierRepository for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn find_supplier_for_change(
        &mut self,
        id: SupplierId,
    ) -> Result<Option<Supplier>, InMemoryFailure> {
        Ok(self.suppliers.iter().find(|s| s.id() == id).cloned())
    }

    async fn add_supplier(
        &mut self,
        supplier: &Supplier,
    ) -> Result<SupplierAddition, InMemoryFailure> {
        if self.suppliers.iter().any(|s| s.id() == supplier.id()) {
            let id = supplier.id();
            return Err(InMemoryFailure(format!(
                "a supplier has the identifier {id} already"
            )));
        }
        if self.supplier_named(supplier.name()).is_some() {
            return Ok(SupplierAddition::NameAlreadyUsed);
        }
        self.suppliers.push(supplier.clone());
        Ok(SupplierAddition::Added)
    }

    async fn replace_supplier(
        &mut self,
        supplier: &Supplier,
    ) -> Result<SupplierReplacement, InMemoryFailure> {
        let Some(at) = self.suppliers.iter().position(|s| s.id() == supplier.id()) else {
            return Ok(SupplierReplacement::UnknownSupplier);
        };
        let named = self.supplier_named(supplier.name());
        if named.is_some_and(|same_name| same_name.id() != supplier.id()) {
            return Ok(SupplierReplacement::NameAlreadyUsed);
        }
        self.suppliers[at] = supplier.clone();
        Ok(SupplierReplacement::Replaced)
    }

    async fn remove_supplier(&mut self, id: SupplierId) -> Result<bool, InMemoryFailure> {
        let before = self.suppliers.len();
        self.suppliers.retain(|supplier| supplier.id() != id);
        Ok(self.suppliers.len() != before)
    }
}

impl SupplierUses for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn offers_of_supplier(
        &mut self,
        supplier_id: SupplierId,
    ) -> Result<Vec<OfferOfSupplier>, InMemoryFailure> {
        let of_the_supplier = self
            .offers
            .iter()
            .filter(|o| o.supplier_id() == supplier_id);
        let offers = of_the_supplier
            .map(|offer| self.of_supplier(offer))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(in_the_order_named(offers))
    }
}

/// In memory the units run one after the other: reading inside one is reading alone.
impl OfferRepository for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn find_offer_for_change(
        &mut self,
        id: OfferId,
    ) -> Result<Option<Offer>, InMemoryFailure> {
        Ok(self.offers.iter().find(|o| o.id() == id).cloned())
    }

    async fn list_offers_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<Offer>, InMemoryFailure> {
        Ok(self.offers_of(article_id).cloned().collect())
    }

    async fn add_offer(&mut self, offer: &Offer) -> Result<(), InMemoryFailure> {
        self.offers.push(offer.clone());
        Ok(())
    }

    async fn replace_offer(&mut self, offer: &Offer) -> Result<bool, InMemoryFailure> {
        let at = self.offers.iter().position(|o| o.id() == offer.id());
        let Some(at) = at.filter(|_| !self.writes_nothing_of(offer.id())) else {
            return Ok(false);
        };
        self.offers[at] = offer.clone();
        Ok(true)
    }

    async fn remove_offer(&mut self, id: OfferId) -> Result<bool, InMemoryFailure> {
        if self.writes_nothing_of(id) {
            return Ok(false);
        }
        let before = self.offers.len();
        self.offers.retain(|offer| offer.id() != id);
        Ok(self.offers.len() != before)
    }

    fn offer_fault(&self, fault: OfferFault) -> InMemoryFailure {
        failure_of(fault)
    }

    async fn offer_uses_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<ArticleUse>, InMemoryFailure> {
        let uses = self
            .offers_of(article_id)
            .map(|offer| {
                let supplier_name = self.supplier_name_of(offer)?;
                Ok(ArticleUse::Offer {
                    id: offer.id(),
                    name: format!("{}, {}", supplier_name.value(), offer.pack().said()),
                })
            })
            .collect::<Result<Vec<_>, InMemoryFailure>>()?;
        Ok(in_the_order_of_their_names(uses))
    }

    async fn find_variant_for_change(
        &mut self,
        id: VariantId,
    ) -> Result<Option<Variant>, InMemoryFailure> {
        Ok(self.variants.iter().find(|v| v.id() == id).cloned())
    }

    async fn list_variants_of_article(
        &mut self,
        article_id: ArticleId,
    ) -> Result<Vec<Variant>, InMemoryFailure> {
        Ok(self.variants_of(article_id).cloned().collect())
    }

    /// As the table: a name belongs to one variant of an article, then an identifier is never
    /// met twice.
    async fn add_variant(&mut self, variant: &Variant) -> Result<(), InMemoryFailure> {
        let named = self
            .variants_of(variant.article_id())
            .any(|v| v.name().is_same_as(variant.name()));
        if named || self.variants.iter().any(|v| v.id() == variant.id()) {
            let id = variant.id();
            return Err(InMemoryFailure(format!(
                "the variant {id} has the identifier or the name of another"
            )));
        }
        self.variants.push(variant.clone());
        Ok(())
    }

    async fn replace_variant(&mut self, variant: &Variant) -> Result<bool, InMemoryFailure> {
        let Some(at) = self.variants.iter().position(|v| v.id() == variant.id()) else {
            return Ok(false);
        };
        self.variants[at] = variant.clone();
        Ok(true)
    }

    async fn remove_variant(&mut self, id: VariantId) -> Result<bool, InMemoryFailure> {
        let before = self.variants.len();
        self.variants.retain(|variant| variant.id() != id);
        Ok(self.variants.len() != before)
    }
}

/// In memory the units run one after the other: reading inside one is reading alone.
impl PurchasePriceRepository for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn find_purchase_price_for_change(
        &mut self,
        id: PurchasePriceId,
    ) -> Result<Option<PurchasePrice>, InMemoryFailure> {
        Ok(self.purchase_prices.iter().find(|p| p.id() == id).cloned())
    }

    async fn list_purchase_prices_of_offer(
        &mut self,
        offer_id: OfferId,
    ) -> Result<Vec<PurchasePrice>, InMemoryFailure> {
        Ok(self.prices_of(offer_id).cloned().collect())
    }

    async fn add_purchase_price(
        &mut self,
        price: &PurchasePrice,
    ) -> Result<PurchasePriceAddition, InMemoryFailure> {
        // The date is looked at first, as the unique constraint of a table is: the same identifier
        // for the same date of the same offer is the refusal of the date.
        if self
            .prices_of(price.offer_id())
            .any(|p| p.date() == price.date())
        {
            return Ok(PurchasePriceAddition::DateAlreadyPriced);
        }
        if self.purchase_prices.iter().any(|p| p.id() == price.id()) {
            let id = price.id();
            return Err(InMemoryFailure(format!(
                "a purchase price has the identifier {id} already"
            )));
        }
        self.purchase_prices.push(price.clone());
        Ok(PurchasePriceAddition::Added)
    }

    async fn replace_purchase_price(
        &mut self,
        price: &PurchasePrice,
    ) -> Result<bool, InMemoryFailure> {
        let at = self
            .purchase_prices
            .iter()
            .position(|p| p.id() == price.id());
        let Some(at) = at.filter(|_| !self.write_nothing_of_purchase_prices) else {
            return Ok(false);
        };
        self.purchase_prices[at] = price.clone();
        Ok(true)
    }

    async fn remove_purchase_price(
        &mut self,
        id: PurchasePriceId,
    ) -> Result<bool, InMemoryFailure> {
        if self.write_nothing_of_purchase_prices {
            return Ok(false);
        }
        let before = self.purchase_prices.len();
        self.purchase_prices.retain(|price| price.id() != id);
        Ok(self.purchase_prices.len() != before)
    }

    fn purchase_price_fault(&self, fault: PurchasePriceFault) -> InMemoryFailure {
        failure_of(fault)
    }
}

impl InvoiceRepository for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn find_invoice_for_change(
        &mut self,
        id: InvoiceId,
    ) -> Result<Option<Invoice>, InMemoryFailure> {
        let invoices = self.invoices.iter();
        Ok(invoices.map(|(i, _)| i).find(|i| i.id() == id).cloned())
    }

    async fn add_invoice(
        &mut self,
        invoice: &Invoice,
        file: &InvoiceFile,
    ) -> Result<(), InMemoryFailure> {
        if self.invoices.iter().any(|(i, _)| i.id() == invoice.id()) {
            let id = invoice.id();
            return Err(InMemoryFailure(format!(
                "an invoice has the identifier {id} already"
            )));
        }
        self.invoices.push((invoice.clone(), file.clone()));
        Ok(())
    }

    async fn replace_invoice(&mut self, invoice: &Invoice) -> Result<bool, InMemoryFailure> {
        let kept = self
            .invoices
            .iter_mut()
            .find(|(i, _)| i.id() == invoice.id());
        let Some((kept, _)) = kept else {
            return Ok(false);
        };
        *kept = invoice.clone();
        Ok(true)
    }

    async fn remove_invoice(&mut self, id: InvoiceId) -> Result<bool, InMemoryFailure> {
        let before = self.invoices.len();
        self.invoices.retain(|(invoice, _)| invoice.id() != id);
        Ok(self.invoices.len() != before)
    }

    async fn find_recorded_invoice(
        &mut self,
        supplier_id: SupplierId,
        number: &str,
    ) -> Result<Option<Invoice>, InMemoryFailure> {
        let invoices = self.invoices.iter().map(|(invoice, _)| invoice);
        Ok(invoices
            .filter(|invoice| invoice.state().is_recorded())
            .find(|invoice| {
                invoice.supplier_id() == Some(supplier_id) && invoice.number() == Some(number)
            })
            .cloned())
    }
}

impl InvoiceLineMatching for InMemoryPurchasing {
    type Error = InMemoryFailure;

    async fn supplier_by_name(&mut self, name: &Name) -> Result<Option<Supplier>, InMemoryFailure> {
        Ok(self.supplier_named(name).cloned())
    }

    async fn article_by_name(&mut self, name: &Name) -> Result<Option<Article>, InMemoryFailure> {
        Ok(self.article_named(name).cloned())
    }

    async fn labels_confirmed_for(
        &mut self,
        supplier_id: SupplierId,
    ) -> Result<Vec<LabelConfirmed>, InMemoryFailure> {
        let labels = self.labels_confirmed.iter();
        Ok(labels
            .filter(|label| label.supplier_id == supplier_id)
            .cloned()
            .collect())
    }

    async fn find_label_confirmed_for_change(
        &mut self,
        id: LabelConfirmedId,
    ) -> Result<Option<LabelConfirmed>, InMemoryFailure> {
        let mut labels = self.labels_confirmed.iter();
        Ok(labels.find(|label| label.id == id).cloned())
    }

    async fn keep_label_confirmed(
        &mut self,
        label: &LabelConfirmed,
    ) -> Result<(), InMemoryFailure> {
        if self.fail_to_keep_labels {
            return Err(InMemoryFailure(format!(
                "the label confirmed {} was not kept",
                label.id
            )));
        }
        match self
            .labels_confirmed
            .iter_mut()
            .find(|kept| kept.id == label.id)
        {
            Some(kept) => *kept = label.clone(),
            None => self.labels_confirmed.push(label.clone()),
        }
        Ok(())
    }

    async fn remove_label_confirmed(
        &mut self,
        id: LabelConfirmedId,
    ) -> Result<bool, InMemoryFailure> {
        let before = self.labels_confirmed.len();
        self.labels_confirmed.retain(|label| label.id != id);
        Ok(self.labels_confirmed.len() != before)
    }
}

/// The invoices as the units committed them, read outside any unit, each listed with the name of
/// its supplier.
impl InvoiceListing for InMemoryWriteUnit<InMemoryPurchasing> {
    type Error = InMemoryFailure;

    async fn find_invoice(&self, id: InvoiceId) -> Result<Option<Invoice>, InMemoryFailure> {
        let invoices = self.stores().invoices.into_iter();
        Ok(invoices.map(|(i, _)| i).find(|i| i.id() == id))
    }

    async fn find_invoice_file(
        &self,
        id: InvoiceId,
    ) -> Result<Option<InvoiceFile>, InMemoryFailure> {
        let mut invoices = self.stores().invoices.into_iter();
        Ok(invoices.find(|(i, _)| i.id() == id).map(|(_, file)| file))
    }

    async fn list_invoices(&self) -> Result<Vec<ListedInvoice>, InMemoryFailure> {
        let stores = self.stores();
        let supplier_of = |id: SupplierId| {
            let supplier = stores.suppliers.iter().find(|s| s.id() == id);
            supplier.map(|s| (id, s.name().clone()))
        };
        let article_kept = |id: ArticleId| stores.articles.iter().any(|a| a.id() == id);
        // Linked to nothing yet, or to an offer or an article deleted since.
        let is_to_link = |link: &InvoiceLineLink| match link {
            InvoiceLineLink::ToLink => true,
            InvoiceLineLink::Offer { offer_id, .. } => !stores
                .offers
                .iter()
                .any(|offer| offer.id() == *offer_id && article_kept(offer.article_id())),
            InvoiceLineLink::Article { article_id, .. } => !article_kept(*article_id),
            InvoiceLineLink::ToCreate(_) | InvoiceLineLink::Left { .. } => false,
        };
        Ok(stores
            .invoices
            .iter()
            .map(|(invoice, _)| ListedInvoice {
                id: invoice.id(),
                file_name: invoice.file_name().to_string(),
                file_kind: invoice.file_kind(),
                added_at: invoice.added_at(),
                state: *invoice.state(),
                supplier: invoice.supplier_id().and_then(supplier_of),
                supplier_proposed: invoice.supplier_proposed().map(str::to_string),
                supplier_written: invoice.supplier_written().map(str::to_string),
                number: invoice.number().map(str::to_string),
                date: invoice.date().copied(),
                line_count: invoice.lines().len(),
                lines_to_link: invoice
                    .lines()
                    .iter()
                    .filter(|line| is_to_link(line.link()))
                    .count(),
                amount_excluding_vat: invoice.amount_excluding_vat().cloned(),
                amount_including_vat: invoice.amount_including_vat().cloned(),
                labels: invoice
                    .lines()
                    .iter()
                    .map(|line| line.label().to_string())
                    .collect(),
            })
            .collect())
    }

    async fn recorded_invoices_between(
        &self,
        from: &CalendarDay,
        to: &CalendarDay,
    ) -> Result<Vec<Invoice>, InMemoryFailure> {
        let within = |date: &CalendarDay| {
            date.compare(from) != Sign::Negative && date.compare(to) != Sign::Positive
        };
        let invoices = self
            .stores()
            .invoices
            .into_iter()
            .map(|(invoice, _)| invoice);
        Ok(invoices
            .filter(|invoice| invoice.state().is_recorded() && invoice.date().is_some_and(within))
            .collect())
    }

    async fn invoices_to_review_holding(
        &self,
        article_id: ArticleId,
    ) -> Result<Vec<Invoice>, InMemoryFailure> {
        let stores = self.stores();
        let holds = |link: &InvoiceLineLink| match link {
            InvoiceLineLink::Offer { offer_id, .. } => stores
                .offers
                .iter()
                .any(|offer| offer.id() == *offer_id && offer.article_id() == article_id),
            InvoiceLineLink::Article { article_id: id, .. } => *id == article_id,
            _ => false,
        };
        Ok(stores
            .invoices
            .iter()
            .map(|(invoice, _)| invoice)
            .filter(|invoice| *invoice.state() == InvoiceState::ToReview)
            .filter(|invoice| invoice.lines().iter().any(|line| holds(line.link())))
            .cloned()
            .collect())
    }
}

/// Whether the venue is subject to VAT, as a test tells: it is by default, as the venue of the
/// example data is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InMemoryVenueVat {
    pub subject_to_vat: bool,
}

impl Default for InMemoryVenueVat {
    fn default() -> Self {
        Self {
            subject_to_vat: true,
        }
    }
}

impl InMemoryVenueVat {
    /// A venue not subject to VAT, which cannot recover it.
    pub fn not_subject_to_vat() -> Self {
        Self {
            subject_to_vat: false,
        }
    }
}

impl VenueVat for InMemoryVenueVat {
    type Error = InMemoryFailure;

    async fn venue_is_subject_to_vat(&self) -> Result<bool, InMemoryFailure> {
        Ok(self.subject_to_vat)
    }
}

/// The articles as the units committed them, read outside any unit.
impl ArticleReading for InMemoryWriteUnit<InMemoryPurchasing> {
    type Error = InMemoryFailure;

    async fn find_article(&self, id: ArticleId) -> Result<Option<Article>, InMemoryFailure> {
        Ok(self.stores().articles.into_iter().find(|a| a.id() == id))
    }

    async fn find_article_by_name(&self, name: &Name) -> Result<Option<Article>, InMemoryFailure> {
        Ok(self.stores().article_named(name).cloned())
    }

    async fn list_articles(&self) -> Result<Vec<Article>, InMemoryFailure> {
        Ok(self.stores().articles)
    }
}

/// The articles as the units committed them, read by their identifiers outside any unit, in the
/// order they were kept, which is neither the order of the identifiers asked nor its reverse in
/// the contract's cases.
impl ArticlesByIdentifier for InMemoryWriteUnit<InMemoryPurchasing> {
    type Error = InMemoryFailure;

    async fn find_articles_by_ids(
        &self,
        ids: &[ArticleId],
    ) -> Result<Vec<Article>, InMemoryFailure> {
        let articles = self.stores().articles.into_iter();
        Ok(articles.filter(|a| ids.contains(&a.id())).collect())
    }

    async fn find_variants_of_articles(
        &self,
        ids: &[ArticleId],
    ) -> Result<Vec<Variant>, InMemoryFailure> {
        let variants = self.stores().variants.into_iter();
        Ok(variants
            .filter(|variant| ids.contains(&variant.article_id()))
            .collect())
    }
}

/// The suppliers as the units committed them, read outside any unit.
impl SupplierReading for InMemoryWriteUnit<InMemoryPurchasing> {
    type Error = InMemoryFailure;

    async fn find_supplier(&self, id: SupplierId) -> Result<Option<Supplier>, InMemoryFailure> {
        Ok(self.stores().suppliers.into_iter().find(|s| s.id() == id))
    }

    async fn find_supplier_by_name(
        &self,
        name: &Name,
    ) -> Result<Option<Supplier>, InMemoryFailure> {
        Ok(self.stores().supplier_named(name).cloned())
    }

    async fn list_suppliers(&self) -> Result<Vec<Supplier>, InMemoryFailure> {
        Ok(self.stores().suppliers)
    }
}

/// The offers as the units committed them, counted by supplier outside any unit.
impl OfferCounts for InMemoryWriteUnit<InMemoryPurchasing> {
    type Error = InMemoryFailure;

    async fn offer_count_of_each_supplier(
        &self,
    ) -> Result<HashMap<SupplierId, usize>, InMemoryFailure> {
        let mut counts = HashMap::new();
        for offer in self.stores().offers {
            *counts.entry(offer.supplier_id()).or_insert(0) += 1;
        }
        Ok(counts)
    }
}

/// The offers as the units committed them, read outside any unit.
impl OfferReading for InMemoryWriteUnit<InMemoryPurchasing> {
    async fn find_offer(&self, id: OfferId) -> Result<Option<Offer>, InMemoryFailure> {
        Ok(self.stores().offers.into_iter().find(|o| o.id() == id))
    }

    async fn offers_of_article(
        &self,
        article_id: ArticleId,
        today: &CalendarDay,
    ) -> Result<Vec<OfferOfArticle>, InMemoryFailure> {
        let stores = self.stores();
        let offers = stores.offers_of(article_id);
        offers
            .map(|offer| stores.of_article(offer, today))
            .collect()
    }

    async fn preferred_offers(
        &self,
        today: &CalendarDay,
    ) -> Result<Vec<PreferredOfferOfArticle>, InMemoryFailure> {
        let stores = self.stores();
        let preferred = stores.offers.iter().filter(|offer| offer.is_preferred());
        preferred
            .map(|offer| {
                Ok(PreferredOfferOfArticle {
                    preferred: stores.of_article(offer, today)?,
                    offer_count: stores.offers_of(offer.article_id()).count(),
                })
            })
            .collect()
    }

    async fn every_offer(
        &self,
        today: &CalendarDay,
    ) -> Result<Vec<OfferOfArticle>, InMemoryFailure> {
        let stores = self.stores();
        stores
            .offers
            .iter()
            .map(|offer| stores.of_article(offer, today))
            .collect()
    }

    async fn variants_of_article(
        &self,
        article_id: ArticleId,
    ) -> Result<Vec<Variant>, InMemoryFailure> {
        Ok(self.stores().variants_of(article_id).cloned().collect())
    }

    async fn every_variant(&self) -> Result<Vec<Variant>, InMemoryFailure> {
        Ok(self.stores().variants)
    }
}

/// The purchase prices as the units committed them, read outside any unit.
impl PurchasePriceReading for InMemoryWriteUnit<InMemoryPurchasing> {
    type Error = InMemoryFailure;

    async fn purchase_prices_of_offer(
        &self,
        offer_id: OfferId,
    ) -> Result<Vec<PurchasePrice>, InMemoryFailure> {
        Ok(self.stores().prices_of(offer_id).cloned().collect())
    }

    async fn find_purchase_price(
        &self,
        id: PurchasePriceId,
    ) -> Result<Option<PurchasePrice>, InMemoryFailure> {
        let stores = self.stores();
        Ok(stores
            .purchase_prices
            .iter()
            .find(|p| p.id() == id)
            .cloned())
    }
}

/// Every purchase price as the units committed them, read outside any unit in one read.
impl EveryPurchasePrice for InMemoryWriteUnit<InMemoryPurchasing> {
    type Error = InMemoryFailure;

    async fn every_purchase_price(&self) -> Result<Vec<PurchasePrice>, InMemoryFailure> {
        Ok(self.stores().purchase_prices)
    }
}

/// What uses the articles, as the app crate composes it: the offers of the article and the recipes
/// of the components the stores in memory keep, then what a test tells, standing for other
/// recipes, in the order told. It points the components of an article at another too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemoryArticleUses {
    uses: Vec<(ArticleId, ArticleUse)>,
    uses_as_an_ingredient: Vec<(ArticleId, ArticleUse)>,
    offer_uses: Vec<(OfferId, ArticleUse)>,
    variant_uses: Vec<(VariantId, ArticleUse)>,
}

impl InMemoryArticleUses {
    /// These uses, and these too of the article.
    pub fn used_by(mut self, article_id: ArticleId, uses: &[ArticleUse]) -> Self {
        let told = uses.iter().map(|used| (article_id, used.clone()));
        self.uses.extend(told);
        self
    }

    /// These uses, and these too of the article as an ingredient.
    pub fn used_as_an_ingredient_by(mut self, article_id: ArticleId, uses: &[ArticleUse]) -> Self {
        let told = uses.iter().map(|used| (article_id, used.clone()));
        self.uses_as_an_ingredient.extend(told);
        self.used_by(article_id, uses)
    }

    /// These uses, and these too of the variant: the recipes that ask for it.
    pub fn variant_used_by(mut self, variant_id: VariantId, uses: &[ArticleUse]) -> Self {
        let told = uses.iter().map(|used| (variant_id, used.clone()));
        self.variant_uses.extend(told);
        self
    }

    /// These uses, and these too of the offer: the recipes costed at it.
    pub fn offer_used_by(mut self, offer_id: OfferId, uses: &[ArticleUse]) -> Self {
        let told = uses.iter().map(|used| (offer_id, used.clone()));
        self.offer_uses.extend(told);
        self
    }
}

fn told_of(uses: &[(ArticleId, ArticleUse)], article_id: ArticleId) -> Vec<ArticleUse> {
    let of_the_article = uses.iter().filter(|(used, _)| *used == article_id);
    of_the_article.map(|(_, used)| used.clone()).collect()
}

/// The recipes one of whose components the condition holds of, each once, in the order of their
/// names: what the stores answer for Recipes.
fn recipes_of_components(
    stores: &InMemoryPurchasing,
    holds: impl Fn(&ComponentOfRecipe) -> bool,
) -> Vec<ArticleUse> {
    let recipes = stores
        .components
        .iter()
        .filter(|c| holds(c))
        .map(|c| ArticleUse::Recipe {
            id: c.recipe_id,
            name: c.recipe_name.clone(),
        });
    let mut recipes = in_the_order_of_their_names(recipes.collect());
    recipes.dedup();
    recipes
}

/// The uses read from the stores in memory: its offers and the recipes its components name, then
/// what a test tells, so that the uses and the components a merge points never disagree.
impl ArticleUses<InMemoryPurchasing> for InMemoryArticleUses {
    type Error = InMemoryFailure;

    async fn uses_of(
        &self,
        stores: &mut InMemoryPurchasing,
        article_id: ArticleId,
    ) -> Result<Vec<ArticleUse>, InMemoryFailure> {
        let mut uses = stores.offer_uses_of_article(article_id).await?;
        uses.extend(recipes_of_components(stores, |c| {
            c.article_id == article_id
        }));
        uses.extend(told_of(&self.uses, article_id));
        Ok(uses)
    }

    async fn uses_as_an_ingredient(
        &self,
        stores: &mut InMemoryPurchasing,
        article_id: ArticleId,
    ) -> Result<Vec<ArticleUse>, InMemoryFailure> {
        let mut uses = recipes_of_components(stores, |c| c.article_id == article_id);
        uses.extend(told_of(&self.uses_as_an_ingredient, article_id));
        Ok(uses)
    }

    async fn uses_of_offer(
        &self,
        stores: &mut InMemoryPurchasing,
        offer_id: OfferId,
    ) -> Result<Vec<ArticleUse>, InMemoryFailure> {
        let mut uses = recipes_of_components(stores, |c| c.offer_id == Some(offer_id));
        let of_the_offer = self.offer_uses.iter().filter(|(used, _)| *used == offer_id);
        uses.extend(of_the_offer.map(|(_, used)| used.clone()));
        Ok(uses)
    }

    async fn uses_of_variant(
        &self,
        stores: &mut InMemoryPurchasing,
        variant_id: VariantId,
    ) -> Result<Vec<ArticleUse>, InMemoryFailure> {
        let mut uses = recipes_of_components(stores, |c| c.variant_id == Some(variant_id));
        let of_the_variant = self
            .variant_uses
            .iter()
            .filter(|(used, _)| *used == variant_id);
        uses.extend(of_the_variant.map(|(_, used)| used.clone()));
        Ok(uses)
    }
}

/// A component of a recipe that names an article, as a test keeps it in the stores for Recipes,
/// every field of it (glossary, "Component"): its identifier, its recipe by its identifier and its
/// name, its article, its quantity, its note, the percentage of its loss, the offer it is pinned
/// on, the variant it asks for, whether it is on demand, and its position in its recipe.
/// `ComponentOfRecipe { note: None, ..a_component() }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentOfRecipe {
    pub id: Uuid,
    pub recipe_id: RecipeId,
    pub recipe_name: String,
    pub article_id: ArticleId,
    pub quantity: Quantity,
    pub note: Option<String>,
    pub loss: Option<Ratio>,
    pub offer_id: Option<OfferId>,
    pub variant_id: Option<VariantId>,
    pub on_demand: bool,
    pub position: u32,
}

/// An example component, valid as it is: 125 g of the example article, without a note, a loss, an
/// offer or a variant, first of "Pâte sucrée exemple".
pub fn a_component() -> ComponentOfRecipe {
    ComponentOfRecipe {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00a1),
        recipe_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00d1).into(),
        recipe_name: "Pâte sucrée exemple".to_string(),
        article_id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00c1).into(),
        quantity: Quantity::of(125, Unit::Gram),
        note: None,
        loss: None,
        offer_id: None,
        variant_id: None,
        on_demand: false,
        position: 1,
    }
}

/// The kind of object a component is in the change journal, as Recipes names it.
const COMPONENT_OBJECT_KIND: &str = "recipe-component";

/// The components pointed at another article in the stores in memory, so that a unit that keeps
/// nothing keeps none of their changes either, and their quantities converted as the cost of a
/// recipe converts them, which the app crate asks of Profitability: exactly inside a dimension,
/// otherwise with the first of the conversions that links the two.
impl ArticleComponents<InMemoryPurchasing> for InMemoryArticleUses {
    type Error = InMemoryFailure;

    async fn quantities_not_converting(
        &self,
        stores: &mut InMemoryPurchasing,
        article_id: ArticleId,
        unit: Unit,
        conversions: &[Conversion],
    ) -> Result<Vec<QuantityNotConverting>, InMemoryFailure> {
        let converts = |quantity: &Quantity| {
            quantity.dimension() == unit.dimension()
                || conversions
                    .iter()
                    .any(|conversion| quantity.in_unit(unit, Some(conversion)).is_ok())
        };
        let not_converting = stores
            .components
            .iter()
            .filter(|c| c.article_id == article_id && !converts(&c.quantity))
            .map(|c| QuantityNotConverting {
                recipe: ArticleUse::Recipe {
                    id: c.recipe_id,
                    name: c.recipe_name.clone(),
                },
                from: c.quantity.dimension(),
            });
        Ok(not_converting.collect())
    }

    async fn point_components_at(
        &self,
        stores: &mut InMemoryPurchasing,
        entries: &mut Entries,
        from: ArticleId,
        to: ArticleId,
    ) -> Result<(), InMemoryFailure> {
        let naming = stores
            .components
            .iter_mut()
            .filter(|c| c.article_id == from);
        for component in naming {
            component.article_id = to;
            entries.record(ObjectChange {
                object_kind: COMPONENT_OBJECT_KIND.to_string(),
                object_id: component.id.to_string(),
                action: ChangeAction::Changed,
                fields: vec![FieldChange::changed(
                    "articleId",
                    json!(from.to_string()),
                    json!(to.to_string()),
                )],
            });
        }
        Ok(())
    }
}

/// Where an article is used, read outside any unit as the app crate composes it: the article and
/// its offers read from one copy of the stores of the unit, then what the uses tell.
#[derive(Clone)]
pub struct InMemoryArticleUsesReading {
    pub unit: InMemoryWriteUnit<InMemoryPurchasing>,
    pub uses: InMemoryArticleUses,
}

impl ArticleUsesReading for InMemoryArticleUsesReading {
    type Error = InMemoryFailure;

    async fn uses_of_article(
        &self,
        id: ArticleId,
    ) -> Result<Option<Vec<ArticleUse>>, InMemoryFailure> {
        let mut stores = self.unit.stores();
        if !stores.articles.iter().any(|article| article.id() == id) {
            return Ok(None);
        }
        Ok(Some(self.uses.uses_of(&mut stores, id).await?))
    }
}

/// Where the articles are sold and packaging, as a test tells it: nowhere until a test sells one
/// or packs a product in it. It reads
/// nothing of the stores it is given, where the app crate's reads the sales of Profitability, and
/// never fails, so that it answers with the error of any adapter (`E`).
pub struct InMemoryArticleSales<E = InMemoryFailure> {
    sold: Vec<(ArticleId, NamedChannel)>,
    packing: Vec<(ArticleId, NamedChannel)>,
    error: PhantomData<fn() -> E>,
}

impl<E> InMemoryArticleSales<E> {
    /// These sales, and the article sold on these channels too, in the order told.
    pub fn sold_on(mut self, article_id: ArticleId, channels: &[NamedChannel]) -> Self {
        let told = channels.iter().map(|channel| (article_id, channel.clone()));
        self.sold.extend(told);
        self
    }

    /// These sales, and the article packaging of a product on these channels too, in the order
    /// told.
    pub fn packaging_on(mut self, article_id: ArticleId, channels: &[NamedChannel]) -> Self {
        let told = channels.iter().map(|channel| (article_id, channel.clone()));
        self.packing.extend(told);
        self
    }
}

impl<E> Default for InMemoryArticleSales<E> {
    fn default() -> Self {
        Self {
            sold: Vec::new(),
            packing: Vec::new(),
            error: PhantomData,
        }
    }
}

impl<E> Clone for InMemoryArticleSales<E> {
    fn clone(&self) -> Self {
        Self {
            sold: self.sold.clone(),
            packing: self.packing.clone(),
            error: PhantomData,
        }
    }
}

/// In memory the units run one after the other: nothing sells an article meanwhile.
impl<S, E> ArticleSales<S> for InMemoryArticleSales<E> {
    type Error = E;

    async fn channels_selling_article(
        &self,
        _: &mut S,
        id: ArticleId,
    ) -> Result<Vec<NamedChannel>, E> {
        let of_the_article = self.sold.iter().filter(|(sold, _)| *sold == id);
        Ok(of_the_article.map(|(_, channel)| channel.clone()).collect())
    }

    async fn channels_using_article_as_packaging(
        &self,
        _: &mut S,
        id: ArticleId,
    ) -> Result<Vec<NamedChannel>, E> {
        let of_the_article = self.packing.iter().filter(|(packing, _)| *packing == id);
        Ok(of_the_article.map(|(_, channel)| channel.clone()).collect())
    }
}

/// What a merge is judged by, read outside any unit as the app crate composes it: the stores read
/// from one copy of those of the unit, with the uses and the sales a test tells, as a merge reads
/// them in its unit (`read_articles_to_merge`).
#[derive(Clone)]
pub struct InMemoryArticleMergeReading {
    pub unit: InMemoryWriteUnit<InMemoryPurchasing>,
    pub uses: InMemoryArticleUses,
    pub sales: InMemoryArticleSales,
}

impl ArticleMergeReading for InMemoryArticleMergeReading {
    type Error = InMemoryFailure;

    async fn articles_to_merge(
        &self,
        merged_id: ArticleId,
        kept_id: ArticleId,
    ) -> Result<ArticlesToMerge, InMemoryFailure> {
        let mut stores = self.unit.stores();
        let ports = (&self.uses, &self.sales);
        read_articles_to_merge(&mut stores, ports, merged_id, kept_id).await
    }
}

/// The kind of object a packaging of a product on a channel is in the change journal, as
/// Profitability names it.
const PACKAGING_OBJECT_KIND: &str = "sale-packaging";

/// What follows a change of the dose of an article in the stores in memory: the components of the
/// recipes and the packaging of the products they keep, rewritten and journaled as Recipes and
/// Profitability journal the change of a quantity, so that a unit that keeps nothing keeps none of
/// their changes either.
#[derive(Clone, Copy, Debug, Default)]
pub struct InMemoryDoseFollowers;

impl WhatFollowsADose<InMemoryPurchasing> for InMemoryDoseFollowers {
    type Error = InMemoryFailure;

    async fn components_holding(
        &self,
        stores: &mut InMemoryPurchasing,
        article_id: ArticleId,
    ) -> Result<Vec<ComponentToDose>, InMemoryFailure> {
        let holding = stores
            .components
            .iter()
            .filter(|c| c.article_id == article_id);
        Ok(holding
            .map(|c| ComponentToDose {
                id: c.id.into(),
                recipe_id: c.recipe_id,
                recipe_name: c.recipe_name.clone(),
                quantity: c.quantity.clone(),
                variant_id: c.variant_id,
                offer_id: c.offer_id,
            })
            .collect())
    }

    async fn packaging_of(
        &self,
        stores: &mut InMemoryPurchasing,
        article_id: ArticleId,
    ) -> Result<Vec<PackagingToDose>, InMemoryFailure> {
        let of_the_article = stores
            .packaging
            .iter()
            .zip(&stores.packaging_articles)
            .filter(|(_, packing)| **packing == article_id);
        Ok(of_the_article
            .map(|(packaging, _)| packaging.clone())
            .collect())
    }

    async fn requantify_components(
        &self,
        stores: &mut InMemoryPurchasing,
        entries: &mut Entries,
        quantities: &[(ComponentId, Quantity)],
    ) -> Result<(), InMemoryFailure> {
        for (id, quantity) in quantities {
            let id = Uuid::from(*id);
            let Some(component) = stores.components.iter_mut().find(|c| c.id == id) else {
                continue;
            };
            let before = journaled_quantity(Some(&component.quantity));
            component.quantity = quantity.clone();
            entries.record(ObjectChange {
                object_kind: COMPONENT_OBJECT_KIND.to_string(),
                object_id: id.to_string(),
                action: ChangeAction::Changed,
                fields: vec![FieldChange::changed(
                    "quantity",
                    before,
                    journaled_quantity(Some(quantity)),
                )],
            });
        }
        Ok(())
    }

    async fn requantify_packaging(
        &self,
        stores: &mut InMemoryPurchasing,
        entries: &mut Entries,
        quantities: &[(PackagingId, Ratio)],
    ) -> Result<(), InMemoryFailure> {
        for (id, quantity) in quantities {
            let Some(packaging) = stores.packaging.iter_mut().find(|p| p.id == *id) else {
                continue;
            };
            let before = journaled_ratio(Some(&packaging.quantity_per_piece));
            packaging.quantity_per_piece = quantity.clone();
            entries.record(ObjectChange {
                object_kind: PACKAGING_OBJECT_KIND.to_string(),
                object_id: id.to_string(),
                action: ChangeAction::Changed,
                fields: vec![FieldChange::changed(
                    "quantityPerPiece",
                    before,
                    journaled_ratio(Some(quantity)),
                )],
            });
        }
        Ok(())
    }
}

/// What a change of dose is judged by, read outside any unit as the app crate composes it: the
/// stores read from one copy of those of the unit, with the sales a test tells, as a change of
/// dose reads them in its unit (`read_article_to_dose`).
#[derive(Clone)]
pub struct InMemoryArticleDoseReading {
    pub unit: InMemoryWriteUnit<InMemoryPurchasing>,
    pub sales: InMemoryArticleSales,
}

impl ArticleDoseReading for InMemoryArticleDoseReading {
    type Error = InMemoryFailure;

    async fn article_to_dose(
        &self,
        id: ArticleId,
    ) -> Result<Option<ArticleToDose>, InMemoryFailure> {
        let mut stores = self.unit.stores();
        let ports = (&InMemoryDoseFollowers, &self.sales);
        read_article_to_dose(&mut stores, ports, id).await
    }
}

/// What a move of an offer is judged by, read outside any unit as the app crate composes it: the
/// stores read from one copy of those of the unit, with the pins a test tells, as a move reads them
/// in its unit (`read_offer_to_move`).
#[derive(Clone)]
pub struct InMemoryOfferMoveReading {
    pub unit: InMemoryWriteUnit<InMemoryPurchasing>,
    pub pins: InMemoryArticleUses,
}

impl OfferMoveReading for InMemoryOfferMoveReading {
    type Error = InMemoryFailure;

    async fn offer_to_move(
        &self,
        offer_id: OfferId,
        article_id: ArticleId,
    ) -> Result<OfferToMove, InMemoryFailure> {
        let mut stores = self.unit.stores();
        read_offer_to_move(&mut stores, &self.pins, offer_id, article_id).await
    }
}
