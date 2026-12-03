use std::cmp::Ordering;
use std::collections::HashMap;
use std::future::Future;

use comptoir_kernel::{Name, compare_texts};

use crate::domain::article::ArticleId;
use crate::domain::offer::OfferId;
use crate::domain::pack::Pack;
use crate::domain::supplier::{Supplier, SupplierId};

/// What adding a supplier gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupplierAddition {
    Added,
    NameAlreadyUsed,
}

/// What replacing a supplier gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupplierReplacement {
    Replaced,
    NameAlreadyUsed,
    UnknownSupplier,
}

/// The suppliers as a use case reads them outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_purchasing::{Supplier, SupplierReading};
/// async fn adds(suppliers: &impl SupplierReading, supplier: &Supplier) {
///     let _ = suppliers.add_supplier(supplier).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{Supplier, SupplierReading};
/// async fn replaces(suppliers: &impl SupplierReading, supplier: &Supplier) {
///     let _ = suppliers.replace_supplier(supplier).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{SupplierId, SupplierReading};
/// async fn removes(suppliers: &impl SupplierReading, id: SupplierId) {
///     let _ = suppliers.remove_supplier(id).await;
/// }
/// ```
///
/// ```compile_fail
/// # use comptoir_purchasing::{SupplierId, SupplierReading};
/// async fn reads_for_a_change(suppliers: &impl SupplierReading, id: SupplierId) {
///     let _ = suppliers.find_supplier_for_change(id).await;
/// }
/// ```
pub trait SupplierReading {
    type Error;

    fn find_supplier(
        &self,
        id: SupplierId,
    ) -> impl Future<Output = Result<Option<Supplier>, Self::Error>>;

    /// The supplier that has the name, whatever the case of its letters.
    fn find_supplier_by_name(
        &self,
        name: &Name,
    ) -> impl Future<Output = Result<Option<Supplier>, Self::Error>>;

    /// Every supplier, in no order that is promised.
    fn list_suppliers(&self) -> impl Future<Output = Result<Vec<Supplier>, Self::Error>>;
}

/// The suppliers as a use case writes them, a port of the stores of a write unit, where a write is
/// kept with its entry in the change journal. Its methods name the supplier, so that one type of
/// stores implements the ports of every object.
pub trait SupplierRepository {
    type Error;

    /// The supplier as it is now, kept from any other change until the unit ends. A change and a
    /// deletion read the value before through it, so that each journals the true value before.
    fn find_supplier_for_change(
        &mut self,
        id: SupplierId,
    ) -> impl Future<Output = Result<Option<Supplier>, Self::Error>>;

    /// Keeps the supplier, unless one has its name already, whatever the case of its letters. The
    /// repository itself holds that a name belongs to one supplier.
    fn add_supplier(
        &mut self,
        supplier: &Supplier,
    ) -> impl Future<Output = Result<SupplierAddition, Self::Error>>;

    /// Keeps the supplier in the place of the one that has its identifier, unless another has its
    /// name already, and says so when none has the identifier, so that nothing is journaled for a
    /// change that did not happen.
    fn replace_supplier(
        &mut self,
        supplier: &Supplier,
    ) -> impl Future<Output = Result<SupplierReplacement, Self::Error>>;

    /// Removes the supplier, and says whether it did: `false` when none has the identifier.
    fn remove_supplier(
        &mut self,
        id: SupplierId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// One offer that uses a supplier, as a person knows it: its article, by its name, and its pack,
/// with its identifier, which tells apart two offers of one article in the same pack. The
/// identifier of the article leads a screen to its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferOfSupplier {
    pub offer_id: OfferId,
    pub article_id: ArticleId,
    pub article_name: String,
    pub pack: Pack,
}

impl OfferOfSupplier {
    /// The offer as a message names it: `the offer "Farine exemple T55, sac, 25 kg"`.
    pub(crate) fn said(&self) -> String {
        format!("the offer \"{}, {}\"", self.article_name, self.pack.said())
    }
}

/// The offers of a supplier in the order they are named: by the name of their article, then by
/// their pack as it is said, then by their identifier as it is written, so that two offers named
/// alike never swap; texts compared by UTF-16 code unit (`compare_texts`), as the TypeScript does,
/// so the same on every machine and on every adapter.
pub fn in_the_order_named(mut offers: Vec<OfferOfSupplier>) -> Vec<OfferOfSupplier> {
    offers.sort_by(|first, second| {
        let by_article = compare_texts(&first.article_name, &second.article_name);
        let by_pack = || compare_texts(&first.pack.said(), &second.pack.said());
        let by_id = || compare_texts(&first.offer_id.to_string(), &second.offer_id.to_string());
        Ordering::from(by_article)
            .then_with(|| by_pack().into())
            .then_with(|| by_id().into())
    });
    offers
}

/// What tells what uses a supplier, asked before the supplier is deleted: its offers. A port of the
/// stores of a write unit, asked under the lock the unit holds on the supplier. Unlike the uses of
/// an article, it is one of the stores: only an offer, which Purchasing keeps, uses a supplier, so
/// the stores of the database implement it as they implement the offers.
pub trait SupplierUses {
    type Error;

    /// Every offer of the supplier, in the order they are named (`in_the_order_named`): none when
    /// it has none.
    fn offers_of_supplier(
        &mut self,
        supplier_id: SupplierId,
    ) -> impl Future<Output = Result<Vec<OfferOfSupplier>, Self::Error>>;
}

/// How many offers each supplier has, read outside any write unit, for the list of the suppliers.
pub trait OfferCounts {
    type Error;

    /// The number of offers of each supplier that has one; a supplier without an offer is absent.
    fn offer_count_of_each_supplier(
        &self,
    ) -> impl Future<Output = Result<HashMap<SupplierId, usize>, Self::Error>>;
}
