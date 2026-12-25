//! The facts of an article for its label as the screens of the articles show them, written by the
//! core (CPT-26.17): its allergens in its row, in its inspector and in the sheet "Modifier", its
//! values per 100 g and where they come from; how a change gives them; and each refusal of them
//! as a kind of the typed error, on its field. And the line "Sur l'étiquette" of the sheet
//! "Modifier", written as a person types (CPT-26.4).

use comptoir_kernel::{Ratio, Refusal, listed_in_french, shown_day, shown_quantity_value};
use comptoir_labelling as labelling;
use comptoir_purchasing::{
    self as purchasing, Allergen, ArticleField, ArticleType, Cereal, ChangeArticleOutcome,
    ListedOffer, Nut, NutritionChange, SourcedValues, TypedAllergens, ValuesField, ValuesSource,
};

use super::input::typed_optional_number;
use super::offers::shown_pack;
use super::recipe_draft::with_its_first_letter;
use crate::contract::{
    AllergenChoice, AllergenTag, ArticleAllergensShown, ArticleFacts, ArticleFactsForm,
    ArticleValuesShown, ErrorDto, FactChoice, FactsTone, LabelNameShown, LabelNameTyped, LabelRun,
    RefusedField, ShownAllergens, SourceChoice, TypedValues, ValuesInTheirFields, ValuesLine,
    ValuesSourceShown, sentence_of,
};

/// What an article not typed says, its allergens or its values.
const NOT_TYPED: &str = "Pas saisis";

/// What an article typed with no allergen says in its row.
const NONE: &str = "aucun";

/// How many allergens Annex II lists, which an article's count is of.
const OF_THE_FOURTEEN: &str = "sur 14";

/// An allergen by its words, a gluten or fruits à coque contained followed by its cereals or its
/// nuts in brackets, as Annex II names them: `Gluten (blé)`, `Fruits à coque (amandes, noix)`.
fn with_its_kinds(allergen: Allergen, typed: &TypedAllergens) -> String {
    let kinds: Vec<&str> = match allergen {
        Allergen::Gluten => typed.cereals().into_iter().map(Cereal::name).collect(),
        Allergen::Nuts => typed.nuts().into_iter().map(Nut::name).collect(),
        _ => Vec::new(),
    };
    if kinds.is_empty() {
        allergen.name().to_string()
    } else {
        format!("{} ({})", allergen.name(), kinds.join(", "))
    }
}

/// A word in the middle of a phrase: its first letter lowered, `lait`, `œufs`.
fn lowered(text: &str) -> String {
    with_its_first_letter(text, char::to_lowercase)
}

/// The traces as a phrase says them, each by its group alone: `fruits à coque, lait`.
fn traces_said(typed: &TypedAllergens) -> String {
    let traces: Vec<String> = typed.traces().iter().map(|t| lowered(t.name())).collect();
    traces.join(", ")
}

/// The allergens of an article as its row writes them: those it contains with their kinds, then
/// its traces (`Soja, lait, traces de fruits à coque`), its traces alone (`Traces de lait`),
/// `aucun` muted for none, `Pas saisis` in the warn tone while not typed; none for a packaging.
pub(super) fn allergens_in_a_row(article: &purchasing::Article) -> Option<ShownAllergens> {
    if article.article_type() == ArticleType::Packaging {
        return None;
    }
    let Some(typed) = article.allergens().as_typed() else {
        return Some(ShownAllergens {
            shown: NOT_TYPED.to_string(),
            tone: FactsTone::Warn,
        });
    };
    let mut parts: Vec<String> = typed
        .contained()
        .into_iter()
        .map(|allergen| with_its_kinds(allergen, typed))
        .collect();
    if !typed.traces().is_empty() {
        parts.push(format!("traces de {}", traces_said(typed)));
    }
    if parts.is_empty() {
        return Some(ShownAllergens {
            shown: NONE.to_string(),
            tone: FactsTone::Muted,
        });
    }
    let said: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(at, part)| {
            if at == 0 {
                with_its_first_letter(part, char::to_uppercase)
            } else {
                lowered(part)
            }
        })
        .collect();
    Some(ShownAllergens {
        shown: said.join(", "),
        tone: FactsTone::Plain,
    })
}

