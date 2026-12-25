//! A recipe's allergens, values and label as the screens show them, written by the core
//! (CPT-26.19): the column of its technical sheet, the details of its allergens and of its values,
//! and its tab Étiquette with the product label as it prints. Each reads the labelling once
//! (`ReadOnce`): its allergens, its values and its list are drawn from the same reads.

use std::collections::HashSet;
use std::fmt::Display;

use comptoir_kernel::{CalendarDay, StationTime, said_day, shown_quantity};
use comptoir_labelling::{
    Allergen, ArticleFacts, ArticleFactsToLabel, ArticleId, ComponentContent, Composition,
    CompositionsToLabel, Counted, CountedForNothing, DrawnValues, IngredientsList, LabellingPorts,
    NutritionValues, PerHundredGrams, RecipeAllergens, RecipeId, RecipeValues,
    read_ingredients_list, read_recipe_allergens, read_recipe_values,
};
use comptoir_profitability::VenueReading;
use comptoir_recipes::unknown_recipe_message;
use uuid::Uuid;

use super::recipe_draft::with_its_first_letter;
use super::venue::venue_name_of;
use crate::contract::{
    AllergenBrought, AllergenTag, ComponentAllergensShown, ComponentValuesShown, ErrorDto,
    ExactRecipeLabel, ExactRecipeValues, FactsTone, LabelRun, LabelValues, ProductLabel,
    Ratio as ExactRatio, RecipeAllergensShown, RecipeLabelShown, RecipeValuesShown, SheetAllergens,
    SheetValues, ToType, ToTypeIn, ValuesRow, ValuesTable, WithExact, sentence_of,
};
use crate::labelling::ReadOnce;

/// How many allergens Annex II lists, which a recipe's count is of.
const OF_THE_FOURTEEN: &str = "sur 14";

/// What a recipe whose values are not drawn says, a recipe marked without them.
const NO_VALUES: &str = "aucune";

/// What a recipe marked without nutrition values means (AL, choice 16).
const WITHOUT_VALUES: &str = "Sans valeurs nutritionnelles, comme marqué dans son rendement : ses \
                              allergènes seuls sont donnés.";

/// The size of the product label (AL, choice 25).
const PRODUCT_LABEL_SIZE: &str = "70 × 42,3 mm";

/// The column of the technical sheet: its allergens and its values.
pub(super) struct SheetColumn {
    pub allergens: SheetAllergens,
    pub values: SheetValues,
}

/// What a label is drawn from, read once: the composition, the facts of the articles it reaches,
/// and its allergens, values and list.
pub(super) struct Drawn {
    pub(super) composition: Composition,
    facts: Vec<ArticleFacts>,
    pub(super) allergens: RecipeAllergens,
    values: RecipeValues,
}

impl Drawn {
    /// Its values, none for a recipe marked without them.
    pub(super) fn values(&self) -> Option<&DrawnValues> {
        self.values.drawn()
    }
}

/// The refusal of a recipe the station does not have.
pub(super) fn unknown_recipe(id: Uuid) -> ErrorDto {
    ErrorDto::UnknownRecipe {
        message: sentence_of(&unknown_recipe_message(id.into())),
    }
}

/// The composition, the facts, the allergens and the values of the recipe, read once; none when
/// the station has no recipe of the identifier.
pub(super) async fn drawn<C, A, E>(
    ports: &ReadOnce<'_, C, A>,
    id: Uuid,
) -> Result<Option<Drawn>, ErrorDto>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let recipe = RecipeId::from(id);
    let both = || LabellingPorts {
        compositions: ports,
        articles: ports,
    };
    let Some(allergens) =
        (read_recipe_allergens(both(), recipe).await).map_err(ErrorDto::database)?
    else {
        return Ok(None);
    };
    let Some(values) = (read_recipe_values(both(), recipe).await).map_err(ErrorDto::database)?
    else {
        return Ok(None);
    };
    // Read already: kept by `ReadOnce`.
    let Some(composition) = (ports.composition_of(recipe).await).map_err(ErrorDto::database)?
    else {
        return Ok(None);
    };
    let facts = ports
        .facts_of_articles(&reached(&composition))
        .await
        .map_err(ErrorDto::database)?;
    Ok(Some(Drawn {
        composition,
        facts,
        allergens,
        values,
    }))
}

