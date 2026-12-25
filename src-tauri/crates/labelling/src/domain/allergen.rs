use std::collections::BTreeSet;

/// One of the fourteen allergens of Annex II of Regulation (EU) 1169/2011, in its order, which the
/// order of the enum keeps: a set of them reads in the order of the regulation. The keys are those
/// Purchasing gives them (CPT-26.1), which the app crate reads across.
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

    /// Its key: `gluten`, `eggs`, `nuts`.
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

    /// Its name by the words of Annex II, the name of its group: `Œufs`, `Fruits à coque`.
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

/// An allergen contained, with the cereals of its gluten or the nuts of its fruits à coque, none
/// for any other: named as every screen and every paper names it (decided by Bram on 2026-12-24,
/// "The reading of the Code de la consommation and of Annex V").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedAllergen {
    pub allergen: Allergen,
    /// In the order of Annex II; for gluten alone.
    pub cereals: Vec<Cereal>,
    /// In the order of Annex II; for fruits à coque alone.
    pub nuts: Vec<Nut>,
}

impl NamedAllergen {
    /// Its name with its kinds after it, between brackets: `Gluten (blé)`, `Fruits à coque
    /// (amandes, noisettes)`; the name of the group alone for any other, `Lait`.
    pub fn named(&self) -> String {
        let kinds: Vec<&str> = (self.cereals.iter().map(|cereal| cereal.name()))
            .chain(self.nuts.iter().map(|nut| nut.name()))
            .collect();
        if kinds.is_empty() {
            self.allergen.name().to_string()
        } else {
            format!("{} ({})", self.allergen.name(), kinds.join(", "))
        }
    }
}

/// The allergens of an article as Purchasing holds them: not typed, which is to complete, or
/// typed, which is known, none contained included (AL, choices 1 and 2). A packaging holds none and
/// is given typed with none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ArticleAllergens {
    #[default]
    NotTyped,
    Typed(TypedAllergens),
}

impl ArticleAllergens {
    /// Typed, containing none and with no trace.
    pub fn none() -> Self {
        Self::Typed(TypedAllergens::default())
    }

    /// What is typed, or none while it is not.
    pub fn as_typed(&self) -> Option<&TypedAllergens> {
        match self {
            Self::NotTyped => None,
            Self::Typed(typed) => Some(typed),
        }
    }
}

/// The allergens of an article once typed, as Purchasing checks them: those it contains with the
/// cereals of its gluten and the nuts of its fruits à coque, and its traces, each set in the order
/// of Annex II.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypedAllergens {
    pub contained: BTreeSet<Allergen>,
    pub cereals: BTreeSet<Cereal>,
    pub nuts: BTreeSet<Nut>,
    pub traces: BTreeSet<Allergen>,
}