/// The energy per 100 g of an article as its row writes it, `565 kcal`; none while its values are
/// not typed.
pub(super) fn energy_in_a_row(article: &purchasing::Article) -> Option<String> {
    article
        .values()
        .map(|values| kcal(values.values().energy()))
}

fn kcal(energy: &Ratio) -> String {
    format!("{} kcal", shown_quantity_value(energy))
}

fn grams(value: &Ratio) -> String {
    format!("{} g", shown_quantity_value(value))
}

/// What an article whose allergens are not typed means, under "Pas saisis".
const NOT_SAID: &str = "Pas encore dit, ce qui n'est pas \u{AB}\u{202F}aucun\u{202F}\u{BB}.";

/// Whether the page of an article names the recipes it leaves incomplete: those of an ingredient
/// or a product resold whose allergens are not typed.
pub(super) fn leaves_recipes_incomplete(article: &purchasing::Article) -> bool {
    article.article_type() != ArticleType::Packaging && article.allergens().as_typed().is_none()
}

/// The facts of an article as its page shows them, the offers of the article given to name the
/// one its values were typed against, and the names of the recipes that hold it among their
/// components, which its allergens not typed leave incomplete; none for a packaging.
pub(super) fn facts_on_its_page(
    article: &purchasing::Article,
    offers: &[ListedOffer],
    recipes: &[&str],
) -> Option<ArticleFacts> {
    (article.article_type() != ArticleType::Packaging).then(|| ArticleFacts {
        allergens: allergens_on_its_page(article, recipes),
        values: values_on_its_page(article, offers),
        form: form_of(article, offers),
    })
}

/// What an article not typed means, then the recipes it leaves incomplete, by their names as a
/// sentence quotes them: `La recette « Tartelette citron meringuée » reste incomplète tant qu'il
/// ne l'est pas.`
fn not_said_note(recipes: &[&str]) -> String {
    let left = match recipes {
        [] => return NOT_SAID.to_string(),
        [_] => format!(
            "La recette {} reste incompl\u{E8}te tant qu'il ne l'est pas.",
            listed_in_french(recipes)
        ),
        _ => format!(
            "Les recettes {} restent incompl\u{E8}tes tant qu'il ne l'est pas.",
            listed_in_french(recipes)
        ),
    };
    format!("{NOT_SAID} {left}")
}

fn allergens_on_its_page(article: &purchasing::Article, recipes: &[&str]) -> ArticleAllergensShown {
    let Some(typed) = article.allergens().as_typed() else {
        return ArticleAllergensShown::NotTyped {
            shown: NOT_TYPED.to_string(),
            note: not_said_note(recipes),
        };
    };
    let contained = typed.contained();
    let count_shown = if contained.is_empty() {
        format!("{NONE} {OF_THE_FOURTEEN}")
    } else {
        format!("{} {OF_THE_FOURTEEN}", contained.len())
    };
    let tag = |allergen: Allergen, shown: String| AllergenTag {
        key: allergen.key().to_string(),
        icon: allergen.icon().as_str().to_string(),
        shown,
    };
    let traces = typed.traces();
    ArticleAllergensShown::Typed {
        none_shown: (contained.is_empty() && traces.is_empty())
            .then(|| "Ne contient aucun des 14, ni trace.".to_string()),
        contained: contained
            .into_iter()
            .map(|allergen| tag(allergen, with_its_kinds(allergen, typed)))
            .collect(),
        traces: traces
            .into_iter()
            .map(|allergen| tag(allergen, format!("traces de {}", lowered(allergen.name()))))
            .collect(),
        count_shown,
    }
}