/// The articles a composition reaches, in the order the use cases ask their facts.
fn reached(composition: &Composition) -> Vec<ArticleId> {
    (composition.articles_reached().into_iter())
        .map(|(article, _)| article)
        .collect()
}

/// The column of the technical sheet of the recipe; none when the station has no recipe of the
/// identifier.
pub(super) async fn sheet_column<C, A, E>(
    ports: LabellingPorts<'_, C, A>,
    id: Uuid,
) -> Result<Option<SheetColumn>, ErrorDto>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let once = ReadOnce::over(ports.compositions, ports.articles);
    let Some(drawn) = drawn(&once, id).await? else {
        return Ok(None);
    };
    let articles = articles_to_type(&drawn);
    let allergens = &drawn.allergens;
    let complete_with_none =
        allergens.is_complete() && allergens.contained.is_empty() && allergens.traces.is_empty();
    let sheet_allergens = SheetAllergens {
        count_shown: count_of_the_fourteen(allergens.contained.len()),
        contained: contained_tags(allergens),
        traces: (allergens.traces.iter())
            .map(|trace| tag(trace.allergen, trace.allergen.name().to_string()))
            .collect(),
        none_shown: complete_with_none.then(|| "Ne contient aucun des 14, ni trace.".to_string()),
        to_type: (articles.iter())
            .filter(|article| article.allergens)
            .map(ArticleToType::line)
            .collect(),
    };
    let values_to_type: Vec<ToType> = (articles.iter())
        .filter(|article| !article.allergens)
        .map(ArticleToType::line)
        .collect();
    let values = match drawn.values.drawn() {
        None => SheetValues::None {
            shown: NO_VALUES.to_string(),
        },
        Some(values) => sheet_values(values, &drawn.composition, values_to_type),
    };
    Ok(Some(SheetColumn {
        allergens: sheet_allergens,
        values,
    }))
}

/// The values of the column: those of a piece, or of 100 g for a yield in weight, as four lines.
fn sheet_values(
    values: &DrawnValues,
    composition: &Composition,
    mut to_type: Vec<ToType>,
) -> SheetValues {
    let (given_for, shown) = match (&values.per_piece, &values.per_hundred_grams) {
        (Some(piece), PerHundredGrams::Given(_)) => {
            let weight = composition.weight_after_baking.as_ref();
            let given_for = weight.map_or_else(
                || "une pièce".to_string(),
                |weight| format!("une pièce de {}", shown_quantity(weight)),
            );
            (given_for, piece)
        }
        (Some(piece), PerHundredGrams::WaitsForTheWeightAfterBaking) => {
            to_type.push(ToType {
                label: "Pour 100 g".to_string(),
                detail: "poids d'une pièce après cuisson à saisir".to_string(),
                opens: ToTypeIn::Yield,
            });
            ("une pièce".to_string(), piece)
        }
        (Some(piece), PerHundredGrams::NotAMass) => ("une pièce".to_string(), piece),
        (None, PerHundredGrams::Given(hundred)) => ("pour 100 g".to_string(), hundred.as_ref()),
        (None, _) => {
            return SheetValues::None {
                shown: NO_VALUES.to_string(),
            };
        }
    };
    let written = shown.written();
    let line = |label: &str, value: String| ValuesRow {
        label: label.to_string(),
        values: vec![value],
        muted: false,
    };
    SheetValues::Drawn {
        given_for,
        lines: vec![
            line("Énergie", written.energy_kcal),
            line("Matières grasses", written.fat),
            line("Sucres", written.sugars),
            line("Sel", written.salt),
        ],
        to_type,
    }
}

