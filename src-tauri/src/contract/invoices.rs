//! The invoices as the screens ask for them (CPT-29.13): files given to read, by their path or by
//! their bytes, and the list of the invoices with its words. An invoice reviewed (CPT-29.14): read
//! with its lines, its file and the picture of its first page, and what a person changes of it.
//! An invoice recorded (CPT-29.17): what a line's price changes, the recording and its banner, and
//! the source of a price.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::articles::ArticleType;
use super::offer_comparison::RecipeChanged;
use super::quantity::{TypedQuantity, Unit};
use super::reading::present;
use super::supplier_report::{Tone, Toned};

/// A file given to read as an invoice: by the path of a file the open panel answered, or by its
/// bytes in base 64 with the name of its file, for a file dropped on the window.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InvoiceFileGiven {
    Path { path: String },
    Bytes { base64: String, name: String },
}

/// The file the core refuses to read as an invoice, by its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct RefusedFile {
    pub name: String,
}

/// What the list of the invoices keeps: those of the supplier `supplierId`, `null` for every
/// supplier, whose number, supplier or a label of a line holds `search`, whatever its accents,
/// its ligatures and the case of its letters, empty for every invoice.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InvoiceFilter {
    // Given, `null` or an identifier: never left out.
    #[serde(deserialize_with = "Option::deserialize")]
    #[specta(type = Option<Uuid>)]
    pub supplier_id: Option<Uuid>,
    pub search: String,
}

/// Where an invoice stands, as its row shows it: not read yet (or under way), waiting for the
/// network, failed for another reason, to review, recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ShownInvoiceState {
    ToRead,
    WaitingForTheNetwork,
    Failed,
    ToReview,
    Recorded,
}

/// An invoice as its row shows it, every word written by the core: its title, its number once
/// read, else the name of its file; its supplier, its date (`28 nov. 2026`), its count of lines
/// and its amount (`126,10 €`), each `null` before its reading; what its state says (`À relire, 1
/// ligne à relier`) and what the person can do about it (`Choisis un autre fichier.`), `null` for
/// nothing; whether it is a photo, and whether its reading can be asked again ("Réessayer").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoice {
    pub id: Uuid,
    pub state: ShownInvoiceState,
    pub is_a_photo: bool,
    pub title: String,
    pub supplier_shown: Option<String>,
    pub date_shown: Option<String>,
    pub lines_shown: Option<String>,
    pub amount_shown: Option<String>,
    pub state_shown: String,
    pub hint_shown: Option<String>,
    pub can_retry: bool,
}

/// The invoices kept by the filter, in the order of the list: those to read and to review first,
/// then by date, the latest first; the subtitle of the toolbar, the month of today at the venue
/// with its invoices and those to review (`Novembre, 8 factures, 2 à relire`), and the heading of
/// the column of the amounts, `Montant HT`, or `Montant` at a venue not subject to VAT, whose
/// amounts include it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoices {
    pub subtitle: String,
    pub amount_heading: String,
    pub invoices: Vec<ShownInvoice>,
}

/// An invoice as its screen shows it (CPT-29.14), every word written by the core: its title
/// (`Facture EX-2041`) and subtitle (`Laiterie exemple, 28 nov. 2026, 1 ligne à relier`), its
/// fields, the meta of its lines (`4, dont 1 hausse`), each line, the total of the lines with what
/// the check says, the primary button with its count (`Enregistrer 1 prix`), whether it records
/// and why not (`1 ligne à relier avant d'enregistrer.`), and its file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceRead {
    pub id: Uuid,
    pub state: ShownInvoiceState,
    pub title: String,
    pub subtitle: String,
    pub fields: ShownInvoiceFields,
    pub lines_meta: String,
    pub lines: Vec<ShownInvoiceLine>,
    pub total: ShownInvoiceTotal,
    pub record_shown: String,
    pub can_record: bool,
    pub record_help: Option<String>,
    pub file: ShownInvoiceFile,
}

