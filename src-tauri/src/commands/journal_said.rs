//! How the Activité page says a change, written in French by the core: which sentences of the
//! catalog say it, the names they say, `sans nom` for one no entry named, and what changed, its
//! heading, its fields with their values before and after and its closing period, written whole.
//! The journal keeps each value in the JSON form of its field; a value of another shape than its
//! field's (a journal written by an earlier version) is said by nothing, never guessed. The words
//! of the objects of every context meet here, as their names do in `journal_to_read`.

use comptoir_forecast::{
    CHARGE_OBJECT_KIND as FORECAST_CHARGE_OBJECT_KIND, FINANCING_OBJECT_KIND, FORECAST_OBJECT_KIND,
    INVESTMENT_OBJECT_KIND, SALE_OBJECT_KIND as FORECAST_SALE_OBJECT_KIND, SCENARIO_OBJECT_KIND,
    STAFF_MEMBER_OBJECT_KIND,
};
use comptoir_journal::{ChangeAction, FieldChange, ObjectName};
use comptoir_kernel::{
    Amount, BEFORE_A_COLON, CalendarDay, Duration, QuantityWireForm, RatioWireForm, Unit, said_day,
    shown_amount, shown_amount_of_a_bill, shown_count, shown_minutes, shown_percentage,
    shown_quantity, shown_quantity_value, shown_with_its_noun,
};
use comptoir_profitability::{
    APPLIANCE_OBJECT_KIND, CHANNEL_OBJECT_KIND, FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND, KWH_PRICE_OBJECT_KIND, PRODUCTION_HOURS_OBJECT_KIND,
    SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, TARGET_HOURLY_RATE_OBJECT_KIND,
    VENUE_OBJECT_KIND,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, Allergen, Cereal, INVOICE_OBJECT_KIND, LABEL_CONFIRMED_OBJECT_KIND,
    LabelName, Nut, OFFER_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND, SUPPLIER_OBJECT_KIND,
    VARIANT_OBJECT_KIND, ValuesSource,
};
use comptoir_recipes::{
    CATEGORY_OBJECT_KIND, COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND,
};
use comptoir_requests::REQUEST_OBJECT_KIND;
use serde_json::Value;

use crate::contract::{JournalNamesShown, JournalSaid};

/// A name no entry until then held.
const UNNAMED: &str = "sans nom";

/// An invoice no entry numbered, as its screen, the banner and the source of a price say it.
const UNNUMBERED: &str = "sans num\u{E9}ro";

// What joins the parts of a detail. French puts a narrow space that never breaks before a colon
// and inside quotation marks.
const BETWEEN_FIELDS: &str = ", ";
const BECOMES: &str = "devient";
const NOTHING: &str = "rien";

/// The largest whole number the interface read exactly, which a value of the journal was said up
/// to: `Number.MAX_SAFE_INTEGER`.
const MOST_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// What a value of a field is, which says how it is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    Text,
    /// A text said between French quotation marks, as the text of a step.
    Quoted,
    /// The key of the type of an article, said by its name.
    ArticleType,
    /// The name of the unit an article is dosed in, said as a phrase.
    DosedIn,
    /// The key of an icon of the catalogue, said by its name.
    Icon,
    /// The key of a colour of the venue, said by its name.
    VenueColour,
    Quantity,
    Amount,
    /// The amount of a fixed charge, said with its period when the entry tells it: `420,00 € par
    /// an`.
    AmountOfAPeriod,
    /// The period of an amount of a fixed charge: `par mois`, `par an`.
    Period,
    /// The day a price or an amount applies from.
    Day,
    Percent,
    Minutes,
    YesOrNo,
    /// The mark of a recipe without nutrition values, said by what its values are: `aucune` when
    /// it is marked, `tirées des composants` otherwise.
    NutritionValues,
    WholeNumber,
    /// The offer a line is costed at: none for the preferred offer of its article, said only once
    /// a line leaves it or comes back to it.
    Offer,
    /// The variant a line asks for: none for any variant of its article, said only once a line
    /// asks for one or stops asking.
    Variant,
    /// The production hours of a week: `30 h par semaine`.
    HoursPerWeek,
    /// The weeks worked in a year: `46 semaines par an`.
    WeeksPerYear,
    /// The rated power of an appliance: `6 kW`.
    Kilowatts,
    /// A rate in percent, as it was typed: the utilisation of an appliance, `60 %`, `62,5 %`, a
    /// rate of a channel or of a product on it, `5,5 %`.
    PercentAsTyped,
    /// A number as it was typed, the quantity of a packaging a piece takes: `1`, `0,5`.
    Number,
    /// A price of the kWh, as its bill gives it: `0,2516 €`.
    AmountOfABill,
    /// The appliance of a step: its name without an appliance as it is written, or the appliance
    /// of the venue its identifier names (`applianceId`), by its name at the entry.
    ApplianceOfAStep,
    /// The article an offer or a component is on (`articleId`), by the name the article its
    /// identifier names had at the entry: said only by an entry that changes it, an offer moved or
    /// a component pointed at another article (CPT-15.11), `Beurre doux 82 % devient Beurre doux`.
    ArticleOfAnEntry,
    /// The allergens an article contains, with the cereals of its gluten and the nuts of its
    /// fruits à coque (CPT-26.17): `soja, lait`, `gluten (blé)`, `aucun`, `pas saisis`.
    Allergens,
    /// The traces of an article, each by its group: `fruits à coque`, `aucune`; said by nothing
    /// while it is not typed.
    Traces,
    /// The values of an article per 100 g, by their energy, `565 kcal`, then those of the six
    /// others that differ from the other side of the change, `sel 0,02 g`; `pas saisies`.
    ValuesPer100G,
    /// Where the values of an article come from, with the day of their last change: `Table de
    /// référence du 2 mars 2026`.
    ValuesSource,
    /// The name of an article on its label, written as the label writes it, its asterisks left
    /// out unless only they changed: `farine de blé`, `le nom de l'article` for none.
    LabelName,
}

/// A field a detail says: its shape, and its label unless its value says what it is.
struct SaidField {
    name: &'static str,
    shape: Shape,
    label: Option<&'static str>,
}

const fn unlabelled(name: &'static str, shape: Shape) -> SaidField {
    SaidField {
        name,
        shape,
        label: None,
    }
}

const fn labelled(name: &'static str, shape: Shape, label: &'static str) -> SaidField {
    SaidField {
        name,
        shape,
        label: Some(label),
    }
}

const NAME: SaidField = labelled("name", Shape::Text, "Nom");
const NOTE: SaidField = labelled("note", Shape::Text, "Note");
const YIELD: &str = "yield";
const YIELD_NOUN: &str = "yieldNoun";
const AMOUNT: &str = "amount";
const PERIOD: &str = "period";
const DATE: &str = "date";
const POSITION: &str = "position";
const APPLIANCE: &str = "appliance";
const APPLIANCE_ID: &str = "applianceId";

