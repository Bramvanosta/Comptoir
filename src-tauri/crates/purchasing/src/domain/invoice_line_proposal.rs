//! What the reading by AI proposes to create for a line of an invoice that names no article of the
//! station (CPT-2 of the acceptance of 0.3.0-rc.1; decisions.md, "The article a line proposes"):
//! whether the line is an article, a charge or a discount, and for an article its name, the
//! variant that changes its use, its type, what it is dosed in, the pack of its first offer, the
//! container of that pack, the brand, the range and the label of that offer, what else the line
//! prints and the reference the supplier gives it (CPT-20 of the acceptance of 0.3.0-rc.2;
//! decisions.md, "The reading fills the article, its variant and the offer"). The reading copies
//! each part as printed, never computed; the core reads
//! each value alone, a value it cannot read left empty, never guessed, and brings the pack to one
//! quantity, the count of items times the size of each, exact.

use comptoir_kernel::{Name, Quantity, Ratio, Sign, Unit, first_characters_of, fitted_line_of};

use super::article::ArticleType;
use super::invoice_line_price::pack_of_a_unit;
use super::named;
use super::offer_details::{MAXIMUM_DETAIL_LENGTH, MAXIMUM_OFFER_NOTE_LENGTH};
use super::pack::MAXIMUM_PACK_NAME_LENGTH;

/// What the note of an offer writes before the reference of the supplier: `Réf. 12345`.
pub const REFERENCE_IN_A_NOTE: &str = "R\u{E9}f. ";

/// The most characters a reference of a supplier keeps: the note of an offer holds it after
/// `Réf. `.
pub const MAXIMUM_REFERENCE_LENGTH: usize = MAXIMUM_OFFER_NOTE_LENGTH - 5;

/// What a reading answers of the article a line proposes, each part a text as the reading wrote it,
/// none when it gave none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InvoiceLineProposalAsRead {
    /// `article`, `charge` or `discount`.
    pub kind: Option<String>,
    /// The product alone, without its brand, its size, its packaging nor its count: `Farine`
    /// (CPT-20 of the acceptance of 0.3.0-rc.2).
    pub name: Option<String>,
    /// What tells it from the other products of its article and changes its use: `T65`, `70 %`.
    pub variant: Option<String>,
    /// The brand, the range and the label printed, details of its offer.
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    /// What else the line prints of the product that changes nothing of its use, such as its
    /// colour or its material: `blanche`, for the note of its offer.
    pub details: Option<String>,
    /// For a known article without variants and a line that gives one, the variant its offers
    /// would go into, read in their details: `64 %`.
    pub variant_of_its_offers: Option<String>,
    /// A known article the line may be, without certainty: `Noix de pécan exemple`.
    pub resembles: Option<String>,
    /// `ingredient`, `packaging` or `resold_as_it_is`; none when the line does not tell.
    pub article_type: Option<String>,
    /// `gram`, `piece` or `litre`.
    pub dosed_in: Option<String>,
    /// The count of items in one pack as printed: `6` for six bottles.
    pub pack_count: Option<String>,
    /// The size of each item as printed: `25`, `0,75`.
    pub pack_size: Option<String>,
    /// `g`, `kg`, `ml`, `cl`, `dl`, `l` or `piece`.
    pub pack_unit: Option<String>,
    /// The container as printed: `sac`, `paquet`.
    pub pack_name: Option<String>,
    /// The reference of the product at the supplier, as printed.
    pub reference: Option<String>,
}

/// What a line is, as the reading proposes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposedKind {
    /// An article to buy, which the line may create.
    Article,
    /// A charge, such as a delivery: to leave.
    Charge,
    /// A discount: left by the core.
    Discount,
}

impl ProposedKind {
    /// Every kind, in the order a message lists them.
    pub const ALL: [Self; 3] = [Self::Article, Self::Charge, Self::Discount];

    /// Its word on the wire and in a store.
    pub fn word(self) -> &'static str {
        match self {
            Self::Article => "article",
            Self::Charge => "charge",
            Self::Discount => "discount",
        }
    }

    /// The kind of a word, as `word` writes it.
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

