//! The technical sheet of a recipe (CPT-07.7): the recipe as the window reads it and prints it,
//! its bases to prepare apart from what to weigh, its steps and the facts of its head written, and
//! the day at the station, without a cost. The window alone reads it; the local MCP server reads a
//! recipe through `read_recipe_inner`.

use std::collections::HashMap;
use std::fmt::Display;

use comptoir_kernel::{
    StationTime, shown_count, shown_day, shown_quantity, shown_quantity_value, shown_unit,
};
use comptoir_labelling::{ArticleFactsToLabel, CompositionsToLabel, LabellingPorts};
use comptoir_profitability::VenueReading;
use comptoir_purchasing::{OfferDetail, OfferDetails, OfferReading};
use comptoir_recipes::{
    ComponentRead, ComponentWithIngredient, ComponentWithNestedRecipe, RecipeAndWhatItHoldsReading,
    RecipeWithComponents, VariantId, read_recipe,
};
use uuid::Uuid;

use super::recipe_label::{SheetColumn, sheet_column, unknown_recipe};
use super::recipes::{article_type_of, batch_with_its_weight_shown, unknown_read};
use super::steps::{step_totals_said, step_totals_shown, steps_on_its_page};
use super::venue::venue_name_of;
use crate::contract::{
    BaseOnASheet, ErrorDto, FactKind, FactOfASheet, IngredientOnASheet, ShownRecipeSheet,
};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// Whether the window can print on the system it runs on.
///
/// On macOS, `window.print()` reaches Tauri's command `print` of the webview, which wry runs as a
/// print operation of WKWebView, `printOperation(with:)`, only from macOS 11; before, it does
/// nothing and says nothing. Elsewhere, and in the browser of the journeys, the page prints itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Printing {
    Available,
    Unavailable,
}

impl Printing {
    /// Printing on the macOS of this version: from 11, or 10.16, which a macOS 11 or later says
    /// to an application built against an older SDK.
    #[must_use]
    pub fn on_macos(major: isize, minor: isize) -> Self {
        if (major, minor) >= (10, 16) {
            Self::Available
        } else {
            Self::Unavailable
        }
    }
}

/// The technical sheet of the recipe that has the identifier, on the day it is at the station,
/// saying whether it can be printed there. An ingredient pinned on an offer says the supplier of
/// that offer and its brand, range and label, read from Purchasing for the articles of those
/// ingredients alone; its note stays on the page of the article. The foot of the printed page
/// gives the day and the name of the venue, none while it has none.
pub async fn read_shown_recipe_sheet_inner<U, I, R, S, A, C, P, V, LC, LA, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    offers: &P,
    venue: &V,
    station_time: &dyn StationTime,
    printing: Printing,
    id: Uuid,
) -> Result<ShownRecipeSheet, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    P: OfferReading<Error = E>,
    V: VenueReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let (sheet, _) =
        sheet_with_its_recipe(ports, labelling, offers, venue, station_time, printing, id).await?;
    Ok(sheet)
}

