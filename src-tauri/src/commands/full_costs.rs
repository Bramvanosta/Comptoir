//! The operations of the full costs and the margins (CPT-14.12): the full cost of one recipe and of
//! every recipe, the margins of one product on every channel and of every product of one channel,
//! and the tiles of every recipe on one channel, each with labour or without it as asked. Every
//! figure, state and sentence is written here, in the words of the mockups of M2; the interface
//! computes nothing. They write nothing.

use std::fmt::Display;

use comptoir_kernel::Refusal;
use comptoir_kernel::{
    AT_LEAST, Amount, BigInt, Duration, Ratio, Unit, drawn_bar, joined_in_french,
    share_for_drawing, shown_amount, shown_by_reference_unit, shown_duration, shown_percentage,
    shown_quantity, shown_reference_unit, shown_share, shown_unit_price_amount,
};
use comptoir_profitability::{
    self as profitability, ApplianceReading, ChannelCostPart, ChannelFullCost,
    ChannelFullCostCause, ChannelFullCostPorts, CostBeforeTheChannel, CostReadFailure, Energy,
    FullCost, FullCostCause, FullCostPorts, Margin, MarginPorts, MarginState, MarginTotal, Product,
    ReadRecipeCostOutcome, RecipeId, SaleOutcome, VatRateOnAChannel, WorkSetting, list_full_costs,
    read_channels, read_full_cost, read_margins_of_product, read_margins_on_channel,
};
use comptoir_purchasing::{ArticleReading, OfferReading};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::channels::{shown_rate, unknown_channel};
use super::costs::{missing_on_its_page, reason_said};
use crate::contract::{
    DrawnShare, ErrorDto, FullCostPartKind, Labour, MarginStateShown, ProductKind,
    ShownChannelOfAProduct, ShownFullCost, ShownFullCostPart, ShownMargin, ShownMissing,
    ShownRateOfATile, ShownRecipeTile, SoldProduct, TileOnAChannel, sentence_of,
};
use crate::profitability::{FullCostsPorts, VenueReadings};

/// The words before a margin whose cost misses something: it is at most that margin.
const AT_MOST: &str = "au plus";

/// The foot of the tile of a recipe a channel does not sell.
const NOT_SOLD_HERE: &str = "Pas vendue ici";

/// What a setting of the venue missing is said with, after its name.
const SETTING_NOT_TYPED: &str = "r\u{E9}glage de l'\u{E9}tablissement, non saisi";

/// The note of a margin whose cost misses something.
const AT_MOST_NOTE: &str = "Marge au plus : le co\u{FB}t est incomplet.";

/// The note of a margin whose VAT rate is missing, so that it is not known.
const NO_VAT_RATE_NOTE: &str =
    "La TVA manque : saisissez-la sur le canal ou sur le produit pour conna\u{EE}tre la marge.";

/// The percent a bar of rates is drawn on.
const PERCENT: i32 = 100;

/// The labour switch of the wire in the words of Profitability.
pub(super) fn labour_of(labour: Labour) -> profitability::Labour {
    match labour {
        Labour::Included => profitability::Labour::Included,
        Labour::LeftOut => profitability::Labour::LeftOut,
    }
}