/// The detail of the recipe's allergens (`AL-detail-allergenes`).
pub async fn read_recipe_allergens_inner<C, A, E>(
    ports: LabellingPorts<'_, C, A>,
    id: Uuid,
) -> Result<RecipeAllergensShown, ErrorDto>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let once = ReadOnce::over(ports.compositions, ports.articles);
    let drawn = drawn(&once, id).await?.ok_or_else(|| unknown_recipe(id))?;
    let allergens = &drawn.allergens;
    let text = match allergens.up_to_date() {
        Some(day) => format!("Tirés des composants, {day}."),
        None => "Tirés des composants.".to_string(),
    };
    let to_complete = (allergens.components.iter())
        .filter(|component| !component.is_complete())
        .count();
    let components_shown = if to_complete == 0 {
        "Par composant, tous saisis".to_string()
    } else {
        format!("Par composant, {to_complete} à compléter")
    };
    let components = (allergens.components.iter())
        .map(|component| {
            let mut kind = if component.is_a_base {
                "Base".to_string()
            } else {
                "Ingrédient".to_string()
            };
            if component.on_demand {
                kind.push_str(", sur demande");
            }
            let to_type = if component.is_complete() {
                None
            } else if component.is_a_base {
                kind.push_str(", à compléter");
                base_of(&drawn.composition, component.component).map(|recipe_id| ToTypeIn::Base {
                    recipe_id: recipe_id.to_string(),
                })
            } else {
                kind.push_str(", allergènes pas saisis");
                (component.to_complete.first()).map(|article| ToTypeIn::Article {
                    article_id: article.article.to_string(),
                })
            };
            let none = component.is_complete()
                && component.contained.is_empty()
                && component.traces.is_empty();
            ComponentAllergensShown {
                id: component.component.to_string(),
                name: with_its_note(&component.name, component.note.as_deref()),
                kind_shown: kind,
                contained: (component.contained.iter())
                    .map(|named| tag(named.allergen, named.named()))
                    .collect(),
                traces: (component.traces.iter())
                    .map(|&trace| tag(trace, format!("traces de {}", lowered(trace.name()))))
                    .collect(),
                none_shown: none.then(|| "aucun".to_string()),
                to_type,
            }
        })
        .collect();
    Ok(RecipeAllergensShown {
        text,
        contained_shown: format!("Contient, {}", allergens.contained.len()),
        contained: brought_allergens(allergens),
        traces_shown: (!allergens.traces.is_empty())
            .then(|| format!("Peut contenir, {}", allergens.traces.len())),
        traces: brought_traces(allergens),
        not_contained_shown: format!("Ne contient pas, {}", allergens.not_contained.len()),
        reservation: allergens.reservation(),
        not_contained: not_contained_tags(allergens),
        components_shown,
        components,
    })
}

/// The detail of the recipe's values (`AL-detail-valeurs`).
pub async fn read_recipe_values_inner<C, A, E>(
    ports: LabellingPorts<'_, C, A>,
    id: Uuid,
) -> Result<RecipeValuesShown, ErrorDto>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let once = ReadOnce::over(ports.compositions, ports.articles);
    let drawn = drawn(&once, id).await?.ok_or_else(|| unknown_recipe(id))?;
    let Some(values) = drawn.values.drawn() else {
        return Ok(RecipeValuesShown::None {
            shown: NO_VALUES.to_string(),
            text: WITHOUT_VALUES.to_string(),
        });
    };
    let components = (values.components.iter())
        .map(|component| {
            let held = (drawn.composition.components.iter())
                .find(|held| held.id == component.id)
                .unwrap_or_else(|| panic!("the values name a component {} not held", component.id));
            let quantity = shown_quantity(&held.quantity);
            let weight = component.weight.as_ref().map(shown_quantity);
            let (quantity_shown, tone, why, to_type) = match &component.counted {
                Counted::Values(_) => (weight.unwrap_or(quantity), FactsTone::Plain, None, None),
                Counted::ForNothing(CountedForNothing::NotTyped) => {
                    let to_type = match &held.content {
                        ComponentContent::Article(article) => Some(ToTypeIn::Article {
                            article_id: article.to_string(),
                        }),
                        ComponentContent::Recipe(base) => Some(ToTypeIn::Base {
                            recipe_id: base.recipe.to_string(),
                        }),
                    };
                    (
                        quantity,
                        FactsTone::Warn,
                        Some(CountedForNothing::NotTyped),
                        to_type,
                    )
                }
                Counted::ForNothing(why @ CountedForNothing::NoWeight) => {
                    (quantity, FactsTone::Warn, Some(*why), None)
                }
                Counted::ForNothing(why @ CountedForNothing::WithoutNutritionValues) => (
                    weight.unwrap_or(quantity),
                    FactsTone::Muted,
                    Some(*why),
                    None,
                ),
            };
            ComponentValuesShown {
                id: component.id.to_string(),
                name: with_its_note(&component.name, component.note.as_deref()),
                quantity_shown,
                tone,
                energy_shown: component.energy_written(),
                why_shown: why.map(|why| why.said().to_string()),
                to_type,
            }
        })
        .collect();
    Ok(RecipeValuesShown::Drawn {
        text: "Tirées des composants, cuisson comprise.".to_string(),
        table: values_table(values),
        components_shown: "Par composant, une fournée".to_string(),
        components,
    })
}

