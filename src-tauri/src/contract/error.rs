use serde::Serialize;
use specta::Type;

use super::appliances::RecipesUsingTheAppliance;
use super::articles::{ArticleNameAlreadyUsed, UsesAsAnIngredient, UsesOfAnArticle};
use super::categories::CategoryNameAlreadyUsed;
use super::channels::{ChannelsNamed, ProductsSold};
use super::deletions::{DeletionNotUndone, WriteNotUndone};
use super::invoices::{InvoiceRecordedAlready, LinePricedByAnInvoice, LinesRefused, RefusedFile};
use super::moves::{ChannelsOfAField, PackNotConverting, QuantitiesNotConverting};
use super::purchase_prices::DateAlreadyPriced;
use super::reading::{InvalidInput, TypedRefusal};
use super::recipes::{
    RecipeNameAlreadyUsed, RecipeUses, RecipeWouldContainItself, UsesAsAComponent,
};
use super::requests::{OperationNotAccepted, PriceOfTheListRefused, RequestNotDecided};
use super::suppliers::{SupplierInUse, SupplierNameAlreadyUsed};
use super::venue::{DateTaken, RefusedField};

/// The one shape a failed operation answers, whatever the shell: its kind, which the interface
/// tells apart without reading the message, a message the interface may show as it is, and, for a
/// refusal that names something, its data, typed per kind. A refusal's kind is the code of the
/// route it replaces, and its message that route's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ErrorDto {
    /// The database refused a read or a write.
    Database { message: String },
    /// What the arguments hold is refused: the field it is about, as the route named it.
    InvalidInput { message: String, data: InvalidInput },
    /// No article has the identifier.
    UnknownArticle { message: String },
    /// The deletion was not undone, for the reason its data gives: what it removed stays deleted.
    DeletionNotUndone {
        message: String,
        data: DeletionNotUndone,
    },
    /// The write was not undone, for the reason its data gives: what it did stays as it is.
    WriteNotUndone {
        message: String,
        data: WriteNotUndone,
    },
    /// Another article has the name, whatever the case of its letters.
    ArticleNameAlreadyUsed {
        message: String,
        data: ArticleNameAlreadyUsed,
    },
    /// Something uses the article: it is kept.
    ArticleInUse {
        message: String,
        data: UsesOfAnArticle,
    },
    /// The article would become packaging while recipes use it as an ingredient.
    ArticleUsedAsAnIngredient {
        message: String,
        data: UsesAsAnIngredient,
    },
    /// No supplier has the identifier.
    UnknownSupplier { message: String },
    /// Another supplier has the name, whatever the case of its letters.
    SupplierNameAlreadyUsed {
        message: String,
        data: SupplierNameAlreadyUsed,
    },
    /// The supplier has offers: it is kept.
    SupplierInUse {
        message: String,
        data: SupplierInUse,
    },
    /// No offer has the identifier, or the article has no offer that has it.
    UnknownOffer { message: String },
    /// Recipes are costed at the offer, one of their ingredients pinned on it: it is kept.
    OfferInUse {
        message: String,
        data: UsesOfAnArticle,
    },
    /// The offer is the preferred one of an article, or of a variant, that has other offers: it is
    /// kept.
    OfferIsPreferred { message: String },
    /// The offer is on the article it is moved to already, or one article is given twice to a
    /// merge, kept and merged: the field of the form it is about.
    SameArticle { message: String, data: RefusedField },
    /// The offer moved is the preferred one of an article, or of a variant, that has other offers,
    /// which would be left without one: the field it is about, `isPreferred`.
    PreferredOfferWithOthers { message: String, data: RefusedField },
    /// The pack of an offer does not convert to the unit of the article it would be on: the
    /// offer and the conversion that article lacks.
    PackDoesNotConvert {
        message: String,
        // Boxed, so that the typed error stays under the size Clippy allows a `Result`'s error.
        data: Box<PackNotConverting>,
    },
    /// Recipes are costed at the offer, one of their components pinned on it: it is not moved, and
    /// they are named.
    OfferPinned {
        message: String,
        data: UsesOfAnArticle,
    },
    /// The two articles of a merge are not of one type: the field it is about, `keptArticleId`.
    ArticlesOfDifferentTypes { message: String, data: RefusedField },
    /// An article of a merge has variants: the field of the one that has them.
    ArticleWithVariants { message: String, data: RefusedField },
    /// The article merged, which would be deleted, is sold or packaging on these channels, which
    /// are named.
    ArticleOnAChannel {
        message: String,
        data: ChannelsOfAField,
    },
    /// Recipes hold the article merged in a quantity that does not convert to the unit of the
    /// article kept, whose cost the merge would leave incomplete: they are named.
    QuantityDoesNotConvert {
        message: String,
        data: QuantitiesNotConverting,
    },
    /// No variant has the identifier, or the article has no variant that has it.
    UnknownVariant { message: String },
    /// Another variant of the article has the name, whatever the case of its letters.
    VariantNameAlreadyUsed { message: String },
    /// The article already has variants: they are added one at a time.
    ArticleHasVariants { message: String },
    /// The article has no variants: its first two are created together.
    ArticleWithoutVariants { message: String },
    /// The variant has no offer, which the article could be costed at.
    VariantWithoutOffer { message: String },
    /// The variant holds offers: it is kept.
    VariantHasOffers { message: String },
    /// Recipes ask for the variant, one of their ingredients: it is kept, and they are named.
    VariantInUse {
        message: String,
        data: UsesOfAnArticle,
    },
    /// No purchase price has the identifier.
    UnknownPurchasePrice { message: String },
    /// The offer already has a purchase price for the date: nothing is kept.
    DateAlreadyPriced {
        message: String,
        data: DateAlreadyPriced,
    },
    /// No recipe has the identifier.
    UnknownRecipe { message: String },
    /// Another recipe has the name, whatever the case of its letters.
    RecipeNameAlreadyUsed {
        message: String,
        data: RecipeNameAlreadyUsed,
    },
    /// The recipe has no component that has the identifier.
    UnknownComponent { message: String },
    /// No category has the identifier.
    UnknownCategory { message: String },
    /// Another category has the name, whatever the case of its letters.
    CategoryNameAlreadyUsed {
        message: String,
        data: CategoryNameAlreadyUsed,
    },
    /// The recipe has no step that has the identifier, one of another recipe included.
    UnknownStep { message: String },
    /// The article is packaging, which belongs to the channels, not to the components of a recipe.
    ArticleIsPackaging { message: String },
    /// The recipe would contain itself: the path from it back to itself.
    RecipeWouldContainItself {
        message: String,
        data: RecipeWouldContainItself,
    },
    /// The yield would change its dimension while other recipes hold the recipe: they are named,
    /// and their names joined as French writes them.
    RecipeUsedAsAComponent {
        message: String,
        data: UsesAsAComponent,
    },
    /// Other recipes hold the recipe as a component: it is kept, and they are named.
    RecipeInUse { message: String, data: RecipeUses },
    /// The recipe has a price on these channels, which are named: it is kept, deleted or given a
    /// yield of a mass or a volume only once it is sold nowhere.
    RecipeSold {
        message: String,
        data: ChannelsNamed,
    },
    /// The article has a price on these channels, which are named: it is kept, deleted, made
    /// packaging or dosed in a mass or a volume only once it is sold nowhere.
    ArticleSold {
        message: String,
        data: ChannelsNamed,
    },
    /// The article packs a product on these channels, which are named: it is kept, deleted or
    /// given another type or another unit only once it packs nothing.
    ArticleUsedAsPackaging {
        message: String,
        data: ChannelsNamed,
    },
    /// The station has no venue yet: the core makes it at the opening.
    NoVenue { message: String },
    /// The supplier report, or the purchases of a supplier, are read since a day after today at
    /// the venue: no price after it counts yet.
    ReportDayAfterToday { message: String },
    /// Another fixed charge has the name, whatever its accents and the case of its letters: the
    /// field it is on, `name`.
    FixedChargeNameAlreadyUsed { message: String, data: RefusedField },
    /// No fixed charge has the identifier.
    UnknownFixedCharge { message: String },
    /// The fixed charge has no amount that has the identifier.
    UnknownFixedChargeAmount { message: String },
    /// The fixed charge already has an amount from the day: nothing is kept.
    DateAlreadyHasAnAmount { message: String, data: DateTaken },
    /// The fixed charge would be left without an amount: the field it is on, `amount`.
    ChargeWithoutAmount { message: String, data: RefusedField },
    /// The setting already has a value from the day: nothing is kept.
    DateAlreadyHasAValue { message: String, data: DateTaken },
    /// The setting has no dated value that has the identifier.
    UnknownDatedValue { message: String },
    /// Another appliance has the name, whatever its accents and the case of its letters: the
    /// field it is on, `name`.
    ApplianceNameAlreadyUsed { message: String, data: RefusedField },
    /// Steps of these recipes use the appliance, which are named: it is kept, deleted only once no
    /// step uses it (CPT-16.20).
    ApplianceInUse {
        message: String,
        data: RecipesUsingTheAppliance,
    },
    /// No appliance has the identifier: the field it was given by, `applianceId` for the
    /// appliance of a step, `id` for the appliance a command addresses.
    UnknownAppliance { message: String, data: RefusedField },
    /// Another channel has the name, whatever its accents and the case of its letters: the field
    /// it is on, `name`.
    ChannelNameAlreadyUsed { message: String, data: RefusedField },
    /// These products have a price on the channel, which are named: it is kept, deleted only once
    /// it sells nothing (CPT-16.20).
    ChannelSells { message: String, data: ProductsSold },
    /// No channel has the identifier: the field it was given by, `id` for the channel a command
    /// addresses, `channelId` for the channel of a sale.
    UnknownChannel { message: String, data: RefusedField },
    /// The product is not counted in pieces, a recipe whose yield is a mass or a volume or an
    /// article dosed in one: it is not sold in M2.
    ProductNotCountedInPieces { message: String },
    /// The product has a price on the channel already: its price is changed, not given again.
    ProductAlreadySold { message: String },
    /// The product has no price on the channel.
    ProductNotSold { message: String },
    /// Only an article of the type packaging packs a product on a channel.
    ArticleNotPackaging { message: String },
    /// The article packs the product on the channel already: its quantity is changed instead.
    ArticleAlreadyPacking { message: String },
    /// The article does not pack the product on the channel.
    ArticleNotPacking { message: String },
    /// The provider of the assistant refused its key: nothing is kept.
    KeyRefused { message: String },
    /// The provider of the assistant could not be reached: nothing is kept.
    ProviderUnreachable { message: String },
    /// A file given to read as an invoice is no PDF and no image, is empty or more than 30 MB, or
    /// cannot be opened: no file given is added.
    FileUnreadable { message: String, data: RefusedFile },
    /// No invoice has the identifier.
    UnknownInvoice { message: String },
    /// The invoice is read already: to review or recorded, it is not read again.
    InvoiceReadAlready { message: String },
    /// The invoice has no line that has the identifier.
    UnknownInvoiceLine { message: String },
    /// The invoice is recorded: it is neither changed nor discarded, its recording being undone
    /// from the journal instead.
    InvoiceRecorded { message: String },
    /// The invoice has no supplier, which is chosen before its lines are linked: the field it is
    /// on, `supplierId`.
    SupplierMissing { message: String, data: RefusedField },
    /// The offer a line is linked to is of another supplier than the invoice's: the field it is
    /// on, `offerId`.
    OfferOfAnotherSupplier { message: String, data: RefusedField },
    /// The article a line is linked to has no offer of the invoice's supplier and the line says no
    /// size for the one it gains: the field it is on, `packSize`.
    PackSizeMissing { message: String, data: RefusedField },
    /// The invoice is not read yet: it is recorded once read and reviewed.
    InvoiceToRead { message: String },
    /// The invoice has no date, or is dated after today at the venue: the field it is on, `date`.
    InvalidDate { message: String, data: RefusedField },
    /// The supplier's invoice of that number is recorded already: that invoice, and the day it
    /// was.
    InvoiceAlreadyRecorded {
        message: String,
        data: InvoiceRecordedAlready,
    },
    /// Lines of the invoice are still to link, or what they were linked to is gone: those lines.
    LinesToLink { message: String, data: LinesRefused },
    /// The line linked has no unit price: that line.
    LinePriceMissing { message: String, data: LinesRefused },
    /// At a venue not subject to VAT, the line linked has no VAT rate: that line.
    VatRateMissing { message: String, data: LinesRefused },
    /// Lines of the invoice give one offer, or gain one article the same offer: those lines.
    OfferGivenTwice { message: String, data: LinesRefused },
    /// The offer of the line has a price of the invoice's day that another invoice recorded gave,
    /// at another price: the line and that invoice.
    DatePricedByAnInvoice {
        message: String,
        data: LinePricedByAnInvoice,
    },
    /// The Keychain of macOS refused a read or a write of the key.
    Keychain { message: String },
    /// A preference of the station could not be written to the folder of the data: it holds until
    /// the application quits.
    PreferenceNotKept { message: String },
    /// macOS did not do what the shell asked of it: show a folder in the Finder, put a text on the
    /// pasteboard.
    SystemRefused { message: String },
    /// A price of the prices of a supplier is refused, at its place in the list: nothing of the
    /// list is kept (CPT-16.11).
    PriceOfTheListRefused {
        message: String,
        data: PriceOfTheListRefused,
    },
    /// Only an assistant asks a request: a person writes at once.
    NotAnAssistant {
        message: String,
        data: RequestNotDecided,
    },
    /// Only the person in the application accepts or refuses a request.
    NotAPerson {
        message: String,
        data: RequestNotDecided,
    },
    /// No request has the identifier.
    UnknownRequest {
        message: String,
        data: RequestNotDecided,
    },
    /// The request is accepted or refused already: it keeps its decision.
    NoLongerWaiting {
        message: String,
        data: RequestNotDecided,
    },
    /// A later write changed one of the objects of the request since it was asked: nothing is
    /// written, the request still waits and can only be refused.
    ChangedSince {
        message: String,
        data: RequestNotDecided,
    },
    /// The operation of the request refuses at its acceptance, as its command refuses: nothing is
    /// written, the request still waits.
    OperationRefused {
        message: String,
        data: OperationNotAccepted,
    },
    /// The station has started its forecast already: it keeps one (CPT-27.21).
    ForecastAlreadyStarted { message: String },
    /// The station has not started its forecast yet.
    NoForecast { message: String },
    /// A rate of the forecast is below zero, or 100 % or more: the field it is on.
    InvalidRate { message: String, data: RefusedField },
    /// An amount, a count or hours of the forecast is below zero: the field it is on.
    InvalidAmount { message: String, data: RefusedField },
    /// The change of the sales of a year is below -100 %, or a change of a scenario sets a
    /// percentage or a value below zero (CPT-27.24): the field it is on.
    InvalidChange { message: String, data: RefusedField },
    /// The days open of a month are not a whole or half number from 0 to the days of the month:
    /// the field it is on, `days`.
    InvalidDays { message: String, data: RefusedField },
    /// The rate of VAT of the purchases is below zero, or 100 % or more: the field it is on.
    InvalidVatRate { message: String, data: RefusedField },
    /// The month is not one of the first year of the forecast: the field it is on, `month`.
    MonthNotInTheYear { message: String, data: RefusedField },
    /// The helper of a gathering has no name, or a name or a description that is not one line.
    InvalidHelper { message: String, data: RefusedField },
    /// The shares of the months do not make 100 %, or are below zero: the field they are on.
    SharesNotWhole { message: String, data: RefusedField },
    /// A product is listed twice in a basket or at a market: the field it is on.
    ProductListedTwice { message: String, data: RefusedField },
    /// Another object of its kind has the name, whatever the case of its letters: the field it is
    /// on, `name`.
    NameTaken { message: String, data: RefusedField },
    /// A product of a basket or of a market is not sold on the channel of the sale: the field it
    /// is on.
    ProductNotOnTheChannel { message: String, data: RefusedField },
    /// No recipe of the station is the formula of the gathering: the field it is on, `formulaId`.
    UnknownFormula { message: String, data: RefusedField },
    /// No sale of the forecast has the identifier.
    UnknownSale { message: String },
    /// The sale is not forecast by market: it is not switched.
    NotAMarket { message: String },
    /// The sale has no spread of last year to take.
    NoLastYearSpread { message: String },
    /// The low estimate of a charge is above its high one (CPT-27.22): the field it is on, `low`.
    InvalidRange { message: String, data: RefusedField },
    /// The month of a charge of each year is not one from 1 to 12: the field it is on, `month`.
    InvalidMonth { message: String, data: RefusedField },
    /// The charge has a dated change from that month already: the field it is on, `from`.
    MonthAlreadyChanged { message: String, data: RefusedField },
    /// A sale is listed twice in a share of sales: the field it is on, `sales`.
    SaleListedTwice { message: String, data: RefusedField },
    /// The description of a person of the staff is not one line no longer than a name: the field
    /// it is on, `description`.
    InvalidDescription { message: String, data: RefusedField },
    /// No charge of the forecast has the identifier.
    UnknownCharge { message: String },
    /// The charge has no dated change of the identifier.
    UnknownChange { message: String },
    /// A dated change is given to a charge that is not one of each month.
    NotAChargeOfEachMonth { message: String },
    /// No person of the staff has the identifier.
    UnknownStaffMember { message: String },
    /// An investment is depreciated over no year (CPT-27.32): the field it is on,
    /// `depreciationYears`.
    InvalidDepreciation { message: String, data: RefusedField },
    /// No investment of the forecast has the identifier.
    UnknownInvestment { message: String },
    /// A loan of no month or more than 360, a deferral longer than 24 months or a yearly rate
    /// below zero: the field it is on, `months`, `deferral` or `yearlyRate`.
    InvalidLoan { message: String, data: RefusedField },
    /// No loan nor aid of the forecast has the identifier, or none of the kind asked.
    UnknownFinancing { message: String },
    /// No scenario of the forecast has the identifier (CPT-27.24).
    UnknownScenario { message: String },
    /// A change of a scenario names a sale, a line, a charge, an investment or a loan the
    /// forecast does not hold, or a value its way or its kind does not have.
    NothingToChange { message: String },
    /// Another change of the scenario changes the same value already.
    AlreadyChanged { message: String },
    /// The core holds no document of the identifier: it wrote none, or let it go (CPT-26.20).
    UnknownDocument { message: String },
    /// The system no longer lists the printer chosen: the field it is on, `printer`.
    UnknownPrinter { message: String, data: RefusedField },
    /// The system did not send the print: what it said goes to the log.
    PrintFailed { message: String },
    /// A key of an allergen, a cereal or a nut is none of those of Annex II (CPT-26.17): the field
    /// it is given in, `allergens`, `cereals`, `nutKinds` or `traces`.
    InvalidAllergen { message: String, data: RefusedField },
    /// An allergen is given both as contained and as a trace: the field it is on, `traces`.
    InvalidTraces { message: String, data: RefusedField },
    /// Gluten is contained without a cereal, or fruits à coque without a nut: the field of the
    /// kinds missing, `cereals` or `nutKinds`.
    KindsMissing { message: String, data: RefusedField },
    /// A cereal is given without gluten contained, or a nut without fruits à coque: the field of
    /// those kinds, `cereals` or `nutKinds`.
    KindsWithoutAllergen { message: String, data: RefusedField },
    /// The values are typed together with their source, or not at all: the first part missing,
    /// `energy` to `salt` in the order of the declaration, or `valuesSource`.
    IncompleteValues { message: String, data: RefusedField },
    /// A value is below zero, the saturates above the fat, the sugars above the carbohydrate, or
    /// the source none of the four: the field it is on.
    InvalidValues { message: String, data: RefusedField },
    /// The name on the label leaves an asterisk open, marks nothing between two, or is not one
    /// line of 500 characters at most: the field it is on, `labelName`.
    InvalidLabelName { message: String, data: RefusedField },
    /// Allergens, values or a name on the label given to a packaging, which holds none: the field
    /// of what was given, `allergens`, `nutrition` or `labelName`.
    NotAFood { message: String, data: RefusedField },
}

