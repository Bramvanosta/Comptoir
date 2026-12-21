//! The lines of an invoice matched by the core (CPT-29.3): the reading proposes, the core decides
//! (decisions.md, "The reading of a sheet proposes"). When a reading is kept, and when another
//! supplier is chosen, the core finds the supplier by the name proposed and links each line, by the
//! label of a line of that supplier confirmed by an invoice recorded, else by the article proposed
//! and its offer at that supplier whose pack the line's converts to; a discount is left. The person
//! then links a line to an offer of that supplier or to an article without one, marks it to create
//! with its article and its first offer, or leaves it. Each runs in a write unit and keeps what it
//! writes outside the change journal, as every write of an invoice before its recording
//! (decisions.md, "The choices of the tickets of M5", 2).

use std::future::Future;

use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Name, Quantity, Refusal, Unit};

use super::article_ports::ArticleRepository;
use super::invoice_ports::InvoiceRepository;
use super::invoices::{INVOICE_RECORDED, outside_the_journal, unknown_invoice_message};
use super::offer_ports::OfferRepository;
use crate::domain::article::{Article, ArticleId, ArticleType};
use crate::domain::invoice::{Invoice, InvoiceId, InvoiceLine, InvoiceLineId};
use crate::domain::invoice_line_link::{
    ArticleFound, ArticleToCreate, InvoiceLineLink, LabelConfirmed, LabelConfirmedId, LabelLink,
    LeftBy, LinkedBy, VariantOfALine, line_converts_to, link_proposed, offer_converting,
    offers_of_the_supplier, variant_named,
};
use crate::domain::invoice_line_price::{
    line_pack_for, line_pack_named, line_packs_in_one, line_packs_in_one_with, pack_of_a_unit,
};
use crate::domain::named;
use crate::domain::offer::{Offer, OfferId};
use crate::domain::offer_details::{OfferDetail, OfferDetails};
use crate::domain::offer_price::{PackDoesNotConvert, pack_in_the_unit_of};
use crate::domain::pack::{Pack, PackDefinitionOutcome, PackDescription};
use crate::domain::supplier::{Supplier, SupplierId};
use crate::domain::variant::{Variant, VariantId};

/// What the matching of the lines of an invoice reads inside its unit, a port of the stores: the
/// supplier and the article of a name, as names compare, whatever the case of their letters, and
/// the labels confirmed of a supplier. Its methods name what they read, so that one type of stores
/// implements the ports of every object.
pub trait InvoiceLineMatching {
    type Error;

    /// The supplier whose name is this one, whatever the case of its letters.
    fn supplier_by_name(
        &mut self,
        name: &Name,
    ) -> impl Future<Output = Result<Option<Supplier>, Self::Error>>;

    /// The article whose name is this one, whatever the case of its letters.
    fn article_by_name(
        &mut self,
        name: &Name,
    ) -> impl Future<Output = Result<Option<Article>, Self::Error>>;

    /// The labels confirmed for the supplier by the invoices recorded, in no order that is
    /// promised: one per label.
    fn labels_confirmed_for(
        &mut self,
        supplier_id: SupplierId,
    ) -> impl Future<Output = Result<Vec<LabelConfirmed>, Self::Error>>;

    /// The label confirmed of the identifier, as it is now; none when no label has it.
    fn find_label_confirmed_for_change(
        &mut self,
        id: LabelConfirmedId,
    ) -> impl Future<Output = Result<Option<LabelConfirmed>, Self::Error>>;

