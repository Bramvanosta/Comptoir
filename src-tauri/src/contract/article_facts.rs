//! The wire types of the facts of an article for its label (CPT-26.17): its allergens and its
//! traces, its values per 100 g and where they come from, and its name on the label, as the table
//! of the articles, its inspector and the sheet "Modifier" show them, and as a change gives them.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::reading::present;

/// The tone the allergens of an article are said in, in its row: as they are, muted for `aucun`,
/// or warn for `Pas saisis`, an article to complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum FactsTone {
    Plain,
    Muted,
    Warn,
}

/// The allergens of an article as its row writes them (`Soja, lait, traces de fruits à coque`,
/// `Gluten (blé)`, `Traces de lait`, `aucun`, `Pas saisis`), with their tone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ShownAllergens {
    pub shown: String,
    pub tone: FactsTone,
}

/// An allergen as a tag shows it: its key, the key of its icon in the catalogue, and its words,
/// a gluten or fruits à coque contained followed by its cereals or its nuts (`Gluten (blé)`), a
/// trace said as one (`traces de fruits à coque`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct AllergenTag {
    pub key: String,
    pub icon: String,
    pub shown: String,
}

/// The allergens of an article as its inspector shows them, told apart by `state`: not typed,
/// said `Pas saisis`, with what that means and the recipes it leaves incomplete (`Pas encore dit,
/// ce qui n'est pas « aucun ». La recette « Tartelette citron meringuée » reste incomplète tant
/// qu'il ne l'est pas.`); or typed, with their count (`2 sur 14`, `aucun sur 14`), the tags of those
/// it contains and of its traces, in the order of Annex II, and, when it contains none and has no
/// trace, what that means (`Ne contient aucun des 14, ni trace.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ArticleAllergensShown {
    NotTyped {
        shown: String,
        note: String,
    },
    #[serde(rename_all = "camelCase")]
    Typed {
        count_shown: String,
        contained: Vec<AllergenTag>,
        traces: Vec<AllergenTag>,
        none_shown: Option<String>,
    },
}

/// A line of the values per 100 g: its label (`Matières grasses`), its value (`41 g`) and its
/// detail, the saturates of the fat and the sugars of the carbohydrate (`dont saturées 25 g`),
/// `null` for the other lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ValuesLine {
    pub label: String,
    pub value: String,
    pub detail: Option<String>,
}

/// Where the values of an article come from, as "D'après" says it: the source
/// (`Étiquette du fournisseur`), the supplier and the pack of the offer it names
/// (`Chocolatier exemple, sac de 5 kg`), `null` for a source that names none or an offer the
/// article no longer has, and the day of their last change (`30 nov. 2026`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ValuesSourceShown {
    pub source: String,
    pub detail: Option<String>,
    pub day: String,
}

/// The values of an article per 100 g as its inspector shows them, told apart by `state`: not
/// typed, said `Pas saisis`; or typed, as five lines, the energy, the fat, the carbohydrate, the
/// protein and the salt, the saturates and the sugars as the detail of their line, and where they
/// come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ArticleValuesShown {
    NotTyped {
        shown: String,
    },
    Typed {
        lines: Vec<ValuesLine>,
        source: ValuesSourceShown,
    },
}

/// One of the fourteen as the sheet offers it: its key, its name by the words of Annex II, and the
/// key of its icon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct AllergenChoice {
    pub key: String,
    pub name: String,
    pub icon: String,
}

/// A choice of a list the sheet offers by its key and its words: a cereal of gluten (`Blé`), a
/// nut (`Noix du Brésil`), a source of the values (`Étiquette du fournisseur`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct FactChoice {
    pub key: String,
    pub name: String,
}

/// A source of the values as the menu "D'après" of the sheet offers it: its key, its words, and,
/// for a supplier's label or sheet, the offer it names under the menu, the preferred offer of the
/// day of the change (`Chocolatier exemple, sac de 5 kg, l'offre retenue le jour de
/// l'enregistrement`); `null` for a source that names none, or an article without a preferred offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct SourceChoice {
    pub key: String,
    pub name: String,
    pub detail: Option<String>,
}

/// The seven values per 100 g as the fields of the sheet hold them (`8,1`), each empty while the
/// values are not typed: the energy in kcal, the six others in grams.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ValuesInTheirFields {
    pub energy: String,
    pub fat: String,
    pub saturates: String,
    pub carbohydrate: String,
    pub sugars: String,
    pub protein: String,
    pub salt: String,
}

/// The facts of an article as the sheet "Modifier" holds them, and what it offers: its name on the
/// label as typed, its asterisks kept, empty when its name stands for it, which is the
/// placeholder; the keys of the allergens it contains, of the cereals of its gluten, of the nuts of
/// its fruits à coque and of its traces; its seven values in their fields and the key of their
/// source, `null` while they are not typed; and the fourteen, the six cereals and the eight nuts of
/// Annex II, and the four sources, in their order, each with the offer it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArticleFactsForm {
    pub label_name: String,
    pub label_name_placeholder: String,
    pub allergens: Vec<String>,
    pub cereals: Vec<String>,
    pub nut_kinds: Vec<String>,
    pub traces: Vec<String>,
    pub values: ValuesInTheirFields,
    pub values_source: Option<String>,
    pub allergen_choices: Vec<AllergenChoice>,
    pub cereal_choices: Vec<FactChoice>,
    pub nut_choices: Vec<FactChoice>,
    pub source_choices: Vec<SourceChoice>,
}

/// The facts of an ingredient or a product resold for its label, as its page shows them: its
/// allergens, its values per 100 g, and the form of the sheet "Modifier".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct ArticleFacts {
    pub allergens: ArticleAllergensShown,
    pub values: ArticleValuesShown,
    pub form: ArticleFactsForm,
}

/// The seven values per 100 g a change gives, each as typed (`8,1`): the energy in kcal, the six
/// others in grams. A value left out or blank is not given: the seven are given together, or none
/// of them to take the values away.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Type)]
#[serde(deny_unknown_fields)]
pub struct TypedValues {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub energy: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub fat: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub saturates: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub carbohydrate: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub sugars: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub protein: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    pub salt: Option<String>,
}

/// What the line "Sur l'étiquette" of the sheet "Modifier" is asked for as a person types (CPT-26.4):
/// the article's name, which stands for its name on the label when that is empty; its name on the
/// label as typed, its asterisks kept; and the keys of the allergens, the cereals of its gluten and
/// the nuts of its fruits à coque turned on in the sheet, a key none of its list left out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LabelNameTyped {
    pub name: String,
    pub label_name: String,
    pub allergens: Vec<String>,
    pub cereals: Vec<String>,
    pub nut_kinds: Vec<String>,
}

/// A run of a name on a label: words as they are written, bold or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct LabelRun {
    pub text: String,
    pub bold: bool,
}

/// A name on the label as the label writes it: its runs, the words it marks bold, its allergens
/// added in brackets, bold, when it marks none (`chocolat noir 64 % (soja, lait)`), and then what
/// that means, `null` otherwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct LabelNameShown {
    pub runs: Vec<LabelRun>,
    pub note: Option<String>,
}