/// A read that failed, or inputs that cannot be costed, which only a store kept corrupted gives:
/// the database's failure, what it said written to the log.
fn failure<E: Display>(failure: CostReadFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

/// A refusal of the reads of the margins as the typed error: a channel none has, on the argument
/// that names it, or a station without a venue yet.
fn refused(refusal: &Refusal<SaleOutcome>) -> ErrorDto {
    match refusal.outcome {
        SaleOutcome::UnknownChannel => unknown_channel("channelId", &refusal.message),
        _ => ErrorDto::NoVenue {
            message: sentence_of(&refusal.message),
        },
    }
}

/// A figure written, after `au moins` when the cost it is part of misses something.
fn at_least(shown: String, is_incomplete: bool) -> String {
    if is_incomplete {
        format!("{AT_LEAST} {shown}")
    } else {
        shown
    }
}

/// A number of minutes, exact, rounded half up to the whole minute, as a time is shown.
fn whole_minutes(minutes: &Ratio) -> Duration {
    let two = BigInt::from(2);
    let rounded =
        (minutes.numerator() * &two + minutes.denominator()) / (minutes.denominator() * &two);
    let rounded = i64::try_from(&rounded).unwrap_or(i64::MAX);
    Duration::of_minutes(rounded.max(0), "a working time")
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The name of a setting of the venue, as the panel says what is missing.
fn setting_named(setting: WorkSetting) -> &'static str {
    match setting {
        WorkSetting::TargetHourlyRate => "Taux horaire cible",
        WorkSetting::ProductionHours => "Heures de production",
        WorkSetting::KwhPrice => "Prix du kWh",
    }
}

/// A cause of the full cost of a recipe, said: the article by its name with its reason and the
/// recipes that lead to it; the step by the name of its appliance, its number and its recipe when
/// it is another; the setting by its name.
fn missing_of_a_recipe(cause: &FullCostCause, costed: Option<RecipeId>) -> ShownMissing {
    match cause {
        FullCostCause::Article(item) => {
            let said = missing_on_its_page(item);
            ShownMissing {
                name: said.article.name,
                said_shown: said.said_shown,
            }
        }
        FullCostCause::NoWorkingTime => ShownMissing {
            name: "Temps de travail".to_string(),
            said_shown: "aucune \u{E9}tape n'en a".to_string(),
        },
        FullCostCause::NameWithoutAnAppliance { step, .. } => {
            let at = format!("appareil inconnu, \u{E9}tape {}", step.number);
            ShownMissing {
                name: step.name.clone(),
                said_shown: if Some(step.recipe_id) == costed {
                    at
                } else {
                    format!("{at} (dans {})", step.recipe_name)
                },
            }
        }
        FullCostCause::MissingSetting(missing) => ShownMissing {
            name: setting_named(missing.setting).to_string(),
            said_shown: SETTING_NOT_TYPED.to_string(),
        },
    }
}

/// A cause of the full cost of a product on a channel, said.
fn missing_on_a_channel(cause: &ChannelFullCostCause, product: Product) -> ShownMissing {
    match cause {
        ChannelFullCostCause::Recipe(cause) => {
            let costed = match product {
                Product::Recipe(id) => Some(id),
                Product::Article(_) => None,
            };
            missing_of_a_recipe(cause, costed)
        }
        ChannelFullCostCause::PurchasePrice { article, reason } => ShownMissing {
            name: article.name.clone(),
            said_shown: reason_said(reason).to_string(),
        },
        ChannelFullCostCause::Packaging(missing) => ShownMissing {
            name: missing.article.name.clone(),
            said_shown: format!("emballage, {}", reason_said(&missing.reason)),
        },
    }
}

/// The foot of a tile whose cost misses something: the first of what it misses.
fn foot_of_the_missing(missing: &[ShownMissing]) -> Option<String> {
    missing
        .first()
        .map(|first| format!("Au moins : {}, {}", first.name, first.said_shown))
}

/// The names of the appliances an energy uses, its own steps first then those of its bases, each
/// once.
fn appliances_of(energy: &Energy, names: &mut Vec<String>) {
    for step in &energy.steps {
        let name = step.appliance.name().value().to_string();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    for base in &energy.from_bases {
        appliances_of(&base.base, names);
    }
}

/// The parts of a full cost as the panel shows them, in their order.
fn parts_of(cost: &FullCost, labour: profitability::Labour) -> Vec<ShownFullCostPart> {
    let total = cost.total(labour);
    let duration = shown_duration(&whole_minutes(&cost.labour.working_time.minutes));
    let no_working_time = cost.labour.working_time.is_none();
    let labour_included = labour == profitability::Labour::Included;
    let per_unit = |amount: &Amount| shown_amount(cost.per_unit_of(amount).amount());

    let material = &cost.material;
    let material_incomplete = !material.missing.is_empty();
    let material_detail = format!(
        "{} la fourn\u{E9}e, au prix des offres retenues",
        at_least(shown_amount(&material.total), material_incomplete)
    );

    let rate = cost.labour.rate.as_ref();
    let labour_detail = if no_working_time {
        "aucun temps de travail".to_string()
    } else if !labour_included {
        format!("{duration} de travail, hors du co\u{FB}t")
    } else if let Some(rate) = rate {
        format!(
            "{duration} de travail \u{E0} {} de l'heure",
            shown_amount(rate.amount())
        )
    } else {
        format!("{duration} de travail, le taux horaire cible manque")
    };
    let labour_incomplete = no_working_time || (labour_included && rate.is_none());

    let energy = &cost.energy;
    let mut appliances = Vec::new();
    appliances_of(&energy.energy, &mut appliances);
    let energy_detail = if energy.price.is_none() {
        "le prix du kWh manque".to_string()
    } else if appliances.is_empty() {
        "aucun appareil".to_string()
    } else {
        joined_in_french(&appliances)
    };

    let workshop = &cost.workshop;
    let workshop_detail = match &workshop.hourly_cost {
        Ok(hourly) if !no_working_time => format!(
            "{duration} \u{E0} {} de l'heure, le co\u{FB}t de l'atelier",
            shown_amount(hourly.per_hour())
        ),
        Ok(_) => "aucun temps de travail".to_string(),
        Err(_) => "les heures de production manquent".to_string(),
    };

    let rows = [
        (
            FullCostPartKind::Material,
            material_detail,
            &material.total,
            true,
            material_incomplete,
        ),
        (
            FullCostPartKind::Labour,
            labour_detail,
            &cost.labour.amount,
            labour_included,
            labour_incomplete,
        ),
        (
            FullCostPartKind::Energy,
            energy_detail,
            &energy.amount,
            true,
            !energy.missing.is_empty(),
        ),
        (
            FullCostPartKind::Workshop,
            workshop_detail,
            &workshop.amount,
            true,
            workshop.hourly_cost.is_err() || no_working_time,
        ),
    ];
    let counted: Vec<Ratio> = rows
        .iter()
        .filter(|row| row.3)
        .map(|row| row.2.euros().clone())
        .collect();
    let mut drawn = drawn_bar(&counted, total.batch.euros()).map(Vec::into_iter);
    rows.into_iter()
        .map(|(part, detail, amount, is_counted, is_incomplete)| {
            let share = if is_counted {
                let drawn = drawn.as_mut().and_then(Iterator::next);
                shown_share(amount.euros(), total.batch.euros())
                    .zip(drawn)
                    .map(|(shown, drawn)| DrawnShare {
                        shown,
                        drawn_start: drawn.start,
                        drawn_width: drawn.width,
                    })
            } else {
                None
            };
            ShownFullCostPart {
                part,
                detail_shown: detail,
                value_shown: per_unit(amount),
                is_counted,
                is_incomplete,
                share,
            }
        })
        .collect()
}

/// The label of a part, as the shares of the cost stack are said.
fn part_named(part: FullCostPartKind) -> &'static str {
    match part {
        FullCostPartKind::Material => "Mati\u{E8}re",
        FullCostPartKind::Labour => "Main d'oeuvre",
        FullCostPartKind::Energy => "\u{C9}nergie",
        FullCostPartKind::Workshop => "Part de l'atelier",
    }
}

/// A full cost as the panel of its recipe shows it, with labour or without it.
fn shown_full_cost(cost: &FullCost, labour: Labour) -> ShownFullCost {
    let switch = labour_of(labour);
    let total = cost.total(switch);
    let is_incomplete = !total.is_complete();
    let parts = parts_of(cost, switch);
    let shares_shown = parts
        .iter()
        .filter_map(|part| {
            part.share
                .as_ref()
                .map(|share| format!("{} {}", part_named(part.part), share.shown))
        })
        .collect::<Vec<_>>()
        .join(", ");
    ShownFullCost {
        recipe_id: cost.recipe_id.to_string(),
        labour,
        cost_shown: at_least(
            shown_unit_price_amount(total.per_unit.amount()),
            is_incomplete,
        ),
        per_shown: shown_by_reference_unit(total.per_unit.unit()),
        batch_shown: at_least(shown_amount(&total.batch), is_incomplete),
        yield_shown: shown_quantity(&cost.r#yield),
        is_incomplete,
        parts,
        shares_shown,
        missing: total
            .missing
            .iter()
            .map(|cause| missing_of_a_recipe(cause, Some(cost.recipe_id)))
            .collect(),
    }
}

/// The ports of the full costs of Profitability, on those composed by the application.
macro_rules! full_cost_ports {
    ($ports:expr, $recipes:expr, $articles:expr) => {
        FullCostPorts {
            recipes: $recipes,
            articles: $articles,
            charges: $ports.venue,
            settings: $ports.venue,
            kwh_prices: $ports.venue,
            station_time: $ports.costs.station_time,
        }
    };
}

/// The full cost of the recipe that has the identifier, today at the venue, as its panel shows it
/// with labour or without it; the refusal of a recipe none has.
pub async fn read_full_cost_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    id: Uuid,
    labour: Labour,
) -> Result<ShownFullCost, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let (recipes, articles) = (
        ports.costs.recipes_to_cost(),
        ports.costs.articles_to_cost(),
    );
    let read = read_full_cost(full_cost_ports!(ports, &recipes, &articles), id.into())
        .await
        .map_err(failure)?;
    let cost = read.map_err(|refusal| match refusal.outcome {
        ReadRecipeCostOutcome::UnknownRecipe => ErrorDto::UnknownRecipe {
            message: sentence_of(&refusal.message),
        },
    })?;
    Ok(shown_full_cost(&cost, labour))
}