    /// Keeps the label confirmed in the place of the one of its identifier, or adds it: the
    /// recording that writes it reads the labels of the supplier first, so that a supplier has one
    /// per label (CPT-29.4).
    fn keep_label_confirmed(
        &mut self,
        label: &LabelConfirmed,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Removes the label confirmed, and says whether it did: `false` when none has the
    /// identifier.
    fn remove_label_confirmed(
        &mut self,
        id: LabelConfirmedId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The link of a line the matching keeps: an article the person marked to create, or a line the
/// person left; another supplier chosen matches every other line again (decisions.md, "The lines
/// matched by the core").
fn kept_by_the_person(line: &InvoiceLine) -> Option<InvoiceLineLink> {
    match line.link() {
        kept @ (InvoiceLineLink::ToCreate(_) | InvoiceLineLink::Left { by: LeftBy::Person }) => {
            Some(kept.clone())
        }
        _ => None,
    }
}

/// The invoice with its supplier, the one it has or else the one of the name proposed, none to
/// choose, and each of its lines linked as the core proposes (`link_proposed`): every line to
/// link without a supplier, but those the person keeps (`kept_by_the_person`).
pub(super) async fn matched<S, E>(stores: &mut S, invoice: &Invoice) -> Result<Invoice, E>
where
    S: InvoiceLineMatching<Error = E> + OfferRepository<Error = E> + ArticleRepository<Error = E>,
{
    let supplier_id = match invoice.supplier_id() {
        Some(supplier_id) => Some(supplier_id),
        None => match invoice
            .supplier_proposed()
            .and_then(|name| Name::parse(name, named::OF_A_SUPPLIER).ok())
        {
            Some(name) => stores.supplier_by_name(&name).await?.map(|s| s.id()),
            None => None,
        },
    };
    let Some(supplier_id) = supplier_id else {
        let links = invoice
            .lines()
            .iter()
            .map(|line| kept_by_the_person(line).unwrap_or(InvoiceLineLink::ToLink))
            .collect();
        return Ok(invoice.matched(None, links));
    };
    let labels = stores.labels_confirmed_for(supplier_id).await?;
    let mut links = Vec::with_capacity(invoice.lines().len());
    for line in invoice.lines() {
        if let Some(kept) = kept_by_the_person(line) {
            links.push(kept);
            continue;
        }
        // A line without a label is matched by none.
        let label = labels
            .iter()
            .filter(|_| !line.label().is_empty())
            .find(|confirmed| confirmed.label == line.label())
            .map(|confirmed| confirmed.link);
        let label = match label {
            Some(LabelLink::Offer(offer_id)) => {
                still_linking(stores, supplier_id, line, offer_id).await?
            }
            other => other,
        };
        let proposed = match line
            .article_proposed()
            .and_then(|name| Name::parse(name, named::OF_AN_ARTICLE).ok())
        {
            Some(name) => match stores.article_by_name(&name).await? {
                Some(article) => {
                    let offers = stores.list_offers_of_article(article.id()).await?;
                    let variants = stores.list_variants_of_article(article.id()).await?;
                    Some(ArticleFound {
                        article,
                        offers,
                        variants,
                    })
                }
                None => None,
            },
            None => None,
        };
        links.push(link_proposed(line, supplier_id, label, proposed.as_ref()));
    }
    Ok(invoice.matched(Some(supplier_id), links))
}

/// The link of a label to an offer, while the offer is still of the supplier and the line's pack
/// converts to its pack; none otherwise, the line matched as if its label were not confirmed.
async fn still_linking<S, E>(
    stores: &mut S,
    supplier_id: SupplierId,
    line: &InvoiceLine,
    offer_id: OfferId,
) -> Result<Option<LabelLink>, E>
where
    S: OfferRepository<Error = E> + ArticleRepository<Error = E>,
{
    let Some(offer) = stores.find_offer_for_change(offer_id).await? else {
        return Ok(None);
    };
    if offer.supplier_id() != supplier_id {
        return Ok(None);
    }
    let Some(article) = stores.find_article_for_change(offer.article_id()).await? else {
        return Ok(None);
    };
    let offers = stores.list_offers_of_article(article.id()).await?;
    let found = ArticleFound {
        article,
        offers,
        variants: Vec::new(),
    };
    Ok(line_converts_to(line, &offer, &found).then_some(LabelLink::Offer(offer_id)))
}

/// Why linking, creating or leaving a line of an invoice is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkInvoiceLineOutcome {
    /// `unknown_invoice`: no invoice has the identifier.
    UnknownInvoice,
    /// `unknown_invoice_line`: the invoice has no line of the identifier.
    UnknownInvoiceLine,
    /// `invoice_recorded`: the invoice is recorded.
    InvoiceRecorded,
    /// `supplier_missing`: the invoice has no supplier, to choose before its lines are linked.
    SupplierMissing,
    /// `unknown_offer`: no offer has the identifier.
    UnknownOffer,
    /// `unknown_article`: no article has the identifier.
    UnknownArticle,
    /// `offer_of_another_supplier`: the offer is not of the invoice's supplier.
    OfferOfAnotherSupplier,
    /// `pack_does_not_convert`: the line's pack does not convert to the pack of the offer, or to
    /// the unit of the article: the conversion the article lacks.
    PackDoesNotConvert(PackDoesNotConvert),
    /// `pack_size_missing`: the article has no offer of the supplier and the line's pack says no
    /// size, which the person gives.
    PackSizeMissing,
    /// `invalid_pack_size` or `invalid_pack_name`: the pack of the offer to gain or to create is
    /// not one.
    InvalidPack(PackDefinitionOutcome),
    /// `invalid_name`: the text is not the name of an article.
    InvalidName,
    /// `name_already_used`: an article has the name, whatever the case of its letters, or another
    /// line of the invoice creates one of it of another type or unit, or in the same pack; the
    /// commands say `article_name_already_used`, as they say a name used on the creation of an
    /// article (CPT-29.14).
    NameAlreadyUsed,
    /// `invalid_note`: the note of the offer is not one line of 120 characters at most.
    InvalidNote,
    /// `invalid_brand`, `invalid_range` or `invalid_label`: a detail of the offer is not one line
    /// of 60 characters at most.
    InvalidDetail(OfferDetail),
    /// `invalid_variant_name`: the text is not the name of a variant.
    InvalidVariantName,
    /// `variant_required`: the article has variants, and the line names none of them; or it has
    /// offers without variants, and the line names the variant of its own offer alone, not the
    /// one its offers go into.
    VariantRequired,
    /// `unknown_variant`: the variant is not one of the variants of the article.
    UnknownVariant,
    /// `variant_name_already_used`: the first two variants of an article have one name, whatever
    /// the case of its letters.
    VariantNameAlreadyUsed,
}

impl LinkInvoiceLineOutcome {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::UnknownInvoice => "unknown_invoice",
            Self::UnknownInvoiceLine => "unknown_invoice_line",
            Self::InvoiceRecorded => "invoice_recorded",
            Self::SupplierMissing => "supplier_missing",
            Self::UnknownOffer => "unknown_offer",
            Self::UnknownArticle => "unknown_article",
            Self::OfferOfAnotherSupplier => "offer_of_another_supplier",
            Self::PackDoesNotConvert(_) => "pack_does_not_convert",
            Self::PackSizeMissing => "pack_size_missing",
            Self::InvalidPack(PackDefinitionOutcome::InvalidPackSize) => "invalid_pack_size",
            Self::InvalidPack(PackDefinitionOutcome::InvalidPackName) => "invalid_pack_name",
            Self::InvalidName => "invalid_name",
            Self::NameAlreadyUsed => "name_already_used",
            Self::InvalidNote => "invalid_note",
            Self::InvalidDetail(OfferDetail::Brand) => "invalid_brand",
            Self::InvalidDetail(OfferDetail::Range) => "invalid_range",
            Self::InvalidDetail(_) => "invalid_label",
            Self::InvalidVariantName => "invalid_variant_name",
            Self::VariantRequired => "variant_required",
            Self::UnknownVariant => "unknown_variant",
            Self::VariantNameAlreadyUsed => "variant_name_already_used",
        }
    }
}

