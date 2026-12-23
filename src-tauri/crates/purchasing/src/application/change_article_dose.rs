use std::future::Future;

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteId, WriteUnit};
use comptoir_kernel::{Quantity, Ratio, Refusal};

use super::article_ports::{ArticleReplacement, ArticleRepository};
use super::article_writes::{JOURNALED_ARTICLE, unknown_article_message};
use super::offer_ports::OfferRepository;
use super::offer_writes::{article_for_change_with_its_offers, write_with_their_entries};
use super::sale_ports::ArticleSales;
use crate::domain::article::{Article, ArticleId};
use crate::domain::article_dose::{
    ArticleDose, ArticleDoseOutcome, ComponentToDose, DoseAsked, HeldByTheArticle, PackagingToDose,
    dosed_again,
};
use crate::domain::channel::{NamedChannel, PackagingId};
use crate::domain::invoice::{Invoice, InvoiceId, InvoiceLineId};
use crate::domain::invoice_line_link::InvoiceLineLink;
use crate::domain::invoice_line_price::{
    line_pack_for, line_pack_named, line_packs_in_one, pack_of_a_unit,
};
use crate::domain::offer::{Offer, OfferField, OfferReplacement, OffersToWrite};
use crate::domain::offer_price::{PackDoesNotConvert, pack_in_the_unit_of};
use crate::domain::recipe::ComponentId;
use crate::domain::variant::Variant;

/// Why changing the dose of an article is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeArticleDoseOutcome {
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
    /// The change itself is refused: the unit the article has, a weight, an article sold, a value
    /// given.
    Dose(ArticleDoseOutcome),
    /// `packaging_without_a_value`: these packagings of the article would keep a quantity per
    /// piece counted in the unit it leaves, which no weight converts and no value replaces.
    PackagingWithoutAValue { packaging: Vec<PackagingId> },
}

/// What follows a change of the dose of an article in the other contexts, read and written through
/// the stores `S` of its unit, under the lock the unit holds on the article, or through the stores
/// of the read transaction of its preview: the lines of the recipes that hold it, which Recipes
/// keeps, and the packaging of the products on the channels it is, which Profitability keeps. A
/// port beside the stores, as `ArticleComponents` is: the app crate composes it, so that
/// Purchasing never names either context.
pub trait WhatFollowsADose<S> {
    type Error;

    /// The lines of the recipes that hold the article, in no order that is promised.
    fn components_holding(
        &self,
        stores: &mut S,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<ComponentToDose>, Self::Error>>;

    /// The packaging of the products on the channels that the article is, in no order that is
    /// promised.
    fn packaging_of(
        &self,
        stores: &mut S,
        article_id: ArticleId,
    ) -> impl Future<Output = Result<Vec<PackagingToDose>, Self::Error>>;

    /// Gives each line its quantity, every other field of it kept, and records the change of each
    /// in the entries of the unit, as Recipes journals the change of the quantity of a component.
    fn requantify_components(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        quantities: &[(ComponentId, Quantity)],
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Gives each packaging its quantity per piece, and records the change of each in the entries
    /// of the unit, as Profitability journals the change of the quantity of a packaging.
    fn requantify_packaging(
        &self,
        stores: &mut S,
        entries: &mut Entries,
        quantities: &[(PackagingId, Ratio)],
    ) -> impl Future<Output = Result<(), Self::Error>>;
}

/// An article as a change of its dose reads it: the article, its offers and its variants, the
/// lines of the recipes that hold it, its packaging, and the channels it is sold on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleToDose {
    pub article: Article,
    pub offers: Vec<Offer>,
    pub variants: Vec<Variant>,
    pub components: Vec<ComponentToDose>,
    pub packaging: Vec<PackagingToDose>,
    pub sold_on: Vec<NamedChannel>,
}

/// What a change of dose is judged by, read outside any write unit at one time, so that a preview
/// takes no lock of writing. The app crate composes it on the stores of one read transaction
/// (`read_article_to_dose`).
pub trait ArticleDoseReading {
    type Error;