/// A kind of object the journal tells: the sentences that say it, the fields its detail says in
/// their order (a field left out, an identifier, the place of a component, the colour of a
/// category, is said by the sentence or by nothing), and the field it is named by, which its
/// sentence says when it is created or deleted.
struct Kind {
    kind: &'static str,
    said: JournalSaid,
    fields: &'static [SaidField],
    named_by: Option<&'static str>,
}

static KINDS: [Kind; 28] = [
    Kind {
        kind: ARTICLE_OBJECT_KIND,
        said: JournalSaid::Article,
        fields: &[
            NAME,
            unlabelled("type", Shape::ArticleType),
            unlabelled("unit", Shape::DosedIn),
            labelled("pieceWeight", Shape::Quantity, "Poids d'une pi\u{E8}ce"),
            labelled("litreWeight", Shape::Quantity, "Poids d'un litre"),
            labelled("icon", Shape::Icon, "Ic\u{F4}ne"),
            labelled("allergens", Shape::Allergens, "Allerg\u{E8}nes"),
            labelled("traces", Shape::Traces, "Traces"),
            labelled("nutrition", Shape::ValuesPer100G, "Valeurs pour 100 g"),
            labelled("valuesSource", Shape::ValuesSource, "D'apr\u{E8}s"),
            labelled("labelName", Shape::LabelName, "Nom sur l'\u{E9}tiquette"),
        ],
        named_by: Some("name"),
    },
    Kind {
        kind: SUPPLIER_OBJECT_KIND,
        said: JournalSaid::Supplier,
        fields: &[NAME, NOTE],
        named_by: Some("name"),
    },
    Kind {
        kind: OFFER_OBJECT_KIND,
        said: JournalSaid::Offer,
        fields: &[
            labelled("articleId", Shape::ArticleOfAnEntry, "Article"),
            labelled("packSize", Shape::Quantity, "Conditionnement"),
            labelled("packName", Shape::Text, "Nom du conditionnement"),
            labelled("isPreferred", Shape::YesOrNo, "Retenue"),
            labelled(
                "isPreferredInVariant",
                Shape::YesOrNo,
                "Retenue dans sa variante",
            ),
            labelled("brand", Shape::Text, "Marque"),
            labelled("range", Shape::Text, "Gamme"),
            labelled("label", Shape::Text, "Label"),
            labelled("link", Shape::Text, "Page du produit"),
            NOTE,
        ],
        named_by: None,
    },
    // A variant is named by its article: its own name is said by its detail.
    Kind {
        kind: VARIANT_OBJECT_KIND,
        said: JournalSaid::Variant,
        fields: &[
            NAME,
            labelled("pieceWeight", Shape::Quantity, "Poids d'une pi\u{E8}ce"),
            labelled("litreWeight", Shape::Quantity, "Poids d'un litre"),
        ],
        named_by: None,
    },
    Kind {
        kind: PURCHASE_PRICE_OBJECT_KIND,
        said: JournalSaid::PurchasePrice,
        fields: &[
            unlabelled("amount", Shape::Amount),
            unlabelled("date", Shape::Day),
        ],
        named_by: None,
    },
    Kind {
        kind: RECIPE_OBJECT_KIND,
        said: JournalSaid::Recipe,
        fields: &[
            NAME,
            labelled(YIELD, Shape::Quantity, "Rendement"),
            labelled(YIELD_NOUN, Shape::Text, "Nom d'une pi\u{E8}ce"),
            labelled(
                "pieceWeightAfterBaking",
                Shape::Quantity,
                "Poids apr\u{E8}s cuisson",
            ),
            labelled(
                "withoutNutritionValues",
                Shape::NutritionValues,
                "Valeurs nutritionnelles",
            ),
        ],
        named_by: Some("name"),
    },
    Kind {
        kind: COMPONENT_OBJECT_KIND,
        said: JournalSaid::Component,
        fields: &[
            labelled("articleId", Shape::ArticleOfAnEntry, "Article"),
            unlabelled("quantity", Shape::Quantity),
            labelled("loss", Shape::Percent, "Perte"),
            NOTE,
            labelled("offerId", Shape::Offer, "Offre"),
            labelled("variantId", Shape::Variant, "Variante"),
            labelled("onDemand", Shape::YesOrNo, "Sur demande, hors co\u{FB}t"),
        ],
        named_by: None,
    },
    Kind {
        kind: STEP_OBJECT_KIND,
        said: JournalSaid::Step,
        fields: &[
            unlabelled("text", Shape::Quoted),
            labelled("workingTime", Shape::Minutes, "Travail"),
            labelled(APPLIANCE, Shape::ApplianceOfAStep, "Appareil"),
            labelled("applianceTime", Shape::Minutes, "Temps d'appareil"),
            labelled("restingTime", Shape::Minutes, "Repos"),
        ],
        named_by: None,
    },
    Kind {
        kind: CATEGORY_OBJECT_KIND,
        said: JournalSaid::Category,
        fields: &[NAME, labelled(POSITION, Shape::WholeNumber, "Place")],
        named_by: Some("name"),
    },
    Kind {
        kind: VENUE_OBJECT_KIND,
        said: JournalSaid::Venue,
        fields: &[
            NAME,
            labelled("timeZone", Shape::Text, "Fuseau horaire"),
            labelled("subjectToVat", Shape::YesOrNo, "Assujettie \u{E0} la TVA"),
            labelled("logo", Shape::Icon, "Logo"),
            labelled("colour", Shape::VenueColour, "Couleur"),
        ],
        named_by: Some("name"),
    },
    Kind {
        kind: FIXED_CHARGE_OBJECT_KIND,
        said: JournalSaid::FixedCharge,
        fields: &[NAME],
        named_by: Some("name"),
    },
    Kind {
        kind: FIXED_CHARGE_AMOUNT_OBJECT_KIND,
        said: JournalSaid::FixedChargeAmount,
        fields: &[
            unlabelled(AMOUNT, Shape::AmountOfAPeriod),
            unlabelled(PERIOD, Shape::Period),
            unlabelled(DATE, Shape::Day),
        ],
        named_by: None,
    },
    Kind {
        kind: TARGET_HOURLY_RATE_OBJECT_KIND,
        said: JournalSaid::TargetHourlyRate,
        fields: &[unlabelled(AMOUNT, Shape::Amount)],
        named_by: Some(DATE),
    },
    Kind {
        kind: PRODUCTION_HOURS_OBJECT_KIND,
        said: JournalSaid::ProductionHours,
        fields: &[
            unlabelled("hoursPerWeek", Shape::HoursPerWeek),
            unlabelled("weeksPerYear", Shape::WeeksPerYear),
        ],
        named_by: Some(DATE),
    },
    Kind {
        kind: APPLIANCE_OBJECT_KIND,
        said: JournalSaid::Appliance,
        fields: &[
            NAME,
            labelled("power", Shape::Kilowatts, "Puissance"),
            labelled("utilisation", Shape::PercentAsTyped, "Utilisation"),
            labelled("icon", Shape::Icon, "Ic\u{F4}ne"),
        ],
        named_by: Some("name"),
    },
    Kind {
        kind: KWH_PRICE_OBJECT_KIND,
        said: JournalSaid::KwhPrice,
        fields: &[unlabelled(AMOUNT, Shape::AmountOfABill)],
        named_by: Some(DATE),
    },
    Kind {
        kind: CHANNEL_OBJECT_KIND,
        said: JournalSaid::Channel,
        fields: &[
            NAME,
            labelled(
                "defaultVatRate",
                Shape::PercentAsTyped,
                "TVA par d\u{E9}faut",
            ),
            labelled(
                "flatAmountPerPiece",
                Shape::AmountOfABill,
                "Forfait par pi\u{E8}ce",
            ),
            labelled("targetMarginRate", Shape::PercentAsTyped, "Marge cible"),
        ],
        named_by: Some("name"),
    },
    Kind {
        kind: SALE_OBJECT_KIND,
        said: JournalSaid::Sale,
        fields: &[
            labelled("price", Shape::AmountOfABill, "Prix"),
            labelled("vatRate", Shape::PercentAsTyped, "TVA"),
        ],
        named_by: None,
    },
    Kind {
        kind: SALE_PACKAGING_OBJECT_KIND,
        said: JournalSaid::SalePackaging,
        fields: &[labelled(
            "quantityPerPiece",
            Shape::Number,
            "Quantit\u{E9} par pi\u{E8}ce",
        )],
        named_by: None,
    },
    // A request is said by the verb and the detail the core writes for it (CPT-16.11).
    Kind {
        kind: REQUEST_OBJECT_KIND,
        said: JournalSaid::Request,
        fields: &[],
        named_by: None,
    },
    // An invoice is said by its number and by the source of its write, `Depuis une facture.`: what
    // its recording wrote is counted among the other objects (CPT-29.17).
    Kind {
        kind: INVOICE_OBJECT_KIND,
        said: JournalSaid::Invoice,
        fields: &[],
        named_by: Some("number"),
    },
    // The forecast is said by its settings a person types, its calendar and its lists of months
    // said by nothing (CPT-27.21), and by what the dossier says of the project (CPT-27.16).
    Kind {
        kind: FORECAST_OBJECT_KIND,
        said: JournalSaid::Forecast,
        fields: &[
            labelled(
                "contributionRate",
                Shape::PercentAsTyped,
                "Taux de cotisations",
            ),
            labelled(
                "netPayAimedFor",
                Shape::Amount,
                "R\u{E9}mun\u{E9}ration nette vis\u{E9}e",
            ),
            labelled(
                "changeOfTheSecondYear",
                Shape::PercentAsTyped,
                "\u{C9}volution de l'ann\u{E9}e 2",
            ),
            labelled(
                "changeOfTheThirdYear",
                Shape::PercentAsTyped,
                "\u{C9}volution de l'ann\u{E9}e 3",
            ),
            labelled("ownContribution", Shape::Amount, "Apport personnel"),
            labelled("purchasesVatRate", Shape::PercentAsTyped, "TVA des achats"),
            labelled("presentation", Shape::Quoted, "Pr\u{E9}sentation"),
            labelled("activity", Shape::Text, "Activit\u{E9}"),
            labelled("place", Shape::Text, "Lieu"),
            labelled("opening", Shape::Text, "Ouverture"),
            labelled("status", Shape::Text, "Statut"),
        ],
        named_by: None,
    },
    // A sale of the forecast is said by its name and the figures a person types, its basket, its
    // pieces and its lists of months said by nothing (CPT-27.21).
    Kind {
        kind: FORECAST_SALE_OBJECT_KIND,
        said: JournalSaid::ForecastSale,
        fields: &[
            NAME,
            labelled(
                "visitorsInWinter",
                Shape::Number,
                "Clients par jour l'hiver",
            ),
            labelled(
                "visitorsInSummer",
                Shape::Number,
                "Clients par jour l'\u{E9}t\u{E9}",
            ),
            labelled("placement", Shape::Amount, "Emplacement"),
            labelled("pricePerPerson", Shape::Amount, "Prix par personne"),
            labelled("peopleInWinter", Shape::Number, "Participants l'hiver"),
            labelled(
                "peopleInSummer",
                Shape::Number,
                "Participants l'\u{E9}t\u{E9}",
            ),
            labelled("hoursPerDate", Shape::Number, "Heures par date"),
            labelled("amount", Shape::Amount, "Montant sur l'ann\u{E9}e"),
            labelled("lastYear", Shape::Amount, "L'an dernier"),
            NOTE,
        ],
        named_by: Some("name"),
    },
    // A charge of the forecast is said by its name and the figures a person types, its dated
    // changes and its sales said by nothing (CPT-27.22).
    Kind {
        kind: FORECAST_CHARGE_OBJECT_KIND,
        said: JournalSaid::ForecastCharge,
        fields: &[
            NAME,
            labelled("low", Shape::Amount, "Basse"),
            labelled("kept", Shape::Amount, "Retenu"),
            labelled("high", Shape::Amount, "Haute"),
            labelled("rate", Shape::PercentAsTyped, "Taux"),
            labelled("amount", Shape::Amount, "Montant"),
            labelled("vatRate", Shape::PercentAsTyped, "TVA"),
            NOTE,
        ],
        named_by: Some("name"),
    },
    // A person of the staff is said by their name, their description and their hourly cost, their
    // hours said by nothing (CPT-27.22).
    Kind {
        kind: STAFF_MEMBER_OBJECT_KIND,
        said: JournalSaid::ForecastStaffMember,
        fields: &[
            NAME,
            labelled("description", Shape::Text, "Description"),
            labelled("hourlyCost", Shape::Amount, "Co\u{FB}t horaire"),
            NOTE,
        ],
        named_by: Some("name"),
    },
    // An investment of the forecast is said by its name, its category and the figures a person
    // types (CPT-27.32).
    Kind {
        kind: INVESTMENT_OBJECT_KIND,
        said: JournalSaid::ForecastInvestment,
        fields: &[
            NAME,
            labelled("category", Shape::Text, "Cat\u{E9}gorie"),
            labelled("low", Shape::Amount, "Basse"),
            labelled("kept", Shape::Amount, "Retenu"),
            labelled("high", Shape::Amount, "Haute"),
            labelled("depreciationYears", Shape::WholeNumber, "Amorti sur"),
            labelled("vatRate", Shape::PercentAsTyped, "TVA"),
            NOTE,
        ],
        named_by: Some("name"),
    },
    // A loan or an aid of the forecast is said by its name and the figures a person types, the
    // month of an aid said by nothing (CPT-27.32).
    Kind {
        kind: FINANCING_OBJECT_KIND,
        said: JournalSaid::ForecastFinancing,
        fields: &[
            NAME,
            labelled("amount", Shape::Amount, "Montant"),
            labelled("yearlyRate", Shape::PercentAsTyped, "Taux"),
            labelled("months", Shape::WholeNumber, "Dur\u{E9}e"),
            labelled("deferral", Shape::WholeNumber, "Diff\u{E9}r\u{E9}"),
            NOTE,
        ],
        named_by: Some("name"),
    },
    // A scenario of the forecast is said by its name, its changes said by nothing (CPT-27.24).
    Kind {
        kind: SCENARIO_OBJECT_KIND,
        said: JournalSaid::ForecastScenario,
        fields: &[NAME],
        named_by: Some("name"),
    },
];