/// The full cost of every recipe, today at the venue, each as its panel shows it with labour or
/// without it, in the order Recipes gives them.
pub async fn list_full_costs_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    labour: Labour,
) -> Result<Vec<ShownFullCost>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let (recipes, articles) = (
        ports.costs.recipes_to_cost(),
        ports.costs.articles_to_cost(),
    );
    let costs = list_full_costs(full_cost_ports!(ports, &recipes, &articles))
        .await
        .map_err(failure)?;
    Ok(costs
        .iter()
        .map(|cost| shown_full_cost(cost, labour))
        .collect())
}

/// A product of Profitability on the wire.
fn sold_product(product: Product) -> SoldProduct {
    match product {
        Product::Recipe(id) => SoldProduct {
            kind: ProductKind::Recipe,
            id: id.into(),
        },
        Product::Article(id) => SoldProduct {
            kind: ProductKind::Article,
            id: id.into(),
        },
    }
}

/// A product of the wire in the words of Profitability.
fn product_of(sold: SoldProduct) -> Product {
    match sold.kind {
        ProductKind::Recipe => Product::Recipe(sold.id.into()),
        ProductKind::Article => Product::Article(sold.id.into()),
    }
}

/// What a piece costs before the costs of its channel, with labour or without it, and whether it
/// misses something.
fn before_the_channel(cost: &ChannelFullCost, labour: profitability::Labour) -> (Amount, bool) {
    match &cost.before_the_channel {
        CostBeforeTheChannel::Recipe(full) => {
            let total = full.total(labour);
            (total.per_unit.amount().clone(), !total.is_complete())
        }
        CostBeforeTheChannel::Article(part) => (part.cost(), part.priced.is_err()),
    }
}