/// The fields of "La facture" as a person corrects them: the supplier chosen, by its identifier
/// and its name, `null` while none is, and as the invoice writes it (`LAITERIE EXEMPLE`); the
/// number; the day prices count from (`28 nov. 2026`); the heading of the amount, `Montant HT`, or
/// `Montant` at a venue not subject to VAT, and that amount (`126,10 €`); each text empty when the
/// invoice gives none; the name as written when no supplier is chosen and none of the station has
/// it, whatever the case of its letters, which "Créer « … »" of the pop-up creates (acceptance of
/// 0.3.0-rc.2, CPT-28), `null` otherwise; and whether they can be changed, not once the invoice is
/// recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceFields {
    pub supplier_id: Option<Uuid>,
    pub supplier_shown: Option<String>,
    pub supplier_written: Option<String>,
    pub supplier_to_create: Option<String>,
    pub number: String,
    pub date_shown: String,
    pub amount_heading: String,
    pub amount_shown: String,
    pub can_change: bool,
}

/// Where a line stands: linked to an offer of the supplier, linked to an article that gains an
/// offer, an article to create, still to link, or left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ShownInvoiceLineState {
    Linked,
    ToGainAnOffer,
    ToCreate,
    ToLink,
    Left,
}

/// What the right of a line shows: the price before and the price the line gives (`9,40 €`,
/// `9,60 €`, a rise in the bad tone), a rate (`inchangé, 1,00 €`, `laissée`, `prix manquant`), a
/// tag and a figure (`créé`, `6,80 € / kg`), or the line to link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ShownInvoiceLinePrice {
    Change {
        before: String,
        after: String,
        tone: Tone,
    },
    Rate {
        shown: String,
        tone: Tone,
    },
    Tagged {
        tag: String,
        shown: String,
    },
    ToLink,
}

/// A line of an invoice as its row shows it: its article (its identifier and the key of its icon,
/// `null` for none), its title and subtitle (`Beurre doux 82 %`, `« BEURRE DX 82% PLQ 1KG »,
/// plaque de 1 kg`), whether it is flagged, to link or refused, its quantity (`10 plaques`, `4 ×
/// 3,40 €`) and its price, what is said of it when the recording would refuse it or correct a
/// price, `null` for nothing; and, for its inspector, its label as printed and its quantity, its
/// unit price and its rate of VAT as they are corrected (`10`, `9,60`, `5,5`), each empty when
/// none was read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceLine {
    pub id: Uuid,
    pub state: ShownInvoiceLineState,
    pub article_id: Option<Uuid>,
    pub icon: Option<String>,
    pub title: String,
    pub subtitle: String,
    /// Whether its subtitle is a warning: a line the reading hesitates on (CPT-20 of the
    /// acceptance of 0.3.0-rc.2).
    pub subtitle_warns: bool,
    /// Whether the reading proposes what the line is, which its badge marks with the sparkles.
    pub proposed: bool,
    pub flagged: bool,
    pub quantity_shown: String,
    pub price: ShownInvoiceLinePrice,
    pub said: Option<String>,
    pub label: String,
    pub quantity: String,
    pub unit_price: String,
    pub vat_rate: String,
    /// For a line to link, what "Ou le créer" is seeded with; `null` for any other line.
    pub proposal: Option<ShownInvoiceLineProposal>,
}

/// What a line is, as its reading proposes it: an article, a charge or a discount.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ProposedKind {
    Article,
    Charge,
    Discount,
}

/// Which values of a proposal the reading by AI interpreted from the line, each marked "Interprété
/// par l'IA" until the person changes it; a value the line prints as it is, a unit printed as its
/// pack, is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposalInterpreted {
    pub name: bool,
    #[serde(rename = "type")]
    pub article_type: bool,
    pub unit: bool,
    pub pack_size: bool,
    pub pack_name: bool,
    pub note: bool,
    pub variant: bool,
    pub brand: bool,
    pub range: bool,
    pub label: bool,
}

/// A variant of an article as the menu of the proposal offers it: its identifier and its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VariantChoice {
    pub variant_id: Uuid,
    pub name: String,
}

/// The variant the offer of a line goes into, as the proposal shows it (CPT-20 of the acceptance
/// of 0.3.0-rc.2): none; one the article has; a new one, `null` while it is to name; or the first
/// variants of an article without variants, the line's and the one its offers go into, with what
/// is said of them (`La ligne dit 70 %, qui change l'usage.`, `Cette offre va dans 70 %. Tes 2
/// offres vont dans :`, `Lu dans leurs détails : Dessert 64 %. Les recettes gardent leur prix.`,
/// and of keeping the article without variants, `Une offre de plus ; 70 % va dans sa gamme.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ProposedVariantShown {
    None,
    Existing {
        variant_id: Uuid,
        name: String,
    },
    New {
        name: Option<String>,
    },
    FirstVariants {
        of_the_line: String,
        of_its_offers: String,
        line_said: String,
        offers_said: String,
        read_said: String,
        kept_said: String,
    },
}

