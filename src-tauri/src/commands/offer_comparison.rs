//! The operations of the comparison of the offers of an article and of the last change of its
//! price (CPT-15.9): what Purchasing knows of the offers and their prices (`compare_offers_of_article`,
//! `read_last_price_change_of_article`), composed here with the full costs and the margins at
//! another price of Profitability (CPT-15.7). Which offer becomes the preferred one, of the article
//! or of its variant alone, is Purchasing's to say; what it costs is Profitability's. Every figure,
//! day, count and sentence is written here, in the words of the mockups `Article-comparer-offres`
//! and `Article-hausse`; the interface computes nothing. They write nothing.

use std::fmt::Display;

use comptoir_kernel::{
    AT_LEAST, Amount, CalendarDay, Ratio as Exact, Sign, Unit, UnitPrice, shown_amount,
    shown_amount_per_reference_unit, shown_by_reference_unit, shown_per_reference_unit,
    shown_percentage, shown_unit_price_amount,
};
use comptoir_profitability::{
    ApplianceReading, Channel, ChannelId, CostsAtAnotherPrice, FullCostTotal, MarginAtAnotherPrice,
    MarginChange, OfferAtAnotherPrice, PricesToChange, Product, RecipeAtAnotherPrice,
    SideOfThePricesGiven, read_channels,
};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, ArticleUnitPrice, CompareOffersOutcome, CompareOffersPorts,
    LastPriceChangePorts, OfferReading, OffersCompared, PurchasePriceReading,
    ReadLastPriceChangeOutcome, SupplierReading, compare_offers_of_article,
    read_last_price_change_of_article,
};
use comptoir_recipes::{
    Category, CategoryReading, IngredientReading, ListedRecipe, RecipeReading, list_categories,
    list_recipes,
};
use uuid::Uuid;

use super::categories::category_of;
use super::full_costs::{
    INCOMPLETE, NO_VAT_RATE, NOT_SOLD_HERE, ON_NO_CHANNEL, at_least, costs_at_another_price,
    counted_of, shown_margin,
};
use super::offers::{shown_pack, starting_a_sentence};
use super::recipe_list::shown_among;
use super::sidebar::ShownOn;
use super::supplier_report::{
    WITHOUT_A_NOTE, WITHOUT_A_PRICE, counted, euros_of, in_the_unit, number_shown, pack_priced,
    percent_of_the_preferred, the_day_beside, unit_price_of,
};
use crate::contract::{
    CalloutTone, CountedParts, ErrorDto, ExactComparedOffer, ExactIfChosen, ExactOfferComparison,
    ExactPriceChange, ExactRecipeCostChanged, FigureShown, IfChosen, MarginStateShown,
    Ratio as ExactRatio, RecipeChanged, RecipeIfChosen, ShownComparedOffer, ShownOfferComparison,
    ShownPriceChange, Tone, Toned, WithExact, sentence_of,
};
use crate::profitability::{FullCostsPorts, VenueReadings};

/// What the difference of the preferred offer itself says.
const PREFERRED: &str = "Retenue";

/// What is said under the supplier of the preferred offer.
const PREFERRED_OFFER: &str = "Offre retenue";

/// The difference of an offer that costs per unit what the preferred one costs.
const SAME_PRICE: &str = "m\u{EA}me prix";

/// Where the rate of a recipe whose yield is a mass or a volume is.
const BASE: &str = "base";

/// The count of the recipes when none changes.
const NO_RECIPE: &str = "aucune recette";

/// A text with its tone.
fn toned(shown: &str, tone: Tone) -> Toned {
    Toned {
        shown: shown.to_string(),
        tone,
    }
}

/// The recipes counted: `6 recettes`, `aucune recette`.
pub(super) fn recipes_counted(count: usize) -> String {
    if count == 0 {
        NO_RECIPE.to_string()
    } else {
        counted(count, "recette", "recettes")
    }
}

/// The difference of an offer with the preferred one per unit, in percent of the preferred unit
/// price with its sign (`-5,3 %`, `+2,1 %`), or, against a preferred offer at zero, which no
/// percentage compares with, in euros (`+3,20 €`); a place to buy for less (`is_cheaper`, as
/// Purchasing rules it: not a free sample) in the good tone, the same price muted.
fn difference_shown(difference: &Amount, preferred: &Amount, is_cheaper: bool) -> Toned {
    if difference.is_zero() {
        return toned(SAME_PRICE, Tone::Muted);
    }
    let written = percent_of_the_preferred(difference, preferred).map_or_else(
        || shown_unit_price_amount(difference),
        |percent| shown_percentage(&percent),
    );
    if difference.sign() == Sign::Positive {
        Toned {
            shown: format!("+{written}"),
            tone: Tone::Plain,
        }
    } else {
        Toned {
            shown: written,
            tone: if is_cheaper { Tone::Good } else { Tone::Plain },
        }
    }
}

