//! The nutrition values of an article per 100 g, where they come from, and the day and the offer
//! they were typed against (CPT-26.2; AL, choices 2, 3 and 6).

use comptoir_kernel::{CalendarDay, Ratio, Refusal, Sign};

use super::offer::OfferId;

/// A part of the values of an article a refusal names: one of the seven values, in the order of
/// the declaration of article 30(1) of Regulation (EU) 1169/2011, or their source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ValuesField {
    Energy,
    Fat,
    Saturates,
    Carbohydrate,
    Sugars,
    Protein,
    Salt,
    Source,
}

impl ValuesField {
    /// The seven values, in the order of the declaration.
    pub const VALUES: [Self; 7] = [
        Self::Energy,
        Self::Fat,
        Self::Saturates,
        Self::Carbohydrate,
        Self::Sugars,
        Self::Protein,
        Self::Salt,
    ];

    /// Its key, as a change names it and the change journal keeps it: `energy`, `saturates`,
    /// `salt`, `valuesSource` for the source.
    pub fn key(self) -> &'static str {
        match self {
            Self::Energy => "energy",
            Self::Fat => "fat",
            Self::Saturates => "saturates",
            Self::Carbohydrate => "carbohydrate",
            Self::Sugars => "sugars",
            Self::Protein => "protein",
            Self::Salt => "salt",
            Self::Source => "valuesSource",
        }
    }

    /// The part as a message says it.
    fn said(self) -> &'static str {
        match self {
            Self::Energy => "the energy",
            Self::Fat => "the fat",
            Self::Saturates => "the saturates",
            Self::Carbohydrate => "the carbohydrate",
            Self::Sugars => "the sugars",
            Self::Protein => "the protein",
            Self::Salt => "the salt",
            Self::Source => "the source of the values",
        }
    }
}

/// Why the values of an article are refused, with the parts the refusal names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValuesOutcome {
    /// `incomplete_values`: the values are typed together or not at all (AL, choice 2), and with
    /// their source: these parts are missing, in the order of the declaration.
    IncompleteValues { missing: Vec<ValuesField> },
    /// `invalid_values`: the value is below zero, the saturates are above the fat, the sugars
    /// above the carbohydrate, or the source is none of the four.
    InvalidValues { field: ValuesField },
    /// `not_a_food`: a packaging holds no values (AL, choice 1).
    NotAFood,
}

/// The values a person types for an article per 100 g, each given or not: the seven or none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NutritionChange {
    /// In kcal (AL, choice 3).
    pub energy: Option<Ratio>,
    /// In grams, as each value below.
    pub fat: Option<Ratio>,
    pub saturates: Option<Ratio>,
    pub carbohydrate: Option<Ratio>,
    pub sugars: Option<Ratio>,
    pub protein: Option<Ratio>,
    pub salt: Option<Ratio>,
}

impl NutritionChange {
    /// The seven values given, as typed.
    pub fn of(values: &NutritionValues) -> Self {
        let given = |field| values.value(field).cloned();
        Self {
            energy: given(ValuesField::Energy),
            fat: given(ValuesField::Fat),
            saturates: given(ValuesField::Saturates),
            carbohydrate: given(ValuesField::Carbohydrate),
            sugars: given(ValuesField::Sugars),
            protein: given(ValuesField::Protein),
            salt: given(ValuesField::Salt),
        }
    }

    fn given(&self, field: ValuesField) -> Option<&Ratio> {
        match field {
            ValuesField::Energy => self.energy.as_ref(),
            ValuesField::Fat => self.fat.as_ref(),
            ValuesField::Saturates => self.saturates.as_ref(),
            ValuesField::Carbohydrate => self.carbohydrate.as_ref(),
            ValuesField::Sugars => self.sugars.as_ref(),
            ValuesField::Protein => self.protein.as_ref(),
            ValuesField::Salt => self.salt.as_ref(),
            ValuesField::Source => None,
        }
    }
}

/// The nutrition values of an article per 100 g, in the order of the declaration of article 30(1)
/// of Regulation (EU) 1169/2011: its energy in kcal, which serves the article alone, a recipe's
/// being calculated by Annex XIV (AL, choice 3), and six quantities in grams, none below zero, the
/// saturates no more than the fat and the sugars no more than the carbohydrate. Zero is a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NutritionValues {
    energy: Ratio,
    fat: Ratio,
    saturates: Ratio,
    carbohydrate: Ratio,
    sugars: Ratio,
    protein: Ratio,
    salt: Ratio,
}

