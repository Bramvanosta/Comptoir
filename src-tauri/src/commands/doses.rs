//! The operations of a change of the unit an article is dosed in (CPT-6): its preview and the
//! change, on the use cases of Purchasing (`preview_article_dose`, `change_article_dose`). What
//! follows in the recipes and the packaging is composed by the app crate
//! (`WhatFollowsADoseInTheContexts`), and what the change does to the costs is Profitability's
//! (`PricesToChange::ArticleDosedAgain`). Every name, number and sentence is written here, in the
//! words of the mockups `Dosage-convertit`, `Dosage-poids-manquant`, `Dosage-bloque` and
//! `Dosage-fait`, and every refusal said in French on the field it is about. The preview writes
//! nothing and takes no lock of writing.

use std::fmt::Display;

use comptoir_kernel::{
    BEFORE_A_COLON, Quantity, Refusal, Unit, joined_in_french, shown_amount, shown_day,
    shown_quantity, shown_quantity_value, shown_unit,
};
use comptoir_profitability::{
    ApplianceReading, ComponentAtAnotherQuantity, OfferAtAnotherUnitPrice, PricesToChange, Product,
    RecipeAtAnotherPrice,
};
use comptoir_purchasing::{
    self as purchasing, ArticleDose, ArticleDoseOutcome, ArticleDoseReading, ArticleReading,
    ArticleSales, ChangeArticleDoseOutcome, ChangeArticleDosePorts, ChangeArticleDoseRequest,
    DoseAsked, DoseRow, Fate, InvoiceLineDosed, ListedOffer, OfferReading,
    PreviewArticleDoseRequest, ValuesGiven, WeightField, WhatFollowsADose, as_the_variant_of,
    change_article_dose, invoice_lines_after_the_dose, preview_article_dose, unit_price_of,
};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::full_costs::costs_at_another_price;
use super::input::{typed_number, typed_quantity};
use super::moves::unit_price_shown;
use super::offer_comparison::per_unit_shown;
use super::offers::{offers_and_variants_of_article, shown_pack, starting_a_sentence};
use super::supplier_report::pack_priced;
use crate::contract::{
    ArticleDoseTyped, ChannelsNamed, Conversion, CountedParts, DoseRowFate, DoseRowKind, ErrorDto,
    Named, ShownArticleDose, ShownArticleDosed, ShownDoseBlock, ShownDoseChange, ShownDoseInvoice,
    ShownDoseNotice, ShownDoseRow, ShownDoseWeight, ShownWeight,
};
use crate::profitability::{FullCostsPorts, VenueReadings, price_to_cost};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

// The fields a refusal is about, as the commands name their arguments.
const UNIT: &str = "unit";
const PIECE_WEIGHT: &str = "pieceWeight";
const LITRE_WEIGHT: &str = "litreWeight";
const VALUES: &str = "values";

/// What the sheet says when every row still converts.
const CONVERTS_AS_TYPED: &str = "Ce qui se convertit reste tel que tu l'as saisi.";

/// What "Ce que ça change" says when no cost changes.
const NO_COST_CHANGES: &str =
    "Aucun co\u{FB}t ne change\u{202F}: chaque quantit\u{E9} garde son poids.";

/// The label of the line of the price of the preferred offer.
const PREFERRED_PRICE: &str = "Prix de l'offre retenue";

/// What a row left without a value makes of a cost, and of a packaging, which the change refuses.
const COST_INCOMPLETE: &str = "co\u{FB}t incomplet";
const TO_GIVE: &str = "\u{E0} donner pour doser";

/// The tag of a row that converts.
const CONVERTS: &str = "se convertit";

/// The unit a person asks, with its words: `pièces` after a number and in a title.
pub(super) fn units_said(unit: Unit) -> &'static str {
    match unit {
        Unit::Gram => "grammes",
        Unit::Kilogram => "kilogrammes",
        Unit::Millilitre => "millilitres",
        Unit::Litre => "litres",
        Unit::Piece => "pi\u{E8}ces",
    }
}