fn kind_of(kind: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|told| told.kind == kind)
}

/// Which sentences of the catalog say a change of an object of this kind.
pub fn said_of(kind: &str) -> JournalSaid {
    kind_of(kind).map_or(JournalSaid::Other, |told| told.said)
}

/// The noun an object of a kind is counted by, in the singular and the plural: `composant`,
/// `composants`.
pub(super) fn counted_as(said: JournalSaid) -> (&'static str, &'static str) {
    match said {
        JournalSaid::Article => ("article", "articles"),
        JournalSaid::Supplier => ("fournisseur", "fournisseurs"),
        JournalSaid::Offer => ("offre", "offres"),
        JournalSaid::Variant => ("variante", "variantes"),
        JournalSaid::PurchasePrice => ("prix", "prix"),
        JournalSaid::Recipe => ("recette", "recettes"),
        JournalSaid::Component => ("composant", "composants"),
        JournalSaid::Step => ("\u{E9}tape", "\u{E9}tapes"),
        JournalSaid::Category => ("cat\u{E9}gorie", "cat\u{E9}gories"),
        JournalSaid::Venue => ("\u{E9}tablissement", "\u{E9}tablissements"),
        JournalSaid::FixedCharge => ("charge fixe", "charges fixes"),
        JournalSaid::FixedChargeAmount => ("montant", "montants"),
        JournalSaid::TargetHourlyRate => ("taux horaire cible", "taux horaires cibles"),
        // The glossary's term kept, the noun counted is the entry typed, as "non saisi" says it.
        JournalSaid::ProductionHours => (
            "saisie des heures de production",
            "saisies des heures de production",
        ),
        JournalSaid::Appliance => ("appareil", "appareils"),
        JournalSaid::KwhPrice => ("prix du kWh", "prix du kWh"),
        JournalSaid::Channel => ("canal", "canaux"),
        JournalSaid::Sale => ("vente", "ventes"),
        JournalSaid::SalePackaging => ("emballage", "emballages"),
        JournalSaid::Request => ("demande", "demandes"),
        JournalSaid::Invoice => ("facture", "factures"),
        JournalSaid::Forecast => ("pr\u{E9}visionnel", "pr\u{E9}visionnels"),
        JournalSaid::ForecastSale => ("vente", "ventes"),
        JournalSaid::ForecastCharge => ("charge", "charges"),
        JournalSaid::ForecastStaffMember => ("personne", "personnes"),
        JournalSaid::ForecastInvestment => ("investissement", "investissements"),
        JournalSaid::ForecastFinancing => ("financement", "financements"),
        JournalSaid::ForecastScenario => ("sc\u{E9}nario", "sc\u{E9}narios"),
        JournalSaid::Other => ("objet", "objets"),
    }
}

