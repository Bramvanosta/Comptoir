//! The wire types of a recipe's allergens, values and label (CPT-26.19): the column of its
//! technical sheet, the details of its allergens and of its values, and its tab Étiquette, every
//! word, day and tone written by the core. The screens write the energy in kcal and "dont
//! saturées"; the label as it prints, the energy in kJ and kcal and "dont acides gras saturés"
//! (AL, choice 18).

use serde::Serialize;
use specta::Type;

use super::article_facts::{AllergenTag, FactsTone, LabelRun};

/// What a "Saisir" opens: the sheet "Modifier" of an article, a base on its tab Étiquette, or the
/// yield's form of the recipe for its weight after baking (AL, choices 13 and 21).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToTypeIn {
    #[serde(rename_all = "camelCase")]
    Article {
        article_id: String,
    },
    #[serde(rename_all = "camelCase")]
    Base {
        recipe_id: String,
    },
    Yield,
}

/// A thing to type before a recipe's label is whole, as "Incomplet" and the column say it, in the
/// warn tone with "Saisir": what (`Citron vert`, `Poids après cuisson à saisir`), what it misses
/// (`allergènes et valeurs pas saisis`), and what its "Saisir" opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ToType {
    pub label: String,
    pub detail: String,
    pub opens: ToTypeIn,
}

/// The allergens in the column of the technical sheet: their count (`3 sur 14`, `aucun sur 14`),
/// the tags of those it contains, each with its cereals or nuts (`Gluten (blé)`), and of its
/// traces by their name alone, which "Peut contenir" leads; what none means
/// (`Ne contient aucun des 14, ni trace.`) for a recipe complete with none; and the articles whose
/// allergens are not typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SheetAllergens {
    pub count_shown: String,
    pub contained: Vec<AllergenTag>,
    pub traces: Vec<AllergenTag>,
    pub none_shown: Option<String>,
    pub to_type: Vec<ToType>,
}

/// A line of values as a screen writes it: its label (`Énergie`, `dont saturées`), its value in
/// each column (`494 kcal`, `27 g`), and whether it is muted, a "dont" line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ValuesRow {
    pub label: String,
    pub values: Vec<String>,
    pub muted: bool,
}

/// The values in the column of the technical sheet, told apart by `state`: none, a recipe marked
/// without nutrition values (`aucune`); or drawn, for what they are given (`une pièce de 100 g`,
/// `une pièce`, `pour 100 g`), four lines, the energy, the fat, the sugars and the salt, and what
/// is to type for them (`Pour 100 g`, `poids d'une pièce après cuisson à saisir`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum SheetValues {
    None {
        shown: String,
    },
    #[serde(rename_all = "camelCase")]
    Drawn {
        given_for: String,
        lines: Vec<ValuesRow>,
        to_type: Vec<ToType>,
    },
}

/// An allergen or a trace of a recipe as a list shows it: its tag, and what brings it
/// (`Crème citron, pâte sucrée, par farine T55`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AllergenBrought {
    pub tag: AllergenTag,
    pub brought_by: String,
}

/// A component as the detail of the allergens lists it: its name with its note
/// (`Beurre doux 82 %, pour les moules`), what it is (`Base`, `Ingrédient`,
/// `Ingrédient, allergènes pas saisis`), the tags of what it contains and of its traces
/// (`traces de lait`), `aucun` for a component complete with none, and what its "Saisir" opens
/// while it is to complete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ComponentAllergensShown {
    pub id: String,
    pub name: String,
    pub kind_shown: String,
    pub contained: Vec<AllergenTag>,
    pub traces: Vec<AllergenTag>,
    pub none_shown: Option<String>,
    pub to_type: Option<ToTypeIn>,
}

