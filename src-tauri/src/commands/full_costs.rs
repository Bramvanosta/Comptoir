//! The operations of the full costs and the margins (CPT-14.12): the full cost of one recipe and of
//! every recipe, the margins of one product on every channel and of every product of one channel,
//! and the tiles of every recipe on one channel, each of the parts counted as asked. Every
//! figure, state and sentence is written here, in the words of the mockups of M2; the interface
//! computes nothing. They write nothing.

use std::fmt::Display;

use comptoir_kernel::Refusal;
use comptoir_kernel::{
    AT_LEAST, Amount, BigInt, Duration, Ratio, Unit, drawn_bar, joined_in_french, listed_in_french,
    share_for_drawing, shown_amount, shown_by_reference_unit, shown_duration,
    shown_per_reference_unit, shown_percentage, shown_quantity, shown_reference_unit, shown_share,
    shown_unit_price_amount,
};
use comptoir_profitability::{
    self as profitability, ApplianceReading, ChannelCostPart, ChannelFullCost,
    ChannelFullCostCause, ChannelFullCostPorts, CostBeforeTheChannel, CostLine, CostReadFailure,
    CostsAtAnotherPrice, CostsAtAnotherPriceOutcome, CostsAtAnotherPriceRequest, Energy, FullCost,
    FullCostCause, FullCostPorts, Margin, MarginPorts, MarginState, MarginTotal, MaterialCost,
    MissingItem, MissingItemReason, PricesToChange, Product, ReadRecipeCostOutcome, RecipeId, Sale,
    SaleOutcome, VatRateOnAChannel, WorkSetting, list_full_costs, read_channels,
    read_costs_at_another_price, read_full_cost, read_margin_of_a_sale, read_margins_of_product,
    read_margins_on_channel,
};
use comptoir_purchasing::{ArticleReading, OfferReading};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::channels::{shown_rate, unknown_channel};
use super::costs::{missing_on_its_page, reason_said};
use super::recipe_draft::with_its_first_letter;
use super::steps::of_in_french;
use crate::contract::{
    CauseAction, CountedParts, DrawnShare, ErrorDto, ExactChannelOfAProduct, ExactFullCost,
    ExactFullCostPart, ExactMargin, FullCostPartKind, MarginStateShown, ProductKind,
    Ratio as ExactRatio, ShownCause, ShownChannelOfAProduct, ShownCup, ShownFullCost,
    ShownFullCostPart, ShownMargin, ShownMissing, ShownRateOfATile, ShownRecipeTile, SoldProduct,
    TileOfARecipe, TileOnAChannel, VenueSettingShown, WithExact, sentence_of,
};
use crate::profitability::{FullCostsPorts, VenueReadings};

/// The words before a margin whose cost misses something: it is at most that margin.
const AT_MOST: &str = "au plus";

/// The foot of the tile of a recipe a channel does not sell.
pub(super) const NOT_SOLD_HERE: &str = "Pas vendue ici";

/// The foot of the tile of a recipe at a station that has no channel yet.
pub(super) const ON_NO_CHANNEL: &str = "Sur aucun canal";

/// The foot of the tile of a recipe sold without a VAT rate, whose margin is not known.
pub(super) const NO_VAT_RATE: &str = "La TVA manque";

/// What the table of the cups says of a recipe without a working time.
const NO_WORKING_TIME: &str = "aucun";

/// What a tile whose cost misses something says where its rate is.
pub(super) const INCOMPLETE: &str = "incomplet";

/// What a setting of the venue missing is said with, after its name.
const SETTING_NOT_TYPED: &str = "r\u{E9}glage de l'\u{E9}tablissement, non saisi";

/// The note of a margin whose cost misses something.
const AT_MOST_NOTE: &str = "Marge au plus : le co\u{FB}t est incomplet.";

/// The note of a margin whose VAT rate is missing, so that it is not known.
const NO_VAT_RATE_NOTE: &str =
    "La TVA manque : saisissez-la sur le canal ou sur le produit pour conna\u{EE}tre la marge.";

/// What a bar says before a colon: a narrow space that never breaks, so that no line starts with it.
const BEFORE_A_COLON: &str = "\u{202F}:";

/// The percent a bar of rates is drawn on.
const PERCENT: i32 = 100;

/// What a part left out says after its detail, and what a total of the times says of it.
pub(super) const OUT_OF_THE_COST: &str = "hors du co\u{FB}t";

/// The parts counted of the wire in the words of Profitability.
pub(super) fn counted_of(counted_parts: CountedParts) -> profitability::CountedParts {
    profitability::CountedParts {
        labour: counted_parts.labour,
        energy: counted_parts.energy,
        workshop: counted_parts.workshop,
    }
}

/// What the parts counted leave out of a cost, in the order of the breakdown: `sans main
/// d'oeuvre`, `sans énergie`, `sans la part de l'atelier`, two of them joined by `ni` (`sans main
/// d'oeuvre ni énergie`), `matière seule` when none of the three is counted; none when every part
/// is.
pub(super) fn left_out_said(counted_parts: CountedParts) -> Option<String> {
    let left_out: Vec<&str> = [
        (counted_parts.labour, "main d'oeuvre"),
        (counted_parts.energy, "\u{E9}nergie"),
        (counted_parts.workshop, "la part de l'atelier"),
    ]
    .into_iter()
    .filter(|(is_counted, _)| !is_counted)
    .map(|(_, part)| part)
    .collect();
    match left_out.as_slice() {
        [] => None,
        [_, _, _] => Some("mati\u{E8}re seule".to_string()),
        parts => Some(format!("sans {}", parts.join(" ni "))),
    }
}

/// A read that failed, or inputs that cannot be costed, which only a store kept corrupted gives:
/// the database's failure, what it said written to the log.
pub(super) fn failure<E: Display>(failure: CostReadFailure<E>) -> ErrorDto {
    ErrorDto::database(failure)
}

/// A refusal of the reads of the margins as the typed error: a channel none has, on the argument
/// that names it, or a station without a venue yet.
pub(super) fn refused(refusal: &Refusal<SaleOutcome>) -> ErrorDto {
    match refusal.outcome {
        SaleOutcome::UnknownChannel => unknown_channel("channelId", &refusal.message),
        _ => ErrorDto::NoVenue {
            message: sentence_of(&refusal.message),
        },
    }
}

/// A figure written, after `au moins` when the cost it is part of misses something.
pub(super) fn at_least(shown: String, is_incomplete: bool) -> String {
    if is_incomplete {
        format!("{AT_LEAST} {shown}")
    } else {
        shown
    }
}