/// Where a rate in percent is drawn on a bar of 100: below zero at its start, above a hundred at
/// its end.
fn drawn_rate(rate: &Ratio) -> Option<String> {
    let hundred = Ratio::from(PERCENT);
    let kept = if rate.sign() == comptoir_kernel::Sign::Negative {
        Ratio::zero()
    } else if rate.compare(&hundred) == comptoir_kernel::Sign::Positive {
        hundred.clone()
    } else {
        rate.clone()
    };
    share_for_drawing(&kept, &hundred)
}

/// The state of a margin on the wire.
fn state_of(state: MarginState) -> MarginStateShown {
    match state {
        MarginState::Reached => MarginStateShown::Reached,
        MarginState::Under => MarginStateShown::Under,
        MarginState::Incomplete => MarginStateShown::Incomplete,
        MarginState::NoTarget => MarginStateShown::NoTarget,
    }
}

/// The note of the minimum price of a margin: at the target from that price, the price it would
/// need, or why there is none; "TTC" left out at a venue not subject to VAT.
fn note_of(total: &MarginTotal, margin: &Margin) -> Option<String> {
    let target = margin.target.as_ref().map(|target| shown_rate(target).0);
    let tax = if margin.vat_rate == VatRateOnAChannel::NotSubjectToVat {
        ""
    } else {
        " TTC"
    };
    let minimum = total
        .minimum_price
        .as_ref()
        .map(|price| format!("{}{tax}", shown_amount(price)));
    match (total.state, target, minimum) {
        (MarginState::Incomplete, _, _) => Some(AT_MOST_NOTE.to_string()),
        (MarginState::Reached, Some(target), Some(minimum)) => {
            Some(format!("\u{C0} l'objectif de {target} d\u{E8}s {minimum}."))
        }
        (MarginState::Under, Some(target), Some(minimum)) => {
            Some(format!("Il faudrait {minimum} pour atteindre {target}."))
        }
        _ => None,
    }
}