/// The units an article is dosed in, as the reading names them.
const DOSED_IN: [Unit; 3] = [Unit::Gram, Unit::Piece, Unit::Litre];

/// The article a line proposes, each value read alone: none where the reading gave none or one
/// the core cannot read. A charge and a discount propose nothing more than their kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceLineProposal {
    pub kind: ProposedKind,
    /// A name an article may have.
    pub name: Option<Name>,
    /// A name a variant may have: what changes the use of the product (CPT-20 of the acceptance of
    /// 0.3.0-rc.2).
    pub variant: Option<Name>,
    /// The brand, the range and the label of its first offer, each one line of 60 characters at
    /// most.
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    /// What else the line prints, one line its note keeps before the reference: `blanche`.
    pub details: Option<String>,
    /// The variant the offers of an article without variants would go into once it has some,
    /// read in their details: `64 %` (case 3 of the decision).
    pub variant_of_its_offers: Option<Name>,
    /// An article of the station the line may be, which the reading is not sure of: the person
    /// chooses (case 6 of the decision).
    pub resembles: Option<Name>,
    pub article_type: Option<ArticleType>,
    /// Grams, pieces or litres, following the dimension of the pack.
    pub unit: Option<Unit>,
    /// One pack: the count of items times the size of each, above zero; centilitres and
    /// decilitres in millilitres.
    pub pack_size: Option<Quantity>,
    /// The container, one line of 60 characters at most, never a unit.
    pub pack_name: Option<String>,
    /// The reference of the supplier, one line the note of an offer holds after `Réf. `.
    pub reference: Option<String>,
}

/// A number above zero the reading wrote, as French writes it.
fn above_zero(text: Option<&str>) -> Option<Ratio> {
    text.and_then(|text| Ratio::parse(text).ok())
        .filter(|number| number.sign() == Sign::Positive)
}

/// One of a unit the reading names, in the unit a pack is kept in: a centilitre is 10 ml, a
/// decilitre 100 ml.
fn one_of(unit: &str) -> Option<Quantity> {
    let (number, unit) = match unit.trim() {
        "g" => (1, Unit::Gram),
        "kg" => (1, Unit::Kilogram),
        "ml" => (1, Unit::Millilitre),
        "cl" => (10, Unit::Millilitre),
        "dl" => (100, Unit::Millilitre),
        "l" => (1, Unit::Litre),
        "piece" => (1, Unit::Piece),
        _ => return None,
    };
    Some(Quantity::of(number, unit))
}

/// The pack the reading wrote: the count of items times the size of each in its unit, either
/// alone counting as one; none without a unit, or without a count and a size.
fn pack_of(read: &InvoiceLineProposalAsRead) -> Option<Quantity> {
    let one = one_of(read.pack_unit.as_deref()?)?;
    let count = above_zero(read.pack_count.as_deref());
    let size = above_zero(read.pack_size.as_deref());
    if count.is_none() && size.is_none() {
        return None;
    }
    let items = count.unwrap_or_else(Ratio::one);
    let each = size.unwrap_or_else(Ratio::one);
    Some(one.times(&items.times(&each)))
}

/// The unit a pack of this dimension doses an article in, which has no conversion yet.
pub fn dosed_in_for(pack: &Quantity) -> Unit {
    match pack.unit().reference_quantity().unit() {
        Unit::Kilogram => Unit::Gram,
        Unit::Litre => Unit::Litre,
        _ => Unit::Piece,
    }
}

/// A text the reading wrote, made one line and trimmed; none when it is longer than `most`
/// characters, never cut.
fn line_of(text: Option<&str>, most: usize) -> Option<String> {
    text.and_then(|text| fitted_line_of(text, usize::MAX))
        .filter(|line| first_characters_of(line, most) == line)
}

