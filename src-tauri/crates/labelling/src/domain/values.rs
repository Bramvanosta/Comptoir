use comptoir_kernel::{Ratio, Sign, shown_number_to_decimals};

/// The six values of a declaration after its energy, in grams, exact: what 100 g of an article
/// hold, what a component brings to a batch, a batch, 100 g or a piece of a recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NutritionValues {
    pub fat: Ratio,
    /// Of the fat.
    pub saturates: Ratio,
    pub carbohydrate: Ratio,
    /// Of the carbohydrate.
    pub sugars: Ratio,
    pub protein: Ratio,
    pub salt: Ratio,
}

// The factors of Annex XIV of Regulation (EU) 1169/2011, article 31(1), a gram of each.
const KCAL_OF_FAT: i32 = 9;
const KJ_OF_FAT: i32 = 37;
const KCAL_OF_CARBOHYDRATE_OR_PROTEIN: i32 = 4;
const KJ_OF_CARBOHYDRATE_OR_PROTEIN: i32 = 17;

impl NutritionValues {
    /// Nothing of each.
    pub fn zero() -> Self {
        Self {
            fat: Ratio::zero(),
            saturates: Ratio::zero(),
            carbohydrate: Ratio::zero(),
            sugars: Ratio::zero(),
            protein: Ratio::zero(),
            salt: Ratio::zero(),
        }
    }

    /// Each value with the other's added.
    #[must_use]
    pub fn plus(&self, other: &Self) -> Self {
        Self {
            fat: self.fat.plus(&other.fat),
            saturates: self.saturates.plus(&other.saturates),
            carbohydrate: self.carbohydrate.plus(&other.carbohydrate),
            sugars: self.sugars.plus(&other.sugars),
            protein: self.protein.plus(&other.protein),
            salt: self.salt.plus(&other.salt),
        }
    }

    /// Each value times the factor.
    #[must_use]
    pub fn times(&self, factor: &Ratio) -> Self {
        Self {
            fat: self.fat.times(factor),
            saturates: self.saturates.times(factor),
            carbohydrate: self.carbohydrate.times(factor),
            sugars: self.sugars.times(factor),
            protein: self.protein.times(factor),
            salt: self.salt.times(factor),
        }
    }

    /// The energy in kcal by Annex XIV: 9 kcal a gram of fat, 4 a gram of carbohydrate or of
    /// protein.
    pub fn energy_kcal(&self) -> Ratio {
        self.energy(KCAL_OF_FAT, KCAL_OF_CARBOHYDRATE_OR_PROTEIN)
    }

    /// The energy in kJ by Annex XIV: 37 kJ a gram of fat, 17 a gram of carbohydrate or of
    /// protein.
    pub fn energy_kj(&self) -> Ratio {
        self.energy(KJ_OF_FAT, KJ_OF_CARBOHYDRATE_OR_PROTEIN)
    }

    fn energy(&self, of_fat: i32, of_carbohydrate_or_protein: i32) -> Ratio {
        let carbohydrate_and_protein = self.carbohydrate.plus(&self.protein);
        (self.fat.times(&Ratio::from(of_fat)))
            .plus(&carbohydrate_and_protein.times(&Ratio::from(of_carbohydrate_or_protein)))
    }

    /// The values as a screen and a label write them, rounded by table 4 of the guidance of the
    /// Commission of December 2012: `2 065 kJ`, `494 kcal`, `6,3 g`, `< 0,5 g`.
    pub fn written(&self) -> WrittenValues {
        WrittenValues {
            energy_kj: written_kj(&self.energy_kj()),
            energy_kcal: written_kcal(&self.energy_kcal()),
            fat: written_grams(Nutrient::Fat, &self.fat),
            saturates: written_grams(Nutrient::Saturates, &self.saturates),
            carbohydrate: written_grams(Nutrient::Carbohydrate, &self.carbohydrate),
            sugars: written_grams(Nutrient::Sugars, &self.sugars),
            protein: written_grams(Nutrient::Protein, &self.protein),
            salt: written_grams(Nutrient::Salt, &self.salt),
        }
    }
}

/// One of the six values of a declaration after its energy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nutrient {
    Fat,
    Saturates,
    Carbohydrate,
    Sugars,
    Protein,
    Salt,
}

/// The values of 100 g or of a piece of a recipe as a screen and a label write them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenValues {
    pub energy_kj: String,
    pub energy_kcal: String,
    pub fat: String,
    pub saturates: String,
    pub carbohydrate: String,
    pub sugars: String,
    pub protein: String,
    pub salt: String,
}