/// A margin as its card and its row show it, with labour or without it.
fn shown_margin(margin: &Margin, labour: Labour) -> ShownMargin {
    let switch = labour_of(labour);
    let cost = &margin.full_cost;
    let total = cost.total(switch);
    let is_incomplete = !total.is_complete();
    let (before, before_incomplete) = before_the_channel(cost, switch);
    let packaging: Vec<&Amount> = cost
        .channel_costs
        .parts
        .iter()
        .filter_map(|part| match part {
            ChannelCostPart::Packaging(part) => Some(&part.priced.cost),
            ChannelCostPart::FlatAmount(_) => None,
        })
        .collect();
    let packaging_incomplete = !cost.channel_costs.is_complete();
    let packaging_shown = if packaging.is_empty() && !packaging_incomplete {
        "aucun".to_string()
    } else {
        let sum = packaging
            .into_iter()
            .fold(Amount::zero(), |sum, part| sum.plus(part));
        at_least(shown_amount(&sum), packaging_incomplete)
    };
    let flat_amount_shown = cost
        .channel_costs
        .parts
        .iter()
        .find_map(|part| match part {
            ChannelCostPart::FlatAmount(amount) => Some(shown_amount(amount)),
            ChannelCostPart::Packaging(_) => None,
        })
        .unwrap_or_else(|| "aucun".to_string());
    let figures = margin.total(switch).ok();
    let (state, note_shown) = match figures {
        Some(figures) => (state_of(figures.state), note_of(figures, margin)),
        None => (
            MarginStateShown::NoVatRate,
            Some(NO_VAT_RATE_NOTE.to_string()),
        ),
    };
    ShownMargin {
        channel_id: margin.channel_id().to_string(),
        product: sold_product(margin.product()),
        labour,
        price_shown: shown_amount(&margin.price_including_tax),
        vat_rate_shown: margin.vat_rate.rate().map(|rate| shown_rate(rate).0),
        price_excluding_tax_shown: margin
            .figures
            .as_ref()
            .ok()
            .map(|figures| shown_amount(&figures.price_excluding_tax)),
        cost_before_the_channel_shown: at_least(shown_amount(&before), before_incomplete),
        packaging_shown,
        flat_amount_shown,
        full_cost_shown: at_least(shown_amount(&total.per_piece), is_incomplete),
        margin_shown: figures.map(|figures| shown_amount(&figures.margin)),
        rate_shown: figures.map(|figures| shown_percentage(&figures.rate)),
        at_most_shown: (figures.is_some() && is_incomplete).then(|| AT_MOST.to_string()),
        state,
        rate_drawn: figures.and_then(|figures| drawn_rate(&figures.rate)),
        target_drawn: margin.target.as_ref().and_then(drawn_rate),
        note_shown,
        missing: total
            .missing
            .iter()
            .map(|cause| missing_on_a_channel(cause, margin.product()))
            .collect(),
    }
}