/// What linking, creating or leaving a line goes through: the write unit.
pub struct LinkInvoiceLinePorts<'a, U> {
    pub writes: &'a U,
}

/// What a line is linked to by the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineLinkedTo {
    /// An offer of the invoice's supplier.
    Offer(OfferId),
    /// An article of the station: its offer at the invoice's supplier whose pack the line's
    /// converts to, or, when it has none of that supplier, an offer to gain in the line's pack,
    /// of the size given, or else of the size the line's pack says (a unit, or the pack of an
    /// offer of the article of that name); in the variant given, which an article with variants
    /// asks (CPT-20 of the acceptance of 0.3.0-rc.2).
    Article {
        article_id: ArticleId,
        pack_size: Option<Quantity>,
        variant: Option<VariantGiven>,
    },
}

/// The variant of an article a person links a line to, each name as typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantGiven {
    /// One the article has.
    Existing(VariantId),
    /// One to add at the recording, or the one of that name the article has.
    New(String),
    /// The first variants of an article without variants: the one its offers go into, and the
    /// line's.
    FirstVariants {
        of_its_offers: String,
        of_the_line: String,
    },
}

/// The line of an invoice a person links, what to, and who links it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkInvoiceLineRequest {
    pub invoice_id: InvoiceId,
    pub line_id: InvoiceLineId,
    pub to: LineLinkedTo,
    pub actor: Actor,
}