/// An offer compared, as its line shows it.
fn shown_compared_offer(
    one: &purchasing::OfferCompared,
    selected: purchasing::OfferId,
    preferred: Option<&Amount>,
    today: &CalendarDay,
) -> ShownComparedOffer {
    let pack = one.offer.pack();
    let in_the_unit_now = one
        .current_price
        .as_ref()
        .map(|price| in_the_unit(&one.unit_price, price));
    let supplier_said = if one.is_preferred {
        PREFERRED_OFFER.to_string()
    } else {
        one.supplier
            .as_ref()
            .and_then(purchasing::Supplier::note)
            .unwrap_or(WITHOUT_A_NOTE)
            .to_string()
    };
    let difference = if one.is_preferred {
        Some(toned(PREFERRED, Tone::Good))
    } else {
        one.difference
            .as_ref()
            .zip(preferred)
            .map(|(difference, preferred)| difference_shown(difference, preferred, one.is_cheaper))
    };
    ShownComparedOffer {
        offer_id: one.offer.id().to_string(),
        supplier_id: one.offer.supplier_id().to_string(),
        supplier_name: one.supplier_name.value().to_string(),
        supplier_said,
        pack: starting_a_sentence(&shown_pack(pack)),
        detail: one.current_price.as_ref().map_or_else(
            || WITHOUT_A_PRICE.to_string(),
            |price| pack_priced(price.amount(), pack),
        ),
        price: in_the_unit_now.as_ref().map(|(price, _)| price.clone()),
        per: in_the_unit_now.and_then(|(_, per)| per),
        price_since: one
            .current_price
            .as_ref()
            .map(|price| format!("depuis {}", the_day_beside(price.date(), today))),
        difference,
        is_preferred: one.is_preferred,
        is_selected: one.offer.id() == selected,
    }
}

/// The recipes whose cost per unit really changes (Profitability answers every recipe that
/// reaches the article, some at an equal cost): those sold by the piece first, then the bases,
/// each in the order Profitability gives them, as the mockups `Article-comparer-offres` and
/// `Article-hausse` list them.
pub(super) fn changed(costs: &CostsAtAnotherPrice) -> Vec<&RecipeAtAnotherPrice> {
    let (mut pieces, bases): (Vec<_>, Vec<_>) = costs
        .recipes
        .iter()
        .filter(|recipe| recipe.before != recipe.after)
        .partition(|recipe| recipe.after.per_unit.unit() == Unit::Piece);
    pieces.extend(bases);
    pieces
}

/// A cost per unit, after `au moins` when it misses something: `3,73 €`.
pub(super) fn per_unit_shown(total: &FullCostTotal) -> String {
    at_least(
        shown_unit_price_amount(total.per_unit.amount()),
        !total.is_complete(),
    )
}

/// The margin of a recipe on a channel, before and after the change; none where it is not sold.
fn margin_on<'a>(
    recipe: &RecipeAtAnotherPrice,
    costs: &'a CostsAtAnotherPrice,
    channel: ChannelId,
) -> Option<&'a MarginAtAnotherPrice> {
    costs.margins.iter().find(|margin| {
        margin.after.product() == Product::Recipe(recipe.recipe_id)
            && margin.after.channel_id() == channel
    })
}

/// A recipe whose cost the change of a price changes, exact: its cost per unit before and after,
/// and its rate after on the channel, in percent, where it is sold there by the piece with a rate.
fn exact_recipe_changed(
    recipe: &RecipeAtAnotherPrice,
    costs: &CostsAtAnotherPrice,
    channel: Option<ChannelId>,
    counted_parts: CountedParts,
) -> ExactRecipeCostChanged {
    let rate = channel
        .filter(|_| recipe.after.per_unit.unit() == Unit::Piece)
        .and_then(|channel| margin_on(recipe, costs, channel))
        .and_then(|margin| margin.after.total(counted_of(counted_parts)).ok())
        .map(|total| ExactRatio::of(&total.rate));
    ExactRecipeCostChanged {
        recipe_id: recipe.recipe_id.to_string(),
        before: euros_of(recipe.before.per_unit.amount()),
        after: euros_of(recipe.after.per_unit.amount()),
        rate,
    }
}