/// The other objects of a write, counted by their kind in the order given, written: `8
/// composants, 5 étapes.`; nothing for a write of one object.
pub fn others_shown(others: &[(String, u64)]) -> Option<String> {
    if others.is_empty() {
        return None;
    }
    let counted: Vec<String> = others
        .iter()
        .map(|(kind, count)| {
            // A label an invoice confirmed for its supplier is no object the journal tells: it is
            // counted by the glossary's word.
            let (singular, plural) = if kind == LABEL_CONFIRMED_OBJECT_KIND {
                ("libell\u{E9}", "libell\u{E9}s")
            } else {
                counted_as(said_of(kind))
            };
            shown_count(*count, singular, plural)
        })
        .collect();
    Some(format!("{}.", counted.join(BETWEEN_FIELDS)))
}

fn said_name(named: Option<&ObjectName>) -> String {
    named
        .and_then(|named| named.name.clone())
        .unwrap_or_else(|| UNNAMED.to_string())
}

/// The names the sentence and the detail of a change say, read by the kind of what they name,
/// `sans nom` for one no entry named, `sans numéro` for an invoice; a dated value of a setting by its day. A component is named by its recipe, then by its article or
/// the recipe it nests, which may be of the same kind: there alone the order of the names tells
/// them apart. A sale is named by its channel, then by its product, a recipe or an article; a
/// packaging by the same two, then by its article, last, which may be of the kind of the product.
pub fn names_shown(kind: &str, names: &[ObjectName]) -> JournalNamesShown {
    let of_kind = |kind: &str| said_name(names.iter().find(|named| named.kind == kind));
    let packaging = (kind == SALE_PACKAGING_OBJECT_KIND)
        .then(|| {
            names
                .iter()
                .rposition(|named| named.kind == ARTICLE_OBJECT_KIND)
        })
        .flatten();
    // Only a sale and its packaging sell a product: the recipe of a step is no product.
    let sold = [SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND].contains(&kind);
    let product = names.iter().enumerate().find(|(place, named)| {
        sold && Some(*place) != packaging
            && [RECIPE_OBJECT_KIND, ARTICLE_OBJECT_KIND].contains(&named.kind.as_str())
    });
    let recipe = names
        .iter()
        .position(|named| named.kind == RECIPE_OBJECT_KIND);
    // A dated value of a setting of the work is named by its day, said as a sentence says it.
    let dated = [
        TARGET_HOURLY_RATE_OBJECT_KIND,
        PRODUCTION_HOURS_OBJECT_KIND,
        KWH_PRICE_OBJECT_KIND,
    ]
    .contains(&kind);
    let name = match names.iter().find(|named| named.kind == kind) {
        Some(ObjectName { name: None, .. }) | None if kind == INVOICE_OBJECT_KIND => {
            UNNUMBERED.to_string()
        }
        named => said_name(named),
    };
    JournalNamesShown {
        name: match CalendarDay::parse(&name) {
            Ok(day) if dated => said_day(&day),
            _ => name,
        },
        charge: of_kind(FIXED_CHARGE_OBJECT_KIND),
        channel: of_kind(CHANNEL_OBJECT_KIND),
        product: said_name(product.map(|(_, named)| named)),
        article: match packaging {
            Some(place) => said_name(names.get(place)),
            None => of_kind(ARTICLE_OBJECT_KIND),
        },
        supplier: of_kind(SUPPLIER_OBJECT_KIND),
        recipe: said_name(recipe.and_then(|place| names.get(place))),
        component: said_name(
            names
                .iter()
                .enumerate()
                .find(|(place, _)| Some(*place) != recipe)
                .map(|(_, named)| named),
        ),
    }
}