/// The line of an invoice a person marks to create with its article and its first offer at the
/// invoice's supplier, in the line's pack of the size given, and who marks it. A name another line
/// creates, of the same type and unit, gives that article another offer in this line's pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkInvoiceLineToCreateRequest {
    pub invoice_id: InvoiceId,
    pub line_id: InvoiceLineId,
    /// As typed.
    pub name: String,
    pub article_type: ArticleType,
    /// The unit it is dosed in.
    pub unit: Unit,
    /// The size of the pack of its first offer, the line's pack: 500 g for a pot.
    pub pack_size: Quantity,
    /// The container of that pack as typed, an empty text for none (`sac`); none for the one the
    /// line gives (`pack_of_the_line`).
    pub pack_name: Option<String>,
    /// The note of its offer as typed (`Réf. 12345`), an empty text for none.
    pub note: Option<String>,
    /// The variant its offer belongs to, as typed, an empty text for none (CPT-20 of the
    /// acceptance of 0.3.0-rc.2).
    pub variant: Option<String>,
    /// The brand, the range and the label of its offer as typed, an empty text for none.
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    pub actor: Actor,
}

/// The line of an invoice a person leaves, and who leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaveInvoiceLineRequest {
    pub invoice_id: InvoiceId,
    pub line_id: InvoiceLineId,
    pub actor: Actor,
}

type Linking = Result<Invoice, Refusal<LinkInvoiceLineOutcome>>;

fn refusal(outcome: LinkInvoiceLineOutcome, message: String) -> Refusal<LinkInvoiceLineOutcome> {
    Refusal { outcome, message }
}

fn pack_does_not_convert(
    PackDoesNotConvert { from, to }: PackDoesNotConvert,
    what: &str,
) -> Refusal<LinkInvoiceLineOutcome> {
    refusal(
        LinkInvoiceLineOutcome::PackDoesNotConvert(PackDoesNotConvert { from, to }),
        format!("the pack of the line does not convert to {what}: from {from} to {to}"),
    )
}

/// The invoice and the line, read for a change: or the refusal of an identifier none has, or of a
/// recorded invoice.
async fn invoice_and_line<S: InvoiceRepository>(
    stores: &mut S,
    invoice_id: InvoiceId,
    line_id: InvoiceLineId,
) -> Result<Result<(Invoice, InvoiceLine), Refusal<LinkInvoiceLineOutcome>>, S::Error> {
    let Some(invoice) = stores.find_invoice_for_change(invoice_id).await? else {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::UnknownInvoice,
            unknown_invoice_message(invoice_id),
        )));
    };
    if invoice.state().is_recorded() {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::InvoiceRecorded,
            INVOICE_RECORDED.to_string(),
        )));
    }
    let Some(line) = invoice.line(line_id).cloned() else {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::UnknownInvoiceLine,
            format!("the invoice has no line of the identifier {line_id}"),
        )));
    };
    Ok(Ok((invoice, line)))
}

fn supplier_of(invoice: &Invoice) -> Result<SupplierId, Refusal<LinkInvoiceLineOutcome>> {
    invoice.supplier_id().ok_or_else(|| {
        refusal(
            LinkInvoiceLineOutcome::SupplierMissing,
            "the invoice has no supplier: choose it before its lines are linked".to_string(),
        )
    })
}

/// The pack of an offer the line gives to an article, of the size given: the container the
/// reading proposed, else the line's pack name unless it is a unit.
fn pack_of_the_line(
    line: &InvoiceLine,
    size: Quantity,
) -> Result<Pack, Refusal<LinkInvoiceLineOutcome>> {
    let name = line
        .proposal()
        .and_then(|proposal| proposal.pack_name.as_deref())
        .or_else(|| {
            line.pack_name()
                .filter(|name| pack_of_a_unit(name).is_none())
        })
        .map(str::to_string);
    pack_named(size, name)
}

/// A pack of the size and of the name given, or the refusal of either.
fn pack_named(
    size: Quantity,
    name: Option<String>,
) -> Result<Pack, Refusal<LinkInvoiceLineOutcome>> {
    Pack::define(PackDescription { size, name }).map_err(|refused| {
        refusal(
            LinkInvoiceLineOutcome::InvalidPack(refused.outcome),
            refused.message,
        )
    })
}