/// The dose a request keeps as the tool sent it, read again; none when it is not one.
pub(super) fn dose_of_a_request(dose: &serde_json::Value) -> Option<ArticleDoseTyped> {
    serde_json::from_value(dose.clone()).ok()
}

/// The unit a change of dose kept by a request asks; none when it is not one.
pub(super) fn unit_of_a_dose_asked(dose: &serde_json::Value) -> Option<Unit> {
    dose_of_a_request(dose).map(|typed| typed.unit.into())
}

/// The word of a unit after a value typed in it, in the plural: `pièces`, `g`, `l`.
fn unit_after_a_value(unit: Unit) -> String {
    shown_unit(&Quantity::of(comptoir_kernel::Ratio::of(2, 1), unit)).to_string()
}

/// What a person asks, read: the dose typed in the domain's words, or its refusal on its field.
pub(super) fn dose_asked(typed: &ArticleDoseTyped) -> Result<DoseAsked, ErrorDto> {
    let weight = |field: &str, typed: Option<&crate::contract::TypedQuantity>| {
        typed
            .filter(|typed| !typed.value.trim().is_empty())
            .map(|typed| typed_quantity(field, typed))
            .transpose()
    };
    let mut values = Vec::new();
    for value in &typed.values {
        if value.value.trim().is_empty() {
            continue;
        }
        let id: Uuid = value
            .id
            .parse()
            .map_err(|_| ErrorDto::invalid_input(VALUES, "a row is named by its identifier"))?;
        let row = match value.kind {
            DoseRowKind::Offer => DoseRow::Offer(id.into()),
            DoseRowKind::Component => DoseRow::Component(id.into()),
            DoseRowKind::Packaging => DoseRow::Packaging(id.into()),
        };
        values.push((row, typed_number(&value.id, &value.value)?));
    }
    Ok(DoseAsked {
        unit: typed.unit.into(),
        piece_weight: weight(PIECE_WEIGHT, typed.piece_weight.as_ref())?,
        litre_weight: weight(LITRE_WEIGHT, typed.litre_weight.as_ref())?,
        given: ValuesGiven { values },
    })
}

/// The field of a row, its identifier.
fn row_field(row: DoseRow) -> String {
    match row {
        DoseRow::Offer(id) => id.to_string(),
        DoseRow::Component(id) => id.to_string(),
        DoseRow::Packaging(id) => id.to_string(),
    }
}

/// The refusal of a change of dose, in French on its field.
pub(super) fn dose_refused(refusal: Refusal<ChangeArticleDoseOutcome>) -> ErrorDto {
    let message = refusal.message;
    match refusal.outcome {
        ChangeArticleDoseOutcome::UnknownArticle => ErrorDto::UnknownArticle {
            message: crate::contract::sentence_of(&message),
        },
        ChangeArticleDoseOutcome::PackagingWithoutAValue { packaging } => {
            let field = packaging
                .first()
                .map_or_else(|| VALUES.to_string(), ToString::to_string);
            ErrorDto::invalid_input(field, &message)
        }
        ChangeArticleDoseOutcome::Dose(outcome) => match outcome {
            ArticleDoseOutcome::SameUnit => ErrorDto::invalid_input(UNIT, &message),
            ArticleDoseOutcome::InvalidWeight { field } => {
                let field = match field {
                    WeightField::PieceWeight => PIECE_WEIGHT,
                    WeightField::LitreWeight => LITRE_WEIGHT,
                };
                ErrorDto::invalid_input(field, &message)
            }
            ArticleDoseOutcome::ArticleSold { channels } => ErrorDto::ArticleSold {
                message: crate::contract::sentence_of(&message),
                data: ChannelsNamed::of(
                    channels
                        .iter()
                        .map(|channel| (channel.id.to_string(), channel.name.as_str())),
                ),
            },
            ArticleDoseOutcome::InvalidValue { row }
            | ArticleDoseOutcome::ValueNotAsked { row } => {
                ErrorDto::invalid_input(row_field(row), &message)
            }
        },
    }
}