/// The longest working time a duration holds: 30 days.
const LONGEST_WORKING_TIME: i64 = 43_200;

/// A number of minutes, exact, rounded half up to the whole minute, as a time is shown: a time
/// under half a minute shows as a minute, one beyond 30 days as 30 days.
fn whole_minutes(minutes: &Ratio) -> Duration {
    let two = BigInt::from(2);
    let rounded =
        (minutes.numerator() * &two + minutes.denominator()) / (minutes.denominator() * &two);
    let rounded = i64::try_from(&rounded).unwrap_or(i64::MAX);
    Duration::of_minutes(rounded.clamp(1, LONGEST_WORKING_TIME), "a working time")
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
pub(super) fn missing_on_a_channel(cause: &ChannelFullCostCause, product: Product) -> ShownMissing {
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

/// How the line of an ingredient a cost misses asks for its article: pinned on one of its offers,
/// asking for one of its variants, or neither, costed at the preferred offer of the article.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    Offer,
    Variant,
    Article,
}

/// How the line that misses the item asks for its article, found down the lines of the material
/// cost by its article and its name, which names its variant: the article's preferred offer when
/// no line is found.
fn asked_of(material: &MaterialCost, item: &MissingItem) -> Asked {
    for line in &material.lines {
        let asked = match line {
            CostLine::Ingredient(line)
                if line.component.article_id == item.article.id
                    && line.name == item.article.name
                    && line.line_cost.is_err() =>
            {
                if line.component.offer_id.is_some() {
                    Asked::Offer
                } else if line.component.variant_id.is_some() {
                    Asked::Variant
                } else {
                    Asked::Article
                }
            }
            CostLine::Ingredient(_) => continue,
            CostLine::NestedRecipe(nested) => asked_of(&nested.nested_cost, item),
        };
        if asked != Asked::Article {
            return asked;
        }
    }
    Asked::Article
}

/// Why an article counts for nothing, as a line of the panel says it: the offer chosen without a
/// price, the variant asked without an offer, an article without an offer, so without a price, or
/// the reason of the material cost; then the nested recipes that lead to it, as the material cost
/// says them (`aucun prix (dans Pâte › Crème)`).
fn article_said(item: &MissingItem, asked: Asked) -> String {
    let reason = match (&item.reason, asked) {
        (MissingItemReason::NoPrice, Asked::Offer) => "offre sans prix",
        (MissingItemReason::NoOffer, Asked::Variant) => "aucune offre",
        (MissingItemReason::NoOffer, _) => "aucune offre, donc aucun prix",
        (reason, _) => reason_said(reason),
    };
    let said = missing_on_its_page(item).said_shown;
    let nested = said.strip_prefix(reason_said(&item.reason)).unwrap_or("");
    format!("{reason}{nested}")
}

/// What a setting of the venue is on the wire.
fn setting_shown(setting: WorkSetting) -> VenueSettingShown {
    match setting {
        WorkSetting::TargetHourlyRate => VenueSettingShown::TargetHourlyRate,
        WorkSetting::ProductionHours => VenueSettingShown::ProductionHours,
        WorkSetting::KwhPrice => VenueSettingShown::KwhPrice,
    }
}

/// A cause of the full cost of a recipe as a line of its panel says it, with what its button
/// leads to: the article by its name and why, to give it a price; the step by the name it holds
/// quoted and its number, its recipe when it is another, to link the name; the setting by its name,
/// to type it; no working time, which no button gives.
fn cause_of(cause: &FullCostCause, cost: &FullCost) -> ShownCause {
    match cause {
        FullCostCause::Article(item) => ShownCause {
            label_shown: item.article.name.clone(),
            detail_shown: article_said(item, asked_of(&cost.material, item)),
            action: CauseAction::GivePrice {
                article_id: item.article.id.to_string(),
            },
        },
        FullCostCause::NoWorkingTime => ShownCause {
            label_shown: "Temps de travail".to_string(),
            detail_shown: "aucune \u{E9}tape n'en a".to_string(),
            action: CauseAction::None,
        },
        FullCostCause::NameWithoutAnAppliance { step, .. } => ShownCause {
            label_shown: format!(
                "{}, \u{E9}tape {}",
                listed_in_french(&[&step.name]),
                step.number
            ),
            detail_shown: if step.recipe_id == cost.recipe_id {
                "appareil inconnu".to_string()
            } else {
                format!("appareil inconnu, dans {}", step.recipe_name)
            },
            action: CauseAction::Link {
                name: step.name.clone(),
            },
        },
        FullCostCause::MissingSetting(missing) => ShownCause {
            label_shown: setting_named(missing.setting).to_string(),
            detail_shown: SETTING_NOT_TYPED.to_string(),
            action: CauseAction::TypeSetting {
                setting: setting_shown(missing.setting),
            },
        },
    }
}

/// A count at the start of a sentence, in words up to ten (`Deux`), in figures after.
fn count_at_the_start(count: usize) -> String {
    const IN_WORDS: [&str; 9] = [
        "Deux", "Trois", "Quatre", "Cinq", "Six", "Sept", "Huit", "Neuf", "Dix",
    ];
    count
        .checked_sub(2)
        .and_then(|place| IN_WORDS.get(place))
        .map_or_else(|| count.to_string(), |word| (*word).to_string())
}

/// The sentence of the callout of an incomplete cost: what a setting missing leaves out of every
/// recipe, why an offer chosen or a variant asked counts for nothing, or how many things are
/// missing; `None` when nothing is.
fn incomplete_said(missing: &[FullCostCause], cost: &FullCost) -> Option<String> {
    let said = match missing {
        [] => return None,
        [FullCostCause::MissingSetting(setting)] => match setting.setting {
            WorkSetting::KwhPrice => {
                "Le prix du kWh manque : l'\u{E9}nergie de chaque recette n'est pas compt\u{E9}e."
            }
            WorkSetting::TargetHourlyRate => {
                "Le taux horaire cible manque : la main d'oeuvre de chaque recette n'est pas \
                 compt\u{E9}e."
            }
            WorkSetting::ProductionHours => {
                "Les heures de production manquent : la part de l'atelier de chaque recette n'est \
                 pas compt\u{E9}e."
            }
        }
        .to_string(),
        [FullCostCause::Article(item)] => match (&item.reason, asked_of(&cost.material, item)) {
            (MissingItemReason::NoPrice, Asked::Offer) => {
                "L'offre choisie n'a pas de prix : le co\u{FB}t ne prend jamais une autre offre \
                 \u{E0} sa place."
            }
            (MissingItemReason::NoOffer, Asked::Variant) => {
                "La variante demand\u{E9}e n'a aucune offre : le co\u{FB}t ne prend jamais une \
                 autre variante \u{E0} sa place."
            }
            _ => ONE_THING_MISSING,
        }
        .to_string(),
        [_] => ONE_THING_MISSING.to_string(),
        many => format!(
            "{} choses manquent pour un co\u{FB}t complet.",
            count_at_the_start(many.len())
        ),
    };
    Some(said)
}

/// The sentence of the callout of a cost that misses one thing, which its line names.
const ONE_THING_MISSING: &str = "Une chose manque pour un co\u{FB}t complet.";

/// The offers chosen and the variants asked on the lines of the recipe itself, said after the
/// material (`2 offres choisies sur la recette`), `None` when no line chooses one.
fn chosen_on_the_recipe(material: &MaterialCost) -> Option<String> {
    let (mut offers, mut variants) = (0_usize, 0_usize);
    for line in &material.lines {
        if let CostLine::Ingredient(line) = line {
            if line.component.offer_id.is_some() {
                offers += 1;
            } else if line.component.variant_id.is_some() {
                variants += 1;
            }
        }
    }
    let mut parts = Vec::new();
    match offers {
        0 => {}
        1 => parts.push("1 offre choisie".to_string()),
        _ => parts.push(format!("{offers} offres choisies")),
    }
    match variants {
        0 => {}
        1 => parts.push("1 variante demand\u{E9}e".to_string()),
        _ => parts.push(format!("{variants} variantes demand\u{E9}es")),
    }
    (!parts.is_empty()).then(|| format!("{} sur la recette", joined_in_french(&parts)))
}

/// What the material is made of: its batch at the offers kept, or, when it misses an article,
/// without the articles it misses, each name with a small first letter (`sans purée de
/// framboise`); then the offers chosen and the variants asked on the recipe.
fn material_said(material: &MaterialCost) -> String {
    let head = if material.missing.is_empty() {
        format!(
            "{} la fourn\u{E9}e, au prix des offres retenues",
            shown_amount(&material.total)
        )
    } else {
        let mut names: Vec<String> = Vec::new();
        for item in &material.missing {
            let name = with_its_first_letter(&item.article.name, char::to_lowercase);
            if !names.contains(&name) {
                names.push(name);
            }
        }
        format!("sans {}", joined_in_french(&names))
    };
    match chosen_on_the_recipe(material) {
        Some(chosen) => format!("{head}, {chosen}"),
        None => head,
    }
}

/// What the energy is made of: the price of the kWh missing; or without the steps whose name is
/// no appliance (`sans l'étape 3, dont l'appareil est inconnu`); or the appliances used, as typed.
fn energy_said(cost: &FullCost, missing: &[FullCostCause]) -> String {
    let energy = &cost.energy;
    if energy.price.is_none() {
        return "le prix du kWh manque".to_string();
    }
    let unknown: Vec<String> = missing
        .iter()
        .filter_map(|cause| match cause {
            FullCostCause::NameWithoutAnAppliance { step, .. } => {
                Some(if step.recipe_id == cost.recipe_id {
                    format!("l'\u{E9}tape {}", step.number)
                } else {
                    format!("l'\u{E9}tape {} de {}", step.number, step.recipe_name)
                })
            }
            _ => None,
        })
        .collect();
    match unknown.len() {
        0 => {}
        1 => {
            return format!(
                "sans {}, dont l'appareil est inconnu",
                joined_in_french(&unknown)
            );
        }
        _ => {
            return format!(
                "sans {}, dont les appareils sont inconnus",
                joined_in_french(&unknown)
            );
        }
    }
    let mut appliances = Vec::new();
    appliances_of(&energy.energy, &mut appliances);
    if appliances.is_empty() {
        "aucun appareil".to_string()
    } else {
        joined_in_french(&appliances)
    }
}

/// A detail of a part left out of the cost: `1 h 12 de travail, hors du coût`.
fn out_of_the_cost(detail: String, is_counted: bool) -> String {
    if is_counted {
        detail
    } else {
        format!("{detail}, {OUT_OF_THE_COST}")
    }
}

/// The parts of a full cost as the panel shows them, in their order, each part not counted with
/// `hors du coût` after its detail. A cost that misses something says what is already counted: the
/// material known, and the share of the workshop without the cost of the workshop named.
fn parts_of(cost: &FullCost, counted: profitability::CountedParts) -> Vec<ShownFullCostPart> {
    let total = cost.total(counted);
    let no_working_time = cost.labour.working_time.is_none();
    // Said only of a recipe whose steps have a working time.
    let duration = if no_working_time {
        String::new()
    } else {
        shown_duration(&whole_minutes(&cost.labour.working_time.minutes))
    };
    // A recipe without any working time misses it while labour or the workshop is counted.
    let time_missing = no_working_time && (counted.labour || counted.workshop);
    let per_unit = |amount: &Amount| shown_amount(cost.per_unit_of(amount).amount());

    let material = &cost.material;
    let material_incomplete = !material.missing.is_empty();
    let material_label = if material_incomplete {
        "Mati\u{E8}re connue"
    } else {
        part_named(FullCostPartKind::Material)
    };

    let rate = cost.labour.rate.as_ref();
    let labour_detail = if no_working_time {
        "aucun temps de travail".to_string()
    } else if !counted.labour {
        format!("{duration} de travail, {OUT_OF_THE_COST}")
    } else if let Some(rate) = rate {
        format!(
            "{duration} de travail \u{E0} {} de l'heure",
            shown_amount(rate.amount())
        )
    } else {
        format!("{duration} de travail, le taux horaire cible manque")
    };
    let labour_incomplete = time_missing || (counted.labour && rate.is_none());

    let energy = &cost.energy;
    let energy_detail = out_of_the_cost(energy_said(cost, &cost.causes.energy), counted.energy);
    let workshop = &cost.workshop;
    let workshop_detail = match &workshop.hourly_cost {
        Ok(hourly) if !no_working_time => {
            let at = format!(
                "{duration} \u{E0} {} de l'heure",
                shown_amount(hourly.per_hour())
            );
            if !counted.workshop {
                format!("{at}, {OUT_OF_THE_COST}")
            } else if total.is_complete() {
                format!("{at}, le co\u{FB}t de l'atelier")
            } else {
                at
            }
        }
        Ok(_) => "aucun temps de travail".to_string(),
        Err(_) => out_of_the_cost(
            "les heures de production manquent".to_string(),
            counted.workshop,
        ),
    };

    let rows = [
        (
            FullCostPartKind::Material,
            material_label,
            material_said(material),
            &material.total,
            true,
            material_incomplete,
        ),
        (
            FullCostPartKind::Labour,
            part_named(FullCostPartKind::Labour),
            labour_detail,
            &cost.labour.amount,
            counted.labour,
            labour_incomplete,
        ),
        (
            FullCostPartKind::Energy,
            part_named(FullCostPartKind::Energy),
            energy_detail,
            &energy.amount,
            counted.energy,
            counted.energy && !energy.missing.is_empty(),
        ),
        (
            FullCostPartKind::Workshop,
            part_named(FullCostPartKind::Workshop),
            workshop_detail,
            &workshop.amount,
            counted.workshop,
            (counted.workshop && workshop.hourly_cost.is_err()) || time_missing,
        ),
    ];
    let counted_amounts: Vec<Ratio> = rows
        .iter()
        .filter(|row| row.4)
        .map(|row| row.3.euros().clone())
        .collect();
    let mut drawn = drawn_bar(&counted_amounts, total.batch.euros()).map(Vec::into_iter);
    rows.into_iter()
        .map(|(part, label, detail, amount, is_counted, is_incomplete)| {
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
                label_shown: label.to_string(),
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

/// A full cost as the panel of its recipe shows it, of the parts counted.
fn shown_full_cost(cost: &FullCost, counted_parts: CountedParts) -> ShownFullCost {
    let switch = counted_of(counted_parts);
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
    let amount_shown = shown_unit_price_amount(total.per_unit.amount());
    let per_shown = shown_by_reference_unit(total.per_unit.unit());
    let batch_shown = at_least(shown_amount(&total.batch), is_incomplete);
    let yield_shown = shown_quantity(&cost.r#yield);
    ShownFullCost {
        recipe_id: cost.recipe_id.to_string(),
        counted_parts,
        left_out_shown: left_out_said(counted_parts),
        cost_shown: at_least(amount_shown.clone(), is_incomplete),
        batch_said: format!(
            "{batch_shown} la fourn\u{E9}e de {yield_shown}, avant les co\u{FB}ts de chaque canal."
        ),
        total_label_shown: if is_incomplete {
            format!("Au moins, {per_shown}")
        } else {
            with_its_first_letter(&per_shown, char::to_uppercase)
        },
        at_least_said: is_incomplete.then(|| format!("Au moins {amount_shown} {per_shown}")),
        incomplete_said: incomplete_said(&total.missing, cost),
        causes: total
            .missing
            .iter()
            .map(|cause| cause_of(cause, cost))
            .collect(),
        amount_shown,
        per_shown,
        batch_shown,
        yield_shown,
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
/// of the parts counted; the refusal of a recipe none has.
pub async fn read_full_cost_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    id: Uuid,
    counted_parts: CountedParts,
) -> Result<ShownFullCost, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    Ok(read_full_cost_with_exact_inner(ports, id, counted_parts)
        .await?
        .shown)
}

/// The full cost as `read_full_cost_inner` reads it, with the exact values of its total and its
/// parts beside it.
pub async fn read_full_cost_with_exact_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    id: Uuid,
    counted_parts: CountedParts,
) -> Result<WithExact<ShownFullCost, ExactFullCost>, ErrorDto>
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
    Ok(WithExact {
        shown: shown_full_cost(&cost, counted_parts),
        exact: exact_full_cost(&cost, counted_parts),
    })
}

/// The full cost a recipe not kept yet would have today at the venue, of the parts counted,
/// as its panel would show it (CPT-16.17, a recipe written whole asked by a request): the recipe
/// and its new articles, which have no offer, costed with the recipes it holds and the articles
/// kept, nothing written. Gives the full cost as the domain computes it and as it is shown; none
/// when the domain cannot compute it, a fault of the stores below the recipe, which a request
/// never causes.
pub(super) async fn full_cost_of_a_recipe_to_be<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    recipe: profitability::RecipeToCost,
    new_articles: Vec<profitability::ArticleToCost>,
    counted_parts: CountedParts,
) -> Result<Option<(FullCost, ShownFullCost)>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let id = recipe.id;
    let recipes = WithARecipeToBe {
        kept: ports.costs.recipes_to_cost(),
        recipe,
    };
    let articles = WithArticlesToBe {
        kept: ports.costs.articles_to_cost(),
        articles: new_articles,
    };
    let read = match read_full_cost(full_cost_ports!(ports, &recipes, &articles), id).await {
        Ok(read) => read,
        Err(CostReadFailure::Fault(_)) => return Ok(None),
        Err(reading) => return Err(failure(reading)),
    };
    let cost = read.map_err(|refusal| ErrorDto::database(refusal.message))?;
    let shown = shown_full_cost(&cost, counted_parts);
    Ok(Some((cost, shown)))
}

/// The recipes to cost, with a recipe not kept yet beside them.
struct WithARecipeToBe<K> {
    kept: K,
    recipe: profitability::RecipeToCost,
}

impl<K: profitability::RecipesToCost> profitability::RecipesToCost for WithARecipeToBe<K> {
    type Error = K::Error;

    async fn every_recipe_to_cost(&self) -> Result<Vec<profitability::RecipeToCost>, Self::Error> {
        let mut every = self.kept.every_recipe_to_cost().await?;
        every.push(self.recipe.clone());
        Ok(every)
    }

    async fn recipe_to_cost_with_every_recipe_below(
        &self,
        id: RecipeId,
    ) -> Result<Option<Vec<profitability::RecipeToCost>>, Self::Error> {
        if id != self.recipe.id {
            return self.kept.recipe_to_cost_with_every_recipe_below(id).await;
        }
        // The recipe to be and the recipes it holds, to any depth, each once: a fault of a recipe
        // it does not hold never reaches its cost.
        let mut below = vec![self.recipe.clone()];
        for component in &self.recipe.components {
            let profitability::ComponentToCost::Recipe(nested) = component else {
                continue;
            };
            let held = self
                .kept
                .recipe_to_cost_with_every_recipe_below(nested.recipe_id);
            for recipe in held.await?.unwrap_or_default() {
                if !below.iter().any(|kept| kept.id == recipe.id) {
                    below.push(recipe);
                }
            }
        }
        Ok(Some(below))
    }
}

/// The articles to cost, with articles not kept yet beside them.
struct WithArticlesToBe<K> {
    kept: K,
    articles: Vec<profitability::ArticleToCost>,
}

impl<K: profitability::ArticlesToCost> profitability::ArticlesToCost for WithArticlesToBe<K> {
    type Error = K::Error;

    async fn every_article_to_cost(
        &self,
    ) -> Result<Vec<profitability::ArticleToCost>, Self::Error> {
        let mut every = self.kept.every_article_to_cost().await?;
        every.extend(self.articles.iter().cloned());
        Ok(every)
    }
}

/// The exact values of a full cost of the parts counted: its batch, its reference quantity
/// and its four parts, in euros.
fn exact_full_cost(cost: &FullCost, counted_parts: CountedParts) -> ExactFullCost {
    let total = cost.total(counted_of(counted_parts));
    let part = |part: FullCostPartKind, amount: &Amount| ExactFullCostPart {
        part,
        batch: ExactRatio::of(amount.euros()),
        per_unit: ExactRatio::of(cost.per_unit_of(amount).amount().euros()),
    };
    ExactFullCost {
        batch: ExactRatio::of(total.batch.euros()),
        per_unit: ExactRatio::of(total.per_unit.amount().euros()),
        parts: vec![
            part(FullCostPartKind::Material, &cost.material.total),
            part(FullCostPartKind::Labour, &cost.labour.amount),
            part(FullCostPartKind::Energy, &cost.energy.amount),
            part(FullCostPartKind::Workshop, &cost.workshop.amount),
        ],
    }
}

/// The exact values of a margin of the parts counted.
pub(super) fn exact_margin(margin: &Margin, counted_parts: CountedParts) -> ExactMargin {
    let switch = counted_of(counted_parts);
    let cost = &margin.full_cost;
    let (before, _) = before_the_channel(cost, switch);
    let packaging = cost
        .channel_costs
        .parts
        .iter()
        .filter_map(|part| match part {
            ChannelCostPart::Packaging(part) => Some(&part.priced.cost),
            ChannelCostPart::FlatAmount(_) => None,
        })
        .fold(Amount::zero(), |sum, part| sum.plus(part));
    let flat_amount = cost.channel_costs.parts.iter().find_map(|part| match part {
        ChannelCostPart::FlatAmount(amount) => Some(ExactRatio::of(amount.euros())),
        ChannelCostPart::Packaging(_) => None,
    });
    let margin_total = margin.total(switch).ok();
    let figures = margin_total.as_ref();
    ExactMargin {
        price_including_tax: ExactRatio::of(margin.price_including_tax.euros()),
        vat_rate: margin.vat_rate.rate().map(ExactRatio::of),
        price_excluding_tax: margin
            .figures
            .as_ref()
            .ok()
            .map(|figures| ExactRatio::of(figures.price_excluding_tax.euros())),
        cost_before_the_channel: ExactRatio::of(before.euros()),
        packaging: ExactRatio::of(packaging.euros()),
        flat_amount,
        full_cost: ExactRatio::of(cost.total(switch).per_piece.euros()),
        margin: figures.map(|figures| ExactRatio::of(figures.margin.euros())),
        rate: figures.map(|figures| ExactRatio::of(&figures.rate)),
        minimum_price: figures
            .and_then(|figures| figures.minimum_price.as_ref())
            .map(|price| ExactRatio::of(price.euros())),
        target: margin.target.as_ref().map(ExactRatio::of),
    }
}

/// The full cost of every recipe, today at the venue, each as its panel shows it with labour or
/// without it, in the order Recipes gives them.
pub async fn list_full_costs_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    counted_parts: CountedParts,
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
        .map(|cost| shown_full_cost(cost, counted_parts))
        .collect())
}