/// The message of a failure of the database, the interface's own: what SQLite said (a path, a
/// query, a code) goes to the log, never to a screen.
pub const DATABASE_MESSAGE: &str = concat!(
    "Les données de ",
    env!("COMPTOIR_PRODUCT_NAME"),
    " n'ont pas pu être lues ou écrites."
);

/// The message of a failure of the Keychain, the interface's own: what the system said goes to
/// the log.
pub const KEYCHAIN_MESSAGE: &str = "Le trousseau de macOS n'a pas pu être lu ou écrit.";

/// The message of a preference of the station that could not be written, the interface's own: what
/// the system said goes to the log.
pub const PREFERENCE_MESSAGE: &str =
    "Le réglage s'applique, mais n'a pas pu être gardé pour le prochain démarrage.";

/// The message of a request macOS did not carry out, the interface's own: what the system said
/// goes to the log.
pub const SYSTEM_MESSAGE: &str = "macOS n'a pas pu le faire. Réessaie.";

impl ErrorDto {
    /// A request macOS did not carry out: its own message, what the system said written to the log.
    pub fn system_refused(error: impl std::fmt::Display) -> Self {
        eprintln!("comptoir: macOS refused a request: {error}");
        Self::SystemRefused {
            message: SYSTEM_MESSAGE.to_string(),
        }
    }

