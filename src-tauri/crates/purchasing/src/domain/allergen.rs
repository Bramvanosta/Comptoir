use std::collections::BTreeSet;

use comptoir_icons::IconKey;
use comptoir_kernel::Refusal;

/// One of the fourteen allergens of Annex II of Regulation (EU) 1169/2011, in its order, which the
/// order of the enum keeps: a set of them reads in the order of the regulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Allergen {
    Gluten,
    Crustaceans,
    Eggs,
    Fish,
    Peanuts,
    Soybeans,
    Milk,
    Nuts,
    Celery,
    Mustard,
    Sesame,
    Sulphites,
    Lupin,
    Molluscs,
}

impl Allergen {
    /// The fourteen, in the order of Annex II.
    pub const ALL: [Self; 14] = [
        Self::Gluten,
        Self::Crustaceans,
        Self::Eggs,
        Self::Fish,
        Self::Peanuts,
        Self::Soybeans,
        Self::Milk,
        Self::Nuts,
        Self::Celery,
        Self::Mustard,
        Self::Sesame,
        Self::Sulphites,
        Self::Lupin,
        Self::Molluscs,
    ];

    /// Its key, as a change gives it and the change journal keeps it: `gluten`, `eggs`, `nuts`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Gluten => "gluten",
            Self::Crustaceans => "crustaceans",
            Self::Eggs => "eggs",
            Self::Fish => "fish",
            Self::Peanuts => "peanuts",
            Self::Soybeans => "soybeans",
            Self::Milk => "milk",
            Self::Nuts => "nuts",
            Self::Celery => "celery",
            Self::Mustard => "mustard",
            Self::Sesame => "sesame",
            Self::Sulphites => "sulphites",
            Self::Lupin => "lupin",
            Self::Molluscs => "molluscs",
        }
    }

    /// Its name by the words of Annex II: `Œufs`, `Fruits à coque`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Gluten => "Gluten",
            Self::Crustaceans => "Crustacés",
            Self::Eggs => "Œufs",
            Self::Fish => "Poissons",
            Self::Peanuts => "Arachides",
            Self::Soybeans => "Soja",
            Self::Milk => "Lait",
            Self::Nuts => "Fruits à coque",
            Self::Celery => "Céleri",
            Self::Mustard => "Moutarde",
            Self::Sesame => "Sésame",
            Self::Sulphites => "Sulfites",
            Self::Lupin => "Lupin",
            Self::Molluscs => "Mollusques",
        }
    }

    /// The allergen of a key, or none.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|allergen| allergen.key() == key)
    }

    /// Its icon, of the group "Allergènes" of the catalogue: the wheat of gluten, the nut of
    /// fruits à coque.
    pub fn icon(self) -> IconKey {
        let key = match self {
            Self::Gluten => "wheat",
            Self::Crustaceans => "shrimp",
            Self::Eggs => "egg",
            Self::Fish => "fish",
            Self::Peanuts => "arachide",
            Self::Soybeans => "bean",
            Self::Milk => "milk",
            Self::Nuts => "nut",
            Self::Celery => "celeri",
            Self::Mustard => "moutarde",
            Self::Sesame => "sesame",
            Self::Sulphites => "sulfites",
            Self::Lupin => "lupin",
            Self::Molluscs => "shell",
        };
        IconKey::of(key).expect("the icon of an allergen is in the catalogue")
    }
}

/// A cereal containing gluten, as point 1 of Annex II lists them, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cereal {
    Wheat,
    Rye,
    Barley,
    Oats,
    Spelt,
    Kamut,
}

impl Cereal {
    /// The six, in the order of Annex II.
    pub const ALL: [Self; 6] = [
        Self::Wheat,
        Self::Rye,
        Self::Barley,
        Self::Oats,
        Self::Spelt,
        Self::Kamut,
    ];

    /// Its key: `wheat`, `spelt`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Wheat => "wheat",
            Self::Rye => "rye",
            Self::Barley => "barley",
            Self::Oats => "oats",
            Self::Spelt => "spelt",
            Self::Kamut => "kamut",
        }
    }

    /// Its name by the words of Annex II: `blé`, `épeautre`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Wheat => "blé",
            Self::Rye => "seigle",
            Self::Barley => "orge",
            Self::Oats => "avoine",
            Self::Spelt => "épeautre",
            Self::Kamut => "kamut",
        }
    }

    /// The cereal of a key, or none.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|cereal| cereal.key() == key)
    }
}

/// A nut, as point 8 of Annex II lists them, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Nut {
    Almonds,
    Hazelnuts,
    Walnuts,
    Cashews,
    Pecans,
    BrazilNuts,
    Pistachios,
    Macadamia,
}

impl Nut {
    /// The eight, in the order of Annex II.
    pub const ALL: [Self; 8] = [
        Self::Almonds,
        Self::Hazelnuts,
        Self::Walnuts,
        Self::Cashews,
        Self::Pecans,
        Self::BrazilNuts,
        Self::Pistachios,
        Self::Macadamia,
    ];