    /// The article and what follows its dose, as `read_article_to_dose` reads them; none when no
    /// article has the identifier.
    fn article_to_dose(
        &self,
        id: ArticleId,
    ) -> impl Future<Output = Result<Option<ArticleToDose>, Self::Error>>;
}

/// Reads what a change of dose is judged by through the stores it is given: the article for a
/// change with its offers and its variants, then the lines that hold it, its packaging and the
/// channels it is sold on. A change reads it in its unit, and what answers `ArticleDoseReading` in
/// a read transaction, so that a preview reads what the change reads.
pub async fn read_article_to_dose<S, E, F, C>(
    stores: &mut S,
    (follows, sales): (&F, &C),
    id: ArticleId,
) -> Result<Option<ArticleToDose>, E>
where
    S: ArticleRepository<Error = E> + OfferRepository<Error = E>,
    F: WhatFollowsADose<S, Error = E>,
    C: ArticleSales<S, Error = E>,
{
    let Some((article, offers, variants)) = article_for_change_with_its_offers(stores, id).await?
    else {
        return Ok(None);
    };
    let components = follows.components_holding(stores, id).await?;
    let packaging = follows.packaging_of(stores, id).await?;
    let sold_on = sales.channels_selling_article(stores, id).await?;
    Ok(Some(ArticleToDose {
        article,
        offers,
        variants,
        components,
        packaging,
        sold_on,
    }))
}

/// What changing the dose of an article goes through: the write unit, what follows a dose in the
/// other contexts, and where the article is sold, both asked through the stores of the unit.
pub struct ChangeArticleDosePorts<'a, U, F, C> {
    pub writes: &'a U,
    pub follows: &'a F,
    pub sales: &'a C,
}

/// The article whose dose a person changes, the dose asked, and who changes it, as the change
/// journal names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeArticleDoseRequest {
    pub article_id: ArticleId,
    pub asked: DoseAsked,
    pub actor: Actor,
}

type Dosing = Result<ArticleDose, Refusal<ChangeArticleDoseOutcome>>;

/// What a change of dose did, and the write it is, which its undo names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoseChanged {
    pub dose: ArticleDose,
    pub write: WriteId,
}

/// Changes the unit an article is dosed in, with the weights given, and what follows it, all as
/// one unit with an entry for each change (CPT-6): the article first, the lead of the write, which
/// Activité tells it by, then each offer whose pack is rewritten, each line of a recipe whose
/// quantity is, as Recipes journals it, and each packaging whose quantity per piece is, as
/// Profitability journals it; so that its undo, the latest first, gives the packaging and the
/// lines back before the article its unit. What still converts stays as typed. What the change is
/// judged by is read in the unit (`read_article_to_dose`), the article for a change, and judged as
/// `preview_article_dose` judges it; a packaging left without a value is refused besides, as its
/// quantity per piece is counted in the unit of its article. Gives what the change did.
pub async fn change_article_dose<U, F, C>(
    ports: ChangeArticleDosePorts<'_, U, F, C>,
    request: ChangeArticleDoseRequest,
) -> Result<Result<DoseChanged, Refusal<ChangeArticleDoseOutcome>>, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error> + OfferRepository<Error = U::Error>,
    F: WhatFollowsADose<U::Stores, Error = U::Error>,
    C: ArticleSales<U::Stores, Error = U::Error>,
{
    let ChangeArticleDoseRequest {
        article_id,
        asked,
        actor,
    } = request;
    let (follows, sales) = (ports.follows, ports.sales);
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let read = read_article_to_dose(stores, (follows, sales), article_id).await?;
        let dose = match judged_asked(read, article_id, &asked) {
            Ok(dose) => dose,
            Err(refusal) => return Ok(Outcome::Undo(Err(refusal))),
        };
        let without = dose.packaging_without_a_value();
        if !without.is_empty() {
            return Ok(Outcome::Undo(Err(Refusal {
                outcome: ChangeArticleDoseOutcome::PackagingWithoutAValue { packaging: without },
                message: format!(
                    "the article \"{}\" packs products on channels: give each packaging its quantity per piece in the new unit, which no weight converts",
                    dose.before.name().value()
                ),
            })));
        }
        match stores.replace_article(&dose.after).await? {
            ArticleReplacement::Replaced => {}
            ArticleReplacement::NameAlreadyUsed | ArticleReplacement::UnknownArticle => {
                return Ok(Outcome::Undo(Err(Refusal {
                    outcome: ChangeArticleDoseOutcome::UnknownArticle,
                    message: unknown_article_message(article_id),
                })));
            }
        }
        let id = article_id.to_string();
        entries.record_lead(JOURNALED_ARTICLE.changed(
            id,
            &dose.changed_fields,
            &dose.before,
            &dose.after,
        ));
        let to_replace = dose
            .offers
            .iter()
            .filter(|dosed| dosed.fate.is_rewritten())
            .map(|dosed| OfferReplacement {
                before: dosed.before.clone(),
                after: dosed.after.clone(),
                changed_fields: vec![OfferField::PackSize],
            })
            .collect();
        let offers = OffersToWrite {
            to_replace,
            ..OffersToWrite::default()
        };
        write_with_their_entries(stores, entries, &offers).await?;
        let components: Vec<(ComponentId, Quantity)> = dose
            .components
            .iter()
            .filter(|dosed| dosed.fate.is_rewritten())
            .map(|dosed| (dosed.component.id, dosed.quantity.clone()))
            .collect();
        if !components.is_empty() {
            follows
                .requantify_components(stores, entries, &components)
                .await?;
        }
        let packaging: Vec<(PackagingId, Ratio)> = dose
            .packaging
            .iter()
            .filter(|dosed| dosed.fate.is_rewritten())
            .map(|dosed| (dosed.packaging.id, dosed.quantity_per_piece.clone()))
            .collect();
        if !packaging.is_empty() {
            follows
                .requantify_packaging(stores, entries, &packaging)
                .await?;
        }
        let write = entries
            .write()
            .unwrap_or_else(|| panic!("A change of dose records its article first."));
        Ok(Outcome::Commit(Ok(DoseChanged { dose, write })))
    };
    ports.writes.run(&actor, work).await
}