/// The offer a line gives an article, as the card of the proposal shows it: its supplier, `null`
/// without one, its pack (`sac de 25 kg`) and the price the line gives it (`0,86 € / kg`), `null`
/// without one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposedOfferShown {
    pub supplier: Option<String>,
    pub pack: Option<String>,
    pub price: Option<String>,
}

/// The article of the station of the name a line proposes, without an offer of the invoice's
/// supplier, on top of "Relier à un article": its identifier, its name and the key of its icon,
/// and the offer it gains said under it (`Une offre de plus : plaque de 1 kg, 9,20 € / kg.`), in
/// the pack proposed (`null` without one).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposedArticle {
    pub article_id: Uuid,
    pub name: String,
    pub icon: String,
    pub pack_size: Option<TypedQuantity>,
    pub said: String,
    /// Under its name (`Dans tes articles, 3 variantes`, `Dans tes articles, sans variante, 2
    /// offres`), CPT-20 of the acceptance of 0.3.0-rc.2.
    pub subtitle: String,
    /// Whether the reading is sure it is the line's article; else it resembles it, and the person
    /// chooses between it and a new article.
    pub is_sure: bool,
    /// Its variants, in the order shown, for the menu of the variant.
    pub variants: Vec<VariantChoice>,
    pub variant: ProposedVariantShown,
    pub offer: ProposedOfferShown,
    /// The details of the offer read from the line, each a tag (`Marque exemple`, `Note : blanche,
    /// réf. BX-2008`).
    pub details: Vec<String>,
    /// Said in an option when the reading hesitates (`Dans tes articles, sans variante. Le même
    /// produit : une offre de plus, sac de 1 kg, 21,00 € / kg.`).
    pub option_said: String,
    /// Said in the other option, a new article (`Cerneaux de pécan, prérempli ci-dessous depuis la
    /// ligne, gamme « extra » dans les détails.`).
    pub new_said: String,
}

/// The article another line of the invoice creates under the name a line proposes, on top of
/// "Relier à un article": that line's number (`Créé par la ligne 2`), the name, the type and the
/// unit of the article, and the second offer this line gives it said under it (`Sa deuxième offre
/// : sac de 1 kg, 1,10 € / kg.`), in the pack proposed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProposedCreation {
    pub line_number: u32,
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub unit: Unit,
    pub pack_size: TypedQuantity,
    pub pack_name: Option<String>,
    pub note: Option<String>,
    pub said: String,
    /// The variant this line's offer goes into, the brand, the range and the label of that offer,
    /// each `null` for none (CPT-20 of the acceptance of 0.3.0-rc.2).
    pub variant: Option<String>,
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    /// Under its name (`Créé par la ligne 6, avec 18 x 8 cm`).
    pub subtitle: String,
    pub offer: ProposedOfferShown,
    pub details: Vec<String>,
}

/// What a line to link proposes to create (CPT-2 of the acceptance of 0.3.0-rc.1): its kind,
/// `null` for a line read before the proposals; for an article, its name, its type, the unit it is
/// dosed in, the size and the container of the pack of its first offer and the note of that offer
/// (`Réf. 12345`), each `null` when none is proposed, and which of them the reading interpreted; a
/// charge or a discount proposes nothing more. A line read before the proposals proposes a unit
/// printed as its pack (`kg`: 1 kg) and its pack as printed when it is no unit. On top of "Relier
/// à un article", the article of the station of that name, or the one another line creates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceLineProposal {
    pub kind: Option<ProposedKind>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub article_type: Option<ArticleType>,
    pub unit: Option<Unit>,
    pub pack_size: Option<TypedQuantity>,
    pub pack_name: Option<String>,
    pub note: Option<String>,
    /// The variant, the brand, the range and the label of the article and its first offer, each
    /// `null` when none is proposed (CPT-20 of the acceptance of 0.3.0-rc.2).
    pub variant: Option<String>,
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    /// What "Détails de l'offre" says closed, of what the reading read (`Gamme : kraft ; note : 12
    /// x 25 cm, réf. SC-1225`), `null` for nothing.
    pub details_shown: Option<String>,
    /// What is said under the variant of the form of the other lines that give the article a
    /// variant (`Les lignes 7 à 10 ajoutent les autres variantes.`), `null` for none.
    pub variant_said: Option<String>,
    /// The supplier of the first offer, as "Première offre, chez Grossiste exemple" names it.
    pub supplier: Option<String>,
    pub interpreted: ProposalInterpreted,
    pub existing_article: Option<ProposedArticle>,
    pub created_by_line: Option<ProposedCreation>,
}