fn values_on_its_page(article: &purchasing::Article, offers: &[ListedOffer]) -> ArticleValuesShown {
    let Some(sourced) = article.values() else {
        return ArticleValuesShown::NotTyped {
            shown: NOT_TYPED.to_string(),
        };
    };
    let values = sourced.values();
    let line = |label: &str, value: String, detail: Option<String>| ValuesLine {
        label: label.to_string(),
        value,
        detail,
    };
    ArticleValuesShown::Typed {
        lines: vec![
            line("\u{C9}nergie", kcal(values.energy()), None),
            line(
                "Mati\u{E8}res grasses",
                grams(values.fat()),
                Some(format!("dont satur\u{E9}es {}", grams(values.saturates()))),
            ),
            line(
                "Glucides",
                grams(values.carbohydrate()),
                Some(format!("dont sucres {}", grams(values.sugars()))),
            ),
            line("Prot\u{E9}ines", grams(values.protein()), None),
            line("Sel", grams(values.salt()), None),
        ],
        source: source_shown(sourced, offers),
    }
}

/// Where the values come from: the source, the supplier and the pack of the offer it names among
/// the offers of the article, none for one it no longer has, and the day.
fn source_shown(sourced: &SourcedValues, offers: &[ListedOffer]) -> ValuesSourceShown {
    let detail = sourced.offer().and_then(|id| {
        offers
            .iter()
            .find(|listed| listed.offer.id() == id)
            .map(|listed| {
                format!(
                    "{}, {}",
                    listed.supplier_name.value(),
                    shown_pack(listed.offer.pack())
                )
            })
    });
    ValuesSourceShown {
        source: sourced.source().name().to_string(),
        detail,
        day: shown_day(&sourced.day()),
    }
}

/// What a supplier's label or sheet names under the menu "D'après": the supplier and the pack of
/// the preferred offer of the article, which the values keep the day they are saved.
fn preferred_offer_named(offers: &[ListedOffer]) -> Option<String> {
    offers
        .iter()
        .find(|listed| listed.offer.is_preferred())
        .map(|listed| {
            format!(
                "{}, {}, l'offre retenue le jour de l'enregistrement",
                listed.supplier_name.value(),
                shown_pack(listed.offer.pack())
            )
        })
}

fn form_of(article: &purchasing::Article, offers: &[ListedOffer]) -> ArticleFactsForm {
    let keys = |allergens: Vec<Allergen>| -> Vec<String> {
        allergens.iter().map(|a| a.key().to_string()).collect()
    };
    let typed = article.allergens().as_typed();
    let field = |field: ValuesField| {
        article
            .values()
            .and_then(|sourced| sourced.values().value(field))
            .map(shown_quantity_value)
            .unwrap_or_default()
    };
    let choice = |key: &str, name: &str| FactChoice {
        key: key.to_string(),
        name: with_its_first_letter(name, char::to_uppercase),
    };
    ArticleFactsForm {
        label_name: article
            .label_name()
            .map(|name| name.typed().to_string())
            .unwrap_or_default(),
        label_name_placeholder: article.name().value().to_string(),
        allergens: typed.map(|t| keys(t.contained())).unwrap_or_default(),
        cereals: typed
            .map(|t| t.cereals().iter().map(|c| c.key().to_string()).collect())
            .unwrap_or_default(),
        nut_kinds: typed
            .map(|t| t.nuts().iter().map(|n| n.key().to_string()).collect())
            .unwrap_or_default(),
        traces: typed.map(|t| keys(t.traces())).unwrap_or_default(),
        values: ValuesInTheirFields {
            energy: field(ValuesField::Energy),
            fat: field(ValuesField::Fat),
            saturates: field(ValuesField::Saturates),
            carbohydrate: field(ValuesField::Carbohydrate),
            sugars: field(ValuesField::Sugars),
            protein: field(ValuesField::Protein),
            salt: field(ValuesField::Salt),
        },
        values_source: article
            .values()
            .map(|sourced| sourced.source().key().to_string()),
        allergen_choices: Allergen::ALL
            .iter()
            .map(|allergen| AllergenChoice {
                key: allergen.key().to_string(),
                name: allergen.name().to_string(),
                icon: allergen.icon().as_str().to_string(),
            })
            .collect(),
        cereal_choices: Cereal::ALL
            .iter()
            .map(|cereal| choice(cereal.key(), cereal.name()))
            .collect(),
        nut_choices: Nut::ALL
            .iter()
            .map(|nut| choice(nut.key(), nut.name()))
            .collect(),
        source_choices: ValuesSource::ALL
            .iter()
            .map(|source| SourceChoice {
                key: source.key().to_string(),
                name: source.name().to_string(),
                detail: source
                    .is_the_suppliers()
                    .then(|| preferred_offer_named(offers))
                    .flatten(),
            })
            .collect(),
    }
}