/// What dosing an article in another unit would change, written nowhere and read outside any
/// write unit, as the sheet "Doser … en …" shows it: the weights the change needs, each offer, line
/// of a recipe and packaging with what becomes of it, the price of the preferred offer before and
/// after, the recipes whose cost would be incomplete, or, for an article sold on a channel that
/// would leave pieces, what blocks it (Q-1102). Another refusal is said in French on its field.
pub async fn preview_article_dose_inner<U, A, R, C, E, P, RR, I, AA, V>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    costs: &FullCostsPorts<'_, P, RR, I, AA, V, E>,
    article_id: Uuid,
    typed: ArticleDoseTyped,
    counted_parts: CountedParts,
) -> Result<ShownArticleDose, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: ArticleDoseReading<Error = E>,
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    RR: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    AA: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let asked = dose_asked(&typed)?;
    let request = PreviewArticleDoseRequest {
        article_id: article_id.into(),
        asked: asked.clone(),
    };
    let previewed = preview_article_dose(ports.uses_reading, request)
        .await
        .map_err(ErrorDto::database)?;
    let dose = match previewed {
        Ok(dose) => dose,
        Err(Refusal {
            outcome: ChangeArticleDoseOutcome::Dose(ArticleDoseOutcome::ArticleSold { channels }),
            ..
        }) => return blocked(ports, costs, article_id, asked.unit, &channels).await,
        Err(refusal) => return Err(dose_refused(refusal)),
    };
    let listed = offers_and_variants_of_article(ports, article_id).await?;
    let variants: Vec<purchasing::Variant> = listed
        .variants
        .iter()
        .map(|listed| listed.variant.clone())
        .collect();
    let after_prices = offers_after(&dose, &listed.offers, &variants);
    let prices = PricesToChange::ArticleDosedAgain {
        article: article_id.into(),
        offers: after_prices
            .iter()
            .map(|(id, price)| OfferAtAnotherUnitPrice {
                offer_id: Uuid::from(*id).into(),
                price: price_to_cost(price),
            })
            .collect(),
        conversions: dose.after.conversions(),
        variants: variants
            .iter()
            .map(|variant| {
                (
                    Uuid::from(variant.id()).into(),
                    dose.after.as_its_variant(variant).conversions(),
                )
            })
            .collect(),
        quantities: dose
            .components
            .iter()
            .filter(|dosed| dosed.fate.is_rewritten())
            .map(|dosed| ComponentAtAnotherQuantity {
                component_id: Uuid::from(dosed.component.id).into(),
                quantity: dosed.quantity.clone(),
            })
            .collect(),
    };
    let recipes = costs_at_another_price(costs, prices, counted_parts)
        .await?
        .recipes;
    let (invoices, invoices_said) =
        invoices_shown(ports.unit, &dose, units_said(asked.unit)).await?;
    Ok(ShownArticleDose {
        invoices,
        invoices_said,
        ..dose_shown(&dose, &asked, &listed.offers, &after_prices, &recipes)
    })
}

/// The unit price each offer of the article gives once dosed again, in the order of the offers
/// listed: each offer as the article of its variant converts it.
fn offers_after(
    dose: &ArticleDose,
    listed: &[ListedOffer],
    variants: &[purchasing::Variant],
) -> Vec<(purchasing::OfferId, purchasing::ArticleUnitPrice)> {
    listed
        .iter()
        .filter_map(|read| {
            let dosed = dose
                .offers
                .iter()
                .find(|dosed| dosed.after.id() == read.offer.id())?;
            let article = as_the_variant_of(&dose.after, &dosed.after, variants);
            let price = unit_price_of(&article, Some(&dosed.after), read.current_price.as_ref());
            Some((dosed.after.id(), price))
        })
        .collect()
}