fn safe_integer(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .filter(|number| (-MOST_SAFE_INTEGER..=MOST_SAFE_INTEGER).contains(number))
}

pub(super) fn ratio_of(value: &Value) -> Option<comptoir_kernel::Ratio> {
    RatioWireForm {
        numerator: value.get("numerator")?.as_str()?.to_string(),
        denominator: value.get("denominator")?.as_str()?.to_string(),
    }
    .read()
    .ok()
}

/// A quantity, in pieces with their noun when one is given: `24 financiers`.
fn quantity_said(value: &Value, noun: Option<&Value>) -> Option<String> {
    let quantity = QuantityWireForm {
        value: RatioWireForm {
            numerator: value.get("value")?.get("numerator")?.as_str()?.to_string(),
            denominator: value
                .get("value")?
                .get("denominator")?
                .as_str()?
                .to_string(),
        },
        unit: value.get("unit")?.as_str()?.to_string(),
    }
    .read()
    .ok()?;
    match noun.and_then(Value::as_str) {
        Some(noun) if quantity.unit() == Unit::Piece => {
            Some(shown_with_its_noun(quantity.value(), noun))
        }
        _ => Some(shown_quantity(&quantity)),
    }
}

fn text_said(shape: Shape, text: &str) -> Option<String> {
    match shape {
        Shape::Quoted => Some(format!("\u{AB}\u{202F}{text}\u{202F}\u{BB}")),
        Shape::ArticleType => match text {
            "ingredient" => Some("Ingr\u{E9}dient".to_string()),
            "packaging" => Some("Emballage".to_string()),
            "resold_as_it_is" => Some("Revendu tel quel".to_string()),
            _ => None,
        },
        Shape::Icon => comptoir_icons::IconKey::of(text).map(|icon| icon.name().to_string()),
        Shape::VenueColour => comptoir_profitability::VenueColour::of(text)
            .map(|colour| super::venue::colour_said(colour).to_string()),
        Shape::DosedIn => match text {
            "gram" => Some("se dose en grammes".to_string()),
            "kilogram" => Some("se dose en kilogrammes".to_string()),
            "millilitre" => Some("se dose en millilitres".to_string()),
            "litre" => Some("se dose en litres".to_string()),
            "piece" => Some("se dose \u{E0} la pi\u{E8}ce".to_string()),
            _ => None,
        },
        Shape::Day => CalendarDay::parse(text)
            .ok()
            .map(|day| format!("\u{E0} partir du {}", said_day(&day))),
        Shape::Period => match text {
            "month" => Some("par mois".to_string()),
            "year" => Some("par an".to_string()),
            _ => None,
        },
        _ => Some(text.to_string()),
    }
}

/// A value as the page says it, or nothing for a value of another shape, `null` among them. A
/// quantity in pieces is said with the noun of a piece when one is given, the amount of a fixed
/// charge with its period.
fn value_said(shape: Shape, value: Option<&Value>, companion: Option<&Value>) -> Option<String> {
    let value = value?;
    match shape {
        Shape::Quantity => quantity_said(value, companion),
        Shape::Amount => ratio_of(value).map(|euros| shown_amount(&Amount::of_euros(euros))),
        Shape::AmountOfAPeriod => {
            let amount = ratio_of(value).map(|euros| shown_amount(&Amount::of_euros(euros)))?;
            let period = companion
                .and_then(Value::as_str)
                .and_then(|period| text_said(Shape::Period, period));
            Some(match period {
                Some(period) => format!("{amount} {period}"),
                None => amount,
            })
        }
        Shape::HoursPerWeek => {
            ratio_of(value).map(|hours| format!("{} h par semaine", shown_quantity_value(&hours)))
        }
        Shape::WeeksPerYear => safe_integer(value).map(|weeks| format!("{weeks} semaines par an")),
        Shape::Kilowatts => {
            ratio_of(value).map(|power| format!("{}\u{A0}kW", shown_quantity_value(&power)))
        }
        Shape::PercentAsTyped => {
            ratio_of(value).map(|percent| format!("{}\u{A0}%", shown_quantity_value(&percent)))
        }
        Shape::Number => ratio_of(value).map(|number| shown_quantity_value(&number)),
        Shape::AmountOfABill => {
            ratio_of(value).map(|euros| shown_amount_of_a_bill(&Amount::of_euros(euros)))
        }
        Shape::Percent => ratio_of(value).map(|percent| shown_percentage(&percent)),
        Shape::Minutes => safe_integer(value)
            .and_then(|minutes| Duration::of_minutes(minutes, "a time of the journal").ok())
            .map(|duration| shown_minutes(&duration)),
        Shape::WholeNumber => safe_integer(value).map(|number| number.to_string()),
        Shape::YesOrNo => value
            .as_bool()
            .map(|yes| if yes { "oui" } else { "non" }.to_string()),
        Shape::NutritionValues => value.as_bool().map(|without| {
            if without {
                "aucune"
            } else {
                "tir\u{E9}es des composants"
            }
            .to_string()
        }),
        Shape::Offer => Some(
            if value.is_null() {
                "l'offre pr\u{E9}f\u{E9}r\u{E9}e"
            } else {
                "une offre retenue"
            }
            .to_string(),
        ),
        Shape::Variant => Some(
            if value.is_null() {
                "toute variante"
            } else {
                "une variante retenue"
            }
            .to_string(),
        ),
        // Said by its name, which the objects of the entry hold (`article_of_an_entry_said`).
        Shape::ArticleOfAnEntry => None,
        Shape::Allergens => allergens_said(value),
        Shape::Traces => traces_said(value),
        Shape::ValuesPer100G => values_per_100_g_said(value, companion),
        Shape::ValuesSource => values_source_said(value),
        Shape::LabelName => label_name_said(value, companion),
        Shape::Text
        | Shape::ApplianceOfAStep
        | Shape::Quoted
        | Shape::ArticleType
        | Shape::DosedIn
        | Shape::Icon
        | Shape::VenueColour
        | Shape::Period
        | Shape::Day => text_said(shape, value.as_str()?),
    }
}