    /// Its key: `hazelnuts`, `brazil_nuts`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Almonds => "almonds",
            Self::Hazelnuts => "hazelnuts",
            Self::Walnuts => "walnuts",
            Self::Cashews => "cashews",
            Self::Pecans => "pecans",
            Self::BrazilNuts => "brazil_nuts",
            Self::Pistachios => "pistachios",
            Self::Macadamia => "macadamia",
        }
    }

    /// Its name by the words of Annex II: `noisettes`, `noix du Brésil`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Almonds => "amandes",
            Self::Hazelnuts => "noisettes",
            Self::Walnuts => "noix",
            Self::Cashews => "noix de cajou",
            Self::Pecans => "noix de pécan",
            Self::BrazilNuts => "noix du Brésil",
            Self::Pistachios => "pistaches",
            Self::Macadamia => "noix de macadamia",
        }
    }

    /// The nut of a key, or none.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|nut| nut.key() == key)
    }
}

/// The allergens of an article: not typed, which is to complete, or typed, which is known, none
/// contained included (AL, choices 1 and 2). Typed, they are boxed, so that an article stays small.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Allergens {
    #[default]
    NotTyped,
    Typed(Box<TypedAllergens>),
}

impl Allergens {
    /// Typed: the allergens contained, the cereals of its gluten, the nuts of its fruits à coque and
    /// its traces, each read back in the order of Annex II whatever the order given. Refused
    /// `invalid_traces` for an allergen contained also given as a trace, `kinds_missing` for gluten
    /// contained without a cereal or fruits à coque without a nut, `kinds_without_allergen` for a
    /// cereal without gluten contained or a nut without fruits à coque; a trace records no kind
    /// (decided by Bram on 2026-12-24, "The reading of the Code de la consommation and of Annex V").
    pub fn typed(
        contained: impl IntoIterator<Item = Allergen>,
        cereals: impl IntoIterator<Item = Cereal>,
        nuts: impl IntoIterator<Item = Nut>,
        traces: impl IntoIterator<Item = Allergen>,
    ) -> Result<Self, Refusal<AllergensOutcome>> {
        let typed = TypedAllergens {
            contained: contained.into_iter().collect(),
            cereals: cereals.into_iter().collect(),
            nuts: nuts.into_iter().collect(),
            traces: traces.into_iter().collect(),
        };
        typed
            .refusal()
            .map_or_else(|| Ok(Self::Typed(Box::new(typed))), Err)
    }

    /// Typed, containing none and with no trace.
    pub fn none() -> Self {
        Self::Typed(Box::default())
    }

    pub fn is_typed(&self) -> bool {
        matches!(self, Self::Typed(_))
    }

    /// What is typed, or none while it is not.
    pub fn as_typed(&self) -> Option<&TypedAllergens> {
        match self {
            Self::NotTyped => None,
            Self::Typed(typed) => Some(typed),
        }
    }

    /// Whether a change gives any of the allergens, their kinds or the traces.
    pub fn changed_by_any(change: &AllergensChange) -> bool {
        change.allergens.is_some()
            || change.cereals.is_some()
            || change.nut_kinds.is_some()
            || change.traces.is_some()
    }

    /// These allergens with what a change gives, typed from then on: each part given replaces
    /// what was typed, each part not given is kept, none while they were not typed. Refused
    /// `invalid_allergen` for a key that is none of its list, then as `typed` is.
    pub fn changed_by(&self, change: &AllergensChange) -> Result<Self, Refusal<AllergensOutcome>> {
        if !Self::changed_by_any(change) {
            return Ok(self.clone());
        }
        let was = self.as_typed().cloned().unwrap_or_default();
        let contained = match &change.allergens {
            Some(keys) => allergens_of(keys, "allergen")?,
            None => was.contained.clone(),
        };
        let cereals = match &change.cereals {
            Some(keys) => keys_of(keys, Cereal::of_key, "cereal", "the six of Annex II")?,
            None => was.cereals.clone(),
        };
        let nuts = match &change.nut_kinds {
            Some(keys) => keys_of(keys, Nut::of_key, "nut", "the eight of Annex II")?,
            None => was.nuts.clone(),
        };
        let traces = match &change.traces {
            Some(keys) => allergens_of(keys, "trace")?,
            None => was.traces.clone(),
        };
        Self::typed(contained, cereals, nuts, traces)
    }
}

/// The allergens of an article once typed. Two empty sets: it contains none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypedAllergens {
    contained: BTreeSet<Allergen>,
    cereals: BTreeSet<Cereal>,
    nuts: BTreeSet<Nut>,
    traces: BTreeSet<Allergen>,
}

impl TypedAllergens {
    /// The allergens it contains, in the order of Annex II.
    pub fn contained(&self) -> Vec<Allergen> {
        self.contained.iter().copied().collect()
    }

    /// The cereals of its gluten, in the order of Annex II: none when it contains no gluten.
    pub fn cereals(&self) -> Vec<Cereal> {
        self.cereals.iter().copied().collect()
    }