/// The sheet of a change of dose, its rows, its weights and what it changes.
fn dose_shown(
    dose: &ArticleDose,
    asked: &DoseAsked,
    listed: &[ListedOffer],
    after_prices: &[(purchasing::OfferId, purchasing::ArticleUnitPrice)],
    recipes: &[RecipeAtAnotherPrice],
) -> ShownArticleDose {
    let name = dose.before.name().value();
    let unit = asked.unit;
    let units = units_said(unit);
    let offers: Vec<ShownDoseRow> = listed
        .iter()
        .filter_map(|read| {
            let dosed = dose
                .offers
                .iter()
                .find(|dosed| dosed.before.id() == read.offer.id())?;
            let pack = match &read.current_price {
                Some(price) => pack_priced(price.amount(), dosed.before.pack()),
                None => shown_pack(dosed.before.pack()),
            };
            Some(row_shown(
                DoseRowKind::Offer,
                dosed.before.id().to_string(),
                read.supplier_name.value().to_string(),
                starting_a_sentence(&pack),
                &dosed.fate,
                (unit, COST_INCOMPLETE),
                None,
            ))
        })
        .collect();
    let component_rows: Vec<ShownDoseRow> = dose
        .components
        .iter()
        .map(|dosed| {
            let component = &dosed.component;
            row_shown(
                DoseRowKind::Component,
                component.id.to_string(),
                component.recipe_name.clone(),
                shown_quantity(&component.quantity),
                &dosed.fate,
                (unit, COST_INCOMPLETE),
                Some(component.recipe_id.to_string()),
            )
        })
        .collect();
    let packaging: Vec<ShownDoseRow> = dose
        .packaging
        .iter()
        .map(|dosed| {
            let packaging = &dosed.packaging;
            let held = Quantity::of(packaging.quantity_per_piece.clone(), dose.before.unit());
            row_shown(
                DoseRowKind::Packaging,
                packaging.id.to_string(),
                packaging.product.clone(),
                format!(
                    "Sur {}, {} par pi\u{E8}ce vendue",
                    packaging.channel.name,
                    shown_quantity(&held)
                ),
                &dosed.fate,
                (unit, TO_GIVE),
                None,
            )
        })
        .collect();
    let incomplete = incomplete_notice(dose, recipes, units);
    let changed: Vec<&RecipeAtAnotherPrice> = recipes
        .iter()
        .filter(|recipe| recipe.before.per_unit != recipe.after.per_unit)
        .collect();
    let mut changes: Vec<ShownDoseChange> = preferred_price_change(listed, after_prices)
        .into_iter()
        .collect();
    // A cost made incomplete is said by the notice, every other cost changed by its line.
    if incomplete.is_none() {
        changes.extend(changed.iter().map(|recipe| ShownDoseChange {
            label: recipe.name.clone(),
            before: Some(cost_shown(&recipe.before)),
            value: cost_shown(&recipe.after),
        }));
    }
    let changes_said = changed.is_empty().then(|| NO_COST_CHANGES.to_string());
    let packaging_left = !dose.packaging_without_a_value().is_empty();
    ShownArticleDose {
        article_id: dose.before.id().to_string(),
        unit: unit.into(),
        title: format!("Doser {name} en {units}"),
        text: CONVERTS_AS_TYPED.to_string(),
        action: format!("Doser en {units}"),
        weights: weights_shown(dose, asked),
        offers,
        recipes: component_rows,
        packaging,
        invoices: Vec::new(),
        invoices_said: None,
        changes,
        changes_said,
        incomplete,
        blocked: None,
        can_dose: !packaging_left,
    }
}

