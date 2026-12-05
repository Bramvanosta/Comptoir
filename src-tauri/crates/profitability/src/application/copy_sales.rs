//! The copy of the sales of a recipe onto its copy, in the unit that duplicates it (CPT-13.6,
//! Q-1107): the copy is sold on each channel the original is sold on, at the same price, with the
//! same VAT rate of its own and the same packaging, each sale and each packaging under an
//! identifier of its own, so that the two are changed apart from then on.

use std::cmp::Ordering;

use comptoir_journal::Entries;
use comptoir_kernel::{IdGenerator, Refusal, compare_texts, in_french_order};

use super::channel_ports::ChannelRepository;
use super::sale_ports::{ProductsToSell, SaleRepository};
use super::sales::{JOURNALED_PACKAGING, JOURNALED_SALE, PACKAGING_FIELDS, sell_in_a_unit};
use crate::domain::channel::Channel;
use crate::domain::sale::{Packaging, Product, Sale, SaleDescription, SaleField, SaleOutcome};

/// Sells the copy of a product on each channel the original is sold on, in the order of the
/// names of the channels in French, at the price of the original there, with its VAT rate of its
/// own and its packaging in its order, through the stores of a unit the caller runs beside writes
/// of its own: the duplication of a recipe (CPT-13.6). Each sale is journaled with the value of
/// every field, its rate included, then each of its packaging, as
/// `sell_product_with_its_packaging` journals one; a product sold nowhere gives a copy sold
/// nowhere and journals nothing. Each sale is refused as a sale made by a person is, in the order
/// of `sell_in_a_unit`: the caller then undoes the unit, as a refusal may leave sales of the copy
/// kept before it. Gives the sales of the copy, in their order.
///
/// The original is read for a change, so that its sales are copied as they are at one moment;
/// identifiers are taken for each sale, then for each of its packaging, in their order.
pub async fn copy_sales_in_a_unit<S, P>(
    stores: &mut S,
    entries: &mut Entries,
    products: &P,
    ids: &dyn IdGenerator,
    original: Product,
    copy: Product,
) -> Result<Result<Vec<Sale>, Refusal<SaleOutcome>>, <S as SaleRepository>::Error>
where
    S: ChannelRepository<Error = <S as SaleRepository>::Error> + SaleRepository,
    P: ProductsToSell<S, Error = <S as SaleRepository>::Error>,
{
    let mut channels = stores.channels_selling_for_change(original).await?;
    channels.sort_by(in_the_order_of_their_names);
    let mut copied = Vec::with_capacity(channels.len());
    for channel in channels {
        let Some(sold) = stores.find_sale_for_change(channel.id(), original).await? else {
            continue;
        };
        let sale = match copy_of(&sold, copy, ids) {
            Ok(sale) => sale,
            Err(refusal) => return Ok(Err(refusal)),
        };
        if let Err(refusal) = sell_in_a_unit(stores, products, &sale).await? {
            return Ok(Err(refusal));
        }
        entries.record(JOURNALED_SALE.created(sale.id().to_string(), &SaleField::ALL, &sale));
        for packaging in sale.packaging() {
            let (id, added) = (packaging.id.to_string(), (sale.id(), packaging.clone()));
            entries.record(JOURNALED_PACKAGING.created(id, &PACKAGING_FIELDS, &added));
        }
        copied.push(sale);
    }
    Ok(Ok(copied))
}

/// The channels in the order of their names in French, then of their identifiers as they are
/// written.
fn in_the_order_of_their_names(first: &Channel, second: &Channel) -> Ordering {
    Ordering::from(in_french_order(first.name().value(), second.name().value()))
        .then_with(|| compare_texts(&first.id().to_string(), &second.id().to_string()).into())
}

/// The sale of the copy on the channel of the original's: its price, its VAT rate of its own and
/// its packaging, under identifiers of its own.
fn copy_of(
    sold: &Sale,
    copy: Product,
    ids: &dyn IdGenerator,
) -> Result<Sale, Refusal<SaleOutcome>> {
    let id = ids.new_id().into();
    let packaging = sold
        .packaging()
        .iter()
        .map(|packed| Packaging {
            id: ids.new_id().into(),
            article_id: packed.article_id,
            quantity_per_piece: packed.quantity_per_piece.clone(),
        })
        .collect();
    Sale::define(SaleDescription {
        id,
        channel_id: sold.channel_id(),
        product: copy,
        price: sold.price().clone(),
        vat_rate: sold.vat_rate().cloned(),
        packaging,
    })
}