/// The change of dose a person previews: the article and the dose asked. A read, which names no
/// actor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewArticleDoseRequest {
    pub article_id: ArticleId,
    pub asked: DoseAsked,
}

/// What `change_article_dose` would do, read outside any write unit (`ArticleDoseReading`) and
/// judged as the change judges it: it writes nothing and takes no lock of writing. A packaging
/// left without a value is not refused here: the preview says it, and the change refuses it.
pub async fn preview_article_dose<R: ArticleDoseReading>(
    reading: &R,
    request: PreviewArticleDoseRequest,
) -> Result<Dosing, R::Error> {
    let PreviewArticleDoseRequest { article_id, asked } = request;
    let read = reading.article_to_dose(article_id).await?;
    Ok(judged_asked(read, article_id, &asked))
}

/// The article read judged with the dose asked, the refusal of the domain as the outcome of this
/// use case.
fn judged_asked(read: Option<ArticleToDose>, id: ArticleId, asked: &DoseAsked) -> Dosing {
    let Some(read) = read else {
        return Err(Refusal {
            outcome: ChangeArticleDoseOutcome::UnknownArticle,
            message: unknown_article_message(id),
        });
    };
    let held = HeldByTheArticle {
        offers: &read.offers,
        variants: &read.variants,
        components: &read.components,
        packaging: &read.packaging,
        sold_on: &read.sold_on,
    };
    dosed_again(&read.article, held, asked).map_err(|refusal| Refusal {
        outcome: ChangeArticleDoseOutcome::Dose(refusal.outcome),
        message: refusal.message,
    })
}

/// A line of an invoice still to review that holds the article whose dose changes, as its
/// recording will check it in the new unit (CPT-6, decided by Bram on 2026-12-23): the invoice,
/// the line, and what its pack lacks to be counted in the new unit, `None` when it converts with
/// the weights of the article after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceLineDosed {
    pub invoice_id: InvoiceId,
    pub line_id: InvoiceLineId,
    pub missing: Option<PackDoesNotConvert>,
}

/// The lines of the invoices given that hold the article of the dose, in the order of the
/// invoices and of their lines, each checked as `record_invoice` checks it once the dose is
/// changed: a line linked to an offer, its pack against the offer's after the change; a line
/// linked to the article to gain an offer of it, the pack it gains in the unit of the article, then
/// its pack printed against the one it gains.
pub fn invoice_lines_after_the_dose(
    dose: &ArticleDose,
    invoices: &[Invoice],
) -> Vec<InvoiceLineDosed> {
    let offers: Vec<Offer> = dose
        .offers
        .iter()
        .map(|dosed| dosed.after.clone())
        .collect();
    let article = &dose.after;
    let mut dosed = Vec::new();
    for invoice in invoices {
        for line in invoice.lines() {
            let missing = match line.link() {
                InvoiceLineLink::Offer { offer_id, .. } => {
                    let Some(offer) = offers.iter().find(|offer| offer.id() == *offer_id) else {
                        continue;
                    };
                    let line_pack = line_pack_for(line.pack_name(), offer, &offers);
                    line_packs_in_one(article, offer.pack().size(), line_pack.as_ref()).err()
                }
                InvoiceLineLink::Article {
                    article_id, pack, ..
                } if *article_id == article.id() => {
                    let unit = line.pack_name().and_then(pack_of_a_unit);
                    let named = line_pack_named(line.pack_name(), &offers);
                    let line_pack = unit
                        .as_ref()
                        .or(named.as_ref())
                        .filter(|size| *size != pack.size());
                    pack_in_the_unit_of(article, pack.size())
                        .and_then(|_| line_packs_in_one(article, pack.size(), line_pack))
                        .err()
                }
                _ => continue,
            };
            dosed.push(InvoiceLineDosed {
                invoice_id: invoice.id(),
                line_id: line.id(),
                missing,
            });
        }
    }
    dosed
}