/// The ports of the margins of Profitability, on those composed by the application.
macro_rules! margin_ports {
    ($ports:expr, $recipes:expr, $articles:expr, $products:expr) => {
        MarginPorts {
            full_costs: ChannelFullCostPorts {
                costs: full_cost_ports!($ports, $recipes, $articles),
                channels: $ports.venue,
                sales: $ports.venue,
                products: $products,
            },
            venue: $ports.venue,
        }
    };
}

/// The margins of one piece of a product on every channel, today at the venue, in the order the
/// channels were created, with labour or without it: each channel with its target and the margin
/// of the product there, none where it is not sold. A product none has is sold nowhere. A station
/// without a venue yet is refused, when the product is sold.
pub async fn read_margins_of_product_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    product: SoldProduct,
    labour: Labour,
) -> Result<Vec<ShownChannelOfAProduct>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let (recipes, articles) = (
        ports.costs.recipes_to_cost(),
        ports.costs.articles_to_cost(),
    );
    let products = ports.products_to_sell();
    let read = read_margins_of_product(
        margin_ports!(ports, &recipes, &articles, &products),
        product_of(product),
    )
    .await
    .map_err(failure)?;
    let margins = read.map_err(|refusal| refused(&refusal))?;
    let channels = read_channels(ports.venue)
        .await
        .map_err(ErrorDto::database)?;
    Ok(channels
        .iter()
        .map(|channel| ShownChannelOfAProduct {
            channel_id: channel.id().to_string(),
            name: channel.name().value().to_string(),
            target_shown: channel
                .target_margin_rate()
                .map(|target| format!("Objectif {}", shown_rate(target).0)),
            margin: margins
                .iter()
                .find(|margin| margin.channel_id() == channel.id())
                .map(|margin| shown_margin(margin, labour)),
        })
        .collect())
}

/// The margins of one piece of every product sold on a channel, today at the venue, with labour
/// or without it: those to look at first (under the target, incomplete, or without a VAT rate),
/// then the others, each in the order the products of a channel are listed. A channel none has is
/// refused, and a station without a venue yet when something is sold on it.
pub async fn read_margins_on_channel_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    labour: Labour,
) -> Result<Vec<ShownMargin>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let (recipes, articles) = (
        ports.costs.recipes_to_cost(),
        ports.costs.articles_to_cost(),
    );
    let products = ports.products_to_sell();
    let read = read_margins_on_channel(
        margin_ports!(ports, &recipes, &articles, &products),
        channel_id.into(),
        labour_of(labour),
    )
    .await
    .map_err(failure)?;
    let margins = read.map_err(|refusal| refused(&refusal))?;
    Ok(margins
        .iter()
        .map(|margin| shown_margin(margin, labour))
        .collect())
}

/// The tile of a recipe on a channel: sold there, its full cost on the channel and its rate; not
/// sold there, its own full cost; a base, its full cost per kilogram or litre, no rate.
fn tile_of(cost: &FullCost, margin: Option<&Margin>, labour: Labour) -> ShownRecipeTile {
    let switch = labour_of(labour);
    let own = cost.total(switch);
    let unit = own.per_unit.unit();
    let unit_shown = shown_reference_unit(unit).to_string();
    let recipe_id = cost.recipe_id.to_string();
    let (Some(margin), Unit::Piece) = (margin, unit) else {
        let missing: Vec<ShownMissing> = own
            .missing
            .iter()
            .map(|cause| missing_of_a_recipe(cause, Some(cost.recipe_id)))
            .collect();
        let is_incomplete = !own.is_complete();
        let on_the_channel = if unit == Unit::Piece {
            TileOnAChannel::NotSold
        } else {
            TileOnAChannel::Base
        };
        let foot_shown = foot_of_the_missing(&missing).or_else(|| {
            (on_the_channel == TileOnAChannel::NotSold).then(|| NOT_SOLD_HERE.to_string())
        });
        return ShownRecipeTile {
            recipe_id,
            on_the_channel,
            cost_shown: at_least(
                shown_unit_price_amount(own.per_unit.amount()),
                is_incomplete,
            ),
            unit_shown,
            is_incomplete,
            rate: None,
            foot_shown,
            is_to_look_at: is_incomplete,
        };
    };
    let shown = shown_margin(margin, labour);
    let is_incomplete = !margin.full_cost.total(switch).is_complete();
    let rate_shown = if is_incomplete {
        "incomplet".to_string()
    } else {
        shown.rate_shown.clone().unwrap_or_default()
    };
    ShownRecipeTile {
        recipe_id,
        on_the_channel: TileOnAChannel::Sold,
        cost_shown: shown.full_cost_shown,
        unit_shown,
        is_incomplete,
        rate: Some(ShownRateOfATile {
            rate_shown,
            state: shown.state,
            rate_drawn: shown.rate_drawn,
            target_drawn: shown.target_drawn,
        }),
        foot_shown: foot_of_the_missing(&shown.missing),
        is_to_look_at: margin.is_to_look_at(switch),
    }
}