/// The invoices still to review that hold the article, as the sheet names them once the dose is
/// changed (CPT-6, decided by Bram on 2026-12-23), the earliest first, and the sentence under
/// them, `None` for none: each stays to review, its line checked again at its recording.
async fn invoices_shown<U, E>(
    unit: &U,
    dose: &ArticleDose,
    units: &str,
) -> Result<(Vec<ShownDoseInvoice>, Option<String>), ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let invoices = unit
        .invoices_to_review_holding(dose.before.id())
        .await
        .map_err(ErrorDto::database)?;
    let lines = invoice_lines_after_the_dose(dose, &invoices);
    let mut held: Vec<&purchasing::Invoice> = invoices
        .iter()
        .filter(|invoice| lines.iter().any(|line| line.invoice_id == invoice.id()))
        .collect();
    held.sort_by_key(|invoice| {
        (
            invoice.date().map(ToString::to_string),
            invoice.id().to_string(),
        )
    });
    let mut shown = Vec::new();
    for invoice in held {
        let supplier = match invoice.supplier_id() {
            Some(id) => unit.find_supplier(id).await.map_err(ErrorDto::database)?,
            None => None,
        };
        let mut said = vec![supplier.map_or_else(
            || "Fournisseur \u{E0} choisir".to_string(),
            |supplier| supplier.name().value().to_string(),
        )];
        said.extend(invoice.date().map(shown_day));
        let of_the_invoice: Vec<&InvoiceLineDosed> = lines
            .iter()
            .filter(|line| line.invoice_id == invoice.id())
            .collect();
        let missing = of_the_invoice.iter().find_map(|line| line.missing.as_ref());
        let becomes = match missing {
            None if of_the_invoice.len() == 1 => format!("Sa ligne se compte en {units}."),
            None => format!(
                "Ses {} lignes se comptent en {units}.",
                of_the_invoice.len()
            ),
            Some(missing) => format!("Il lui faut {}.", what_a_pack_lacks(missing, units)),
        };
        shown.push(ShownDoseInvoice {
            invoice_id: invoice.id().to_string(),
            title: invoice.number().map_or_else(
                || "Facture sans num\u{E9}ro".to_string(),
                |number| format!("Facture {number}"),
            ),
            detail: format!("{}. {becomes}", said.join(", ")),
            warns: missing.is_some(),
        });
    }
    let said = match shown.len() {
        0 => None,
        1 => Some(format!(
            "Elle reste \u{E0} relire{BEFORE_A_COLON} sa ligne est v\u{E9}rifi\u{E9}e de nouveau \u{E0} l'enregistrement."
        )),
        _ => Some(format!(
            "Elles restent \u{E0} relire{BEFORE_A_COLON} chaque ligne est v\u{E9}rifi\u{E9}e de nouveau \u{E0} l'enregistrement."
        )),
    };
    Ok((shown, said))
}

/// What a pack of a line lacks to be counted in the unit of its article: the weight of a piece
/// between a mass and pieces, of a litre between a mass and a volume; between pieces and a volume
/// no weight converts, a pack in the new unit does.
fn what_a_pack_lacks(missing: &purchasing::PackDoesNotConvert, units: &str) -> String {
    use comptoir_kernel::Dimension::{Mass, Piece, Volume};
    match (missing.from, missing.to) {
        (Mass, Piece) | (Piece, Mass) => "le poids d'une pi\u{E8}ce".to_string(),
        (Mass, Volume) | (Volume, Mass) => "le poids d'un litre".to_string(),
        _ => format!("un format en {units}"),
    }
}

/// A cost per unit as a line writes it: `0,38 € / pièce`, after `au moins` when it misses
/// something.
fn cost_shown(total: &comptoir_profitability::FullCostTotal) -> String {
    format!(
        "{} {}",
        per_unit_shown(total),
        comptoir_kernel::shown_per_reference_unit(total.per_unit.unit())
    )
}

/// A row of the sheet: what is said under it and at its end, by what becomes of it.
fn row_shown(
    kind: DoseRowKind,
    id: String,
    title: String,
    held: String,
    fate: &Fate,
    (unit, left_said): (Unit, &str),
    recipe_id: Option<String>,
) -> ShownDoseRow {
    let field = |value: Option<String>| (value, Some(unit_after_a_value(unit)));
    let (detail, warns, fate_shown, tag, (value, unit_shown)) = match fate {
        Fate::InTheUnit => (
            held,
            false,
            DoseRowFate::InTheUnit,
            Some(format!("d\u{E9}j\u{E0} en {}", units_said(unit))),
            (None, None),
        ),
        Fate::Converts { converted } => (
            format!("{held}, soit {}", shown_quantity(converted)),
            false,
            DoseRowFate::Converts,
            Some(CONVERTS.to_string()),
            (None, None),
        ),
        Fate::Rewritten { value, .. } => (
            held,
            false,
            DoseRowFate::Rewritten,
            None,
            field(Some(shown_quantity_value(value.value()))),
        ),
        Fate::LeftWithout => (
            format!("{held}, rien de saisi{BEFORE_A_COLON} {left_said}"),
            true,
            DoseRowFate::LeftWithout,
            None,
            field(Some(String::new())),
        ),
    };
    ShownDoseRow {
        kind,
        id,
        title,
        detail,
        warns,
        fate: fate_shown,
        tag,
        value,
        unit_shown,
        recipe_id,
    }
}