/// Keeps the invoice with the line linked so, outside the change journal; or the refusal of an
/// identifier no invoice has any longer.
async fn kept_linked<S: InvoiceRepository>(
    stores: &mut S,
    entries: &mut Entries,
    invoice: &Invoice,
    line_id: InvoiceLineId,
    link: InvoiceLineLink,
) -> Result<Outcome<Linking>, S::Error> {
    let Some(linked) = invoice.with_line_linked(line_id, link) else {
        return Ok(Outcome::Undo(Err(refusal(
            LinkInvoiceLineOutcome::UnknownInvoiceLine,
            format!("the invoice has no line of the identifier {line_id}"),
        ))));
    };
    if !stores.replace_invoice(&linked).await? {
        return Ok(Outcome::Undo(Err(refusal(
            LinkInvoiceLineOutcome::UnknownInvoice,
            unknown_invoice_message(linked.id()),
        ))));
    }
    Ok(outside_the_journal(entries, Ok(linked)))
}

/// The link of a line to an offer the person chose: an offer of the invoice's supplier whose pack
/// the line's converts to.
async fn link_to_offer<S, E>(
    stores: &mut S,
    supplier_id: SupplierId,
    line: &InvoiceLine,
    offer_id: OfferId,
) -> Result<Result<InvoiceLineLink, Refusal<LinkInvoiceLineOutcome>>, E>
where
    S: OfferRepository<Error = E> + ArticleRepository<Error = E>,
{
    let Some(offer) = stores.find_offer_for_change(offer_id).await? else {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::UnknownOffer,
            format!("no offer has the identifier {offer_id}"),
        )));
    };
    if offer.supplier_id() != supplier_id {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::OfferOfAnotherSupplier,
            "the offer is of another supplier than the invoice's".to_string(),
        )));
    }
    let Some(article) = stores.find_article_for_change(offer.article_id()).await? else {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::UnknownOffer,
            format!("no offer has the identifier {offer_id}"),
        )));
    };
    let offers = stores.list_offers_of_article(article.id()).await?;
    let line_pack = line_pack_for(line.pack_name(), &offer, &offers);
    Ok(
        match line_packs_in_one(&article, offer.pack().size(), line_pack.as_ref()) {
            Ok(_) => Ok(InvoiceLineLink::Offer {
                offer_id,
                by: LinkedBy::Person,
            }),
            Err(missing) => Err(pack_does_not_convert(missing, "the pack of the offer")),
        },
    )
}

/// The link of a line to an article the person chose: its offer at the supplier whose pack the
/// line's converts to; or, when it has no offer of the supplier, an offer to gain in the line's
/// pack, which converts to its unit.
async fn link_to_article<S, E>(
    stores: &mut S,
    supplier_id: SupplierId,
    line: &InvoiceLine,
    article_id: ArticleId,
    pack_size: Option<Quantity>,
    variant: Option<&VariantGiven>,
) -> Result<Result<InvoiceLineLink, Refusal<LinkInvoiceLineOutcome>>, E>
where
    S: OfferRepository<Error = E> + ArticleRepository<Error = E>,
{
    let Some(article) = stores.find_article_for_change(article_id).await? else {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::UnknownArticle,
            format!("no article has the identifier {article_id}"),
        )));
    };
    let offers = stores.list_offers_of_article(article_id).await?;
    let variants = stores.list_variants_of_article(article_id).await?;
    let variant = match variant_of_the_link(variant, &variants, !offers.is_empty()) {
        Ok(variant) => variant,
        Err(refused) => return Ok(Err(refused)),
    };
    // The offers the line may price: those of its variant, none of a variant to add.
    let considered: Vec<Offer> = match &variant {
        None => offers.clone(),
        Some(VariantOfALine::Existing(id)) => offers
            .iter()
            .filter(|offer| offer.variant_id() == Some(*id))
            .cloned()
            .collect(),
        Some(_) => Vec::new(),
    };
    let of_the_supplier = offers_of_the_supplier(&considered, supplier_id);
    if let Some(first) = of_the_supplier.first() {
        return Ok(
            match offer_converting(line, supplier_id, &article, &considered) {
                Some(offer) => Ok(InvoiceLineLink::Offer {
                    offer_id: offer.id(),
                    by: LinkedBy::Person,
                }),
                None => {
                    let line_pack = line_pack_for(line.pack_name(), first, &considered);
                    let missing =
                        line_packs_in_one(&article, first.pack().size(), line_pack.as_ref())
                            .err()
                            .unwrap_or_else(|| panic!("An offer converts that none converted."));
                    Err(pack_does_not_convert(
                        missing,
                        "the pack of an offer of the supplier",
                    ))
                }
            },
        );
    }
    let Some(size) = pack_size.or_else(|| line_pack_named(line.pack_name(), &offers)) else {
        return Ok(Err(refusal(
            LinkInvoiceLineOutcome::PackSizeMissing,
            "the pack of the line says no size: give the size of the offer it gains".to_string(),
        )));
    };
    let pack = match pack_of_the_line(line, size) {
        Ok(pack) => pack,
        Err(refused) => return Ok(Err(refused)),
    };
    if let Err(missing) = pack_in_the_unit_of(&article, pack.size()) {
        return Ok(Err(pack_does_not_convert(
            missing,
            "the unit of the article",
        )));
    }
    let unit_printed = line.pack_name().and_then(pack_of_a_unit);
    if let Err(missing) = line_packs_in_one(&article, pack.size(), unit_printed.as_ref()) {
        return Ok(Err(pack_does_not_convert(missing, "the pack given")));
    }
    Ok(Ok(InvoiceLineLink::Article {
        article_id,
        pack,
        variant,
    }))
}