/// The first offer of an article "Ou le créer" would create, as typed before it is sent: the unit
/// the article is dosed in, the size of its pack and its container (`sac`, empty or `null` for
/// none).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FirstOfferGiven {
    pub unit: Unit,
    pub pack_size: TypedQuantity,
    pub pack_name: Option<String>,
}

/// That first offer as "Ou le créer" shows it under "Première offre": its pack (`paquet de 50
/// pièces`) and the price the line gives it, per kilogram, litre or piece (`0,25 € / pièce`), else
/// of its pack (`12,40 €`); each `null` while the size typed is none, the price while the line has
/// none or the pack converts to neither the line's nor that unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FirstOfferPriced {
    pub pack_shown: Option<String>,
    pub price_shown: Option<String>,
}

/// The total of the lines under its heading, `Total des lignes` (`126,10 €`, `null` while a line
/// has no amount), and what its check against the amount of the invoice says (`égal au montant de
/// la facture` in the good tone, `3,90 € de moins que le montant de la facture` in the bad one).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceTotal {
    pub heading: String,
    pub shown: Option<String>,
    pub checked: Toned,
}

/// The file of an invoice as its inspector shows it: its name, whether it is a photo, and the note
/// of its last reading (`Analysée par l'IA aujourd'hui à 14:38`), `null` while it was never read
/// (Recette 0.3.0-rc.2, CPT-23 and CPT-24: what left the Mac and what the readings cost are said
/// in Réglages alone).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceFile {
    pub name: String,
    pub is_a_photo: bool,
    pub read_shown: Option<String>,
}

/// The picture of a page of the file of an invoice: a PNG for a PDF, the photo as it was made
/// ready, a JPEG, for an image; its type, its bytes in base 64, the page drawn, counted from 1, its
/// pages (`1` when they cannot be counted), and its pages as said (`2 pages`, empty when they
/// cannot be counted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InvoicePreview {
    pub media_type: String,
    pub base64: String,
    pub page: u32,
    pub pages: u32,
    pub pages_shown: String,
}

/// What a person changes of an invoice, each as typed, only the fields given changing: the
/// supplier chosen, the number, the day prices count from (`28/11/2026`, `28 nov. 2026`) and the
/// amount the field shows, excluding VAT at a venue subject to VAT, including it at one that is
/// not (`126,10`, `126,10 €`). A text empty once trimmed empties its field.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InvoiceChangeGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub supplier_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub number: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub date: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub amount: Option<String>,
}

/// What a person corrects of a line, each as typed, only the fields given changing: its quantity
/// (`10`), its unit price (`9,60`, `9,60 €`) and its rate of VAT in percent (`5,5`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InvoiceLineCorrectionGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub quantity: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub unit_price: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub vat_rate: Option<String>,
}

/// What a person links a line to: an offer of the invoice's supplier, or an article of the
/// station, with the size of the pack of the offer it gains when it has none of that supplier and
/// the line says no size (`null` otherwise).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum InvoiceLineLinkGiven {
    Offer {
        offer_id: Uuid,
    },
    Article {
        article_id: Uuid,
        pack_size: Option<TypedQuantity>,
        #[serde(default)]
        #[specta(optional)]
        variant: Option<VariantOfALinkGiven>,
    },
}