/// The technical sheet of the recipe, as `read_shown_recipe_sheet_inner` writes it, with the recipe
/// it was written from: the printed sheet (CPT-26.13) lays out the one with what the other holds.
pub(super) async fn sheet_with_its_recipe<U, I, R, S, A, C, P, V, LC, LA, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    offers: &P,
    venue: &V,
    station_time: &dyn StationTime,
    printing: Printing,
    id: Uuid,
) -> Result<(ShownRecipeSheet, RecipeWithComponents), ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    P: OfferReading<Error = E>,
    V: VenueReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let read = read_recipe(&ports.recipe_reading, id.into())
        .await
        .map_err(ErrorDto::database)?;
    let recipe = read.map_err(unknown_read)?;
    let today = station_time.today();
    let mut suppliers: HashMap<Uuid, PinnedOffer> = HashMap::new();
    for read in &recipe.components {
        let ComponentRead::WithIngredient(ComponentWithIngredient {
            component,
            ingredient,
        }) = read
        else {
            continue;
        };
        let Some(offer_id) = component.offer_id().map(Uuid::from) else {
            continue;
        };
        if suppliers.contains_key(&offer_id) {
            continue;
        }
        let of_the_article = offers
            .offers_of_article(Uuid::from(ingredient.id).into(), &today)
            .await
            .map_err(ErrorDto::database)?;
        for one in of_the_article {
            suppliers.insert(
                one.offer.id().into(),
                PinnedOffer {
                    supplier: one.supplier_name.value().to_string(),
                    tags: tags_of(one.offer.details()),
                    variant_id: one.offer.variant_id().map(|id| Uuid::from(id).into()),
                },
            );
        }
    }
    // Read after the recipe: a recipe deleted in between is one the station no longer has.
    let column = sheet_column(labelling, id)
        .await?
        .ok_or_else(|| unknown_recipe(id))?;
    let foot = Foot {
        day_shown: shown_day(&today),
        venue_name: venue_name_of(venue).await?,
    };
    let sheet = sheet_of(&recipe, &suppliers, column, foot, printing);
    Ok((sheet, recipe))
}

/// What the foot of the printed page gives: the day written and the name of the venue.
struct Foot {
    day_shown: String,
    venue_name: Option<String>,
}

/// The offer an ingredient is pinned on, as the sheet says it: its supplier and its tags, and the
/// variant of its article it belongs to, which names the ingredient.
struct PinnedOffer {
    supplier: String,
    tags: Vec<String>,
    variant_id: Option<VariantId>,
}

/// The brand, the range and the label of an offer, in this order, those it has.
fn tags_of(details: &OfferDetails) -> Vec<String> {
    [OfferDetail::Brand, OfferDetail::Range, OfferDetail::Label]
        .into_iter()
        .filter_map(|detail| details.of(detail).map(str::to_string))
        .collect()
}

/// The sheet of a recipe read, with its foot.
fn sheet_of(
    recipe: &RecipeWithComponents,
    suppliers: &HashMap<Uuid, PinnedOffer>,
    column: SheetColumn,
    foot: Foot,
    printing: Printing,
) -> ShownRecipeSheet {
    let bases: Vec<BaseOnASheet> = recipe.components.iter().filter_map(base_of).collect();
    let ingredients: Vec<IngredientOnASheet> = recipe
        .components
        .iter()
        .filter_map(|read| ingredient_of(read, suppliers))
        .collect();
    ShownRecipeSheet {
        id: recipe.id.to_string(),
        name: recipe.name.value().to_string(),
        category_id: recipe.category_id.map(|id| id.to_string()),
        icon: recipe.icon.name().to_string(),
        batch_shown: batch_with_its_weight_shown(
            &recipe.r#yield,
            recipe.piece_weight_after_baking.as_ref(),
        ),
        facts: std::iter::once(batch_fact(recipe))
            .chain(step_totals_said(&recipe.steps, &recipe.appliances))
            .collect(),
        bases_shown: shown_count(count_of(bases.len()), "recette", "recettes"),
        bases,
        ingredients_shown: shown_count(count_of(ingredients.len()), "ingrédient", "ingrédients"),
        ingredients,
        steps: steps_on_its_page(&recipe.steps, &recipe.appliances),
        step_totals: step_totals_shown(&recipe.steps, &recipe.appliances),
        allergens: column.allergens,
        values: column.values,
        day_shown: foot.day_shown,
        venue_name: foot.venue_name,
        print_available: printing == Printing::Available,
    }
}

fn count_of(length: usize) -> u64 {
    u64::try_from(length).expect("a count fits a u64")
}