/// A product of Profitability on the wire.
pub(super) fn sold_product(product: Product) -> SoldProduct {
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
pub(super) fn product_of(sold: SoldProduct) -> Product {
    match sold.kind {
        ProductKind::Recipe => Product::Recipe(sold.id.into()),
        ProductKind::Article => Product::Article(sold.id.into()),
    }
}

/// What a piece costs before the costs of its channel, of the parts counted, and whether it
/// misses something.
fn before_the_channel(
    cost: &ChannelFullCost,
    labour: profitability::CountedParts,
) -> (Amount, bool) {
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

/// What follows a price including tax: "TTC", left out at a venue not subject to VAT.
fn tax_of(margin: &Margin) -> &'static str {
    if margin.vat_rate == VatRateOnAChannel::NotSubjectToVat {
        ""
    } else {
        " TTC"
    }
}

/// The note of the minimum price of a margin: at the target from that price, the price it would
/// need, or why there is none; "TTC" left out at a venue not subject to VAT.
fn note_of(total: &MarginTotal, margin: &Margin) -> Option<String> {
    let target = margin.target.as_ref().map(|target| shown_rate(target).0);
    let tax = tax_of(margin);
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

/// A margin as its card and its row show it, of the parts counted.
pub(super) fn shown_margin(margin: &Margin, counted_parts: CountedParts) -> ShownMargin {
    let switch = counted_of(counted_parts);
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
    let margin_total = margin.total(switch).ok();
    let figures = margin_total.as_ref();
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
        counted_parts,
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
/// channels were created, of the parts counted: each channel with its target and the margin
/// of the product there, none where it is not sold. A product none has is sold nowhere. A station
/// without a venue yet is refused, when the product is sold.
pub async fn read_margins_of_product_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    product: SoldProduct,
    counted_parts: CountedParts,
) -> Result<Vec<ShownChannelOfAProduct>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let channels = read_margins_of_product_with_exact_inner(ports, product, counted_parts).await?;
    Ok(channels.into_iter().map(|channel| channel.shown).collect())
}

/// The margins of a product as `read_margins_of_product_inner` reads them, each channel with the
/// exact values of its target and of the margin of the product on it beside it.
pub async fn read_margins_of_product_with_exact_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    product: SoldProduct,
    counted_parts: CountedParts,
) -> Result<Vec<WithExact<ShownChannelOfAProduct, ExactChannelOfAProduct>>, ErrorDto>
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
        .map(|channel| {
            let margin = margins
                .iter()
                .find(|margin| margin.channel_id() == channel.id());
            WithExact {
                shown: ShownChannelOfAProduct {
                    channel_id: channel.id().to_string(),
                    name: channel.name().value().to_string(),
                    target_shown: channel
                        .target_margin_rate()
                        .map(|target| format!("Objectif {}", shown_rate(target).0)),
                    margin: margin.map(|margin| shown_margin(margin, counted_parts)),
                },
                exact: ExactChannelOfAProduct {
                    target: channel.target_margin_rate().map(ExactRatio::of),
                    margin: margin.map(|margin| exact_margin(margin, counted_parts)),
                },
            }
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
    counted_parts: CountedParts,
) -> Result<Vec<ShownMargin>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let margins = margins_on_channel(ports, channel_id, counted_parts).await?;
    Ok(margins
        .iter()
        .map(|margin| shown_margin(margin, counted_parts))
        .collect())
}