/// The tab Étiquette of the recipe (`AL-etiquette`), its product label made today at the venue.
pub async fn read_recipe_label_inner<C, A, V, E>(
    ports: LabellingPorts<'_, C, A>,
    venue: &V,
    station_time: &dyn StationTime,
    id: Uuid,
) -> Result<RecipeLabelShown, ErrorDto>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
    V: VenueReading<Error = E>,
    E: Display,
{
    Ok(
        read_recipe_label_with_exact_inner(ports, venue, station_time, id)
            .await?
            .shown,
    )
}

/// The tab Étiquette of the recipe as `read_recipe_label_inner` reads it, with the exact values of
/// its values per 100 g and per piece beside it (CPT-26.14).
pub async fn read_recipe_label_with_exact_inner<C, A, V, E>(
    ports: LabellingPorts<'_, C, A>,
    venue: &V,
    station_time: &dyn StationTime,
    id: Uuid,
) -> Result<WithExact<RecipeLabelShown, ExactRecipeLabel>, ErrorDto>
where
    C: CompositionsToLabel<Error = E>,
    A: ArticleFactsToLabel<Error = E>,
    V: VenueReading<Error = E>,
    E: Display,
{
    let once = ReadOnce::over(ports.compositions, ports.articles);
    let drawn = drawn(&once, id).await?.ok_or_else(|| unknown_recipe(id))?;
    let list = read_ingredients_list(
        LabellingPorts {
            compositions: &once,
            articles: &once,
        },
        id.into(),
    )
    .await
    .map_err(ErrorDto::database)?
    .ok_or_else(|| unknown_recipe(id))?;
    let allergens = &drawn.allergens;
    let values = drawn.values.drawn();
    let mut to_type: Vec<ToType> = (articles_to_type(&drawn).iter())
        .map(ArticleToType::line)
        .collect();
    to_type.extend(list.to_complete.iter().map(|article| ToType {
        label: article.name.clone(),
        detail: "allergènes à marquer dans son nom sur l'étiquette".to_string(),
        opens: ToTypeIn::Article {
            article_id: article.article.to_string(),
        },
    }));
    if values.is_some_and(DrawnValues::waits_for_the_weight_after_baking) {
        to_type.push(ToType {
            label: "Poids après cuisson à saisir".to_string(),
            detail: "les valeurs pour 100 g l'attendent, l'étiquette les imprime sans".to_string(),
            opens: ToTypeIn::Yield,
        });
    }
    let label_values = match values {
        None => LabelValues::None {
            shown: NO_VALUES.to_string(),
            text: WITHOUT_VALUES.to_string(),
        },
        Some(values) => LabelValues::Drawn {
            shown: match (&values.per_piece, &values.per_hundred_grams) {
                (None, _) => "pour 100 g de ce qu'elle donne, tirées des composants, cuisson \
                              comprise"
                    .to_string(),
                (Some(_), PerHundredGrams::WaitsForTheWeightAfterBaking) => {
                    "tirées des composants, cuisson comprise ; pour 100 g, le poids après \
                     cuisson manque"
                        .to_string()
                }
                (Some(_), _) => "tirées des composants, cuisson comprise".to_string(),
            },
            table: values_table(values),
        },
    };
    let not_contained_shown = match allergens.reservation() {
        Some(reservation) => format!("{}, {reservation}", allergens.not_contained.len()),
        None => allergens.not_contained.len().to_string(),
    };
    let label = product_label(
        &drawn.composition,
        allergens,
        values,
        &list,
        venue_name_of(venue).await?,
        &station_time.today(),
    );
    let exact = ExactRecipeLabel {
        per_hundred_grams: values.and_then(|values| match &values.per_hundred_grams {
            PerHundredGrams::Given(hundred) => Some(exact_values(hundred)),
            PerHundredGrams::WaitsForTheWeightAfterBaking | PerHundredGrams::NotAMass => None,
        }),
        per_piece: values.and_then(|values| values.per_piece.as_ref().map(exact_values)),
    };
    let shown = RecipeLabelShown {
        allergens_shown: format!(
            "{}, tirés des composants",
            count_of_the_fourteen(allergens.contained.len())
        ),
        allergens: brought_allergens(allergens),
        traces_shown: (!allergens.traces.is_empty())
            .then(|| format!("{}, les traces de ses composants", allergens.traces.len())),
        traces: brought_traces(allergens),
        values: label_values,
        label,
        to_type,
        not_contained_shown,
        not_contained: not_contained_tags(allergens),
    };
    Ok(WithExact { shown, exact })
}

