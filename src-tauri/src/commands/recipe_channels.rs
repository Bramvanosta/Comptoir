//! The reads of the channels on the page of a recipe (CPT-14.7): every channel with the margin of
//! the recipe where it is sold and its sale, what the toolbar and the section "Par canal" say of
//! them; and the margin a sale typed in the sheet "Vendre sur …" would have, kept nowhere. Every
//! figure and every word is written by the core; they write nothing.

use std::fmt::Display;

use comptoir_kernel::shown_count;
use comptoir_profitability::{
    ApplianceReading, Packaging, Product, Sale, SaleDescription, read_the_venue,
};
use comptoir_purchasing::{ArticleReading, OfferReading};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::full_costs::{
    left_out_said, margin_of_a_sale, read_full_cost_inner, read_margins_of_product_inner,
    shown_margin,
};
use super::input::typed_euros;
use super::sales::{
    QUANTITY_PER_PIECE, product_of, refused, shown_sale, typed_quantity_per_piece, typed_rate,
};
use crate::contract::{
    CountedParts, ErrorDto, ProductKind, SaleCreation, ShownChannelOfARecipe,
    ShownChannelsOfARecipe, ShownMargin, SoldProduct,
};
use crate::profitability::{FullCostsPorts, VenueReadings};

/// What the toolbar says after the batch of a recipe whose full cost misses something.
const INCOMPLETE_COST: &str = "co\u{FB}t incomplet";

/// What the section "Par canal" says after its title, by what its cards show.
const PRICES_TYPED_WITH_TAX: &str = "prix saisis TTC, marge et taux de marque hors taxes";
const PRICES_TYPED: &str = "prix saisis, marge et taux de marque";
const PRICES_TYPED_WITH_TAX_SHORT: &str = "prix saisis TTC";
const PRICES_TYPED_SHORT: &str = "prix saisis";
const MARGINS_AT_MOST: &str = "marges au plus, le co\u{FB}t est incomplet";

/// What the toolbar says after the batch: the cost incomplete first, then on how many channels the
/// recipe is sold, nothing for none.
fn subtitle_said(is_incomplete: bool, sold: usize) -> Option<String> {
    if is_incomplete {
        return Some(INCOMPLETE_COST.to_string());
    }
    let sold = u64::try_from(sold).expect("a count fits a u64");
    (sold > 0).then(|| format!("vendue sur {}", shown_count(sold, "canal", "canaux")))
}

/// What the section says after its title: the margins at most when the cost misses something,
/// else the prices typed, with tax at a venue subject to VAT, after what the parts counted leave
/// out (`sans énergie, prix saisis TTC`, `matière seule, prix saisis`).
fn meta_said(is_incomplete: bool, subject_to_vat: bool, counted_parts: CountedParts) -> String {
    match (is_incomplete, left_out_said(counted_parts), subject_to_vat) {
        (true, _, _) => MARGINS_AT_MOST.to_string(),
        (false, Some(left_out), true) => format!("{left_out}, {PRICES_TYPED_WITH_TAX_SHORT}"),
        (false, Some(left_out), false) => format!("{left_out}, {PRICES_TYPED_SHORT}"),
        (false, None, true) => PRICES_TYPED_WITH_TAX.to_string(),
        (false, None, false) => PRICES_TYPED.to_string(),
    }
}

/// A target as the sheet says it after the name of the recipe: `objectif 40 %`.
fn target_said(shown: &str) -> String {
    let mut letters = shown.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}

