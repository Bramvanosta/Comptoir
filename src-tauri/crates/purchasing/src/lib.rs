//! Purchasing: what the tea room buys and from whom. The articles (an ingredient, a packaging or a
//! product resold as it is, dosed in a unit, with the weight of a piece and of a litre when they
//! are known), the suppliers, the offers that tie them in a pack, one of them the preferred offer
//! of its article, the dated purchase prices of an offer, and the unit price of an article. Its
//! application: the use cases that create, change, delete and read an article or a supplier, that
//! add, change, choose, delete and read the offers of an article and move one to another article
//! or preview that move,
//! that merge an article into another and preview that merge, that add, correct, remove and read
//! the prices of an offer, that read the unit prices of the articles today at the venue, and that
//! read the supplier report since a day and the purchases of one supplier, and that undo a write
//! from the change journal, each write with its entries in the change journal, and the ports they
//! read and write through.
//! The supplier invoices (M5): an invoice added to read from its file, what a reading by AI answers
//! of it read into its lines, corrected, listed, read with the price each line gives at the venue,
//! and discarded, kept outside the change journal until its recording; whether the venue is subject
//! to VAT is asked of Profitability through a port of its own (`VenueVat`); the file of an invoice
//! is read behind the AI port (`InvoiceFileReading`), given the names of the suppliers and of the
//! articles alone; the lines of an invoice are matched by the core, its supplier found by the name
//! proposed and each line linked by the label confirmed of a line of that supplier or by the
//! article proposed, its price brought to the pack of its offer, then linked, marked to create or
//! left by the person, its totals checked (`InvoiceLineMatching`); an invoice reviewed recorded in
//! one write from the source `invoice`, each price it gives a dated price of its offer whose source
//! is the invoice, the articles it creates and the labels of its lines confirmed for its supplier,
//! and that write undone at once, its undo undone in turn while the invoice is as the undo left it.
//! The real spending read from the invoices recorded: per supplier over a month, three or twelve,
//! and for one supplier its months and what is bought there most.
//! An article sold on a channel is neither deleted, made packaging nor dosed in a mass or a volume
//! (Q-1102), and one that packs a product on a channel is neither deleted nor stops being
//! packaging: where it is sold or packaging is asked of Profitability through a port of its own.
//! The unit an article is dosed in changes through a change of its dose alone, which previews and
//! writes what follows it in its offers, the lines of the recipes that hold it and the quantities
//! per piece of its packaging (CPT-6), asked of Recipes and Profitability through a port of its own
//! (`WhatFollowsADose`).

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::add_offer::{AddOfferOutcome, AddOfferPorts, AddOfferRequest, add_offer};
pub use application::add_offer_with_its_price::{
    AddOfferWithItsPriceOutcome, AddOfferWithItsPricePorts, FirstPrice, add_offer_with_its_price,
};
pub use application::add_purchase_price::{
    AddPurchasePriceOutcome, AddPurchasePricePorts, AddPurchasePriceRequest, add_purchase_price,
};
pub use application::add_purchase_prices::{
    AddPurchasePricesOutcome, AddPurchasePricesPorts, AddPurchasePricesRequest, PriceOfTheList,
    PriceOfTheListOutcome, add_purchase_prices,
};
pub use application::add_variant::{
    AddVariantOutcome, AddVariantPorts, AddVariantRequest, add_variant,
};
pub use application::article_ports::{
    ArticleAddition, ArticleReading, ArticleReplacement, ArticleRepository, ArticleUse,
    ArticleUses, ArticleUsesReading, ArticlesByIdentifier, ArticlesKeptFromDeletion,
    in_the_order_of_their_names,
};
pub use application::article_writes::ARTICLE_OBJECT_KIND;
pub use application::change_article::{
    ChangeArticleOutcome, ChangeArticlePorts, ChangeArticleRequest, change_article,
};
pub use application::change_article_dose::{
    ArticleDoseReading, ArticleToDose, ChangeArticleDoseOutcome, ChangeArticleDosePorts,
    ChangeArticleDoseRequest, DoseChanged, InvoiceLineDosed, PreviewArticleDoseRequest,
    WhatFollowsADose, change_article_dose, invoice_lines_after_the_dose, preview_article_dose,
    read_article_to_dose,
};
pub use application::change_offer::{
    ChangeOfferOutcome, ChangeOfferPorts, ChangeOfferRequest, ChangedOffer, change_offer,
};
pub use application::change_supplier::{
    ChangeSupplierOutcome, ChangeSupplierPorts, ChangeSupplierRequest, change_supplier,
};
pub use application::change_variant::{
    ChangeVariantOutcome, ChangeVariantPorts, ChangeVariantRequest, ChangedVariant, change_variant,
};
pub use application::choose_preferred_offer::{
    ChoosePreferredOfferOutcome, ChoosePreferredOfferPorts, ChoosePreferredOfferRequest,
    choose_preferred_offer,
};
pub use application::choose_variant_for_article::{
    ChooseVariantForArticleOutcome, ChooseVariantForArticlePorts, ChooseVariantForArticleRequest,
    choose_variant_for_article,
};
pub use application::compare_offers::{
    CompareOffersOutcome, CompareOffersPorts, LastPriceChange, LastPriceChangePorts, OfferCompared,
    OffersCompared, ReadLastPriceChangeOutcome, compare_offers_of_article,
    read_last_price_change_of_article,
};
pub use application::component_ports::{ArticleComponents, QuantityNotConverting};
pub use application::correct_purchase_price::{
    CorrectPurchasePriceOutcome, CorrectPurchasePricePorts, CorrectPurchasePriceRequest,
    correct_purchase_price,
};
pub use application::create_article::{
    CreateArticleOutcome, CreateArticlePorts, CreateArticleRequest, create_article,
    create_article_in_a_unit,
};
pub use application::create_article_with_an_offer::{
    CreateArticleWithAnOfferOutcome, CreateArticleWithAnOfferPorts, FirstOffer,
    create_article_with_an_offer,
};
pub use application::create_supplier::{
    CreateSupplierOutcome, CreateSupplierPorts, CreateSupplierRequest, create_supplier,
};
pub use application::create_variants::{
    CreateVariantsOutcome, CreateVariantsPorts, CreateVariantsRequest, CreatedVariants,
    create_variants,
};
pub use application::delete_article::{
    DeleteArticleOutcome, DeleteArticlePorts, DeleteArticleRequest, delete_article,
};
pub use application::delete_offer::{
    DeleteOfferOutcome, DeleteOfferPorts, DeleteOfferRequest, delete_offer,
};
pub use application::delete_supplier::{
    DeleteSupplierOutcome, DeleteSupplierPorts, DeleteSupplierRequest, delete_supplier,
};
pub use application::delete_variant::{
    DeleteVariantOutcome, DeleteVariantPorts, DeleteVariantRequest, delete_variant,
};
pub use application::invoice_lines::{
    InvoiceLineMatching, LeaveInvoiceLineRequest, LineLinkedTo, LinkInvoiceLineOutcome,
    LinkInvoiceLinePorts, LinkInvoiceLineRequest, MarkInvoiceLineToCreateRequest,
    UnlinkInvoiceLineRequest, VariantGiven, leave_invoice_line, link_invoice_line,
    mark_invoice_line_to_create, unlink_invoice_line,
};
pub use application::invoice_ports::{
    InvoiceListing, InvoiceRepository, ListedInvoice, VenueVat, in_the_order_listed,
};
pub use application::invoice_reading::{
    InvoiceFileRead, InvoiceFileReading, InvoiceNamesKnown, ReadInvoiceFilePorts,
    ReadInvoiceFileRequest, read_invoice_through,
};
pub use application::invoice_writes::{
    INVOICE_KINDS, INVOICE_OBJECT_KIND, LABEL_CONFIRMED_OBJECT_KIND,
};
pub use application::invoices::{
    AddInvoiceOutcome, AddInvoicePorts, AddInvoiceRequest, AddInvoicesRequest,
    ChangeInvoiceRequest, CorrectInvoiceLineRequest, CorrectInvoiceOutcome, CorrectInvoicePorts,
    DiscardInvoiceOutcome, DiscardInvoicePorts, DiscardInvoiceRequest, FileRefused,
    KeepInvoiceReadingOutcome, KeepInvoiceReadingPorts, KeepInvoiceReadingRequest,
    add_invoice_to_read, add_invoices_to_read, change_invoice, correct_invoice_line,
    discard_invoice, keep_invoice_reading, unknown_invoice_message,
};
pub use application::merge_articles::{
    ArticleMerge, ArticleMergeReading, ArticleToMerge, ArticlesToMerge, MergeArticlesOutcome,
    MergeArticlesPorts, MergeArticlesRequest, PreviewArticleMergeRequest, merge_articles,
    preview_article_merge, read_articles_to_merge,
};
pub use application::move_offer::{
    ArticleOfAMove, MoveOfferOutcome, MoveOfferPorts, MoveOfferRequest, OfferMove,
    OfferMoveReading, OfferToMove, PreviewOfferMoveRequest, move_offer, preview_offer_move,
    read_offer_to_move,
};
pub use application::offer_ports::{
    OfferFault, OfferOfArticle, OfferReading, OfferRepository, PreferredOfferOfArticle,
    in_the_order_shown,
};
pub use application::offer_writes::OFFER_OBJECT_KIND;
pub use application::prices_undone::{
    OfferPricesNowAndAfter, read_prices_added, read_prices_undone,
};
pub use application::purchase_price_ports::{
    EveryPurchasePrice, PurchasePriceAddition, PurchasePriceFault, PurchasePriceReading,
    PurchasePriceRepository,
};
pub use application::purchase_price_writes::PURCHASE_PRICE_OBJECT_KIND;
pub use application::read_articles::{
    ReadArticleOutcome, list_articles, read_article, read_article_uses,
};
pub use application::read_invoices::{
    InvoiceRead, LineMatched, LineNotPriced, LinePriced, LineProposed, LineRead, LineToLink,
    PreferredKept, PriceCompared, PriceOfAFirstOfferPorts, PriceOnTheDay, ProposedVariant,
    ReadInvoiceOutcome, ReadInvoicePorts, SameDayPrice, SameDayPriceBy, TotalsChecked,
    list_invoices, price_of_a_first_offer, price_on_the_day, read_invoice, read_invoice_file,
};
pub use application::read_offers::{
    ListOffersOfArticlePorts, ListOffersOutcome, ListedOffer, ListedVariant, OffersAndVariants,
    list_offers_and_variants_of_article, list_offers_of_article,
};
pub use application::read_purchase_prices::{
    ListPurchasePricesOfOfferPorts, ListPurchasePricesOutcome, PurchasePricesOfOffer,
    list_purchase_prices_of_offer,
};
pub use application::read_spending::{
    ReadSpendingPorts, ReadSpendingRequest, Spending, SupplierSpending, read_spending,
};
pub use application::read_spending_of_supplier::{
    ArticleBought, MonthSpent, PacksBought, ReadSpendingOfSupplierOutcome,
    ReadSpendingOfSupplierPorts, ReadSpendingOfSupplierRequest, RestBought, SpendingOfSupplier,
    read_spending_of_supplier,
};
pub use application::read_supplier_report::{
    BoughtFromSupplier, ChangedPrice, CheaperElsewhere, OfferBought, PriceSince,
    PurchasesOfSupplier, ReadPurchasesOfSupplierOutcome, ReadSupplierReportOutcome, SupplierReport,
    SupplierReportPorts, read_purchases_of_supplier, read_supplier_report,
};
pub use application::read_suppliers::{
    ListSuppliersWithTheirOfferCountsPorts, ReadSupplierOutcome, SupplierWithItsOfferCount,
    list_suppliers, list_suppliers_in_french_order, list_suppliers_with_their_offer_counts,
    read_supplier,
};
pub use application::read_unit_prices::{
    ArticleWithItsUnitPrice, ArticlesKept, ListOfArticles, OfferWithItsUnitPrice, PreferredOffer,
    ReadUnitPriceOutcome, ReadUnitPricePorts, VariantWithItsUnitPrice, as_the_variant_of,
    list_articles_with_their_unit_prices, list_offers_with_their_unit_prices,
    list_the_articles_kept, list_variants_with_their_unit_prices, read_unit_price_of_article,
};
pub use application::record_invoice::{
    RecordInvoiceOutcome, RecordInvoicePorts, RecordInvoiceRequest, record_invoice,
};
pub use application::remove_purchase_price::{
    RemovePurchasePriceOutcome, RemovePurchasePricePorts, RemovePurchasePriceRequest,
    remove_purchase_price,
};
pub use application::sale_ports::ArticleSales;
pub use application::supplier_ports::{
    OfferCounts, OfferOfSupplier, SupplierAddition, SupplierReading, SupplierReplacement,
    SupplierRepository, SupplierUses, in_the_order_named,
};
pub use application::supplier_writes::SUPPLIER_OBJECT_KIND;
pub use application::undo_deletion::{
    DeletedPurchasingObject, UndoPurchasingDeletionPorts, UndoPurchasingDeletionRequest,
    undo_purchasing_deletion, undo_with_its_entries as undo_purchasing_deletion_entries,
};
pub use application::undo_write::{
    PURCHASING_KINDS, PURCHASING_OWNED, UndoPurchasingWriteOutcome, UndoPurchasingWritePorts,
    UndoPurchasingWriteRequest, undo_purchasing_entries, undo_purchasing_write,
    undo_recording_entries,
};
pub use application::variant_writes::VARIANT_OBJECT_KIND;
pub use domain::allergen::{
    Allergen, Allergens, AllergensChange, AllergensOutcome, Cereal, Nut, TypedAllergens,
};
pub use domain::article::{
    Article, ArticleChange, ArticleChangeOutcome, ArticleChanging, ArticleDefinitionOutcome,
    ArticleDescription, ArticleField, ArticleId, ArticleType, WeightField,
};
/// How the names of what Purchasing names are called in a refusal, for an adapter that reads a
/// name alone through `Name::parse`.
pub use domain::article_dose::{
    ArticleDose, ArticleDoseOutcome, ComponentDosed, ComponentToDose, DoseAsked, DoseRow, Fate,
    HeldByTheArticle, OfferDosed, PackagingDosed, PackagingToDose, ValuesGiven, dosed_again,
};
pub use domain::channel::{
    ChannelId, NamedChannel, PackagingId, channels_in_the_order_of_their_names,
};
pub use domain::invoice::{
    CorrectedField, Invoice, InvoiceChange, InvoiceCorrectionOutcome, InvoiceDefinitionOutcome,
    InvoiceDescription, InvoiceField, InvoiceId, InvoiceLine, InvoiceLineCorrection,
    InvoiceLineDescription, InvoiceLineField, InvoiceLineId, InvoiceState, LinePriceOutcome,
    MAXIMUM_INVOICE_TEXT_LENGTH, ReadingByAi,
};
pub use domain::invoice_as_read::{InvoiceAsRead, InvoiceLineAsRead, InvoiceReadingFailure};
pub use domain::invoice_file::{
    InvoiceFile, InvoiceFileKind, InvoiceFileOutcome, MAXIMUM_FILE_NAME_LENGTH,
    MAXIMUM_INVOICE_FILE_BYTES, invoice_file_too_large, invoice_file_unreadable,
};
pub use domain::invoice_line_link::{
    ArticleToCreate, InvoiceLineLink, LabelConfirmed, LabelConfirmedId, LabelLink, LeftBy,
    LinkedBy, VariantOfALine,
};
pub use domain::invoice_line_price::pack_of_a_unit;
pub use domain::invoice_line_proposal::{
    InvoiceLineProposal, InvoiceLineProposalAsRead, MAXIMUM_REFERENCE_LENGTH, ProposedKind,
    REFERENCE_IN_A_NOTE, dosed_in_for,
};
pub use domain::label_name::{LabelName, LabelNameOutcome, LabelPart, MAXIMUM_LABEL_NAME_LENGTH};
pub use domain::named;
pub use domain::nutrition::{
    NutritionChange, NutritionValues, SourcedValues, ValuesField, ValuesOutcome, ValuesSource,
    ValuesStamp,
};
pub use domain::offer::{
    ArticleMergeField, ArticleMergeOutcome, ArticleMerging, ArticleOffers, ArticleOffersOutcome,
    Offer, OfferAdding, OfferChange, OfferChanging, OfferChoiceOutcome, OfferDefinitionOutcome,
    OfferDescription, OfferField, OfferId, OfferMoveOutcome, OfferMoving, OfferReplacement,
    OfferVariant, OfferVariantOutcome, OffersToWrite, VariantReplacement, VariantsOutcome,
    VariantsToWrite,
};
pub use domain::offer_details::{
    MAXIMUM_DETAIL_LENGTH, MAXIMUM_LINK_LENGTH, MAXIMUM_OFFER_NOTE_LENGTH, OfferDetail,
    OfferDetails,
};
pub use domain::offer_price::{
    ArticlePriced, ArticleUnitPrice, NoUnitPriceReason, PackDoesNotConvert, pack_in_the_unit_of,
    reference_quantity_of, unit_price_of,
};
pub use domain::pack::{MAXIMUM_PACK_NAME_LENGTH, Pack, PackDefinitionOutcome, PackDescription};
pub use domain::price_change::{
    PriceChange, last_change_among, price_change_since, prices_since, report_day_by_default,
};
pub use domain::purchase_price::{
    PurchasePrice, PurchasePriceCorrection, PurchasePriceCorrectionOutcome,
    PurchasePriceDefinitionOutcome, PurchasePriceDescription, PurchasePriceField, PurchasePriceId,
    current_price_among, from_the_latest,
};
pub use domain::recipe::{ComponentId, RecipeId};
pub use domain::spending::{Month, SpendingPeriod};
pub use domain::supplier::{
    MAXIMUM_NOTE_LENGTH, Supplier, SupplierChange, SupplierChanging, SupplierDefinitionOutcome,
    SupplierDescription, SupplierField, SupplierId,
};
pub use domain::variant::{
    Variant, VariantChange, VariantChanging, VariantDefinitionOutcome, VariantDescription,
    VariantField, VariantId,
};