impl WrittenValues {
    /// The values as a label declares them, with the words of Annex XV of Regulation (EU)
    /// 1169/2011 and the energy in kJ and kcal (AL, choice 18): `énergie 2 065 kJ / 494 kcal ;
    /// matières grasses 27 g, dont acides gras saturés 16 g ; glucides 57 g, dont sucres 47 g ;
    /// protéines 6,3 g ; sel 0,13 g`.
    pub fn declared(&self) -> String {
        format!(
            "énergie {} / {} ; matières grasses {}, dont acides gras saturés {} ; glucides {}, \
             dont sucres {} ; protéines {} ; sel {}",
            self.energy_kj,
            self.energy_kcal,
            self.fat,
            self.saturates,
            self.carbohydrate,
            self.sugars,
            self.protein,
            self.salt
        )
    }

    /// The short declaration of article 30(5)(b) of Regulation (EU) 1169/2011, which a food of
    /// article 44(1) may limit a voluntary declaration to: the energy, the fat, the saturates, the
    /// sugars and the salt, with the words of Annex XV ("The reading of the Code de la consommation
    /// and of Annex V", 3): `énergie 1 684 kJ / 403 kcal ; matières grasses 24 g, dont acides gras
    /// saturés 13 g ; sucres 31 g ; sel 0,11 g`.
    pub fn declared_short(&self) -> String {
        format!(
            "énergie {} / {} ; matières grasses {}, dont acides gras saturés {} ; sucres {} ; sel {}",
            self.energy_kj, self.energy_kcal, self.fat, self.saturates, self.sugars, self.salt
        )
    }
}

/// An energy in kJ written to the unit, a half up: `2 065 kJ`.
pub fn written_kj(energy: &Ratio) -> String {
    format!("{} kJ", shown_number_to_decimals(energy, 0))
}

/// An energy in kcal written to the unit, a half up: `494 kcal`, `4 418 kcal` for 4 417,5.
pub fn written_kcal(energy: &Ratio) -> String {
    format!("{} kcal", shown_number_to_decimals(energy, 0))
}

/// How table 4 of the guidance of the Commission of December 2012 rounds a value: at or under its
/// threshold it is written below it, under its coarse bound to its fine decimals, from it to its
/// coarse decimals.
struct Rounding {
    /// The threshold, at or under which a value above zero is written `< 0,5 g`.
    threshold: Ratio,
    /// The threshold as written.
    threshold_written: &'static str,
    fine_decimals: u32,
    /// From this value on, the value is rounded to its coarse decimals.
    coarse_from: Ratio,
    coarse_decimals: u32,
}

impl Rounding {
    fn of(nutrient: Nutrient) -> Self {
        match nutrient {
            // To the gram from 10 g, to 0,1 g under it and over 0,5 g, "< 0,5 g" at or under.
            Nutrient::Fat | Nutrient::Carbohydrate | Nutrient::Sugars | Nutrient::Protein => Self {
                threshold: Ratio::of(1, 2),
                threshold_written: "0,5",
                fine_decimals: 1,
                coarse_from: Ratio::from(10),
                coarse_decimals: 0,
            },
            // The same with 0,1 g as the threshold.
            Nutrient::Saturates => Self {
                threshold: Ratio::of(1, 10),
                threshold_written: "0,1",
                fine_decimals: 1,
                coarse_from: Ratio::from(10),
                coarse_decimals: 0,
            },
            // To 0,1 g from 1 g, to 0,01 g under it and over 0,0125 g, "< 0,01 g" at or under.
            Nutrient::Salt => Self {
                threshold: Ratio::of(1, 80),
                threshold_written: "0,01",
                fine_decimals: 2,
                coarse_from: Ratio::from(1),
                coarse_decimals: 1,
            },
        }
    }

    /// The value as written: `0 g` for zero alone (AL, choice 17), the threshold below it, else
    /// rounded a half up. A value whose fine rounding reaches the coarse bound is written as from
    /// it: 9,96 g is `10 g`, not `10,0 g`.
    fn written(&self, grams: &Ratio) -> String {
        if grams.is_zero() {
            return "0 g".to_string();
        }
        if grams.compare(&self.threshold) != Sign::Positive {
            return format!("< {} g", self.threshold_written);
        }
        let half_of_a_fine_step = Ratio::of(1, 2 * 10_i64.pow(self.fine_decimals));
        let decimals =
            if grams.compare(&self.coarse_from.minus(&half_of_a_fine_step)) == Sign::Negative {
                self.fine_decimals
            } else {
                self.coarse_decimals
            };
        format!("{} g", shown_number_to_decimals(grams, decimals))
    }
}

/// A value in grams written by table 4 of the guidance of the Commission of December 2012, a half
/// up: `27 g`, `6,3 g`, `< 0,5 g`, `0,13 g`, `< 0,01 g`, `0 g` for zero alone.
pub fn written_grams(nutrient: Nutrient, grams: &Ratio) -> String {
    Rounding::of(nutrient).written(grams)
}