    /// A failure of the Keychain: its own message, what the system said written to the log.
    pub fn keychain(error: impl std::fmt::Display) -> Self {
        eprintln!("comptoir: the Keychain refused a request: {error}");
        Self::Keychain {
            message: KEYCHAIN_MESSAGE.to_string(),
        }
    }

    /// A preference of the station not written: its own message, what the system said written to
    /// the log.
    pub fn preference_not_kept(error: impl std::fmt::Display) -> Self {
        eprintln!("comptoir: a preference of the station could not be written: {error}");
        Self::PreferenceNotKept {
            message: PREFERENCE_MESSAGE.to_string(),
        }
    }

    /// A failure of the database: its own message, what the database said written to the log
    /// (the error output of the application).
    pub fn database(error: impl std::fmt::Display) -> Self {
        eprintln!("comptoir: the database refused a request: {error}");
        Self::Database {
            message: DATABASE_MESSAGE.to_string(),
        }
    }

    /// What the arguments hold refused, about `field`, with the message of a use case.
    pub fn invalid_input(field: impl Into<String>, message: &str) -> Self {
        Self::InvalidInput {
            message: sentence_of(message),
            data: InvalidInput {
                field: field.into(),
                reason: None,
            },
        }
    }

    /// A text a person typed refused, about `field`, why, with the message of the reading or of a
    /// use case.
    pub fn refused_as_typed(field: impl Into<String>, reason: TypedRefusal, message: &str) -> Self {
        Self::InvalidInput {
            message: sentence_of(message),
            data: InvalidInput {
                field: field.into(),
                reason: Some(reason),
            },
        }
    }
}

/// The message of a use case's refusal, one line without a capital nor a full stop, as a
/// sentence, as the routes said it: `No article has the identifier ….`
pub fn sentence_of(message: &str) -> String {
    let mut characters = message.chars();
    characters.next().map_or_else(String::new, |first| {
        format!("{}{}.", first.to_uppercase(), characters.as_str())
    })
}