impl NutritionValues {
    /// The values a change types: none when it gives none of the seven, which takes them away;
    /// refused `incomplete_values` naming those missing when it gives some, then `invalid_values`
    /// naming the first below zero, then the saturates above the fat, then the sugars above the
    /// carbohydrate.
    pub fn typed(change: &NutritionChange) -> Result<Option<Self>, Refusal<ValuesOutcome>> {
        let missing: Vec<ValuesField> = ValuesField::VALUES
            .into_iter()
            .filter(|&field| change.given(field).is_none())
            .collect();
        if missing.len() == ValuesField::VALUES.len() {
            return Ok(None);
        }
        let value = |field| change.given(field).cloned();
        let (
            Some(energy),
            Some(fat),
            Some(saturates),
            Some(carbohydrate),
            Some(sugars),
            Some(protein),
            Some(salt),
        ) = (
            value(ValuesField::Energy),
            value(ValuesField::Fat),
            value(ValuesField::Saturates),
            value(ValuesField::Carbohydrate),
            value(ValuesField::Sugars),
            value(ValuesField::Protein),
            value(ValuesField::Salt),
        )
        else {
            return Err(incomplete(missing));
        };
        let values = Self {
            energy,
            fat,
            saturates,
            carbohydrate,
            sugars,
            protein,
            salt,
        };
        values.refusal().map_or(Ok(Some(values)), Err)
    }

    /// Its energy per 100 g, in kcal.
    pub fn energy(&self) -> &Ratio {
        &self.energy
    }

    /// Its fat per 100 g, in grams, as each value below.
    pub fn fat(&self) -> &Ratio {
        &self.fat
    }

    pub fn saturates(&self) -> &Ratio {
        &self.saturates
    }

    pub fn carbohydrate(&self) -> &Ratio {
        &self.carbohydrate
    }

    pub fn sugars(&self) -> &Ratio {
        &self.sugars
    }

    pub fn protein(&self) -> &Ratio {
        &self.protein
    }

    pub fn salt(&self) -> &Ratio {
        &self.salt
    }

    /// One of the seven values; none for the source, which is none of them.
    pub fn value(&self, field: ValuesField) -> Option<&Ratio> {
        match field {
            ValuesField::Energy => Some(&self.energy),
            ValuesField::Fat => Some(&self.fat),
            ValuesField::Saturates => Some(&self.saturates),
            ValuesField::Carbohydrate => Some(&self.carbohydrate),
            ValuesField::Sugars => Some(&self.sugars),
            ValuesField::Protein => Some(&self.protein),
            ValuesField::Salt => Some(&self.salt),
            ValuesField::Source => None,
        }
    }

    fn refusal(&self) -> Option<Refusal<ValuesOutcome>> {
        let invalid = |field: ValuesField, message: String| Refusal {
            outcome: ValuesOutcome::InvalidValues { field },
            message,
        };
        if let Some(field) = ValuesField::VALUES.into_iter().find(|&field| {
            self.value(field)
                .is_some_and(|v| v.sign() == Sign::Negative)
        }) {
            return Some(invalid(
                field,
                format!("{} is a value of zero or more", field.said()),
            ));
        }
        if self.saturates.compare(&self.fat) == Sign::Positive {
            return Some(invalid(
                ValuesField::Saturates,
                "the saturates are part of the fat: no more than the fat".to_string(),
            ));
        }
        (self.sugars.compare(&self.carbohydrate) == Sign::Positive).then(|| {
            invalid(
                ValuesField::Sugars,
                "the sugars are part of the carbohydrate: no more than the carbohydrate"
                    .to_string(),
            )
        })
    }
}

fn incomplete(missing: Vec<ValuesField>) -> Refusal<ValuesOutcome> {
    let said: Vec<&str> = missing.iter().map(|field| field.said()).collect();
    Refusal {
        message: format!(
            "the values are typed together, with their source, or not at all: {} missing",
            said.join(", ")
        ),
        outcome: ValuesOutcome::IncompleteValues { missing },
    }
}

/// Where the values of an article come from, "d'après" (AL, choice 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValuesSource {
    SupplierLabel,
    SupplierSheet,
    ReferenceTable,
    Estimated,
}

impl ValuesSource {
    /// The four, in the order the sheet "Modifier" offers them.
    pub const ALL: [Self; 4] = [
        Self::SupplierLabel,
        Self::SupplierSheet,
        Self::ReferenceTable,
        Self::Estimated,
    ];