/// The margins of every product sold on a channel as the domain gives them, those to look at
/// first, of the parts counted for that order alone.
pub(super) async fn margins_on_channel<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    counted_parts: CountedParts,
) -> Result<Vec<Margin>, ErrorDto>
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
        counted_of(counted_parts),
    )
    .await
    .map_err(failure)?;
    read.map_err(|refusal| refused(&refusal))
}

/// The full costs and the margins with some offers at another price, today at the venue, as the
/// domain gives them (CPT-15.7), of the parts counted: an offer no article has refused as
/// `unknown_offer`, a station without a venue as `no_venue` when a recipe costed is sold.
pub(super) async fn costs_at_another_price<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    prices: PricesToChange,
    counted_parts: CountedParts,
) -> Result<CostsAtAnotherPrice, ErrorDto>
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
    let read = read_costs_at_another_price(
        margin_ports!(ports, &recipes, &articles, &products),
        CostsAtAnotherPriceRequest {
            prices,
            counted: counted_of(counted_parts),
        },
    )
    .await
    .map_err(failure)?;
    read.map_err(|refusal| {
        let message = sentence_of(&refusal.message);
        match refusal.outcome {
            CostsAtAnotherPriceOutcome::UnknownOffer => ErrorDto::UnknownOffer { message },
            CostsAtAnotherPriceOutcome::UnknownArticle => ErrorDto::UnknownArticle { message },
            CostsAtAnotherPriceOutcome::NoVenue => ErrorDto::NoVenue { message },
        }
    })
}