/// The batch as the head of the printed sheet says it: its number apart, then the noun of a piece
/// (`12` and `pièces`), or the word of its unit (`1,2` and `kg`).
fn batch_fact(recipe: &RecipeWithComponents) -> FactOfASheet {
    let quantity = recipe.r#yield.quantity();
    FactOfASheet {
        kind: FactKind::Batch,
        value: shown_quantity_value(quantity.value()),
        said: recipe
            .r#yield
            .noun()
            .map_or_else(|| shown_unit(quantity).to_string(), str::to_string),
    }
}

/// A name followed by the note of its component, when it has one.
fn with_its_note(name: &str, note: Option<&str>) -> String {
    match note {
        Some(note) => format!("{name}, {note}"),
        None => name.to_string(),
    }
}

/// A component that nests a recipe, as the sheet lists it; none for an ingredient.
fn base_of(read: &ComponentRead) -> Option<BaseOnASheet> {
    let ComponentRead::WithNestedRecipe(ComponentWithNestedRecipe {
        component,
        nested_recipe,
    }) = read
    else {
        return None;
    };
    Some(BaseOnASheet {
        id: component.id().to_string(),
        recipe_id: nested_recipe.id.to_string(),
        category_id: nested_recipe.category_id.map(|id| id.to_string()),
        icon: nested_recipe.icon.name().to_string(),
        name_shown: with_its_note(nested_recipe.name.value(), component.note()),
        quantity_shown: shown_quantity(component.quantity()),
    })
}

/// A component that is an ingredient, as the sheet lists it, with the supplier and the tags of the
/// offer it is pinned on among those given; none for a nested recipe.
fn ingredient_of(
    read: &ComponentRead,
    suppliers: &HashMap<Uuid, PinnedOffer>,
) -> Option<IngredientOnASheet> {
    let ComponentRead::WithIngredient(ComponentWithIngredient {
        component,
        ingredient,
    }) = read
    else {
        return None;
    };
    let pinned = component
        .offer_id()
        .and_then(|offer_id| suppliers.get(&Uuid::from(offer_id)));
    // The variant the line asks for, or the one of the offer it is pinned on, follows the name of
    // the article: `Chocolat noir 70 %`.
    let variant = component
        .variant_id()
        .or_else(|| pinned.and_then(|offer| offer.variant_id))
        .and_then(|id| ingredient.variant_name(id));
    let name = match variant {
        Some(variant) => format!("{} {variant}", ingredient.name),
        None => ingredient.name.clone(),
    };
    Some(IngredientOnASheet {
        id: component.id().to_string(),
        article_type: article_type_of(ingredient.r#type),
        icon: ingredient.icon.as_str().to_string(),
        name_shown: with_its_note(&name, component.note()),
        quantity_shown: shown_quantity(component.quantity()),
        offer_shown: pinned.map(|offer| offer.supplier.clone()),
        offer_tags: pinned.map(|offer| offer.tags.clone()).unwrap_or_default(),
    })
}

/// The Tauri command of the sheet, its operation on the Recipes of the application and the time
/// at the station Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_labelling::LabellingPorts;
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ErrorDto, ShownRecipeSheet};
    use crate::labelling::LabellingOnSqlite;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes as RecipesOfTheStation;

    /// The technical sheet of a recipe, every value written, on the day at the station.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_recipe_sheet(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, RecipesOfTheStation>,
        database: State<'_, Database>,
        id: Uuid,
    ) -> Result<ShownRecipeSheet, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        super::read_shown_recipe_sheet_inner(
            &recipes.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.unit,
            purchasing.unit,
            purchasing.station_time,
            printing_of_this_system(),
            id,
        )
        .await
    }

    /// Whether the window prints on the macOS it runs on, as `NSProcessInfo` gives its version.
    #[cfg(target_os = "macos")]
    fn printing_of_this_system() -> super::Printing {
        let version = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
        super::Printing::on_macos(version.majorVersion, version.minorVersion)
    }

    /// The webview of another system prints the page itself.
    #[cfg(not(target_os = "macos"))]
    fn printing_of_this_system() -> super::Printing {
        super::Printing::Available
    }
}