/// The channels of the recipe that has the identifier as its page shows them (CPT-14.7), today at
/// the venue, of the parts counted: every channel in the order they were created, each with
/// its target, and where the recipe is sold the margin of its card and its sale; the channels
/// named in `stoppingOn`, whose sale waits for its banner to be stopped, as if it were. What the
/// toolbar says after the batch, what the section says after its title, and whether the venue is
/// subject to VAT, a station without a venue yet being so. A recipe none has is refused, and a
/// station without a venue yet when it is sold.
pub async fn read_channels_of_recipe_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    recipe_id: Uuid,
    stopping_on: Vec<Uuid>,
    counted_parts: CountedParts,
) -> Result<ShownChannelsOfARecipe, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let cost = read_full_cost_inner(ports, recipe_id, counted_parts).await?;
    let recipe = SoldProduct {
        kind: ProductKind::Recipe,
        id: recipe_id,
    };
    let margins = read_margins_of_product_inner(ports, recipe, counted_parts).await?;
    let sales = ports
        .venue
        .sales_of_product(Product::Recipe(recipe_id.into()))
        .await
        .map_err(ErrorDto::database)?;
    let venue = read_the_venue(ports.venue)
        .await
        .map_err(ErrorDto::database)?;
    let subject_to_vat = venue.as_ref().is_none_or(|venue| venue.is_subject_to_vat());
    let channels: Vec<ShownChannelOfARecipe> = margins
        .into_iter()
        .map(|channel| {
            let is_stopping = stopping_on
                .iter()
                .any(|id| id.to_string() == channel.channel_id);
            let sale = sales
                .iter()
                .find(|sale| Uuid::from(sale.channel_id()).to_string() == channel.channel_id)
                .filter(|_| !is_stopping)
                .map(shown_sale);
            ShownChannelOfARecipe {
                target_said: channel.target_shown.as_deref().map(target_said),
                margin: channel.margin.filter(|_| !is_stopping),
                sale,
                channel_id: channel.channel_id,
                name: channel.name,
                target_shown: channel.target_shown,
            }
        })
        .collect();
    let sold = channels
        .iter()
        .filter(|channel| channel.margin.is_some())
        .count();
    Ok(ShownChannelsOfARecipe {
        subject_to_vat,
        subtitle_shown: subtitle_said(cost.is_incomplete, sold),
        meta_shown: meta_said(cost.is_incomplete, subject_to_vat, counted_parts),
        channels,
    })
}

/// The margin one piece of a product would have on the channel that has the identifier, sold as
/// typed in the sheet "Vendre sur …" (CPT-14.7): its price including tax, its VAT rate of its own,
/// blank for the channel's, and its packaging, today at the venue, of the parts counted, kept
/// nowhere. What a sale refuses is refused as selling it would refuse it, on its field: the price
/// typed, the rate, a quantity of a packaging on its place in the list
/// (`packaging.0.quantityPerPiece`); then a channel none has, a product that may not be sold, an
/// article that may not pack it, and a station without a venue yet.
pub async fn read_margin_of_a_sale_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    sale: SaleCreation,
    counted_parts: CountedParts,
) -> Result<ShownMargin, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let price = typed_euros("price", &sale.price)?;
    let vat_rate = typed_rate(&sale.vat_rate)?;
    let packaging = sale
        .packaging
        .iter()
        .enumerate()
        .map(|(place, given)| {
            let field = format!("packaging.{place}.{QUANTITY_PER_PIECE}");
            Ok(Packaging {
                id: Uuid::nil().into(),
                article_id: given.article_id.into(),
                quantity_per_piece: typed_quantity_per_piece(&field, &given.quantity_per_piece)?,
            })
        })
        .collect::<Result<Vec<_>, ErrorDto>>()?;
    let product = product_of(sale.product);
    let typed = Sale::define(SaleDescription {
        id: Uuid::nil().into(),
        channel_id: channel_id.into(),
        product,
        price,
        vat_rate: vat_rate.clone(),
        packaging,
    })
    .map_err(|refusal| refused(&refusal, product, vat_rate.as_ref()))?;
    let margin = margin_of_a_sale(ports, typed, |refusal| {
        refused(refusal, product, vat_rate.as_ref())
    })
    .await?;
    Ok(shown_margin(&margin, counted_parts))
}

/// The Tauri commands of the channels on the page of a recipe, each its operation on the
/// Purchasing, the Recipes and the venue settings of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        CountedParts, ErrorDto, SaleCreation, ShownChannelsOfARecipe, ShownMargin,
    };
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The channels of a recipe as its page shows them, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_channels_of_recipe(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        recipe_id: Uuid,
        stopping_on: Vec<Uuid>,
        counted_parts: CountedParts,
    ) -> Result<ShownChannelsOfARecipe, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_channels_of_recipe_inner(&ports, recipe_id, stopping_on, counted_parts).await
    }

    /// The margin a product would have on a channel sold as typed, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_margin_of_a_sale(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        sale: SaleCreation,
        counted_parts: CountedParts,
    ) -> Result<ShownMargin, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_margin_of_a_sale_inner(&ports, channel_id, sale, counted_parts).await
    }
}