/// The margin of the sale given, kept nowhere, as the domain gives it (CPT-14.7): a product sold
/// on a channel at a price typed, with the VAT rate and the packaging typed. The refusals of a sale
/// are told by `refusal_of`.
pub(super) async fn margin_of_a_sale<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    sale: Sale,
    refusal_of: impl FnOnce(&Refusal<SaleOutcome>) -> ErrorDto,
) -> Result<Margin, ErrorDto>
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
    let read = read_margin_of_a_sale(margin_ports!(ports, &recipes, &articles, &products), sale)
        .await
        .map_err(failure)?;
    read.map_err(|refusal| refusal_of(&refusal))
}

/// The rate of a tile whose cost misses something, wherever it is: `incomplet`, in the state of an
/// incomplete margin, drawn on no bar.
fn incomplete_rate() -> ShownRateOfATile {
    ShownRateOfATile {
        rate_shown: INCOMPLETE.to_string(),
        state: MarginStateShown::Incomplete,
        rate_drawn: None,
        target_drawn: None,
    }
}

/// Where a margin stands against the target of its channel, as the bar of a tile says it after its
/// rate.
fn standing_said(state: MarginStateShown) -> &'static str {
    match state {
        MarginStateShown::Reached => "objectif atteint",
        MarginStateShown::Under => "sous l'objectif",
        MarginStateShown::Incomplete => "co\u{FB}t incomplet",
        MarginStateShown::NoTarget => "pas d'objectif sur ce canal",
        MarginStateShown::NoVatRate => "la TVA manque",
    }
}