    /// Its key, as a change gives it and the change journal keeps it.
    pub fn key(self) -> &'static str {
        match self {
            Self::SupplierLabel => "supplier_label",
            Self::SupplierSheet => "supplier_sheet",
            Self::ReferenceTable => "reference_table",
            Self::Estimated => "estimated",
        }
    }

    /// Its words, as the mockups of AL write them.
    pub fn name(self) -> &'static str {
        match self {
            Self::SupplierLabel => "Étiquette du fournisseur",
            Self::SupplierSheet => "Fiche technique du fournisseur",
            Self::ReferenceTable => "Table de référence",
            Self::Estimated => "Estimé",
        }
    }

    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.key() == key)
    }

    /// Whether it is a supplier's label or sheet, which names the preferred offer of the day.
    pub fn is_the_suppliers(self) -> bool {
        matches!(self, Self::SupplierLabel | Self::SupplierSheet)
    }

    /// The source a key gives, or `invalid_values` naming the source.
    pub fn parse(key: &str) -> Result<Self, Refusal<ValuesOutcome>> {
        Self::of_key(key).ok_or_else(|| Refusal {
            outcome: ValuesOutcome::InvalidValues {
                field: ValuesField::Source,
            },
            message: format!(
                "the source \"{key}\" is none of supplier_label, supplier_sheet, reference_table and estimated"
            ),
        })
    }
}

/// What a change of the values is stamped with: the day at the venue, and the preferred offer of
/// the article that day, which a supplier's label or sheet names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValuesStamp {
    pub day: CalendarDay,
    pub preferred_offer: Option<OfferId>,
}

/// The values of an article with their source, the day of their last change and, for a supplier's
/// label or sheet, the preferred offer of the article that day, which names its supplier and its
/// pack (AL, choice 6); none for another source, or for an article without an offer that day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcedValues {
    values: NutritionValues,
    source: ValuesSource,
    day: CalendarDay,
    offer: Option<OfferId>,
}

impl SourcedValues {
    /// The values with their source, typed on the day with the offer: the offer is kept for a
    /// supplier's label or sheet alone.
    pub fn of(
        values: NutritionValues,
        source: ValuesSource,
        day: CalendarDay,
        offer: Option<OfferId>,
    ) -> Self {
        Self {
            values,
            source,
            day,
            offer: offer.filter(|_| source.is_the_suppliers()),
        }
    }

    pub fn values(&self) -> &NutritionValues {
        &self.values
    }

    pub fn source(&self) -> ValuesSource {
        self.source
    }

    /// The day of their last change, at the venue.
    pub fn day(&self) -> CalendarDay {
        self.day
    }

    /// The preferred offer of the article on that day, for a supplier's label or sheet.
    pub fn offer(&self) -> Option<OfferId> {
        self.offer
    }

    /// Whether the source, its day and its offer are those of the other values.
    pub fn has_same_source(&self, other: &Self) -> bool {
        (self.source, self.day, self.offer) == (other.source, other.day, other.offer)
    }

    /// The values of an article once a change gives its values, its source or both: refused
    /// `invalid_values` for a source that is none of the four, then as `NutritionValues::typed`
    /// is, then `incomplete_values` for values without a source or a source without values. Seven
    /// values none given take them away with their source. Values and a source as they were keep
    /// their day and their offer; otherwise they take those of the stamp.
    pub fn changed_by(
        before: Option<&Self>,
        values: Option<&NutritionChange>,
        source: Option<&str>,
        stamp: &ValuesStamp,
    ) -> Result<Option<Self>, Refusal<ValuesOutcome>> {
        if values.is_none() && source.is_none() {
            return Ok(before.cloned());
        }
        let source = match source {
            Some(key) => Some(ValuesSource::parse(key)?),
            None => before.map(Self::source),
        };
        let values = match values {
            Some(change) => match NutritionValues::typed(change)? {
                Some(values) => values,
                None => return Ok(None),
            },
            None => match before {
                Some(before) => before.values.clone(),
                None => return Err(incomplete(ValuesField::VALUES.to_vec())),
            },
        };
        let Some(source) = source else {
            return Err(incomplete(vec![ValuesField::Source]));
        };
        if let Some(before) = before.filter(|b| b.values == values && b.source == source) {
            return Ok(Some(before.clone()));
        }
        Ok(Some(Self::of(
            values,
            source,
            stamp.day,
            stamp.preferred_offer,
        )))
    }
}