/// The variant of an article a line is linked to (CPT-20 of the acceptance of 0.3.0-rc.2): one it
/// has, a new one by its name as typed, or the first variants of an article without variants, the
/// one its offers go into and the line's, as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum VariantOfALinkGiven {
    Existing {
        variant_id: Uuid,
    },
    New {
        name: String,
    },
    FirstVariants {
        of_its_offers: String,
        of_the_line: String,
    },
}

/// The article a line creates at the recording, as "Ou le créer" gives it: its name as typed, its
/// type, the unit it is dosed in, the size of the pack of its first offer, the line's pack (`500 g`
/// for a pot), and, each as typed, the container of that pack (`pot`, empty for none; left out for
/// the line's own) and the note of that offer (`Réf. 12345`, empty or left out for none). The name
/// of an article another line creates, of its type and unit, gives that article a second offer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArticleOfAnInvoiceLine {
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    pub unit: Unit,
    pub pack_size: TypedQuantity,
    #[serde(default)]
    #[specta(type = String, optional)]
    pub pack_name: Option<String>,
    #[serde(default)]
    #[specta(type = String, optional)]
    pub note: Option<String>,
    /// The variant of its offer, its brand, its range and its label, each as typed, empty or left
    /// out for none (CPT-20 of the acceptance of 0.3.0-rc.2).
    #[serde(default)]
    #[specta(type = String, optional)]
    pub variant: Option<String>,
    #[serde(default)]
    #[specta(type = String, optional)]
    pub brand: Option<String>,
    #[serde(default)]
    #[specta(type = String, optional)]
    pub range: Option<String>,
    #[serde(default)]
    #[specta(type = String, optional)]
    pub label: Option<String>,
}

/// What the price a line gives changes, as the inspector of the line shows it (`M5-hausse`): the
/// new price in the unit of the figure (`9,60 €`, `/ kg`, `null` when the pack does not convert
/// and the price is the pack's) from the invoice's day (`à partir du 28 nov. 2026`), the price
/// before it in the same unit since its day (`9,40 €`, `depuis le 12 nov. 2026`), the change
/// under its heading (`Hausse` or `Baisse`, `2,1 %` in the bad tone for a rise, the good one for a
/// fall); the recipes whose cost per unit it changes, counted (`6 recettes`), those sold by the
/// piece first, each before and after; a sentence for each margin it lowers under its target, or
/// a fall raises to it; and the offers of the article that cost less per unit than the new price,
/// the cheapest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceLineChange {
    pub line_id: Uuid,
    pub article_id: Uuid,
    pub price_shown: String,
    pub per: Option<String>,
    pub from_shown: String,
    pub before_shown: String,
    pub before_since: String,
    pub change_heading: String,
    pub change: Toned,
    pub recipes_shown: String,
    pub recipes: Vec<RecipeChanged>,
    pub margins_said: Vec<String>,
    pub cheaper: Vec<ShownCheaperOffer>,
}

/// An offer of the article that costs less per unit than the price a line gives, as "Moins cher
/// ailleurs" shows it: its supplier (`Grossiste exemple`), and its unit price with its pack
/// (`8,90 € / kg, carton de 10 kg`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownCheaperOffer {
    pub offer_id: Uuid,
    pub supplier_name: String,
    pub said: String,
}

/// An invoice recorded (`M5-prix-enregistres`): the write of its recording, which `undo_write`
/// undoes and the banner's "Annuler" asks; the banner's sentence (`2 prix enregistrés depuis la
/// facture EX-2041`); and the first article, in the order of the lines, whose price it wrote,
/// which Articles opens on, `null` when it wrote none; and the articles it created, in the order
/// of the lines, which Articles says "nouveau" (CPT-29.8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownInvoiceRecording {
    pub write: String,
    pub said: String,
    pub article_id: Option<String>,
    pub created_article_ids: Vec<String>,
}

/// The lines a refusal of the recording is about, in the order of the invoice: each is said on
/// its line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LinesRefused {
    pub line_ids: Vec<Uuid>,
}

/// The line whose offer has a price of the invoice's day another invoice recorded gave, at
/// another price, and that invoice, which the message names by its number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LinePricedByAnInvoice {
    pub line_id: Uuid,
    pub invoice_id: Uuid,
}

/// The invoice of the supplier and of the number already recorded, and the day it was, as the
/// wire writes it (`2026-11-28`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceRecordedAlready {
    pub invoice_id: Uuid,
    pub day: String,
}