/// What the bar of the tile of a recipe sold on a channel says, on two lines: its price as typed,
/// the channel, its full cost and its margin (`Vendue 6,90 € TTC sur Salon de thé, coût complet
/// 3,74 €, marge 2,53 €`), then its rate, the target of the channel and where the rate stands
/// (`Taux de marque 40,3 %, objectif 40 % : objectif atteint`). An incomplete cost says `au moins`
/// before the cost and `au plus` before the margin and the rate; without a VAT rate there is no
/// margin, and the rate is unknown (`Taux de marque inconnu, objectif 40 % : la TVA manque`).
fn margin_said(margin: &Margin, shown: &ShownMargin, channel: &str) -> String {
    let sold = format!(
        "Vendue {}{} sur {channel}, co\u{FB}t complet {}",
        shown.price_shown,
        tax_of(margin),
        shown.full_cost_shown
    );
    let at_most = shown
        .at_most_shown
        .as_deref()
        .map_or_else(String::new, |words| format!("{words} "));
    let target = margin.target.as_ref().map_or_else(String::new, |target| {
        format!(", objectif {}", shown_rate(target).0)
    });
    let standing = standing_said(shown.state);
    match (&shown.margin_shown, &shown.rate_shown) {
        (Some(margin_shown), Some(rate)) => format!(
            "{sold}, marge {at_most}{margin_shown}\n\
             Taux de marque {at_most}{rate}{target}{BEFORE_A_COLON} {standing}"
        ),
        _ => format!("{sold}\nTaux de marque inconnu{target}{BEFORE_A_COLON} {standing}"),
    }
}

/// Where a tile is when its recipe is not sold on the channel shown: not sold there, on no channel
/// at a station without one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChannelOfTheTiles {
    One,
    None,
}