/// The seven values a change gives, each read as a person typed it and refused on its own key
/// (`salt`), a value blank not given.
pub(super) fn typed_values(typed: &TypedValues) -> Result<NutritionChange, ErrorDto> {
    let read = |field: ValuesField, text: &Option<String>| -> Result<Option<Ratio>, ErrorDto> {
        match text {
            Some(text) => typed_optional_number(field.key(), text),
            None => Ok(None),
        }
    };
    Ok(NutritionChange {
        energy: read(ValuesField::Energy, &typed.energy)?,
        fat: read(ValuesField::Fat, &typed.fat)?,
        saturates: read(ValuesField::Saturates, &typed.saturates)?,
        carbohydrate: read(ValuesField::Carbohydrate, &typed.carbohydrate)?,
        sugars: read(ValuesField::Sugars, &typed.sugars)?,
        protein: read(ValuesField::Protein, &typed.protein)?,
        salt: read(ValuesField::Salt, &typed.salt)?,
    })
}

/// The lists of keys a change gives, which tell the field a key refused is given in.
pub(super) struct KeysGiven {
    pub(super) allergens: Option<Vec<String>>,
    pub(super) cereals: Option<Vec<String>>,
    pub(super) nut_kinds: Option<Vec<String>>,
    pub(super) traces: Option<Vec<String>>,
}

impl KeysGiven {
    /// The field a key refused is given in: the first list, in the order the core reads them,
    /// that holds it and where it is none of its kind.
    fn field_of(&self, key: &str) -> &'static str {
        let holds = |keys: &Option<Vec<String>>, known: bool| {
            !known
                && keys
                    .as_ref()
                    .is_some_and(|keys| keys.iter().any(|k| k == key))
        };
        if holds(&self.allergens, Allergen::of_key(key).is_some()) {
            "allergens"
        } else if holds(&self.cereals, Cereal::of_key(key).is_some()) {
            "cereals"
        } else if holds(&self.nut_kinds, Nut::of_key(key).is_some()) {
            "nutKinds"
        } else if holds(&self.traces, Allergen::of_key(key).is_some()) {
            "traces"
        } else {
            "allergens"
        }
    }
}

/// The field of the arguments of a change a field of an article is given by.
fn wire_name_of(field: ArticleField) -> &'static str {
    match field {
        ArticleField::Traces => "traces",
        ArticleField::Nutrition => "nutrition",
        ArticleField::ValuesSource => "valuesSource",
        ArticleField::LabelName => "labelName",
        _ => "allergens",
    }
}

/// The field of the kinds a refusal of gluten or fruits à coque is about: the cereals when gluten
/// is among the allergens it names, the nuts otherwise.
fn kinds_field(allergens: &[Allergen]) -> &'static str {
    if allergens.contains(&Allergen::Gluten) {
        "cereals"
    } else {
        "nutKinds"
    }
}

