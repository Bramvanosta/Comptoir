//! The wire types of the steps of a recipe as its page shows them (CPT-07.9): every value written
//! by the core, and what a person typed of a step sent as typed.

use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::reading::present;

/// A time of a step as its page shows it: its minutes as the field holds them (`120`), and the
/// time written (`2 h`, `15 min`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TimeOfAStep {
    pub value: String,
    pub shown: String,
}

/// The appliance a step uses as its page shows it: its name as it is written, and its time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ApplianceOfAStep {
    pub name: String,
    pub time: TimeOfAStep,
}

/// A step as the page of its recipe shows it: its number among the steps written (`3`), its text,
/// and each time it has, `null` for one it does not have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StepOnItsPage {
    pub id: String,
    pub number: String,
    pub text: String,
    pub working_time: Option<TimeOfAStep>,
    pub appliance: Option<ApplianceOfAStep>,
    pub resting_time: Option<TimeOfAStep>,
}

/// The steps of a recipe in their order, as its page shows them: what a move answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct StepsOnItsPage {
    pub steps: Vec<StepOnItsPage>,
}

/// What adds a step to a recipe from its page, after those it has: its text as it was typed, which
/// may hold several lines, and no time yet.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct TypedStepAddition {
    pub text: String,
}

/// What changes a step, each field as it was typed: only the fields given change. A time left
/// blank removes it; an appliance is removed with its time, both left blank, and one of the two
/// left blank alone is refused as missing. An appliance of the venue chosen is given by its
/// identifier (`applianceId`) in the place of a name typed, never both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TypedStepChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub text: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub working_time: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub appliance: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    pub appliance_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub appliance_time: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub resting_time: Option<String>,
}

/// What links a name without an appliance to an appliance of the venue: the name as the steps hold
/// it, whatever its accents and case, and the identifier of the appliance.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NameLinking {
    pub name: String,
    pub appliance_id: Uuid,
}

/// A step linked to an appliance: its recipe, by its identifier and its name, and the step, by its
/// identifier and its number among the steps of its recipe (`3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LinkedStep {
    pub recipe_id: String,
    pub recipe: String,
    pub id: String,
    pub number: String,
}

/// What linking a name to an appliance answers: the appliance by its name, and the steps linked to
/// it, in the order of the names of their recipes, then of their numbers, none when no step held
/// the name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct StepsLinked {
    pub appliance: String,
    pub steps: Vec<LinkedStep>,
}

/// A cost of a step as its page writes it: `Main d'oeuvre 5,00 €`, `Énergie 0,38 €`, or the
/// setting it misses (`Énergie : le prix du kWh manque`), and whether one is missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownCostOfAStep {
    pub shown: String,
    pub is_missing: bool,
}

/// The appliance of a step that is a name without an appliance: the name as the step holds it,
/// what the step says of it, and the action that creates it (`Créer « Four à sole »`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UnknownApplianceOfAStep {
    pub name: String,
    pub said: String,
    pub create_shown: String,
}

/// What a step costs as its page shows it, at the values of today at the venue: its labour, `null`
/// without a working time or with labour left out; its energy, `null` without an appliance of the
/// venue or with energy left out, and the line of its computation (`Énergie 0,38 € : 6 kW × 25 min × 60 % × 0,25 € le
/// kWh`), `null` without a price of the kWh; and its appliance when it is a name without an
/// appliance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StepCostOnItsPage {
    pub id: String,
    pub number: String,
    pub labour: Option<ShownCostOfAStep>,
    pub energy: Option<ShownCostOfAStep>,
    pub energy_line: Option<String>,
    pub unknown_appliance: Option<UnknownApplianceOfAStep>,
}

/// A total of the times of the steps as "Les temps" of the panel of the recipe shows it: what it
/// is the time of (`Travail`, `Four ventilé`, `Repos`), what it costs or why it does not count
/// (`13,33 € la fournée`, `0,38 € d'énergie`, `hors du coût` for a part left out, `non compté`),
/// and the time (`40 min`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownTimeOfTheSteps {
    pub label_shown: String,
    pub detail_shown: String,
    pub value_shown: String,
}

/// The costs of the steps of a recipe as its page shows them, of the parts counted: each
/// step in its order, the heading of the steps (`6, avec 40 min de travail à 13,33 €, 25 min de
/// Four ventilé à 0,38 € et 2 h de repos`), and each total that is not nothing as "Les temps"
/// shows it, the working time, each appliance in the order the steps first use it, the time of the
/// names without an appliance, then the resting time; none without a time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct StepCostsOnItsPage {
    pub steps: Vec<StepCostOnItsPage>,
    pub heading: String,
    pub times: Vec<ShownTimeOfTheSteps>,
}