/// Values as the core draws them, each an exact ratio, the energy in kJ and in kcal by Annex XIV.
fn exact_values(values: &NutritionValues) -> ExactRecipeValues {
    ExactRecipeValues {
        energy_kj: ExactRatio::of(&values.energy_kj()),
        energy_kcal: ExactRatio::of(&values.energy_kcal()),
        fat: ExactRatio::of(&values.fat),
        saturates: ExactRatio::of(&values.saturates),
        carbohydrate: ExactRatio::of(&values.carbohydrate),
        sugars: ExactRatio::of(&values.sugars),
        protein: ExactRatio::of(&values.protein),
        salt: ExactRatio::of(&values.salt),
    }
}

/// The product label as it prints: its name, its list, its traces, its values declared with the
/// words of Annex XV and its foot, made on the day given, today on the tab (AL, choices 18 and
/// 29).
pub(super) fn product_label(
    composition: &Composition,
    allergens: &RecipeAllergens,
    values: Option<&DrawnValues>,
    list: &IngredientsList,
    venue_name: Option<String>,
    made: &CalendarDay,
) -> ProductLabel {
    let mut runs: Vec<LabelRun> = Vec::new();
    if !list.runs.is_empty() {
        runs.push(LabelRun {
            text: "Ingrédients : ".to_string(),
            bold: true,
        });
        runs.extend(list.runs.iter().map(|run| LabelRun {
            text: run.text.clone(),
            bold: run.bold,
        }));
        runs.push(LabelRun {
            text: ".".to_string(),
            bold: false,
        });
    }
    let traces: Vec<String> = (allergens.traces.iter())
        .map(|trace| lowered(trace.allergen.name()))
        .collect();
    let declaration = values.and_then(|values| match &values.per_hundred_grams {
        PerHundredGrams::Given(hundred) => {
            Some(format!("Pour 100 g : {}.", hundred.written().declared()))
        }
        PerHundredGrams::WaitsForTheWeightAfterBaking | PerHundredGrams::NotAMass => None,
    });
    let made = said_day(made);
    ProductLabel {
        size_shown: PRODUCT_LABEL_SIZE.to_string(),
        name: composition.name.clone(),
        list: runs,
        traces: (!traces.is_empty()).then(|| format!("Peut contenir : {}.", traces.join(", "))),
        declaration,
        foot: match venue_name {
            Some(venue) => format!("{venue}, fait le {made}"),
            None => format!("Fait le {made}"),
        },
    }
}