/// The line of the price of the preferred offer, before and after; none without a preferred
/// offer.
fn preferred_price_change(
    listed: &[ListedOffer],
    after_prices: &[(purchasing::OfferId, purchasing::ArticleUnitPrice)],
) -> Option<ShownDoseChange> {
    let preferred = listed.iter().find(|read| read.offer.is_preferred())?;
    let (_, after) = after_prices
        .iter()
        .find(|(id, _)| *id == preferred.offer.id())?;
    Some(ShownDoseChange {
        label: PREFERRED_PRICE.to_string(),
        before: Some(unit_price_shown(&preferred.unit_price)),
        value: unit_price_shown(after),
    })
}

/// The weights the change needs, the one of a piece for a change to or from pieces, the one of a
/// litre for a change to or from a volume, each with what the article holds or the person typed.
fn weights_shown(dose: &ArticleDose, asked: &DoseAsked) -> Vec<ShownDoseWeight> {
    use comptoir_kernel::Dimension;
    let (from, to) = (dose.before.unit().dimension(), asked.unit.dimension());
    let from_units = units_said(dose.before.unit());
    let to_units = units_said(asked.unit);
    let needs = |dimension: Dimension| from == dimension || to == dimension;
    let shown = |weight: Conversion, label: &str, held: Option<&Quantity>| {
        let value = held.map(|weight| ShownWeight {
            value: shown_quantity_value(weight.value()),
            unit: weight.unit().into(),
        });
        let hint = if value.is_some() {
            format!(
                "Ce que l'article tient d\u{E9}j\u{E0}. Il convertit ce qui reste en {from_units}."
            )
        } else {
            format!("Sans lui, donne une valeur en {to_units} \u{E0} chaque ligne en {from_units}.")
        };
        ShownDoseWeight {
            weight,
            label: label.to_string(),
            value,
            hint,
        }
    };
    let mut weights = Vec::new();
    if needs(Dimension::Piece) {
        weights.push(shown(
            Conversion::PieceWeight,
            "Poids d'une pi\u{E8}ce",
            dose.after.piece_weight(),
        ));
    }
    if needs(Dimension::Volume) {
        weights.push(shown(
            Conversion::LitreWeight,
            "Poids d'un litre",
            dose.after.litre_weight(),
        ));
    }
    weights
}

/// The recipes whose cost would be incomplete once dosed again and is complete today, said in a
/// notice: each that holds the article without a value in the new unit, then each that uses one.
fn incomplete_notice(
    dose: &ArticleDose,
    recipes: &[RecipeAtAnotherPrice],
    units: &str,
) -> Option<ShownDoseNotice> {
    let becoming: Vec<&RecipeAtAnotherPrice> = recipes
        .iter()
        .filter(|recipe| recipe.before.is_complete() && !recipe.after.is_complete())
        .collect();
    if becoming.is_empty() {
        return None;
    }
    let left: Vec<String> = dose
        .components
        .iter()
        .filter(|dosed| dosed.fate == Fate::LeftWithout)
        .map(|dosed| dosed.component.recipe_id.to_string())
        .collect();
    let holding: Vec<String> = dose
        .recipes()
        .iter()
        .map(|(id, _)| id.to_string())
        .collect();
    let count = becoming.len();
    let (direct, using): (Vec<&RecipeAtAnotherPrice>, Vec<&RecipeAtAnotherPrice>) = becoming
        .into_iter()
        .partition(|recipe| holding.contains(&recipe.recipe_id.to_string()));
    let names = |recipes: &[&RecipeAtAnotherPrice]| {
        let names: Vec<&str> = recipes.iter().map(|recipe| recipe.name.as_str()).collect();
        joined_in_french(&names)
    };
    let (without_a_quantity, without_a_price): (Vec<&RecipeAtAnotherPrice>, Vec<_>) = direct
        .iter()
        .partition(|recipe| left.contains(&recipe.recipe_id.to_string()));
    let mut groups: Vec<String> = Vec::new();
    if !without_a_quantity.is_empty() {
        let said = names(&without_a_quantity);
        groups.push(format!("{said}, sans quantit\u{E9} en {units}"));
    }
    if !without_a_price.is_empty() {
        groups.push(format!("{}, sans prix en {units}", names(&without_a_price)));
    }
    if !using.is_empty() {
        let clause = match (direct.len() > 1, using.len() > 1) {
            (false, false) => "qui l'utilise",
            (false, true) => "qui l'utilisent",
            (true, false) => "qui en utilise une",
            (true, true) => "qui en utilisent",
        };
        groups.push(format!("{}, {clause}", names(&using)));
    }
    // The groups as the mockup says them: `Pâte sucrée, sans quantité en pièces, et Tartelette
    // citron meringuée, qui l'utilise.`
    let text = match groups.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, others)) => format!("{}, et {last}", others.join(", ")),
        None => String::new(),
    };
    let title = if count == 1 {
        "1 recette aura un co\u{FB}t incomplet".to_string()
    } else {
        format!("{count} recettes auront un co\u{FB}t incomplet")
    };
    Some(ShownDoseNotice {
        title,
        text: format!("{text}."),
    })
}