    /// The nuts of its fruits à coque, in the order of Annex II: none when it contains none.
    pub fn nuts(&self) -> Vec<Nut> {
        self.nuts.iter().copied().collect()
    }

    /// Its traces, the "peut contenir" its supplier prints, in the order of Annex II.
    pub fn traces(&self) -> Vec<Allergen> {
        self.traces.iter().copied().collect()
    }

    pub fn contains(&self, allergen: Allergen) -> bool {
        self.contained.contains(&allergen)
    }

    fn refusal(&self) -> Option<Refusal<AllergensOutcome>> {
        let both: Vec<Allergen> = self.contained.intersection(&self.traces).copied().collect();
        if !both.is_empty() {
            return Some(Refusal {
                message: format!(
                    "an allergen the article contains is not also a trace: {}",
                    names(&both)
                ),
                outcome: AllergensOutcome::InvalidTraces { allergens: both },
            });
        }
        let gluten = (Allergen::Gluten, self.cereals.is_empty());
        let nuts = (Allergen::Nuts, self.nuts.is_empty());
        let missing: Vec<Allergen> = [gluten, nuts]
            .into_iter()
            .filter(|&(allergen, none)| none && self.contains(allergen))
            .map(|(allergen, _)| allergen)
            .collect();
        if !missing.is_empty() {
            let said: Vec<String> = missing.iter().map(|&a| said_kinds_missing(a)).collect();
            return Some(Refusal {
                message: said.join("; "),
                outcome: AllergensOutcome::KindsMissing { allergens: missing },
            });
        }
        let without: Vec<Allergen> = [gluten, nuts]
            .into_iter()
            .filter(|&(allergen, none)| !none && !self.contains(allergen))
            .map(|(allergen, _)| allergen)
            .collect();
        if !without.is_empty() {
            let said: Vec<String> = without.iter().map(|&a| said_kinds_without(a)).collect();
            return Some(Refusal {
                message: said.join("; "),
                outcome: AllergensOutcome::KindsWithoutAllergen { allergens: without },
            });
        }
        None
    }
}

/// What a person changes of the allergens of an article, by their keys: only the parts given
/// change. The kinds of nuts are `nut_kinds`, apart from the allergen `nuts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AllergensChange {
    /// The keys of the allergens it contains: `gluten`, `milk`.
    pub allergens: Option<Vec<String>>,
    /// The keys of the cereals of its gluten: `wheat`.
    pub cereals: Option<Vec<String>>,
    /// The keys of the nuts of its fruits à coque: `hazelnuts`.
    pub nut_kinds: Option<Vec<String>>,
    /// The keys of its traces.
    pub traces: Option<Vec<String>>,
}

/// Why the allergens of an article are refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllergensOutcome {
    /// `invalid_allergen`: the key is none of the fourteen allergens, or of the cereals or the nuts
    /// of Annex II, as the field it is given in says.
    InvalidAllergen { key: String },
    /// `invalid_traces`: these allergens are given both as contained and as traces.
    InvalidTraces { allergens: Vec<Allergen> },
    /// `kinds_missing`: gluten contained without a cereal, or fruits à coque without a nut.
    KindsMissing { allergens: Vec<Allergen> },
    /// `kinds_without_allergen`: a cereal given without gluten contained, or a nut without fruits
    /// à coque.
    KindsWithoutAllergen { allergens: Vec<Allergen> },
    /// `not_a_food`: a packaging holds no allergens (AL, choice 1).
    NotAFood,
}

fn names(allergens: &[Allergen]) -> String {
    let names: Vec<&str> = allergens.iter().map(|allergen| allergen.name()).collect();
    names.join(", ")
}

fn said_kinds_missing(allergen: Allergen) -> String {
    let kinds: Vec<&str> = match allergen {
        Allergen::Gluten => Cereal::ALL.iter().map(|cereal| cereal.name()).collect(),
        _ => Nut::ALL.iter().map(|nut| nut.name()).collect(),
    };
    format!(
        "the article contains {}: say which, among {}",
        allergen.name(),
        kinds.join(", ")
    )
}

fn said_kinds_without(allergen: Allergen) -> String {
    let kinds = match allergen {
        Allergen::Gluten => "cereals",
        _ => "nuts",
    };
    format!(
        "{kinds} are given for {}, which the article does not contain",
        allergen.name()
    )
}

fn allergens_of(
    keys: &[String],
    what: &str,
) -> Result<BTreeSet<Allergen>, Refusal<AllergensOutcome>> {
    keys_of(keys, Allergen::of_key, what, "the fourteen of Annex II")
}

fn keys_of<T: Ord>(
    keys: &[String],
    of_key: impl Fn(&str) -> Option<T>,
    what: &str,
    among: &str,
) -> Result<BTreeSet<T>, Refusal<AllergensOutcome>> {
    keys.iter()
        .map(|key| {
            of_key(key).ok_or_else(|| Refusal {
                outcome: AllergensOutcome::InvalidAllergen { key: key.clone() },
                message: format!("the {what} \"{key}\" is none of {among}"),
            })
        })
        .collect()
}