/// The tile of a recipe on a channel: sold there, its full cost on the channel and its rate; not
/// sold there, or at a station without a channel, its own full cost; a base, its full cost per
/// kilogram or litre, no rate. An incomplete cost reads `incomplet` where the rate is, and its
/// foot what it misses first. A recipe sold has its price and what its bar says, with the name of
/// the channel.
fn tile_of(
    cost: &FullCost,
    sold: Option<(&Margin, &str)>,
    counted_parts: CountedParts,
    channel: ChannelOfTheTiles,
) -> ShownRecipeTile {
    let switch = counted_of(counted_parts);
    let own = cost.total(switch);
    let unit = own.per_unit.unit();
    let unit_shown = shown_reference_unit(unit).to_string();
    let per_shown = shown_per_reference_unit(unit);
    let recipe_id = cost.recipe_id.to_string();
    let (Some((margin, channel_name)), Unit::Piece) = (sold, unit) else {
        let missing: Vec<ShownMissing> = own
            .missing
            .iter()
            .map(|cause| missing_of_a_recipe(cause, Some(cost.recipe_id)))
            .collect();
        let is_incomplete = !own.is_complete();
        let on_the_channel = match (unit, channel) {
            (Unit::Piece, ChannelOfTheTiles::One) => TileOnAChannel::NotSold,
            (Unit::Piece, ChannelOfTheTiles::None) => TileOnAChannel::NoChannel,
            _ => TileOnAChannel::Base,
        };
        let foot_shown = foot_of_the_missing(&missing).or_else(|| match on_the_channel {
            TileOnAChannel::NotSold => Some(NOT_SOLD_HERE.to_string()),
            TileOnAChannel::NoChannel => Some(ON_NO_CHANNEL.to_string()),
            TileOnAChannel::Sold | TileOnAChannel::Base => None,
        });
        let amount_shown = shown_unit_price_amount(own.per_unit.amount());
        return ShownRecipeTile {
            recipe_id,
            on_the_channel,
            cost_shown: at_least(amount_shown.clone(), is_incomplete),
            amount_shown,
            per_shown,
            unit_shown,
            is_incomplete,
            sold_at_shown: None,
            margin_said: None,
            rate: is_incomplete.then(incomplete_rate),
            foot_shown,
            is_foot_a_warning: is_incomplete,
            is_to_look_at: is_incomplete,
        };
    };
    let shown = shown_margin(margin, counted_parts);
    let total = margin.full_cost.total(switch);
    let is_incomplete = !total.is_complete();
    let rate = if is_incomplete {
        Some(incomplete_rate())
    } else {
        shown.rate_shown.clone().map(|rate_shown| ShownRateOfATile {
            rate_shown,
            state: shown.state,
            rate_drawn: shown.rate_drawn.clone(),
            target_drawn: shown.target_drawn.clone(),
        })
    };
    let sold_at_shown = format!("Vendue {}{}", shown.price_shown, tax_of(margin));
    let said = margin_said(margin, &shown, channel_name);
    // A sale without a VAT rate has no margin to show: its foot says what it misses.
    let foot_shown = foot_of_the_missing(&shown.missing)
        .or_else(|| (shown.state == MarginStateShown::NoVatRate).then(|| NO_VAT_RATE.to_string()));
    ShownRecipeTile {
        recipe_id,
        on_the_channel: TileOnAChannel::Sold,
        cost_shown: shown.full_cost_shown,
        amount_shown: shown_amount(&total.per_piece),
        per_shown,
        unit_shown,
        is_incomplete,
        sold_at_shown: Some(sold_at_shown),
        margin_said: Some(said),
        is_foot_a_warning: foot_shown.is_some(),
        rate,
        foot_shown,
        is_to_look_at: margin.is_to_look_at(switch),
    }
}

/// The tiles to look at first, then the others, each in the order they were given.
fn to_look_at_first(tiles: Vec<ShownRecipeTile>) -> Vec<ShownRecipeTile> {
    let (mut to_look_at, others): (Vec<_>, Vec<_>) =
        tiles.into_iter().partition(|tile| tile.is_to_look_at);
    to_look_at.extend(others);
    to_look_at
}

/// The full cost of every recipe today at the venue, and their margins on the channel shown, none
/// at a station without a channel, of the parts counted: what the list of recipes shows, its
/// tiles and the table of the cups of a category (CPT-14.14), read once. The name of the channel
/// shown is the one its bars say.
pub(super) struct CostsOfTheList {
    costs: Vec<FullCost>,
    margins: Vec<Margin>,
    channel: ChannelOfTheTiles,
    channel_name: String,
    counted_parts: CountedParts,
}

impl CostsOfTheList {
    /// The margin of a recipe on the channel shown and the name of the channel, none where it is
    /// not sold.
    fn margin_of(&self, recipe_id: RecipeId) -> Option<(&Margin, &str)> {
        self.margins
            .iter()
            .find(|margin| margin.product() == Product::Recipe(recipe_id))
            .map(|margin| (margin, self.channel_name.as_str()))
    }

    fn tile_of(&self, cost: &FullCost) -> ShownRecipeTile {
        tile_of(
            cost,
            self.margin_of(cost.recipe_id),
            self.counted_parts,
            self.channel,
        )
    }

    /// The tiles of every recipe: those to look at first (sold under the target, or incomplete,
    /// or without a VAT rate), then the others, each in the order Recipes gives them.
    pub(super) fn tiles(&self) -> Vec<ShownRecipeTile> {
        to_look_at_first(self.costs.iter().map(|cost| self.tile_of(cost)).collect())
    }

    /// The table "Ce qu'il y a dans une tasse" of the recipes given, in their order, one the costs
    /// do not hold left out: each with what is in it, its material per cup, its working time, its
    /// full cost and its rate as its tile writes them, and its price including tax on the channel
    /// shown, or why it has none there.
    pub(super) fn cups(&self, recipes: &[&TileOfARecipe]) -> Vec<ShownCup> {
        recipes
            .iter()
            .filter_map(|recipe| {
                let cost = self
                    .costs
                    .iter()
                    .find(|cost| cost.recipe_id.to_string() == recipe.id)?;
                let tile = self.tile_of(cost);
                let material = &cost.material;
                let working_time = &cost.labour.working_time;
                let price_shown = match (self.margin_of(cost.recipe_id), tile.on_the_channel) {
                    (Some((margin, _)), _) => shown_amount(&margin.price_including_tax),
                    (None, TileOnAChannel::NoChannel) => ON_NO_CHANNEL.to_string(),
                    (None, _) => NOT_SOLD_HERE.to_string(),
                };
                Some(ShownCup {
                    recipe_id: recipe.id.clone(),
                    name: recipe.name.clone(),
                    icon: recipe.icon.clone(),
                    in_it_shown: in_the_cup(material),
                    material_shown: at_least(
                        shown_amount(cost.per_unit_of(&material.total).amount()),
                        !material.missing.is_empty(),
                    ),
                    working_time_shown: if working_time.is_none() {
                        NO_WORKING_TIME.to_string()
                    } else {
                        shown_duration(&whole_minutes(&working_time.minutes))
                    },
                    full_cost_shown: at_least(tile.amount_shown, tile.is_incomplete),
                    price_shown,
                    rate: tile.rate,
                })
            })
            .collect()
    }
}

