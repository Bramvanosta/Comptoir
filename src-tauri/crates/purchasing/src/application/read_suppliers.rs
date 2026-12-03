use comptoir_kernel::{Refusal, in_french_order};

use super::supplier_ports::{OfferCounts, SupplierReading};
use super::supplier_writes::unknown_supplier_message;
use crate::domain::supplier::{Supplier, SupplierId};

/// Why reading a supplier is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadSupplierOutcome {
    /// `unknown_supplier`: no supplier has the identifier.
    UnknownSupplier,
}

/// What the list of the suppliers with their offer counts reads, outside any unit: the suppliers,
/// and how many offers each has.
pub struct ListSuppliersWithTheirOfferCountsPorts<'a, R, O> {
    pub suppliers: &'a R,
    pub offers: &'a O,
}

/// A supplier as the list of the suppliers shows it: the supplier and how many offers it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierWithItsOfferCount {
    pub supplier: Supplier,
    pub offer_count: usize,
}

/// Every supplier, sorted by its name whatever the case of its letters.
pub async fn list_suppliers<R: SupplierReading>(suppliers: &R) -> Result<Vec<Supplier>, R::Error> {
    let mut listed = suppliers.list_suppliers().await?;
    listed.sort_by(|first, second| first.name().compare(second.name()).into());
    Ok(listed)
}

/// Every supplier, sorted by its name whatever the case of its letters, each with the number of
/// its offers: two reads whatever the number of suppliers, the suppliers then the counts. The two
/// are not one transaction: an offer added between them to a supplier read is counted, and one of
/// a supplier created between them is not shown until the next read.
pub async fn list_suppliers_with_their_offer_counts<R, O>(
    ports: ListSuppliersWithTheirOfferCountsPorts<'_, R, O>,
) -> Result<Vec<SupplierWithItsOfferCount>, R::Error>
where
    R: SupplierReading,
    O: OfferCounts<Error = R::Error>,
{
    let listed = list_suppliers(ports.suppliers).await?;
    let counts = ports.offers.offer_count_of_each_supplier().await?;
    Ok(listed
        .into_iter()
        .map(|supplier| SupplierWithItsOfferCount {
            offer_count: counts.get(&supplier.id()).copied().unwrap_or(0),
            supplier,
        })
        .collect())
}

/// Every supplier with the number of its offers, as `list_suppliers_with_their_offer_counts` gives
/// them, in the order the list shows them: the order of French, two names that French orders
/// alike in the order of `list_suppliers`.
pub async fn list_suppliers_in_french_order<R, O>(
    ports: ListSuppliersWithTheirOfferCountsPorts<'_, R, O>,
) -> Result<Vec<SupplierWithItsOfferCount>, R::Error>
where
    R: SupplierReading,
    O: OfferCounts<Error = R::Error>,
{
    let mut listed = list_suppliers_with_their_offer_counts(ports).await?;
    listed.sort_by(|first, second| {
        in_french_order(
            first.supplier.name().value(),
            second.supplier.name().value(),
        )
        .into()
    });
    Ok(listed)
}

/// The supplier that has an identifier.
pub async fn read_supplier<R: SupplierReading>(
    suppliers: &R,
    id: SupplierId,
) -> Result<Result<Supplier, Refusal<ReadSupplierOutcome>>, R::Error> {
    let found = suppliers.find_supplier(id).await?;
    Ok(found.ok_or_else(|| Refusal {
        outcome: ReadSupplierOutcome::UnknownSupplier,
        message: unknown_supplier_message(id),
    }))
}