/// An offer compared, exact: the amount of its pack and the unit price it gives, and its
/// difference per unit with the preferred one, in euros and in percent.
fn exact_compared_offer(
    one: &purchasing::OfferCompared,
    preferred: Option<&Amount>,
) -> ExactComparedOffer {
    let difference = if one.is_preferred {
        None
    } else {
        one.difference.as_ref()
    };
    ExactComparedOffer {
        offer_id: one.offer.id().to_string(),
        amount: one
            .current_price
            .as_ref()
            .map(|price| euros_of(price.amount())),
        unit_price: one
            .current_price
            .as_ref()
            .and_then(|_| unit_price_of(&one.unit_price)),
        difference: difference.map(euros_of),
        difference_percent: difference
            .zip(preferred)
            .and_then(|(difference, preferred)| percent_of_the_preferred(difference, preferred))
            .map(|percent| ExactRatio::of(&percent)),
    }
}

/// The rate of a recipe on the channel shown at the offer made preferred, or why it has none there.
fn rate_on(
    recipe: &RecipeAtAnotherPrice,
    costs: &CostsAtAnotherPrice,
    channel: Option<ChannelId>,
    counted_parts: CountedParts,
) -> Toned {
    if recipe.after.per_unit.unit() != Unit::Piece {
        return toned(BASE, Tone::Muted);
    }
    let Some(channel) = channel else {
        return toned(ON_NO_CHANNEL, Tone::Muted);
    };
    let Some(margin) = margin_on(recipe, costs, channel) else {
        return toned(NOT_SOLD_HERE, Tone::Muted);
    };
    let shown = shown_margin(&margin.after, counted_parts);
    match (shown.state, shown.rate_shown) {
        (MarginStateShown::Incomplete, _) => toned(INCOMPLETE, Tone::Muted),
        (_, None) => toned(NO_VAT_RATE, Tone::Muted),
        (MarginStateShown::Reached, Some(rate)) => Toned {
            shown: rate,
            tone: Tone::Good,
        },
        (MarginStateShown::Under, Some(rate)) => Toned {
            shown: rate,
            tone: Tone::Bad,
        },
        (_, Some(rate)) => Toned {
            shown: rate,
            tone: Tone::Plain,
        },
    }
}

/// A recipe whose cost making the offer preferred changes, as its line shows it.
fn recipe_if_chosen(
    recipe: &RecipeAtAnotherPrice,
    rate: Toned,
    listed: &[ListedRecipe],
    categories: &[Category],
) -> RecipeIfChosen {
    let listed = listed
        .iter()
        .find(|one| Uuid::from(one.id) == Uuid::from(recipe.recipe_id));
    let category = listed
        .and_then(|one| one.category_id)
        .and_then(|id| categories.iter().find(|category| category.id() == id));
    RecipeIfChosen {
        recipe_id: recipe.recipe_id.to_string(),
        name: recipe.name.clone(),
        icon: listed.map_or_else(String::new, |one| one.icon.name().to_string()),
        category: category.map(category_of),
        cost_shown: format!(
            "{} {}",
            per_unit_shown(&recipe.after),
            shown_per_reference_unit(recipe.after.per_unit.unit())
        ),
        before_shown: format!("{} avant", per_unit_shown(&recipe.before)),
        rate,
    }
}

/// The recipes whose margin on the channel shown the change takes below its target, counted, as
/// "dont N sous l'objectif" counts on the channel the station shows (2026-12-07); none at a
/// station without a channel.
fn fallen_below(
    costs: &CostsAtAnotherPrice,
    recipes: &[&RecipeAtAnotherPrice],
    channel: Option<ChannelId>,
) -> usize {
    let Some(channel) = channel else {
        return 0;
    };
    recipes
        .iter()
        .filter(|recipe| {
            costs.margins.iter().any(|margin| {
                margin.after.product() == Product::Recipe(recipe.recipe_id)
                    && margin.after.channel_id() == channel
                    && margin.change == Some(MarginChange::FellBelowItsTarget)
            })
        })
        .count()
}

/// Which way the costs of the recipes go when the offer is made preferred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Cheaper,
    Dearer,
    /// Not known: a cost misses something, before or after, or some go up and others down.
    Unknown,
}