/// The variant of the article a line is linked to, from the one given (CPT-20 of the acceptance
/// of 0.3.0-rc.2): an article with variants asks one, of its own or a new name, one of a name it
/// has being that one; an article without variants takes none, or the first variants: its offers
/// into one, the line's into the other, a single one when it has no offer.
fn variant_of_the_link(
    given: Option<&VariantGiven>,
    variants: &[Variant],
    has_offers: bool,
) -> Result<Option<VariantOfALine>, Refusal<LinkInvoiceLineOutcome>> {
    let named = |text: &str| {
        Name::parse(text, named::OF_A_VARIANT)
            .map_err(|refused| refusal(LinkInvoiceLineOutcome::InvalidVariantName, refused.message))
    };
    let unknown = |id: VariantId| {
        refusal(
            LinkInvoiceLineOutcome::UnknownVariant,
            format!("the article has no variant with the identifier {id}"),
        )
    };
    if !variants.is_empty() {
        let name = match given {
            None => {
                return Err(refusal(
                    LinkInvoiceLineOutcome::VariantRequired,
                    "the article has variants: the line names one of them, or a new one"
                        .to_string(),
                ));
            }
            Some(VariantGiven::Existing(id)) => {
                return match variants.iter().find(|variant| variant.id() == *id) {
                    Some(_) => Ok(Some(VariantOfALine::Existing(*id))),
                    None => Err(unknown(*id)),
                };
            }
            Some(
                VariantGiven::New(name)
                | VariantGiven::FirstVariants {
                    of_the_line: name, ..
                },
            ) => named(name)?,
        };
        return Ok(Some(match variant_named(variants, &name) {
            Some(variant) => VariantOfALine::Existing(variant.id()),
            None => VariantOfALine::New(name),
        }));
    }
    match given {
        None => Ok(None),
        Some(VariantGiven::Existing(id)) => Err(unknown(*id)),
        Some(VariantGiven::New(_)) if has_offers => Err(refusal(
            LinkInvoiceLineOutcome::VariantRequired,
            "the article has offers without variants: name the variant they go into".to_string(),
        )),
        Some(VariantGiven::New(name)) => Ok(Some(VariantOfALine::New(named(name)?))),
        Some(VariantGiven::FirstVariants {
            of_its_offers,
            of_the_line,
        }) => {
            let of_the_line = named(of_the_line)?;
            if !has_offers {
                return Ok(Some(VariantOfALine::New(of_the_line)));
            }
            let of_its_offers = named(of_its_offers)?;
            if of_its_offers.is_same_as(&of_the_line) {
                return Err(refusal(
                    LinkInvoiceLineOutcome::VariantNameAlreadyUsed,
                    "the two variants have one name".to_string(),
                ));
            }
            Ok(Some(VariantOfALine::FirstVariants {
                of_its_offers,
                of_the_line,
            }))
        }
    }
}