/// What a cup holds, as its line of the table says it: each component counted in its cost, in
/// their order, its quantity then its name with a small first letter (`4 g de thé vert en vrac,
/// 5 g de sucre semoule`), a component on demand left out as the cost leaves it out.
fn in_the_cup(material: &MaterialCost) -> String {
    material
        .lines
        .iter()
        .filter(|line| !line.is_on_demand())
        .map(|line| {
            let (quantity, name) = match line {
                CostLine::Ingredient(line) => (&line.component.quantity_bought, &line.name),
                CostLine::NestedRecipe(line) => (&line.component.quantity, &line.name),
            };
            format!(
                "{} {}",
                shown_quantity(quantity),
                of_in_french(&with_its_first_letter(name, char::to_lowercase))
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The full cost of every recipe today at the venue and their margins on the channel given, or
/// none at a station without a channel, of the parts counted, the channel given by its
/// identifier and its name. Every recipe and the products of the channel are read once each,
/// whatever their number. A channel none has is refused, and a station without a venue yet when
/// something is sold on it.
pub(super) async fn costs_of_the_list<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel: Option<(Uuid, &str)>,
    counted_parts: CountedParts,
) -> Result<CostsOfTheList, ErrorDto>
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
    let channel_name = channel.map_or_else(String::new, |(_, name)| name.to_string());
    let (margins, channel) = match channel {
        Some((channel_id, _)) => {
            let products = ports.products_to_sell();
            let read = read_margins_on_channel(
                margin_ports!(ports, &recipes, &articles, &products),
                channel_id.into(),
                counted_of(counted_parts),
            )
            .await
            .map_err(failure)?;
            (
                read.map_err(|refusal| refused(&refusal))?,
                ChannelOfTheTiles::One,
            )
        }
        None => (Vec::new(), ChannelOfTheTiles::None),
    };
    let costs = list_full_costs(full_cost_ports!(ports, &recipes, &articles))
        .await
        .map_err(failure)?;
    Ok(CostsOfTheList {
        costs,
        margins,
        channel,
        channel_name,
        counted_parts,
    })
}

/// The tiles of every recipe on the channel given, or at a station without a channel when none is
/// given by its identifier and its name, today at the venue, of the parts counted: what the
/// list of recipes shows.
pub(super) async fn tiles_of_every_recipe<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel: Option<(Uuid, &str)>,
    counted_parts: CountedParts,
) -> Result<Vec<ShownRecipeTile>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    Ok(costs_of_the_list(ports, channel, counted_parts)
        .await?
        .tiles())
}

/// The tiles of every recipe on a channel, today at the venue, of the parts counted: those to
/// look at first (sold under the target, or incomplete, or without a VAT rate), then the others,
/// each in the order Recipes gives them. Every recipe and the products of the channel are read
/// once each, whatever their number, and the channels once more, for the name the bars say. A
/// channel none has is refused, and a station without a venue yet when something is sold on it.
pub async fn list_recipe_tiles_on_channel_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    counted_parts: CountedParts,
) -> Result<Vec<ShownRecipeTile>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let channels = read_channels(ports.venue)
        .await
        .map_err(ErrorDto::database)?;
    // A channel none has has no name: the read of its margins refuses it.
    let name = channels
        .iter()
        .find(|channel| Uuid::from(channel.id()) == channel_id)
        .map_or("", |channel| channel.name().value());
    Ok(
        costs_of_the_list(ports, Some((channel_id, name)), counted_parts)
            .await?
            .tiles(),
    )
}

/// The Tauri commands of the full costs and the margins, each its operation on the Purchasing, the
/// Recipes and the venue settings of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        CountedParts, ErrorDto, ShownChannelOfAProduct, ShownFullCost, ShownMargin,
        ShownRecipeTile, SoldProduct,
    };
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The full cost of one recipe as its panel shows it, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_full_cost(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        id: Uuid,
        counted_parts: CountedParts,
    ) -> Result<ShownFullCost, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_full_cost_inner(&ports, id, counted_parts).await
    }

    /// The full cost of every recipe, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_full_costs(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        counted_parts: CountedParts,
    ) -> Result<Vec<ShownFullCost>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_full_costs_inner(&ports, counted_parts).await
    }

    /// The margins of one product on every channel, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_margins_of_product(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        product: SoldProduct,
        counted_parts: CountedParts,
    ) -> Result<Vec<ShownChannelOfAProduct>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_margins_of_product_inner(&ports, product, counted_parts).await
    }

    /// The margins of every product of one channel, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_margins_on_channel(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        counted_parts: CountedParts,
    ) -> Result<Vec<ShownMargin>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_margins_on_channel_inner(&ports, channel_id, counted_parts).await
    }

    /// The tiles of every recipe on one channel, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_recipe_tiles_on_channel(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        counted_parts: CountedParts,
    ) -> Result<Vec<ShownRecipeTile>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_recipe_tiles_on_channel_inner(&ports, channel_id, counted_parts).await
    }
}

#[cfg(test)]
mod tests {
    use comptoir_kernel::{Quantity, Ratio, Unit};
    use comptoir_profitability::{
        ComponentToCost, NestedRecipeToCost, RecipeToCost, RecipesToCost,
    };
    use uuid::Uuid;

    use super::{RecipeId, WithARecipeToBe};

    fn recipe(number: u128, components: Vec<ComponentToCost>) -> RecipeToCost {
        RecipeToCost {
            id: Uuid::from_u128(number).into(),
            name: format!("Recette exemple {number}"),
            r#yield: Quantity::of(Ratio::parse("1").expect("a ratio"), Unit::Kilogram),
            components,
            steps: Vec::new(),
        }
    }

    fn holding(number: u128) -> ComponentToCost {
        ComponentToCost::Recipe(NestedRecipeToCost {
            id: Uuid::from_u128(1000 + number).into(),
            recipe_id: Uuid::from_u128(number).into(),
            quantity: Quantity::of(Ratio::parse("1").expect("a ratio"), Unit::Kilogram),
            on_demand: false,
        })
    }

    /// The recipes kept: 2 holds 3, and 4, which nothing holds, is answered with a recipe it
    /// names that no store has, a fault of the stores.
    struct Kept;

    impl RecipesToCost for Kept {
        type Error = String;

        async fn every_recipe_to_cost(&self) -> Result<Vec<RecipeToCost>, String> {
            Ok(vec![
                recipe(2, vec![holding(3)]),
                recipe(3, Vec::new()),
                recipe(4, vec![holding(99)]),
            ])
        }

        async fn recipe_to_cost_with_every_recipe_below(
            &self,
            id: RecipeId,
        ) -> Result<Option<Vec<RecipeToCost>>, String> {
            Ok((id == Uuid::from_u128(2).into())
                .then(|| vec![recipe(2, vec![holding(3)]), recipe(3, Vec::new())]))
        }
    }

    /// CPT-16.17: the recipe to be is costed with the recipes it holds alone, so that a fault of a
    /// recipe it does not hold never reaches its cost.
    #[tokio::test]
    async fn a_recipe_to_be_is_costed_with_the_recipes_it_holds_alone() {
        let to_be = WithARecipeToBe {
            kept: Kept,
            recipe: recipe(1, vec![holding(2)]),
        };

        let below = to_be
            .recipe_to_cost_with_every_recipe_below(Uuid::from_u128(1).into())
            .await
            .expect("the read")
            .expect("the recipe to be");

        let ids: Vec<Uuid> = below.iter().map(|recipe| Uuid::from(recipe.id)).collect();
        assert_eq!(
            ids,
            [1, 2, 3].map(Uuid::from_u128),
            "the recipe to be, then what it holds"
        );
    }
}