/// Which way the recipes whose cost changes go, read from their costs per unit, each complete
/// before and after: an offer without a price or whose pack does not convert leaves them
/// incomplete, and its way is not known.
fn way_of(changed: &[&RecipeAtAnotherPrice]) -> Way {
    let mut signs = changed.iter().map(|recipe| {
        if recipe.before.is_complete() && recipe.after.is_complete() {
            recipe
                .after
                .per_unit
                .amount()
                .compare(recipe.before.per_unit.amount())
        } else {
            Sign::Zero
        }
    });
    match signs.next() {
        Some(Sign::Negative) if signs.all(|sign| sign == Sign::Negative) => Way::Cheaper,
        Some(Sign::Positive) if signs.all(|sign| sign == Sign::Positive) => Way::Dearer,
        _ => Way::Unknown,
    }
}

/// The sentence of what making the offer preferred changes: the recipes that get cheaper or
/// dearer, or that change when which way is not known, and how many of them pass below their
/// target on the channel shown.
fn if_chosen_said(changed: usize, fallen: usize, way: Way) -> String {
    if changed == 0 {
        return "Aucune recette ne change de co\u{FB}t.".to_string();
    }
    let recipes = match way {
        Way::Cheaper => counted(
            changed,
            "recette moins ch\u{E8}re",
            "recettes moins ch\u{E8}res",
        ),
        Way::Dearer => counted(
            changed,
            "recette plus ch\u{E8}re",
            "recettes plus ch\u{E8}res",
        ),
        Way::Unknown => counted(
            changed,
            "recette change de co\u{FB}t",
            "recettes changent de co\u{FB}t",
        ),
    };
    let fallen = match fallen {
        0 if changed == 1 => "elle ne passe pas sous son objectif".to_string(),
        0 => "aucune ne passe sous son objectif".to_string(),
        1 if changed == 1 => "elle passe sous son objectif".to_string(),
        1 => "1 passe sous son objectif".to_string(),
        count => format!("{} passent sous leur objectif", number_shown(count)),
    };
    format!("{recipes}, {fallen}.")
}

/// What the inspector says of the offer selected: its pack and what the article costs per unit
/// from it (`Carton de 10 kg, 8,90 € / kg`), the amount of its pack when it does not convert, or
/// that it has no price.
fn offer_said(one: &purchasing::OfferCompared) -> String {
    let pack = starting_a_sentence(&shown_pack(one.offer.pack()));
    let price = match (&one.unit_price, &one.current_price) {
        (Ok(priced), _) => shown_amount_per_reference_unit(&priced.amount, priced.per.unit()),
        (Err(_), Some(price)) => shown_amount(price.amount()),
        (Err(_), None) => WITHOUT_A_PRICE.to_string(),
    };
    format!("{pack}, {price}")
}

/// The difference per unit of the offer selected with the preferred one as the inspector shows
/// it: `0,50 €`, `de moins par kg`; none when either has no unit price, when they cost the same,
/// and for an offer that costs less without being a place to buy for less, a free sample.
fn figure_of(one: &purchasing::OfferCompared) -> Option<FigureShown> {
    let difference = one.difference.as_ref()?;
    let unit = one.unit_price.as_ref().ok()?.per.unit();
    let way = match difference.sign() {
        Sign::Negative if one.is_cheaper => "de moins",
        Sign::Negative => return None,
        Sign::Positive => "de plus",
        Sign::Zero => return None,
    };
    let magnitude = if difference.sign() == Sign::Negative {
        Amount::zero().minus(difference)
    } else {
        difference.clone()
    };
    Some(FigureShown {
        value: shown_unit_price_amount(&magnitude),
        unit: format!("{way} {}", shown_by_reference_unit(unit)),
    })
}

/// The channels of the venue, in the order they were created.
pub(super) async fn channels_of<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
) -> Result<Vec<Channel>, ErrorDto>
where
    V: VenueReadings<E>,
    E: Display,
{
    read_channels(ports.venue).await.map_err(ErrorDto::database)
}