/// The tiles of every recipe on a channel, today at the venue, with labour or without it: those to
/// look at first (sold under the target, or incomplete, or without a VAT rate), then the others,
/// each in the order Recipes gives them. Every recipe and the products of the channel are read
/// once each, whatever their number. A channel none has is refused, and a station without a venue
/// yet when something is sold on it.
pub async fn list_recipe_tiles_on_channel_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    labour: Labour,
) -> Result<Vec<ShownRecipeTile>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let (recipes, articles) = (
        ports.costs.recipes_to_cost(),
        ports.costs.articles_to_cost(),
    );
    let products = ports.products_to_sell();
    let read = read_margins_on_channel(
        margin_ports!(ports, &recipes, &articles, &products),
        channel_id.into(),
        labour_of(labour),
    )
    .await
    .map_err(failure)?;
    let margins = read.map_err(|refusal| refused(&refusal))?;
    let costs = list_full_costs(full_cost_ports!(ports, &recipes, &articles))
        .await
        .map_err(failure)?;
    let tiles: Vec<ShownRecipeTile> = costs
        .iter()
        .map(|cost| {
            let margin = margins
                .iter()
                .find(|margin| margin.product() == Product::Recipe(cost.recipe_id));
            tile_of(cost, margin, labour)
        })
        .collect();
    let (mut to_look_at, others): (Vec<_>, Vec<_>) =
        tiles.into_iter().partition(|tile| tile.is_to_look_at);
    to_look_at.extend(others);
    Ok(to_look_at)
}

/// The Tauri commands of the full costs and the margins, each its operation on the Purchasing, the
/// Recipes and the venue settings of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        ErrorDto, Labour, ShownChannelOfAProduct, ShownFullCost, ShownMargin, ShownRecipeTile,
        SoldProduct,
    };
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The full cost of one recipe as its panel shows it, with labour or without it.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_full_cost(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        id: Uuid,
        labour: Labour,
    ) -> Result<ShownFullCost, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_full_cost_inner(&ports, id, labour).await
    }

    /// The full cost of every recipe, with labour or without it.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_full_costs(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        labour: Labour,
    ) -> Result<Vec<ShownFullCost>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_full_costs_inner(&ports, labour).await
    }

    /// The margins of one product on every channel, with labour or without it.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_margins_of_product(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        product: SoldProduct,
        labour: Labour,
    ) -> Result<Vec<ShownChannelOfAProduct>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_margins_of_product_inner(&ports, product, labour).await
    }

    /// The margins of every product of one channel, with labour or without it.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_margins_on_channel(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        labour: Labour,
    ) -> Result<Vec<ShownMargin>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_margins_on_channel_inner(&ports, channel_id, labour).await
    }

    /// The tiles of every recipe on one channel, with labour or without it.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_recipe_tiles_on_channel(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        labour: Labour,
    ) -> Result<Vec<ShownRecipeTile>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_recipe_tiles_on_channel_inner(&ports, channel_id, labour).await
    }
}
