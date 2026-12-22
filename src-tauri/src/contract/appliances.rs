//! The wire types of the appliances of the venue and of the price of the kWh: an appliance with
//! its power and its utilisation, and the price of the kWh with its history. What a screen shows
//! is written by the core in French (`6 kW`, `60 %`, `0,25 €`, `depuis le 1er août 2026`); what a
//! person types is sent as typed (`3,5 kW`, `60 %`, `0,25 €`, `1er août 2026`), and read by the
//! operation. The screen Appareils, its counts and its sentences are CPT-11.10's.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::articles::Named;
use super::reading::present;
use super::venue::HeldStanding;

/// The recipes whose steps use an appliance, as the refusal to delete it names them (CPT-16.20):
/// each once, in the order of their names, by its identifier and its name as it is written, and
/// their names joined as French writes a list (`« Flan vanille » et « Tartelette »`), which a page
/// says, and what the sheet of the refusal says of them (CPT-16.22): `Ces 5 recettes l'utilisent
/// dans leurs étapes. Retire-le de leurs étapes d'abord.`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipesUsingTheAppliance {
    pub recipes: Vec<Named>,
    pub recipes_shown: String,
    pub said: String,
}

impl RecipesUsingTheAppliance {
    /// The recipes as a refusal names them, given each once in the order of their names, by their
    /// identifiers and their names.
    pub fn of(recipes: Vec<Named>) -> Self {
        let names: Vec<&str> = recipes.iter().map(|recipe| recipe.name.as_str()).collect();
        let said = if recipes.len() == 1 {
            "Cette recette l'utilise dans ses étapes. Retire-le de ses étapes d'abord.".to_string()
        } else {
            let counted = comptoir_kernel::shown_count(
                u64::try_from(recipes.len()).unwrap_or(u64::MAX),
                "recette",
                "recettes",
            );
            format!(
                "Ces {counted} l'utilisent dans leurs étapes. Retire-le de leurs étapes d'abord."
            )
        };
        Self {
            recipes_shown: comptoir_kernel::listed_in_french(&names),
            recipes,
            said,
        }
    }
}

/// An appliance of the venue: its name, its rated power written (`6 kW`) and as its field holds it
/// (`6`), its utilisation written (`60 %`) and as its field holds it (`60`), and the key of its icon
/// in the catalogue (`four`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownAppliance {
    pub id: String,
    pub name: String,
    pub power: String,
    pub power_value: String,
    pub utilisation: String,
    pub utilisation_value: String,
    pub icon: String,
}

/// What creates an appliance: its name, its rated power in kW (`6`, `3,5 kW`) and its utilisation
/// in percent (`60`, `60 %`), each as typed; a utilisation left blank is 100 %.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ApplianceCreation {
    pub name: String,
    pub power: String,
    pub utilisation: String,
}

/// What renames an appliance: its name as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ApplianceRenaming {
    pub name: String,
}

/// What changes the power, the utilisation or the icon of an appliance, as typed or chosen: only
/// the fields given change, its name has its own command. The icon is the key of one of the
/// catalogue (`bouilloire`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ApplianceChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub power: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub utilisation: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub icon: Option<String>,
}

/// A dated price of the kWh as its history shows it: its amount written as the bill gives it
/// (`0,25 €`, `0,2516 €`) and as its field holds it (`0,25`), and the days it holds (`depuis le 1er
/// août 2026`, `du 1er mars au 31 juil.`, `à partir du 1er janv. 2027`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownKwhPriceValue {
    pub id: String,
    pub date: String,
    pub amount: String,
    pub value: String,
    pub held: String,
    pub standing: HeldStanding,
}

/// The price of the kWh, excluding tax, on a day, today at the venue: that day as the wire writes
/// it, the price of that day (`0,25 €`), `null` without one, and its history, from the latest.
/// Each write of the price answers it read again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownKwhPrice {
    pub day: String,
    pub amount: Option<String>,
    pub values: Vec<ShownKwhPriceValue>,
}

/// What sets the price of the kWh from a day: the day as typed in French (`1er août 2026`) or as
/// the wire writes it, and the amount as typed, above zero (`0,25`, `0,2516 €`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct KwhPriceSetting {
    pub date: String,
    pub amount: String,
}

/// What corrects a dated price of the kWh: its amount as typed. Its date does not change.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct KwhPriceCorrection {
    pub amount: String,
}