impl InvoiceLineProposal {
    /// The proposal a reading answered, none when it gives no kind the core knows. A charge and a
    /// discount keep their kind alone. Of an article, each value is read alone; the unit it is
    /// dosed in follows the dimension of the pack when they differ, a new article having no
    /// conversion; a container that is a unit is none.
    pub fn read_as(read: &InvoiceLineProposalAsRead) -> Option<Self> {
        let kind = ProposedKind::of_word(read.kind.as_deref()?.trim())?;
        let nothing = Self {
            kind,
            name: None,
            variant: None,
            brand: None,
            range: None,
            label: None,
            details: None,
            variant_of_its_offers: None,
            resembles: None,
            article_type: None,
            unit: None,
            pack_size: None,
            pack_name: None,
            reference: None,
        };
        if kind != ProposedKind::Article {
            return Some(nothing);
        }
        let name = read
            .name
            .as_deref()
            .and_then(|name| Name::parse(name, named::OF_AN_ARTICLE).ok());
        let article_type = read.article_type.as_deref().and_then(|word| {
            ArticleType::ALL
                .into_iter()
                .find(|known| known.word() == word.trim())
        });
        let pack_size = pack_of(read);
        let unit = read
            .dosed_in
            .as_deref()
            .and_then(|word| DOSED_IN.into_iter().find(|unit| unit.name() == word.trim()));
        let unit = match (&pack_size, unit) {
            (Some(pack), Some(unit)) if pack.dimension() != unit.dimension() => {
                Some(dosed_in_for(pack))
            }
            (Some(pack), None) => Some(dosed_in_for(pack)),
            (_, unit) => unit,
        };
        let pack_name = line_of(read.pack_name.as_deref(), MAXIMUM_PACK_NAME_LENGTH)
            .filter(|name| pack_of_a_unit(name).is_none());
        let reference = line_of(read.reference.as_deref(), MAXIMUM_REFERENCE_LENGTH);
        let variant_named = |text: &Option<String>| {
            text.as_deref()
                .and_then(|variant| Name::parse(variant, named::OF_A_VARIANT).ok())
        };
        let variant = variant_named(&read.variant);
        // The variant of its offers only beside the line's own, and of another name.
        let variant_of_its_offers = variant_named(&read.variant_of_its_offers).filter(|first| {
            variant
                .as_ref()
                .is_some_and(|variant| !variant.is_same_as(first))
        });
        let resembles = read
            .resembles
            .as_deref()
            .and_then(|name| Name::parse(name, named::OF_AN_ARTICLE).ok());
        let detail = |text: &Option<String>| line_of(text.as_deref(), MAXIMUM_DETAIL_LENGTH);
        Some(Self {
            name,
            variant,
            brand: detail(&read.brand),
            range: detail(&read.range),
            label: detail(&read.label),
            details: line_of(read.details.as_deref(), MAXIMUM_OFFER_NOTE_LENGTH),
            variant_of_its_offers,
            resembles,
            article_type,
            unit,
            pack_size,
            pack_name,
            reference,
            ..nothing
        })
    }

    /// The note of the first offer it proposes: what else the line prints, then the reference of
    /// the supplier, `Blanche, réf. BX-2008`, `Réf. 12345`, `Blanche` (CPT-20 of the acceptance
    /// of 0.3.0-rc.2); the reference alone when both would not fit the note, none without either.
    pub fn note(&self) -> Option<String> {
        let reference = self
            .reference
            .as_ref()
            .map(|reference| format!("{REFERENCE_IN_A_NOTE}{reference}"));
        let Some(details) = self
            .details
            .as_deref()
            .map(|details| first_letter_in(details, true))
        else {
            return reference;
        };
        let Some(reference) = reference else {
            return Some(details);
        };
        let both = format!("{details}, {}", first_letter_in(&reference, false));
        if both.chars().count() <= MAXIMUM_OFFER_NOTE_LENGTH {
            Some(both)
        } else {
            Some(reference)
        }
    }
}