/// Links a line of an invoice not recorded to an offer of its supplier, or to an article of the
/// station (`LineLinkedTo`), as the person chose: refused `supplier_missing` before a supplier is
/// chosen, `offer_of_another_supplier`, `pack_does_not_convert`, `pack_size_missing`, and
/// `unknown_offer` or `unknown_article`. Nothing is journaled: nothing of the purchases is written
/// before the recording (CPT-29.4).
pub async fn link_invoice_line<U>(
    ports: LinkInvoiceLinePorts<'_, U>,
    request: LinkInvoiceLineRequest,
) -> Result<Linking, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + ArticleRepository<Error = U::Error>,
{
    let LinkInvoiceLineRequest {
        invoice_id,
        line_id,
        to,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let (invoice, line) = match invoice_and_line(stores, invoice_id, line_id).await? {
            Ok(found) => found,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        let supplier_id = match supplier_of(&invoice) {
            Ok(supplier_id) => supplier_id,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        let link = match &to {
            LineLinkedTo::Offer(offer_id) => {
                link_to_offer(stores, supplier_id, &line, *offer_id).await?
            }
            LineLinkedTo::Article {
                article_id,
                pack_size,
                variant,
            } => {
                link_to_article(
                    stores,
                    supplier_id,
                    &line,
                    *article_id,
                    pack_size.clone(),
                    variant.as_ref(),
                )
                .await?
            }
        };
        match link {
            Ok(link) => kept_linked(stores, entries, &invoice, line_id, link).await,
            Err(refused) => Ok(Outcome::Undo(Err(refused))),
        }
    };
    ports.writes.run(&actor, work).await
}

/// Marks a line of an invoice not recorded to create, at its recording, its article under a name
/// no article has, of its type and its unit, with its first offer at the invoice's supplier in the
/// line's pack of the size given, which converts to that unit, in the container and with the note
/// given: refused `supplier_missing`, `invalid_name`, `article_name_already_used` (also for the
/// name of an article another line of the invoice creates of another type or unit, or in the same
/// pack), `invalid_pack_size`, `invalid_pack_name`, `invalid_note` and `pack_does_not_convert`. A
/// name another line creates, of the same type and unit, in another pack, gives that article a
/// second offer (decisions.md, "The article a line proposes"). Nothing is journaled.
pub async fn mark_invoice_line_to_create<U>(
    ports: LinkInvoiceLinePorts<'_, U>,
    request: MarkInvoiceLineToCreateRequest,
) -> Result<Linking, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error> + InvoiceLineMatching<Error = U::Error>,
{
    let MarkInvoiceLineToCreateRequest {
        invoice_id,
        line_id,
        name,
        article_type,
        unit,
        pack_size,
        pack_name,
        note,
        variant,
        brand,
        range,
        label,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let (invoice, line) = match invoice_and_line(stores, invoice_id, line_id).await? {
            Ok(found) => found,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        if let Err(refused) = supplier_of(&invoice) {
            return Ok(Outcome::Undo(Err(refused)));
        }
        let name = match Name::parse(&name, named::OF_AN_ARTICLE) {
            Ok(name) => name,
            Err(refused) => {
                let outcome = LinkInvoiceLineOutcome::InvalidName;
                return Ok(Outcome::Undo(Err(refusal(outcome, refused.message))));
            }
        };
        if let Some(existing) = stores.article_by_name(&name).await? {
            let message = format!(
                "the name is already used by the article \"{}\"",
                existing.name().value()
            );
            let outcome = LinkInvoiceLineOutcome::NameAlreadyUsed;
            return Ok(Outcome::Undo(Err(refusal(outcome, message))));
        }
        let pack = match &pack_name {
            Some(typed) => pack_named(pack_size.clone(), Some(typed.clone())),
            None => pack_of_the_line(&line, pack_size.clone()),
        };
        let pack = match pack {
            Ok(pack) => pack,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        let details = match OfferDetails::define(OfferDetails {
            brand: brand.clone(),
            range: range.clone(),
            label: label.clone(),
            link: None,
            note: note.clone(),
        }) {
            Ok(details) => details,
            Err(refused) => {
                let outcome = match refused.outcome {
                    OfferDetail::Note | OfferDetail::Link => LinkInvoiceLineOutcome::InvalidNote,
                    detail => LinkInvoiceLineOutcome::InvalidDetail(detail),
                };
                return Ok(Outcome::Undo(Err(refusal(outcome, refused.message))));
            }
        };
        let variant = match variant.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(typed) => match Name::parse(typed, named::OF_A_VARIANT) {
                Ok(name) => Some(name),
                Err(refused) => {
                    let outcome = LinkInvoiceLineOutcome::InvalidVariantName;
                    return Ok(Outcome::Undo(Err(refusal(outcome, refused.message))));
                }
            },
        };
        let created_by_another = invoice.lines().iter().find_map(|other| match other.link() {
            InvoiceLineLink::ToCreate(to_create)
                if other.id() != line_id && to_create.name.is_same_as(&name) =>
            {
                Some((other, to_create))
            }
            _ => None,
        });
        if let Some((other, to_create)) = created_by_another {
            let message = if to_create.article_type != article_type || to_create.unit != unit {
                Some(format!(
                    "the name is already given to the article the line \"{}\" creates, of \
                     another type or unit",
                    other.label()
                ))
            } else if to_create.variant.is_some() != variant.is_some() {
                // One article has variants or none: every line of its name gives one, or none.
                Some(format!(
                    "the line \"{}\" creates the article {} variant",
                    other.label(),
                    if variant.is_some() {
                        "without a"
                    } else {
                        "with a"
                    }
                ))
            } else if to_create.pack.has_same_size_as(&pack)
                && match (&to_create.variant, &variant) {
                    (Some(first), Some(second)) => first.is_same_as(second),
                    _ => true,
                }
            {
                Some(format!(
                    "the line \"{}\" already creates the article in this pack",
                    other.label()
                ))
            } else {
                None
            };
            if let Some(message) = message {
                let outcome = LinkInvoiceLineOutcome::NameAlreadyUsed;
                return Ok(Outcome::Undo(Err(refusal(outcome, message))));
            }
        }
        let reference = unit.reference_quantity().unit();
        if let Err(refused) = pack.size().in_unit(reference, None) {
            let comptoir_kernel::QuantityOutcome::MissingConversion { from, to } = refused.outcome;
            let missing = PackDoesNotConvert { from, to };
            let refused = pack_does_not_convert(missing, "the unit of the article");
            return Ok(Outcome::Undo(Err(refused)));
        }
        let unit_printed = line.pack_name().and_then(pack_of_a_unit);
        if let Err(missing) = line_packs_in_one_with(&[], pack.size(), unit_printed.as_ref()) {
            let refused = pack_does_not_convert(missing, "the pack given");
            return Ok(Outcome::Undo(Err(refused)));
        }
        let link = InvoiceLineLink::ToCreate(ArticleToCreate {
            name,
            article_type,
            unit,
            variant,
            pack,
            brand: details.brand,
            range: details.range,
            label: details.label,
            note: details.note,
        });
        kept_linked(stores, entries, &invoice, line_id, link).await
    };
    ports.writes.run(&actor, work).await
}

/// The line of an invoice whose link a person undoes, and who undoes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlinkInvoiceLineRequest {
    pub invoice_id: InvoiceId,
    pub line_id: InvoiceLineId,
    pub actor: Actor,
}

/// Puts a line of an invoice not recorded back to link, whatever it was linked to: the undo of
/// "Créer et relier", which marked it to create its article (CPT-22 of the acceptance of
/// 0.3.0-rc.2). Nothing was created, since the article is created at the recording; the matching
/// does not link it again until the supplier is chosen again. Refused `unknown_invoice`,
/// `unknown_invoice_line` and `invoice_recorded`. Nothing is journaled, as nothing of an invoice is
/// before its recording.
pub async fn unlink_invoice_line<U>(
    ports: LinkInvoiceLinePorts<'_, U>,
    request: UnlinkInvoiceLineRequest,
) -> Result<Linking, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>,
{
    let UnlinkInvoiceLineRequest {
        invoice_id,
        line_id,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let invoice = match invoice_and_line(stores, invoice_id, line_id).await? {
            Ok((invoice, _)) => invoice,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        kept_linked(stores, entries, &invoice, line_id, InvoiceLineLink::ToLink).await
    };
    ports.writes.run(&actor, work).await
}

/// Leaves a line of an invoice not recorded: no article, counted in its totals alone, such as a
/// delivery charge. Nothing is journaled.
pub async fn leave_invoice_line<U>(
    ports: LinkInvoiceLinePorts<'_, U>,
    request: LeaveInvoiceLineRequest,
) -> Result<Linking, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: InvoiceRepository<Error = U::Error>,
{
    let LeaveInvoiceLineRequest {
        invoice_id,
        line_id,
        actor,
    } = request;
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        let invoice = match invoice_and_line(stores, invoice_id, line_id).await? {
            Ok((invoice, _)) => invoice,
            Err(refused) => return Ok(Outcome::Undo(Err(refused))),
        };
        let left = InvoiceLineLink::Left { by: LeftBy::Person };
        kept_linked(stores, entries, &invoice, line_id, left).await
    };
    ports.writes.run(&actor, work).await
}