/// The table of the values: a column for 100 g when given, one for a piece for a yield in
/// pieces, and the seven rows, the energy in kcal and "dont saturées" (AL, choices 18 and 19).
fn values_table(values: &DrawnValues) -> ValuesTable {
    let mut columns: Vec<String> = Vec::new();
    let mut given: Vec<&NutritionValues> = Vec::new();
    if let PerHundredGrams::Given(hundred) = &values.per_hundred_grams {
        columns.push("Pour 100 g".to_string());
        given.push(hundred.as_ref());
    }
    if let Some(piece) = &values.per_piece {
        columns.push("Une pièce".to_string());
        given.push(piece);
    }
    let written: Vec<_> = given.iter().map(|values| values.written()).collect();
    let row =
        |label: &str, muted: bool, value: fn(&comptoir_labelling::WrittenValues) -> &String| {
            ValuesRow {
                label: label.to_string(),
                values: written.iter().map(|one| value(one).clone()).collect(),
                muted,
            }
        };
    ValuesTable {
        columns,
        rows: vec![
            row("Énergie", false, |one| &one.energy_kcal),
            row("Matières grasses", false, |one| &one.fat),
            row("dont saturées", true, |one| &one.saturates),
            row("Glucides", false, |one| &one.carbohydrate),
            row("dont sucres", true, |one| &one.sugars),
            row("Protéines", false, |one| &one.protein),
            row("Sel", false, |one| &one.salt),
        ],
    }
}

/// An article to type, by the name the component that first holds it gives it, and what it
/// misses.
pub(super) struct ArticleToType {
    article: ArticleId,
    name: String,
    allergens: bool,
    values: bool,
}

impl ArticleToType {
    /// The line "Incomplet" and the column write: `Citron vert`, `allergènes et valeurs pas
    /// saisis`.
    pub(super) fn line(&self) -> ToType {
        let detail = match (self.allergens, self.values) {
            (true, true) => "allergènes et valeurs pas saisis",
            (true, false) => "allergènes pas saisis",
            (false, _) => "valeurs pas saisies",
        };
        ToType {
            label: self.name.clone(),
            detail: detail.to_string(),
            opens: ToTypeIn::Article {
                article_id: self.article.to_string(),
            },
        }
    }
}

/// The articles the recipe reaches whose allergens or values are not typed, in the order they are
/// reached: the allergens of every one, the values of those that count in them, a component on
/// demand and a base marked without values left out (AL, choices 9 and 16).
pub(super) fn articles_to_type(drawn: &Drawn) -> Vec<ArticleToType> {
    let mut counted: HashSet<ArticleId> = HashSet::new();
    if drawn.values.drawn().is_some() {
        counted_in_values(&drawn.composition, &mut counted);
    }
    (drawn.composition.articles_reached().into_iter())
        .filter_map(|(article, name)| {
            let allergens =
                (drawn.allergens.to_complete.iter()).any(|named| named.article == article);
            let typed = (drawn.facts.iter())
                .find(|facts| facts.article == article)
                .is_some_and(|facts| facts.values.is_some());
            let values = counted.contains(&article) && !typed;
            (allergens || values).then(|| ArticleToType {
                article,
                name: name.to_string(),
                allergens,
                values,
            })
        })
        .collect()
}

/// The articles whose values count in the composition's, at any depth.
fn counted_in_values(composition: &Composition, counted: &mut HashSet<ArticleId>) {
    for component in &composition.components {
        if component.on_demand {
            continue;
        }
        match &component.content {
            ComponentContent::Article(article) => {
                counted.insert(*article);
            }
            ComponentContent::Recipe(base) if !base.without_nutrition_values => {
                counted_in_values(base, counted);
            }
            ComponentContent::Recipe(_) => {}
        }
    }
}

/// The recipe a component of the composition nests, at any depth; none for an article.
fn base_of(
    composition: &Composition,
    component: comptoir_labelling::ComponentId,
) -> Option<RecipeId> {
    composition
        .components
        .iter()
        .find_map(|held| match &held.content {
            ComponentContent::Recipe(base) if held.id == component => Some(base.recipe),
            ComponentContent::Recipe(base) => base_of(base, component),
            ComponentContent::Article(_) => None,
        })
}