/// What making the offer selected preferred would change, on the channel the station shows and
/// with the labour it keeps.
async fn if_chosen<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    compared: &OffersCompared,
    shown_on: ShownOn,
) -> Result<(IfChosen, ExactIfChosen), ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let selected = compared.selected();
    let costs = costs_at_another_price(
        ports,
        PricesToChange::OfferMadePreferred {
            offer_id: Uuid::from(selected.offer.id()).into(),
            of_the_article: compared.of_the_article,
        },
        shown_on.counted_parts,
    )
    .await?;
    let changed = changed(&costs);
    let channels = channels_of(ports).await?;
    let channel = shown_among(&channels, |one| one.id().into(), shown_on.channel_id);
    let (listed, categories) = if changed.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let recipes = ports.costs.recipes;
        (
            list_recipes(recipes).await.map_err(ErrorDto::database)?,
            list_categories(recipes).await.map_err(ErrorDto::database)?,
        )
    };
    let channel_id = channel.map(Channel::id);
    let exact = ExactIfChosen {
        recipes: changed
            .iter()
            .map(|recipe| exact_recipe_changed(recipe, &costs, channel_id, shown_on.counted_parts))
            .collect(),
    };
    let shown = IfChosen {
        title: format!("Si tu retiens {}", selected.supplier_name.value()),
        recipes_shown: recipes_counted(changed.len()),
        channel_name: channel.map(|one| one.name().value().to_string()),
        recipes: changed
            .iter()
            .map(|recipe| {
                let rate = rate_on(
                    recipe,
                    &costs,
                    channel.map(Channel::id),
                    shown_on.counted_parts,
                );
                recipe_if_chosen(recipe, rate, &listed, &categories)
            })
            .collect(),
        figure: figure_of(selected),
        said: if_chosen_said(
            changed.len(),
            fallen_below(&costs, &changed, channel.map(Channel::id)),
            match way_of(&changed) {
                // A free sample makes the costs lower without being a place to buy for less.
                Way::Cheaper if !selected.is_cheaper => Way::Unknown,
                way => way,
            },
        ),
    };
    Ok((shown, exact))
}

/// The offers of an article compared with its preferred one, today at the venue, as the screen
/// shows them: those of the variant of the offer selected, the preferred one first, each with its
/// supplier, its pack, what the article costs per unit from it since its day and its difference
/// with the preferred one; and, for an offer selected that is not the preferred one, what making it
/// preferred would change: the recipes whose cost per unit changes, at that offer and today, their
/// rate on the channel the station shows, with the labour it keeps (`shown_on`), its difference per
/// unit and the sentence. Without an offer selected (`null`), the comparison opens on the cheapest
/// offer that is not the preferred one, as Purchasing rules it (`compared_first`). An unknown
/// article is refused (`unknown_article`), then an offer that is not one of its offers, or an
/// article without an offer when none is selected (`unknown_offer`), then a station without a
/// venue when a recipe costed is sold (`no_venue`). The reads do not grow with the offers and the
/// recipes.
pub async fn compare_offers_of_article_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    article_id: Uuid,
    offer_id: Option<Uuid>,
    shown_on: ShownOn,
) -> Result<ShownOfferComparison, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E> + SupplierReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    Ok(
        compare_offers_of_article_with_exact_inner(ports, article_id, offer_id, shown_on)
            .await?
            .shown,
    )
}

/// The offers of an article compared as `compare_offers_of_article_inner` reads them, with the
/// exact amounts of each offer and of each recipe whose cost retaining the one selected changes
/// beside them, in the same order (CPT-16.5).
pub async fn compare_offers_of_article_with_exact_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    article_id: Uuid,
    offer_id: Option<Uuid>,
    shown_on: ShownOn,
) -> Result<WithExact<ShownOfferComparison, ExactOfferComparison>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E> + SupplierReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let costs = &ports.costs;
    let read = compare_offers_of_article(
        CompareOffersPorts {
            articles: costs.purchasing,
            offers: costs.purchasing,
            suppliers: costs.purchasing,
            station_time: costs.station_time,
        },
        article_id.into(),
        offer_id.map(Into::into),
    )
    .await
    .map_err(ErrorDto::database)?;
    let compared = read.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            CompareOffersOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
            CompareOffersOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
        }
    })?;
    let today = costs.station_time.today();
    let preferred = compared
        .preferred()
        .and_then(|one| one.unit_price.as_ref().ok())
        .map(|priced| &priced.amount);
    let (if_chosen, exact_if_chosen) = if compared.selected().is_preferred {
        (None, None)
    } else {
        let (shown, exact) = if_chosen(ports, &compared, shown_on).await?;
        (Some(shown), Some(exact))
    };
    let exact = ExactOfferComparison {
        offers: compared
            .offers
            .iter()
            .map(|one| exact_compared_offer(one, preferred))
            .collect(),
        if_chosen: exact_if_chosen,
    };
    let article = &compared.article;
    let shown = ShownOfferComparison {
        article_id: article.id().to_string(),
        name: article.name().value().to_string(),
        icon: article.icon().as_str().to_string(),
        subtitle: format!(
            "Comparer les offres, {}",
            counted(compared.offers.len(), "offre", "offres")
        ),
        offers_shown: number_shown(compared.offers.len()),
        offers: compared
            .offers
            .iter()
            .map(|one| shown_compared_offer(one, compared.selected, preferred, &today))
            .collect(),
        selected_said: offer_said(compared.selected()),
        if_chosen,
        variant_id: compared
            .selected()
            .offer
            .variant_id()
            .map(|variant| variant.to_string()),
    };
    Ok(WithExact { shown, exact })
}