/// A text with its first letter in upper case, as a note starts, or in lower case, as the
/// reference after the details: `Blanche`, `réf. 12345`.
fn first_letter_in(text: &str, upper: bool) -> String {
    let mut letters = text.chars();
    match letters.next() {
        None => String::new(),
        Some(first) if upper => first.to_uppercase().chain(letters).collect(),
        Some(first) => first.to_lowercase().chain(letters).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(kind: &str) -> InvoiceLineProposalAsRead {
        InvoiceLineProposalAsRead {
            kind: Some(kind.to_string()),
            ..InvoiceLineProposalAsRead::default()
        }
    }

    fn texts(
        name: &str,
        dosed_in: &str,
        count: &str,
        size: &str,
        unit: &str,
    ) -> InvoiceLineProposalAsRead {
        let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
        InvoiceLineProposalAsRead {
            name: given(name),
            dosed_in: given(dosed_in),
            pack_count: given(count),
            pack_size: given(size),
            pack_unit: given(unit),
            ..read("article")
        }
    }

    fn proposed(read: &InvoiceLineProposalAsRead) -> InvoiceLineProposal {
        InvoiceLineProposal::read_as(read).expect("a proposal of an article")
    }

    #[test]
    fn a_kind_the_core_does_not_know_proposes_nothing() {
        assert_eq!(InvoiceLineProposal::read_as(&read("service")), None);
        assert_eq!(
            InvoiceLineProposal::read_as(&InvoiceLineProposalAsRead::default()),
            None
        );
    }

    #[test]
    fn a_charge_keeps_its_kind_alone() {
        let charge = InvoiceLineProposalAsRead {
            name: Some("Frais de port".to_string()),
            pack_size: Some("1".to_string()),
            pack_unit: Some("piece".to_string()),
            ..read("charge")
        };
        let proposal = InvoiceLineProposal::read_as(&charge).expect("a charge");
        assert_eq!(proposal.kind, ProposedKind::Charge);
        assert_eq!((proposal.name, proposal.pack_size), (None, None));
    }

    #[test]
    fn a_pack_is_the_count_times_the_size_exactly() {
        let carton = proposed(&texts("Lait entier exemple", "litre", "6", "1", "l"));
        assert_eq!(carton.pack_size, Some(Quantity::of(6, Unit::Litre)));
        let bottles = proposed(&texts("Jus exemple", "litre", "6", "75", "cl"));
        assert_eq!(
            bottles.pack_size,
            Some(Quantity::of(4500, Unit::Millilitre))
        );
        let half = proposed(&texts("Crème exemple", "litre", "", "0,5", "dl"));
        assert_eq!(half.pack_size, Some(Quantity::of(50, Unit::Millilitre)));
    }

    #[test]
    fn a_count_of_pieces_alone_is_a_pack_of_pieces() {
        let boxes = proposed(&texts(
            "Boîte exemple 20x20x8 cm",
            "piece",
            "50",
            "",
            "piece",
        ));
        assert_eq!(boxes.pack_size, Some(Quantity::of(50, Unit::Piece)));
        assert_eq!(boxes.unit, Some(Unit::Piece));
    }

    #[test]
    fn a_pack_without_its_unit_or_its_figures_is_none() {
        assert_eq!(
            proposed(&texts("Sucre exemple", "gram", "", "25", "")).pack_size,
            None
        );
        assert_eq!(
            proposed(&texts("Sucre exemple", "gram", "", "", "kg")).pack_size,
            None
        );
        assert_eq!(
            proposed(&texts("Sucre exemple", "gram", "", "zéro", "kg")).pack_size,
            None
        );
        assert_eq!(
            proposed(&texts("Sucre exemple", "gram", "", "25", "sac")).pack_size,
            None
        );
    }

    #[test]
    fn the_dose_follows_the_dimension_of_the_pack() {
        let flour = proposed(&texts("Farine exemple", "piece", "", "25", "kg"));
        assert_eq!(flour.unit, Some(Unit::Gram));
        let milk = proposed(&texts("Lait exemple", "", "", "1", "l"));
        assert_eq!(milk.unit, Some(Unit::Litre));
        let unsure = proposed(&texts("Thé exemple", "gram", "", "", ""));
        assert_eq!(unsure.unit, Some(Unit::Gram));
        let none = proposed(&texts("Thé exemple", "kilogram", "", "", ""));
        assert_eq!(none.unit, None);
    }

    #[test]
    fn each_value_is_read_alone() {
        let read = InvoiceLineProposalAsRead {
            name: Some("  ".to_string()),
            article_type: Some("ingredient".to_string()),
            pack_name: Some("kg".to_string()),
            reference: Some("REF-1".to_string()),
            ..texts("", "gram", "", "1", "kg")
        };
        let proposal = proposed(&read);
        assert_eq!(proposal.name, None);
        assert_eq!(proposal.article_type, Some(ArticleType::Ingredient));
        assert_eq!(proposal.pack_name, None);
        assert_eq!(proposal.note().as_deref(), Some("R\u{E9}f. REF-1"));
        let unknown_type = InvoiceLineProposalAsRead {
            article_type: Some("unsure".to_string()),
            pack_name: Some("sac".to_string()),
            ..read
        };
        let proposal = proposed(&unknown_type);
        assert_eq!(proposal.article_type, None);
        assert_eq!(proposal.pack_name.as_deref(), Some("sac"));
    }

    #[test]
    fn a_reference_too_long_for_the_note_is_none() {
        let read = InvoiceLineProposalAsRead {
            reference: Some("R".repeat(MAXIMUM_REFERENCE_LENGTH + 1)),
            ..texts("Sucre exemple", "gram", "", "1", "kg")
        };
        assert_eq!(proposed(&read).reference, None);
    }

    // CPT-20 of the acceptance of 0.3.0-rc.2.

    #[test]
    fn cpt_20_the_variant_and_the_details_of_the_offer_are_kept_trimmed_the_note_details_first() {
        let read = InvoiceLineProposalAsRead {
            variant: Some(" 20 x 8 cm ".to_string()),
            brand: Some("Marque exemple".to_string()),
            range: Some("  ".to_string()),
            label: Some("bio".to_string()),
            details: Some("blanche".to_string()),
            reference: Some("BX-2008".to_string()),
            ..texts(
                "Bo\u{EE}te g\u{E2}teau carr\u{E9}e",
                "piece",
                "",
                "50",
                "piece",
            )
        };
        let proposal = proposed(&read);
        assert_eq!(
            proposal.variant.as_ref().map(Name::value),
            Some("20 x 8 cm")
        );
        assert_eq!(proposal.brand.as_deref(), Some("Marque exemple"));
        assert_eq!(proposal.range, None);
        assert_eq!(proposal.label.as_deref(), Some("bio"));
        assert_eq!(
            proposal.note().as_deref(),
            Some("Blanche, r\u{E9}f. BX-2008")
        );
    }

    #[test]
    fn cpt_20_details_too_long_beside_the_reference_leave_the_reference_alone_in_the_note() {
        let read = InvoiceLineProposalAsRead {
            details: Some("b".repeat(115)),
            reference: Some("BX-2008".to_string()),
            ..texts("Sac croissant", "piece", "", "1000", "piece")
        };
        assert_eq!(proposed(&read).note().as_deref(), Some("R\u{E9}f. BX-2008"));
    }

    #[test]
    fn cpt_20_the_variant_of_its_offers_is_kept_only_beside_another_variant_of_the_line() {
        let with = |variant: Option<&str>, of_its_offers: &str| InvoiceLineProposalAsRead {
            variant: variant.map(str::to_string),
            variant_of_its_offers: Some(of_its_offers.to_string()),
            ..texts("Chocolat noir exemple", "gram", "", "5", "kg")
        };
        let kept = proposed(&with(Some("70 %"), "64 %")).variant_of_its_offers;
        assert_eq!(kept.as_ref().map(Name::value), Some("64 %"));
        assert_eq!(
            proposed(&with(Some("70 %"), "70 %")).variant_of_its_offers,
            None
        );
        assert_eq!(proposed(&with(None, "64 %")).variant_of_its_offers, None);
    }
}