/// What asks the energy of a step for an appliance not yet created, each field as typed: its
/// power (`9`, `9 kW`), its utilisation (`100 %`, blank for 100 %) and the time of the step
/// (`35`, `35 min`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct ApplianceEnergyCheck {
    pub power: String,
    pub utilisation: String,
    pub time: String,
}

/// The energy of a step for an appliance not yet created, written: `Énergie de l'étape : 9 kW ×
/// 35 min × 100 % × 0,25 € = 1,31 €`, or the price of the kWh missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownApplianceEnergy {
    pub said: String,
    pub is_missing: bool,
}

/// A step that holds a name without an appliance, as Appareils says it: its recipe and its step
/// by their identifiers, and the step said (`Étape 3 de Entremets framboise pistache, 35 min`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownStepHoldingAName {
    pub recipe_id: String,
    pub step_id: String,
    pub said: String,
}

/// A name the steps hold without an appliance, as Appareils shows it: the name as the steps hold
/// it, the name quoted (`« Four à sole »`), and its steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownNameWithoutAnAppliance {
    pub name: String,
    pub name_shown: String,
    pub steps: Vec<ShownStepHoldingAName>,
}

/// A recipe whose steps use an appliance, as the inspector of Appareils lists it: the recipe by its
/// identifier and its name, and the time of its steps on the appliance with the energy they cost a
/// batch at the price of the kWh of today (`12 min, 0,18 €`), the time alone without a price.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownUseOfAnAppliance {
    pub recipe_id: String,
    pub name: String,
    pub said: String,
}

/// An appliance as Appareils shows it: the appliance; the recipes that use it said (`Sert dans
/// 5 recettes`, `Ne sert dans aucune recette`), and as its column counts them (`5 recettes`,
/// `aucune recette`); what the head of its inspector says under its name (`6 kW à 60 %, sert dans
/// 5 recettes`); what an hour of it draws and costs at the price of the kWh of today (`Une heure de
/// marche : 6 kW × 60 % = 3,6 kWh, soit 0,90 € à 0,25 € le kWh. …`); the recipes that use it, in
/// the order of their names, and what they are said with (`5 recettes, par fournée`), `null` for
/// none; and where its utilisation is drawn on a bar of 100, as a number of SVG (`60`, `62.5`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ApplianceOnItsPage {
    pub appliance: ShownAppliance,
    pub uses_shown: String,
    pub recipes_shown: String,
    pub said: String,
    pub hour_said: String,
    pub uses: Vec<ShownUseOfAnAppliance>,
    pub uses_meta: Option<String>,
    pub utilisation_drawn: String,
}

/// The price of the kWh of today as Appareils shows it: its amount as the bill gives it (`0,25 €`)
/// and the days it holds (`depuis le 1er août 2026`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct KwhPriceOnTheAppliances {
    pub amount: String,
    pub held: String,
}

/// The screen Appareils as the core writes it, today at the venue: its subtitle (`4 appareils dont
/// l'énergie se compte à l'étape`), today as a field of a day holds it (`1er déc. 2026`), which
/// "À partir du" of a new price of the kWh holds as it opens, the names without an appliance with their count written, each
/// appliance in the order of their names, the price of the kWh of today, `null` without one, and
/// the computation of the step of the venue whose energy is highest (`Étape 2 de Flan vanille : 6
/// kW × 50 min × 60 % × 0,25 € = 0,75 € pour la fournée`), `null` without a price or a step that
/// uses an appliance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppliancesOnTheirPage {
    pub subtitle: String,
    pub day_shown: String,
    pub names_without_an_appliance: Vec<ShownNameWithoutAnAppliance>,
    pub names_count_shown: String,
    pub appliances: Vec<ApplianceOnItsPage>,
    pub kwh_price: Option<KwhPriceOnTheAppliances>,
    pub example_step: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::{Named, RecipesUsingTheAppliance};

    fn recipe(name: &str) -> Named {
        Named {
            id: name.to_string(),
            name: name.to_string(),
        }
    }

    /// CPT-16.22: the sheet of a refusal says the recipe whose steps use an appliance in the
    /// singular, and counts them from two.
    #[test]
    fn said_of_one_recipe_and_of_two() {
        assert_eq!(
            RecipesUsingTheAppliance::of(vec![recipe("Flan exemple")]).said,
            "Cette recette l'utilise dans ses étapes. Retire-le de ses étapes d'abord."
        );
        assert_eq!(
            RecipesUsingTheAppliance::of(vec![recipe("Flan exemple"), recipe("Tarte exemple")])
                .said,
            "Ces 2 recettes l'utilisent dans leurs étapes. Retire-le de leurs étapes d'abord."
        );
    }
}