/// The unit price of an article at a price before, for the reference quantity of the article.
fn unit_price_before(unit_price: &ArticleUnitPrice) -> Option<UnitPrice> {
    let priced = unit_price.as_ref().ok()?;
    UnitPrice::of(&priced.amount, &priced.per).ok()
}

/// The detail of the line of a recipe a change of price changed: `par pièce`, or `au moins, par
/// pièce` when its cost misses something.
pub(super) fn detail_of(recipe: &RecipeAtAnotherPrice) -> String {
    let per = shown_by_reference_unit(recipe.after.per_unit.unit());
    if recipe.after.is_complete() {
        per
    } else {
        format!("{AT_LEAST}, {per}")
    }
}

/// A margin a change lowered under its target, said: `Paris-brest individuel passe de 31,5 % à
/// 31,2 % sur Salon de thé, sous l'objectif de 40 %.`; or raised to it: `Tartelette citron
/// meringuée passe de 39,6 % à 40,3 % sur Salon de thé et atteint l'objectif de 40 %.`
fn margin_said(
    name: &str,
    channel: &str,
    rates: (&Exact, &Exact),
    target: &Exact,
    raised: bool,
) -> String {
    let (before, after) = (shown_percentage(rates.0), shown_percentage(rates.1));
    let target = super::channels::shown_rate(target).0;
    if raised {
        format!(
            "{name} passe de {before} \u{E0} {after} sur {channel} et atteint l'objectif de {target}."
        )
    } else {
        format!(
            "{name} passe de {before} \u{E0} {after} sur {channel}, sous l'objectif de {target}."
        )
    }
}

/// The sentences of the margins the change lowered under their target or raised to it, in the
/// order of their recipes then of the channels.
pub(super) fn margins_said(
    costs: &CostsAtAnotherPrice,
    channels: &[Channel],
    counted_parts: CountedParts,
) -> Vec<String> {
    let switch = counted_of(counted_parts);
    costs
        .margins
        .iter()
        .filter(|margin| {
            matches!(
                margin.change,
                Some(
                    MarginChange::FellBelowItsTarget
                        | MarginChange::LoweredUnderItsTarget
                        | MarginChange::RaisedToItsTarget
                )
            )
        })
        .filter_map(|margin| {
            let Product::Recipe(id) = margin.after.product() else {
                return None;
            };
            let recipe = costs.recipes.iter().find(|recipe| recipe.recipe_id == id)?;
            let channel = channels
                .iter()
                .find(|channel| channel.id() == margin.after.channel_id())?;
            let before = margin.before.total(switch).ok()?;
            let after = margin.after.total(switch).ok()?;
            let target = margin.after.target.as_ref()?;
            Some(margin_said(
                &recipe.name,
                channel.name().value(),
                (&before.rate, &after.rate),
                target,
                margin.change == Some(MarginChange::RaisedToItsTarget),
            ))
        })
        .collect()
}

/// What the last change of the price of the preferred offer of an article did, today at the
/// venue, on the parts the station counts: its title and the tone of its callout, the recipes
/// whose cost per unit changed, those sold by the piece first, then the bases, each before and
/// today, and one sentence for each margin under its target after the change that the change
/// lowered and each margin a fall raised to its target, on every channel, as decided on
/// 2026-12-07. `null` for an article without an offer, whose preferred offer has no earlier price
/// of another amount, or whose pack does not convert. An unknown article is refused
/// (`unknown_article`), then a station without a venue when a recipe costed is sold (`no_venue`). The reads do not grow with the offers and the recipes.
pub async fn read_last_price_change_of_article_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    article_id: Uuid,
    counted_parts: CountedParts,
) -> Result<Option<ShownPriceChange>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E> + PurchasePriceReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    Ok(
        read_last_price_change_of_article_with_exact_inner(ports, article_id, counted_parts)
            .await?
            .map(|change| change.shown),
    )
}