/// The refusal of the facts of a change as the kind of the typed error it is, on its field, with
/// the core's message; none for a refusal of another field.
pub(super) fn facts_refused(
    refusal: &Refusal<ChangeArticleOutcome>,
    keys: &KeysGiven,
) -> Option<ErrorDto> {
    let message = sentence_of(&refusal.message);
    let on = |field: &str| RefusedField {
        field: field.to_string(),
    };
    Some(match &refusal.outcome {
        ChangeArticleOutcome::InvalidAllergen { key } => ErrorDto::InvalidAllergen {
            message,
            data: on(keys.field_of(key)),
        },
        ChangeArticleOutcome::InvalidTraces { .. } => ErrorDto::InvalidTraces {
            message,
            data: on("traces"),
        },
        ChangeArticleOutcome::KindsMissing { allergens } => ErrorDto::KindsMissing {
            message,
            data: on(kinds_field(allergens)),
        },
        ChangeArticleOutcome::KindsWithoutAllergen { allergens } => {
            ErrorDto::KindsWithoutAllergen {
                message,
                data: on(kinds_field(allergens)),
            }
        }
        ChangeArticleOutcome::IncompleteValues { missing } => ErrorDto::IncompleteValues {
            message,
            data: on(missing.first().map_or("nutrition", |field| field.key())),
        },
        ChangeArticleOutcome::InvalidValues { field } => ErrorDto::InvalidValues {
            message,
            data: on(field.key()),
        },
        ChangeArticleOutcome::InvalidLabelName => ErrorDto::InvalidLabelName {
            message,
            data: on("labelName"),
        },
        ChangeArticleOutcome::NotAFood { field } => ErrorDto::NotAFood {
            message,
            data: on(wire_name_of(*field)),
        },
        _ => return None,
    })
}

/// What the line "Sur l'étiquette" says once a name on the label marks no word and its allergens
/// are added after it (AL, choice 5; `AL-M2-nom-sans-marque`).
const ALLERGENS_ADDED: &str = "Aucun mot entre ast\u{E9}risques\u{202F}: ses allerg\u{E8}nes suivent son nom entre parenth\u{E8}ses, en gras. Les recettes qui l'utilisent le disent \u{E0} compl\u{E9}ter sur leur onglet \u{C9}tiquette, tant que son nom ne les nomme pas.";

/// The name on the label as the label writes it, from what the sheet "Modifier" holds as a person
/// types (CPT-26.4): its name on the label parsed as a change parses it, the article's name for an
/// empty one, the words it marks bold, and the allergens turned on added in brackets when it marks
/// none, with what that means. Refused `invalid_label_name` on `labelName` as a change refuses it;
/// a key none of its list is left out, which the change refuses on its field. It reads and writes
/// nothing.
pub fn preview_label_name_inner(typed: LabelNameTyped) -> Result<LabelNameShown, ErrorDto> {
    let parsed = purchasing::LabelName::parse(&typed.label_name).map_err(|refusal| {
        ErrorDto::InvalidLabelName {
            message: sentence_of(&refusal.message),
            data: RefusedField {
                field: "labelName".to_string(),
            },
        }
    })?;
    let label_name = parsed.map(|parsed| labelling::LabelName {
        parts: parsed
            .parts()
            .iter()
            .map(|part| labelling::LabelPart {
                text: part.text.clone(),
                marked: part.marked,
            })
            .collect(),
    });
    let allergens = labelling::ArticleAllergens::Typed(labelling::TypedAllergens {
        contained: (typed.allergens.iter())
            .filter_map(|key| labelling::Allergen::of_key(key))
            .collect(),
        cereals: (typed.cereals.iter())
            .filter_map(|key| labelling::Cereal::of_key(key))
            .collect(),
        nuts: (typed.nut_kinds.iter())
            .filter_map(|key| labelling::Nut::of_key(key))
            .collect(),
        traces: Default::default(),
    });
    let named = labelling::NameOnTheLabel::of(&typed.name, label_name.as_ref(), &allergens);
    Ok(LabelNameShown {
        runs: named
            .runs
            .into_iter()
            .map(|run| LabelRun {
                text: run.text,
                bold: run.bold,
            })
            .collect(),
        note: named.allergens_added.then(|| ALLERGENS_ADDED.to_string()),
    })
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use crate::contract::{ErrorDto, LabelNameShown, LabelNameTyped};

    /// The name on the label as the label writes it, from what the sheet "Modifier" holds.
    #[tauri::command]
    #[specta::specta]
    pub async fn preview_label_name(typed: LabelNameTyped) -> Result<LabelNameShown, ErrorDto> {
        super::preview_label_name_inner(typed)
    }
}