fn told<'a>(fields: &'a [FieldChange], name: &str) -> Option<&'a FieldChange> {
    fields.iter().find(|field| field.name() == name)
}

/// The value a field shows for its action: the one after, before for a deletion, or both.
fn values_said(
    said: &SaidField,
    field: &FieldChange,
    action: ChangeAction,
    fields: &[FieldChange],
) -> Option<String> {
    if said_by_nothing(said.shape, field) {
        return None;
    }
    // A yield is said with its noun, the amount of a charge with its period; the values of an
    // article and its name on the label beside the other side of the change.
    let nouns = match said.shape {
        Shape::Quantity if said.name == YIELD => told(fields, YIELD_NOUN),
        Shape::AmountOfAPeriod => told(fields, PERIOD),
        _ => None,
    };
    let beside_the_other = matches!(said.shape, Shape::ValuesPer100G | Shape::LabelName);
    let before = value_said(
        said.shape,
        field.before(),
        if beside_the_other {
            field.after()
        } else {
            nouns.and_then(FieldChange::before)
        },
    );
    let after = value_said(
        said.shape,
        field.after(),
        if beside_the_other {
            field.before()
        } else {
            nouns.and_then(FieldChange::after)
        },
    );
    let preferred = |value: Option<&Value>| value.is_none_or(Value::is_null);
    match action {
        ChangeAction::Created | ChangeAction::Deleted
            if matches!(said.shape, Shape::Offer | Shape::Variant)
                && preferred(if action == ChangeAction::Created {
                    field.after()
                } else {
                    field.before()
                }) =>
        {
            None
        }
        ChangeAction::Created => after,
        ChangeAction::Deleted => before,
        ChangeAction::Changed if before.is_none() && after.is_none() => None,
        // A source whose day and offer moved alone says nothing more than it was.
        ChangeAction::Changed if said.shape == Shape::ValuesSource && before == after => None,
        ChangeAction::Changed => Some(format!(
            "{} {BECOMES} {}",
            before.as_deref().unwrap_or(NOTHING),
            after.as_deref().unwrap_or(NOTHING)
        )),
    }
}

/// Whether a change of a field is said by nothing: the traces of an article first typed with
/// none, or given up with its allergens, which the line of its allergens says.
fn said_by_nothing(shape: Shape, field: &FieldChange) -> bool {
    let none = |value: Option<&Value>| value.and_then(Value::as_array).is_some_and(Vec::is_empty);
    let not_typed = |value: Option<&Value>| value.is_none_or(Value::is_null);
    shape == Shape::Traces
        && ((not_typed(field.before()) && none(field.after()))
            || (none(field.before()) && not_typed(field.after())))
}

/// A name of the fourteen, a cereal or a nut in the middle of a sentence: its first letter
/// lowered, `lait`, `œufs`, `noix du Brésil` kept.
fn lowered(name: &str) -> String {
    let mut characters = name.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_lowercase().collect::<String>() + characters.as_str()
    })
}

/// The keys of a list of the journal, each read by `of_key`; nothing when one is none of them.
fn keys_of<T>(value: &Value, of_key: fn(&str) -> Option<T>) -> Option<Vec<T>> {
    value
        .as_array()?
        .iter()
        .map(|key| of_key(key.as_str()?))
        .collect()
}

/// The allergens an article contains as the journal keeps them, `{"contained": ["gluten"],
/// "cereals": ["wheat"], "nuts": []}`, said with their kinds: `gluten (blé)`; `aucun` for none,
/// `pas saisis` for `null`.
fn allergens_said(value: &Value) -> Option<String> {
    if value.is_null() {
        return Some("pas saisis".to_string());
    }
    let contained = keys_of(value.get("contained")?, Allergen::of_key)?;
    let cereals = keys_of(value.get("cereals")?, Cereal::of_key)?;
    let nuts = keys_of(value.get("nuts")?, Nut::of_key)?;
    if contained.is_empty() {
        return Some("aucun".to_string());
    }
    let said: Vec<String> = contained
        .iter()
        .map(|&allergen| {
            let kinds: Vec<&str> = match allergen {
                Allergen::Gluten => cereals.iter().map(|c| c.name()).collect(),
                Allergen::Nuts => nuts.iter().map(|n| n.name()).collect(),
                _ => Vec::new(),
            };
            let name = lowered(allergen.name());
            if kinds.is_empty() {
                name
            } else {
                format!("{name} ({})", kinds.join(", "))
            }
        })
        .collect();
    Some(said.join(", "))
}

/// The traces of an article as the journal keeps them, `["nuts"]`, each by its group: `fruits à
/// coque`; `aucune` for none, nothing for `null`.
fn traces_said(value: &Value) -> Option<String> {
    let traces = keys_of(value, Allergen::of_key)?;
    if traces.is_empty() {
        return Some("aucune".to_string());
    }
    let said: Vec<String> = traces.iter().map(|t| lowered(t.name())).collect();
    Some(said.join(", "))
}

/// The words of the six values beside the energy, as a sentence says them.
const VALUES_BESIDE_THE_ENERGY: [(&str, &str); 6] = [
    ("fat", "mati\u{E8}res grasses"),
    ("saturates", "satur\u{E9}es"),
    ("carbohydrate", "glucides"),
    ("sugars", "sucres"),
    ("protein", "prot\u{E9}ines"),
    ("salt", "sel"),
];

/// The values of an article per 100 g as the journal keeps them, the exact wire form of each,
/// said by their energy, then those of the six others that differ from the values of the other
/// side of the change, when it has some: `565 kcal, sel 0,02 g`; `pas saisies` for `null`.
fn values_per_100_g_said(value: &Value, other: Option<&Value>) -> Option<String> {
    if value.is_null() {
        return Some("pas saisies".to_string());
    }
    let energy = ratio_of(value.get("energy")?)?;
    let mut said = vec![format!("{} kcal", shown_quantity_value(&energy))];
    for (key, words) in VALUES_BESIDE_THE_ENERGY {
        let grams = ratio_of(value.get(key)?)?;
        let theirs = other.and_then(|other| other.get(key)).and_then(ratio_of);
        if theirs.is_some_and(|theirs| theirs != grams) {
            said.push(format!("{words} {} g", shown_quantity_value(&grams)));
        }
    }
    Some(said.join(", "))
}

/// Where the values come from as the journal keeps it, `{"source": "reference_table", "day":
/// "2026-03-02", "offerId": null}`, said with its day: `Table de référence du 2 mars 2026`.
fn values_source_said(value: &Value) -> Option<String> {
    let source = ValuesSource::of_key(value.get("source")?.as_str()?)?;
    let day = CalendarDay::parse(value.get("day")?.as_str()?).ok()?;
    Some(format!("{} du {}", source.name(), said_day(&day)))
}