/// The sheet of a change of dose the article's sales block (Q-1102): the channels it is sold on,
/// its price there when it is one, and the way to them; nothing else, the change made impossible.
async fn blocked<U, A, R, C, E, P, RR, I, AA, V>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    costs: &FullCostsPorts<'_, P, RR, I, AA, V, E>,
    article_id: Uuid,
    unit: Unit,
    channels: &[purchasing::NamedChannel],
) -> Result<ShownArticleDose, ErrorDto>
where
    U: PurchasingUnit<E>,
    V: VenueReadings<E>,
    E: Display,
{
    let article = ports
        .unit
        .find_article(article_id.into())
        .await
        .map_err(ErrorDto::database)?
        .ok_or_else(|| ErrorDto::UnknownArticle {
            message: crate::contract::sentence_of(&format!(
                "no article has the identifier {article_id}"
            )),
        })?;
    let name = article.name().value();
    let units = units_said(unit);
    let names: Vec<&str> = channels
        .iter()
        .map(|channel| channel.name.as_str())
        .collect();
    let listed = joined_in_french(&names);
    let (title, sold) = match channels {
        [channel] => {
            let sales = costs
                .venue
                .sales_of_product(Product::Article(article_id.into()))
                .await
                .map_err(ErrorDto::database)?;
            let price = sales
                .iter()
                .find(|sale| Uuid::from(sale.channel_id()) == Uuid::from(channel.id))
                .map(|sale| {
                    format!(
                        "{name} s'y vend {} la pi\u{E8}ce. ",
                        shown_amount(sale.price())
                    )
                });
            (
                format!("Vendu sur le canal {}", channel.name),
                price.unwrap_or_default(),
            )
        }
        _ => (format!("Vendu sur les canaux {listed}"), String::new()),
    };
    Ok(ShownArticleDose {
        article_id: article_id.to_string(),
        unit: unit.into(),
        title: format!("Doser {name} en {units}"),
        text: format!("Ses offres et ses recettes se compteraient ensuite en {units}."),
        action: format!("Doser en {units}"),
        weights: Vec::new(),
        offers: Vec::new(),
        recipes: Vec::new(),
        packaging: Vec::new(),
        invoices: Vec::new(),
        invoices_said: None,
        changes: Vec::new(),
        changes_said: None,
        incomplete: None,
        blocked: Some(ShownDoseBlock {
            title,
            text: format!(
                "{sold}Sur un canal, un article se vend en pi\u{E8}ces seulement{BEFORE_A_COLON} retire-le de {listed}, puis reviens changer son dosage."
            ),
            channels: channels
                .iter()
                .map(|channel| Named {
                    id: channel.id.to_string(),
                    name: channel.name.clone(),
                })
                .collect(),
            opens_shown: channels
                .iter()
                .map(|channel| format!("Ouvrir {}", channel.name))
                .collect(),
        }),
        can_dose: false,
    })
}