/// The detail of a recipe's allergens (`AL-detail-allergenes`): its text
/// (`Tirés des composants, à jour du 30 nov. 2026.`); "Contient, 3" and each with what brings it;
/// "Peut contenir, 1" and each trace, none without one; "Ne contient pas, 11", under what is to
/// complete (`sous réserve de Citron vert`), and their outlined tags; "Par composant, 1 à
/// compléter" or "Par composant, tous saisis", and each component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeAllergensShown {
    pub text: String,
    pub contained_shown: String,
    pub contained: Vec<AllergenBrought>,
    pub traces_shown: Option<String>,
    pub traces: Vec<AllergenBrought>,
    pub not_contained_shown: String,
    pub reservation: Option<String>,
    pub not_contained: Vec<AllergenTag>,
    pub components_shown: String,
    pub components: Vec<ComponentAllergensShown>,
}

/// The table of a recipe's values: its columns (`Pour 100 g`, `Une pièce`), and its seven rows,
/// the energy in kcal, the fat, `dont saturées`, the carbohydrate, `dont sucres`, the protein and
/// the salt (AL, choice 19).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ValuesTable {
    pub columns: Vec<String>,
    pub rows: Vec<ValuesRow>,
}

/// A component as the detail of the values lists it for one batch: its name with its note, what
/// it puts into the bowl (`600 g`) or, when it counts for nothing, its quantity (`1 pièce`) with
/// why (`valeurs pas saisies`) in the warn tone, its energy (`2 623 kcal`), and what its
/// "Saisir" opens for an article whose values are not typed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ComponentValuesShown {
    pub id: String,
    pub name: String,
    pub quantity_shown: String,
    pub tone: FactsTone,
    pub energy_shown: Option<String>,
    pub why_shown: Option<String>,
    pub to_type: Option<ToTypeIn>,
}

/// The detail of a recipe's values (`AL-detail-valeurs`), told apart by `state`: none, a recipe
/// marked without nutrition values, and what that means; or drawn, its text
/// (`Tirées des composants, cuisson comprise.`), its table, and "Par composant, une fournée" with
/// each component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum RecipeValuesShown {
    None {
        shown: String,
        text: String,
    },
    #[serde(rename_all = "camelCase")]
    Drawn {
        text: String,
        table: ValuesTable,
        components_shown: String,
        components: Vec<ComponentValuesShown>,
    },
}

/// The values on the tab Étiquette, told apart by `state`: none, `aucune` and what that means; or
/// drawn, what they are (`tirées des composants, cuisson comprise`), and their table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum LabelValues {
    None { shown: String, text: String },
    Drawn { shown: String, table: ValuesTable },
}

/// The product label as it prints (CPT-26.12): its size (`70 × 42,3 mm`), the recipe's name, its
/// list of ingredients as runs (`Ingrédients : ` bold, then the list, then its full stop), its
/// traces (`Peut contenir : fruits à coque.`), its values declared with the words of Annex XV
/// (`Pour 100 g : énergie 2 065 kJ / 494 kcal ; ...`), none without them, and its foot
/// (`Pâtisserie exemple, fait le 30 nov. 2026`, AL, choice 29).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProductLabel {
    pub size_shown: String,
    pub name: String,
    pub list: Vec<LabelRun>,
    pub traces: Option<String>,
    pub declaration: Option<String>,
    pub foot: String,
}

/// The tab Étiquette of a recipe (`AL-etiquette`): "Allergènes" with their count
/// (`3 sur 14, tirés des composants`) and each with what brings it; "Peut contenir" with theirs
/// (`1, les traces de ses composants`), none without a trace; its values; and in the inspector
/// the product label, "Incomplet" with each thing to type, none when complete, and "Ne contient
/// pas" with its count (`11, sous réserve de Citron vert`) and its outlined tags.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeLabelShown {
    pub allergens_shown: String,
    pub allergens: Vec<AllergenBrought>,
    pub traces_shown: Option<String>,
    pub traces: Vec<AllergenBrought>,
    pub values: LabelValues,
    pub label: ProductLabel,
    pub to_type: Vec<ToType>,
    pub not_contained_shown: String,
    pub not_contained: Vec<AllergenTag>,
}