/// The name of an article on its label as typed, said as the label writes it, without its
/// asterisks, unless the other side of the change writes the same, which only its marks tell
/// apart; `le nom de l'article` for `null`, its name standing for it.
fn label_name_said(value: &Value, other: Option<&Value>) -> Option<String> {
    let written = |value: &Value| -> Option<String> {
        if value.is_null() {
            return Some("le nom de l'article".to_string());
        }
        let typed = value.as_str()?;
        Some(LabelName::parse(typed).ok()??.written())
    };
    let mine = written(value)?;
    if other.and_then(written).is_some_and(|theirs| theirs == mine) {
        return value.as_str().map(str::to_string);
    }
    Some(mine)
}

/// The appliance of a step on one side of a change: its name without an appliance, or the name the
/// appliance of the venue it uses had at the entry, `sans nom` for one no entry named; nothing
/// for no appliance.
fn appliance_of_a_step(
    name: Option<&Value>,
    id: Option<&Value>,
    names: &[ObjectName],
) -> Option<String> {
    if let Some(Value::String(name)) = name {
        return Some(name.clone());
    }
    let Some(Value::String(id)) = id else {
        return None;
    };
    Some(said_name(names.iter().find(|named| {
        named.kind == APPLIANCE_OBJECT_KIND && named.id.eq_ignore_ascii_case(id)
    })))
}

/// The appliance of a step as its detail says it, from its two fields, its name without an
/// appliance and the identifier of an appliance of the venue, one of the two or none on each side:
/// `Appareil : four ventilé devient Four ventilé`.
fn appliance_of_a_step_said(
    field: &FieldChange,
    fields: &[FieldChange],
    action: ChangeAction,
    names: &[ObjectName],
) -> Option<String> {
    let id = told(fields, APPLIANCE_ID);
    let before = appliance_of_a_step(field.before(), id.and_then(FieldChange::before), names);
    let after = appliance_of_a_step(field.after(), id.and_then(FieldChange::after), names);
    match action {
        ChangeAction::Created => after,
        ChangeAction::Deleted => before,
        ChangeAction::Changed if before.is_none() && after.is_none() => None,
        ChangeAction::Changed => Some(format!(
            "{} {BECOMES} {}",
            before.as_deref().unwrap_or(NOTHING),
            after.as_deref().unwrap_or(NOTHING)
        )),
    }
}

/// The article an entry moved an offer or pointed a component from and to, each by the name it
/// had at the entry, `sans nom` for one no entry named: `Beurre doux 82 % devient Beurre doux`;
/// nothing for an entry that creates or deletes the object, whose sentence names its article, nor
/// for one that writes the same article before and after.
fn article_of_an_entry_said(
    field: &FieldChange,
    action: ChangeAction,
    names: &[ObjectName],
) -> Option<String> {
    if action != ChangeAction::Changed || field.before() == field.after() {
        return None;
    }
    let named =
        |value: Option<&Value>| match value {
            Some(Value::String(id)) => Some(said_name(names.iter().find(|named| {
                named.kind == ARTICLE_OBJECT_KIND && named.id.eq_ignore_ascii_case(id)
            }))),
            _ => None,
        };
    Some(format!(
        "{} {BECOMES} {}",
        named(field.before())?,
        named(field.after())?
    ))
}

/// What comes before the fields: a step by its place, a price by its supplier, a line of a recipe
/// changed by what it is.
fn heading_of(
    kind: &Kind,
    action: ChangeAction,
    fields: &[FieldChange],
    names: &JournalNamesShown,
) -> Option<String> {
    match kind.said {
        JournalSaid::Step => {
            let position = told(fields, POSITION)?;
            let place = position
                .after()
                .filter(|after| !after.is_null())
                .or(position.before())?;
            Some(format!("\u{C9}tape {}", place.as_i64()?))
        }
        JournalSaid::PurchasePrice => Some(names.supplier.clone()),
        // A change of the unit an article is dosed in is told by its name (CPT-6): `Dosage de
        // Œufs exemple : grammes → pièces`.
        JournalSaid::Article
            if action == ChangeAction::Changed
                && told(fields, "unit").and_then(dose_changed_said).is_some() =>
        {
            Some(format!("Dosage de {}", names.name))
        }
        // A component pointed at another article is said by its line `Article`, which names both:
        // no heading of the article it now names before it.
        JournalSaid::Component
            if action == ChangeAction::Changed
                && !told(fields, "articleId")
                    .is_some_and(|article| article.before() != article.after()) =>
        {
            Some(names.component.clone())
        }
        _ => None,
    }
}

/// A change of the unit an article is dosed in, by the units' words: `grammes → pièces`.
fn dose_changed_said(field: &FieldChange) -> Option<String> {
    let units = |value: Option<&Value>| {
        Some(match value?.as_str()? {
            "gram" => "grammes",
            "kilogram" => "kilogrammes",
            "millilitre" => "millilitres",
            "litre" => "litres",
            "piece" => "pi\u{E8}ces",
            _ => return None,
        })
    };
    Some(format!(
        "{} \u{2192} {}",
        units(field.before())?,
        units(field.after())?
    ))
}

/// Whether a detail ends with a punctuation of its own, or a quotation closed, and so takes no
/// period.
fn ends_itself(detail: &str) -> bool {
    detail.ends_with(['.', '!', '?', '\u{2026}', '\u{BB}'])
}

/// What changed, written whole: `Crème citron : 550 g devient 600 g.`; nothing when nothing is
/// said of it, or of an object of a kind the journal does not tell. The objects the entry is
/// named by (`object_names`) name the appliance of a step.
pub fn detail_shown(
    kind: &str,
    action: ChangeAction,
    fields: &[FieldChange],
    names: &JournalNamesShown,
    object_names: &[ObjectName],
) -> Option<String> {
    let kind = kind_of(kind)?;
    let in_the_sentence = (action != ChangeAction::Changed)
        .then_some(kind.named_by)
        .flatten();
    // A yield is told whole, with its noun, which says it: `24 financiers`; the amount of a charge
    // with its period: `420,00 € par an`.
    let in_the_yield = told(fields, YIELD).map(|_| YIELD_NOUN);
    let in_the_amount = (kind.said == JournalSaid::FixedChargeAmount)
        .then(|| told(fields, AMOUNT).map(|_| PERIOD))
        .flatten();
    let said: Vec<String> = kind
        .fields
        .iter()
        .filter(|said| {
            let told_elsewhere = [in_the_sentence, in_the_yield, in_the_amount];
            !told_elsewhere.contains(&Some(said.name))
        })
        .filter_map(|said| {
            let field = told(fields, said.name)?;
            let value = if said.shape == Shape::ApplianceOfAStep {
                appliance_of_a_step_said(field, fields, action, object_names)?
            } else if said.shape == Shape::ArticleOfAnEntry {
                article_of_an_entry_said(field, action, object_names)?
            } else if let Some(dose) = (said.shape == Shape::DosedIn
                && action == ChangeAction::Changed)
                .then(|| dose_changed_said(field))
                .flatten()
            {
                dose
            } else {
                values_said(said, field, action, fields)?
            };
            Some(match said.label {
                Some(label) => format!("{label}{BEFORE_A_COLON} {value}"),
                None => value,
            })
        })
        .collect();
    let fields_said = said.join(BETWEEN_FIELDS);
    let detail = match heading_of(kind, action, fields, names) {
        Some(heading) if !fields_said.is_empty() => {
            format!("{heading}{BEFORE_A_COLON} {fields_said}")
        }
        Some(heading) => heading,
        None => fields_said,
    };
    if detail.is_empty() {
        return None;
    }
    Some(if ends_itself(&detail) {
        detail
    } else {
        format!("{detail}.")
    })
}