/// What the banner says once an article is dosed again: `Œufs exemple se dose en pièces. 2 offres
/// et 3 recettes ajustées.`, its offers and the recipes that hold it, each counted, and its
/// packaging; the first sentence alone when it holds none.
fn dosed_said(dose: &ArticleDose, unit: Unit) -> String {
    let name = dose.after.name().value();
    let first = format!("{name} se dose en {}.", units_said(unit));
    // Each part counted, with whether its noun is feminine.
    let counted = [
        (dose.offers.len(), "offre", "offres", true),
        (dose.recipes().len(), "recette", "recettes", true),
        (dose.packaging.len(), "emballage", "emballages", false),
    ];
    let parts: Vec<(usize, String, bool)> = counted
        .iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, singular, plural, feminine)| {
            let noun = if *count >= 2 { plural } else { singular };
            (*count, format!("{count} {noun}"), *feminine)
        })
        .collect();
    if parts.is_empty() {
        return first;
    }
    let plural = parts.len() > 1 || parts[0].0 > 1;
    let feminine = parts.iter().all(|(_, _, feminine)| *feminine);
    let adjusted = match (feminine, plural) {
        (true, true) => "ajust\u{E9}es",
        (true, false) => "ajust\u{E9}e",
        (false, true) => "ajust\u{E9}s",
        (false, false) => "ajust\u{E9}",
    };
    let named: Vec<&str> = parts.iter().map(|(_, said, _)| said.as_str()).collect();
    format!("{first} {} {adjusted}.", joined_in_french(&named))
}

/// Doses an article in another unit in one write, each change journaled with the actor of the
/// ports: the article, the lead, then each offer, line of a recipe and packaging rewritten in the
/// new unit; answers the write, which `undo_write` undoes, and the banner's sentence. A change the
/// domain refuses is refused in French on its field, and nothing is kept.
pub async fn change_article_dose_inner<U, A, R, C, F, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    follows: &F,
    article_id: Uuid,
    typed: ArticleDoseTyped,
) -> Result<ShownArticleDosed, ErrorDto>
where
    U: PurchasingUnit<E>,
    C: ArticleSales<U::Stores, Error = E>,
    F: WhatFollowsADose<U::Stores, Error = E>,
    E: Display,
{
    let asked = dose_asked(&typed)?;
    let unit = asked.unit;
    let request = ChangeArticleDoseRequest {
        article_id: article_id.into(),
        asked,
        actor: ports.actor.clone(),
    };
    let dose_ports = ChangeArticleDosePorts {
        writes: ports.unit,
        follows,
        sales: ports.sales,
    };
    let changed = change_article_dose(dose_ports, request)
        .await
        .map_err(ErrorDto::database)?
        .map_err(dose_refused)?;
    Ok(ShownArticleDosed {
        article_id: article_id.to_string(),
        write: changed.write.to_string(),
        said: dosed_said(&changed.dose, unit),
    })
}

/// The Tauri commands of a change of dose, each its operation on the Purchasing of the
/// application, the actor of the write the one Purchasing is composed with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use super::super::ShownOn;
    use crate::contract::{ArticleDoseTyped, ErrorDto, ShownArticleDose, ShownArticleDosed};
    use crate::export::folder_of_the_data;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::{Purchasing, WhatFollowsADoseInTheContexts};
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// What dosing an article in another unit would change, on the parts the station counts.
    #[tauri::command]
    #[specta::specta]
    pub async fn preview_article_dose(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        article_id: Uuid,
        dose: ArticleDoseTyped,
    ) -> Result<ShownArticleDose, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts;
        super::preview_article_dose_inner(&purchasing, &costs, article_id, dose, counted_parts)
            .await
    }

    /// Doses an article in another unit, with what follows in its offers, recipes and packaging.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_article_dose(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
        dose: ArticleDoseTyped,
    ) -> Result<ShownArticleDosed, ErrorDto> {
        super::change_article_dose_inner(
            &purchasing.ports().await,
            &WhatFollowsADoseInTheContexts,
            article_id,
            dose,
        )
        .await
    }
}