/// The count of the allergens of a recipe among the fourteen: `3 sur 14`, `aucun sur 14`.
fn count_of_the_fourteen(count: usize) -> String {
    if count == 0 {
        format!("aucun {OF_THE_FOURTEEN}")
    } else {
        format!("{count} {OF_THE_FOURTEEN}")
    }
}

/// An allergen as a tag shows it: its key, the key of its icon, and its words.
fn tag(allergen: Allergen, shown: String) -> AllergenTag {
    // Both contexts list the fourteen of Annex II under the same keys.
    let icon = comptoir_purchasing::Allergen::of_key(allergen.key())
        .unwrap_or_else(|| panic!("Purchasing knows no allergen {}", allergen.key()))
        .icon();
    AllergenTag {
        key: allergen.key().to_string(),
        icon: icon.as_str().to_string(),
        shown,
    }
}

/// The tags of the allergens a recipe contains, each with its cereals or nuts: `Gluten (blé)`.
fn contained_tags(allergens: &RecipeAllergens) -> Vec<AllergenTag> {
    (allergens.contained.iter())
        .map(|contained| tag(contained.allergen.allergen, contained.allergen.named()))
        .collect()
}

/// The allergens a recipe contains, each with its cereals or nuts and what brings it.
fn brought_allergens(allergens: &RecipeAllergens) -> Vec<AllergenBrought> {
    (allergens.contained.iter())
        .map(|contained| AllergenBrought {
            tag: tag(contained.allergen.allergen, contained.allergen.named()),
            brought_by: contained.brought_by.written.clone(),
        })
        .collect()
}

/// The traces of a recipe, each by its name alone, and what brings it.
fn brought_traces(allergens: &RecipeAllergens) -> Vec<AllergenBrought> {
    (allergens.traces.iter())
        .map(|trace| AllergenBrought {
            tag: tag(trace.allergen, trace.allergen.name().to_string()),
            brought_by: trace.brought_by.written.clone(),
        })
        .collect()
}

/// The outlined tags of what a recipe does not contain, each by its name.
fn not_contained_tags(allergens: &RecipeAllergens) -> Vec<AllergenTag> {
    (allergens.not_contained.iter())
        .map(|&allergen| tag(allergen, allergen.name().to_string()))
        .collect()
}

/// A word in the middle of a phrase: its first letter lowered, `lait`, `fruits à coque`.
pub(super) fn lowered(text: &str) -> String {
    with_its_first_letter(text, char::to_lowercase)
}

/// A name followed by the note of its component, when it has one.
fn with_its_note(name: &str, note: Option<&str>) -> String {
    match note {
        Some(note) => format!("{name}, {note}"),
        None => name.to_string(),
    }
}

/// The commands of the window on the database of the station: the labelling read through the
/// unit of Purchasing, the journal of the database, at the station Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_labelling::LabellingPorts;
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ErrorDto, RecipeAllergensShown, RecipeLabelShown, RecipeValuesShown};
    use crate::labelling::LabellingOnSqlite;
    use crate::purchasing::Purchasing;

    /// The detail of a recipe's allergens, every word written.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_recipe_allergens(
        purchasing: State<'_, Purchasing>,
        database: State<'_, Database>,
        id: Uuid,
    ) -> Result<RecipeAllergensShown, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        super::read_recipe_allergens_inner(ports, id).await
    }

    /// The detail of a recipe's values, every word written.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_recipe_values(
        purchasing: State<'_, Purchasing>,
        database: State<'_, Database>,
        id: Uuid,
    ) -> Result<RecipeValuesShown, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        super::read_recipe_values_inner(ports, id).await
    }

    /// The tab Étiquette of a recipe, its product label made today at the venue, every word
    /// written.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_recipe_label(
        purchasing: State<'_, Purchasing>,
        database: State<'_, Database>,
        id: Uuid,
    ) -> Result<RecipeLabelShown, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        let ports = LabellingPorts {
            compositions: &compositions,
            articles: &articles,
        };
        super::read_recipe_label_inner(ports, purchasing.unit, purchasing.station_time, id).await
    }
}