/// The label of the quantity of a component, as the inspector of a write shows it.
pub const QUANTITY_LABEL: &str = "Quantit\u{E9}";

/// The label of a field the detail says by its value alone, as the inspector of a write shows it
/// beside its values (CPT-16.9).
fn label_in_the_inspector(said: JournalSaid, field: &str) -> &'static str {
    match (said, field) {
        (JournalSaid::PurchasePrice, AMOUNT) => "Prix",
        (JournalSaid::TargetHourlyRate, AMOUNT) => "Taux horaire cible",
        (JournalSaid::KwhPrice, AMOUNT) => "Prix du kWh",
        (_, AMOUNT) => "Montant",
        (_, DATE) => "Date",
        (_, PERIOD) => "P\u{E9}riode",
        (_, "type") => "Type",
        (_, "unit") => "Dosage",
        (_, "quantity") => QUANTITY_LABEL,
        (_, "text") => "Texte",
        (_, "hoursPerWeek") => "Heures par semaine",
        (_, "weeksPerYear") => "Semaines par an",
        _ => "Valeur",
    }
}

/// One side of a value of a field, written as the detail writes it for an object created (the
/// value after) or deleted (the value before), the fields of the entry giving what goes with it.
fn one_side(
    said: &SaidField,
    value: Option<&Value>,
    before: bool,
    fields: &[FieldChange],
    object_names: &[ObjectName],
) -> Option<String> {
    let value = value.cloned();
    let (one, action) = if before {
        (
            FieldChange::with_values(said.name, value, None),
            ChangeAction::Deleted,
        )
    } else {
        (
            FieldChange::with_values(said.name, None, value),
            ChangeAction::Created,
        )
    };
    match said.shape {
        Shape::ApplianceOfAStep => appliance_of_a_step_said(&one, fields, action, object_names),
        Shape::ArticleOfAnEntry => {
            let id = one.before().or(one.after())?.as_str()?;
            Some(said_name(object_names.iter().find(|named| {
                named.kind == ARTICLE_OBJECT_KIND && named.id.eq_ignore_ascii_case(id)
            })))
        }
        _ => values_said(said, &one, action, fields),
    }
}

/// Each field an entry changed, as the inspector of a write shows it (CPT-16.9): its label, and
/// its value before and after, each written as the detail writes it; nothing before for an object
/// created, nothing after for one deleted. The fields the detail says nothing of are left out, as
/// it leaves them out.
pub fn values_shown(
    kind: &str,
    action: ChangeAction,
    fields: &[FieldChange],
    object_names: &[ObjectName],
) -> Vec<(String, Option<String>, Option<String>)> {
    let Some(kind) = kind_of(kind) else {
        return Vec::new();
    };
    kind.fields
        .iter()
        .filter(|said| said.name != YIELD_NOUN && said.name != PERIOD)
        .filter_map(|said| {
            let field = told(fields, said.name)?;
            let label = said
                .label
                .unwrap_or_else(|| label_in_the_inspector(kind.said, said.name))
                .to_string();
            let side = |before: bool| {
                let value = if before {
                    field.before()
                } else {
                    field.after()
                };
                one_side(said, value, before, fields, object_names)
            };
            let before = (action != ChangeAction::Created)
                .then(|| side(true))
                .flatten();
            let after = (action != ChangeAction::Deleted)
                .then(|| side(false))
                .flatten();
            (before.is_some() || after.is_some()).then_some((label, before, after))
        })
        .collect()
}

/// The object of a change as a sentence names it, from its names as the journal says them: itself
/// by its name, a component by what it is (`Crème citron`), a price, an offer, a variant, a step,
/// an amount, a sale and its packaging by what they belong to (`Le prix de Beurre doux 82 % chez
/// Laiterie exemple`), a dated value of a setting by its day (CPT-16.9).
pub fn named_in_a_sentence(kind: &str, names: &JournalNamesShown) -> String {
    match said_of(kind) {
        JournalSaid::Component => names.component.clone(),
        JournalSaid::PurchasePrice => {
            format!("Le prix de {} chez {}", names.article, names.supplier)
        }
        JournalSaid::Offer => format!("L'offre de {} pour {}", names.supplier, names.article),
        JournalSaid::Variant => format!("Une variante de {}", names.article),
        JournalSaid::Step => format!("Une \u{E9}tape de {}", names.recipe),
        JournalSaid::FixedChargeAmount => format!("Un montant de {}", names.charge),
        JournalSaid::TargetHourlyRate => format!("Le taux horaire cible du {}", names.name),
        JournalSaid::ProductionHours => {
            format!("La saisie des heures de production du {}", names.name)
        }
        JournalSaid::KwhPrice => format!("Le prix du kWh du {}", names.name),
        JournalSaid::Invoice => format!("La facture {}", names.name),
        JournalSaid::Forecast => "Le pr\u{E9}visionnel".to_string(),
        JournalSaid::Sale => format!("La vente de {} sur {}", names.product, names.channel),
        JournalSaid::SalePackaging => {
            format!("L'emballage de {} sur {}", names.product, names.channel)
        }
        JournalSaid::Other => "Un objet".to_string(),
        _ => names.name.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::others_shown;

    /// Production hours are counted by the entry typed, the glossary's term kept: one, then two.
    #[test]
    fn counts_production_hours_by_the_entry_typed() {
        let counted = |count: u64| others_shown(&[("production-hours".to_string(), count)]);

        assert_eq!(
            (counted(1), counted(2)),
            (
                Some("1 saisie des heures de production.".to_string()),
                Some("2 saisies des heures de production.".to_string()),
            )
        );
    }
}