/// The last change of the price of an article as `read_last_price_change_of_article_inner` reads
/// it, with the exact amounts of the pack before and now and of each recipe whose cost changed
/// beside it, in the same order (CPT-16.5).
pub async fn read_last_price_change_of_article_with_exact_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    article_id: Uuid,
    counted_parts: CountedParts,
) -> Result<Option<WithExact<ShownPriceChange, ExactPriceChange>>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E> + PurchasePriceReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let costs = &ports.costs;
    let read = read_last_price_change_of_article(
        LastPriceChangePorts {
            articles: costs.purchasing,
            offers: costs.purchasing,
            prices: costs.purchasing,
            station_time: costs.station_time,
        },
        article_id.into(),
    )
    .await
    .map_err(ErrorDto::database)?;
    let change = read.map_err(|refusal| match refusal.outcome {
        ReadLastPriceChangeOutcome::UnknownArticle => ErrorDto::UnknownArticle {
            message: sentence_of(&refusal.message),
        },
    })?;
    let Some(change) = change else {
        return Ok(None);
    };
    let Some(price) = unit_price_before(&change.unit_price_before) else {
        return Ok(None);
    };
    let at_another_price = costs_at_another_price(
        ports,
        PricesToChange::OffersAtAnotherPrice {
            offers: vec![OfferAtAnotherPrice {
                offer_id: Uuid::from(change.offer.id()).into(),
                price,
            }],
            side: SideOfThePricesGiven::Before,
        },
        counted_parts,
    )
    .await?;
    let changed = changed(&at_another_price);
    let said = if at_another_price.margins.is_empty() {
        Vec::new()
    } else {
        margins_said(&at_another_price, &channels_of(ports).await?, counted_parts)
    };
    let rises = change.current.amount().compare(change.before.amount()) == Sign::Positive;
    let exact = ExactPriceChange {
        amount_before: euros_of(change.before.amount()),
        amount: euros_of(change.current.amount()),
        recipes: changed
            .iter()
            .map(|recipe| exact_recipe_changed(recipe, &at_another_price, None, counted_parts))
            .collect(),
    };
    let shown = ShownPriceChange {
        title: if rises {
            "Ce que la hausse a chang\u{E9}".to_string()
        } else {
            "Ce que la baisse a chang\u{E9}".to_string()
        },
        tone: if rises {
            CalloutTone::Warn
        } else {
            CalloutTone::Info
        },
        recipes_shown: recipes_counted(changed.len()),
        recipes: changed
            .iter()
            .map(|recipe| RecipeChanged {
                recipe_id: recipe.recipe_id.to_string(),
                name: recipe.name.clone(),
                detail: detail_of(recipe),
                before: per_unit_shown(&recipe.before),
                after: per_unit_shown(&recipe.after),
            })
            .collect(),
        said,
    };
    Ok(Some(WithExact { shown, exact }))
}

/// The Tauri commands of the comparison of offers, each its operation on the Purchasing, the
/// Recipes and the venue settings of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use super::ShownOn;
    use crate::contract::{ErrorDto, ShownOfferComparison, ShownPriceChange};
    use crate::export::folder_of_the_data;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The offers of an article compared, an offer selected, or else the cheapest that is not
    /// the preferred one; what making it preferred would change shown on the channel and with the
    /// labour the station keeps.
    #[tauri::command]
    #[specta::specta]
    pub async fn compare_offers_of_article(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        article_id: Uuid,
        offer_id: Option<Uuid>,
    ) -> Result<ShownOfferComparison, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let shown_on = ShownOn::kept_in(folder_of_the_data(database.inner()));
        super::compare_offers_of_article_inner(&ports, article_id, offer_id, shown_on).await
    }

    /// What the last change of the price of an article's preferred offer did, with the labour the
    /// station keeps; `null` without a change.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_last_price_change_of_article(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        article_id: Uuid,
    ) -> Result<Option<ShownPriceChange>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts;
        super::read_last_price_change_of_article_inner(&ports, article_id, counted_parts).await
    }
}
