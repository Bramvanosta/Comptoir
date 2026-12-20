//! The operations of the move of an offer to another article and of the merge of two articles
//! (CPT-15.11): the move and its preview, the merge and its preview, on the use cases of Purchasing
//! (`move_offer`, `preview_offer_move`, `merge_articles`, `preview_article_merge`). What a move
//! or a merge does to the costs of the recipes is Profitability's (`PricesToChange::OfferMoved`,
//! `PricesToChange::ArticlesMerged`), composed here. Every name, price and sentence of what
//! changes is written here, in the words of the mockups `Article-deplacer-offre` and
//! `Article-fusionner`, and every refusal said in French on the field of the form it is about. The
//! previews write nothing and take no lock of writing.

use std::fmt::Display;

use comptoir_kernel::{
    BEFORE_A_COLON, Dimension, Refusal, listed_in_french, shown_amount_per_reference_unit,
    shown_per_reference_unit,
};
use comptoir_profitability::{
    ApplianceReading, FullCostCause, FullCostTotal, OfferToCost, PricesToChange,
    RecipeAtAnotherPrice,
};
use comptoir_purchasing::{
    self as purchasing, ArticleComponents, ArticleMerge, ArticleMergeField, ArticleMergeReading,
    ArticleReading, ArticleSales, ArticleUse, ArticleUses as UsesPort, MergeArticlesOutcome,
    MergeArticlesPorts, MergeArticlesRequest, MoveOfferOutcome, MoveOfferPorts, MoveOfferRequest,
    OfferField, OfferMove, OfferMoveReading, OfferReading, PreviewArticleMergeRequest,
    PreviewOfferMoveRequest, Supplier, as_the_variant_of, merge_articles, move_offer,
    preview_article_merge, preview_offer_move, unit_price_of,
};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::articles::uses_of_an_article;
use super::full_costs::costs_at_another_price;
use super::offer_comparison::per_unit_shown;
use super::offers::{listed_offer, offers_of_article, shown_pack, starting_a_sentence};
use super::supplier_report::{WITHOUT_A_PRICE, pack_priced, type_said};
use crate::contract::{
    ChannelsNamed, ChannelsOfAField, CountedParts, ErrorDto, InvalidInput, Named, OfferMovedShown,
    OfferWithItsUnitPrice, PackNotConverting, QuantitiesNotConverting, RefusedField,
    ShownArticleMerge, ShownChange, ShownOfferMove,
};
use crate::profitability::{FullCostsPorts, VenueReadings, price_to_cost, priced_on};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

// The fields of the forms a refusal is about, as the commands name their arguments.
const ARTICLE_ID: &str = "articleId";
const VARIANT_ID: &str = "variantId";
const IS_PREFERRED: &str = "isPreferred";
const KEPT_ARTICLE_ID: &str = "keptArticleId";
const MERGED_ARTICLE_ID: &str = "mergedArticleId";
const PREFERRED_OFFER_ID: &str = "preferredOfferId";

/// What the value of a recipe whose material misses no article once the offer moved says.
const NOW_COSTED: &str = "a maintenant un co\u{FB}t";

/// What a recipe that holds both articles keeps, said under what a merge changes when none does.
const HOLDING_BOTH: &str = "Une recette qui contient les deux garde ses deux lignes.";

/// Where a merge is undone, said under what it changes.
const UNDONE_FROM_ACTIVITE: &str = "La fusion s'annule depuis Activit\u{E9}.";

/// What the offers moved or the preferred offer say when there is none.
const NONE: &str = "aucune";

/// The field of the form a refusal of a move is about, as `MoveOfferOutcome::field` tells it: the
/// article chosen, its variant, or the offer's being preferred; the article chosen for a refusal
/// about no field of the form.
fn move_field(field: Option<OfferField>) -> &'static str {
    match field {
        Some(OfferField::VariantId) => VARIANT_ID,
        Some(OfferField::IsPreferred) => IS_PREFERRED,
        _ => ARTICLE_ID,
    }
}

/// The field of the form a refusal of a merge is about.
fn merge_field(field: ArticleMergeField) -> &'static str {
    match field {
        ArticleMergeField::KeptArticleId => KEPT_ARTICLE_ID,
        ArticleMergeField::MergedArticleId => MERGED_ARTICLE_ID,
        ArticleMergeField::PreferredOfferId => PREFERRED_OFFER_ID,
    }
}

fn on_the_field(field: &str) -> RefusedField {
    RefusedField {
        field: field.to_string(),
    }
}

/// What keeps quantities of the dimensions `from` from converting to the dimension `to` of an
/// article, as a refusal says it after its colon: the weights the article lacks, each once (`il lui
/// manque le poids d'une pi\u{E8}ce et le poids d'un litre`), then the conversions no weight gives,
/// since a cost converts with one weight at a time: a volume and pieces never convert into each
/// other (`un volume ne se convertit pas en pi\u{E8}ces`).
pub(super) fn conversion_lacking(from: &[Dimension], to: Dimension) -> String {
    let lacks = |weight| {
        from.iter()
            .any(|dimension| needs(*dimension, to) == Some(weight))
    };
    let weights: Vec<&str> = [
        (Weight::OfAPiece, "le poids d'une pi\u{E8}ce"),
        (Weight::OfALitre, "le poids d'un litre"),
    ]
    .into_iter()
    .filter(|(weight, _)| lacks(*weight))
    .map(|(_, said)| said)
    .collect();
    let mut clauses = Vec::new();
    if !weights.is_empty() {
        clauses.push(format!(
            "il lui manque {}",
            comptoir_kernel::joined_in_french(&weights)
        ));
    }
    for (never, said) in [
        (
            (Dimension::Volume, Dimension::Piece),
            "un volume ne se convertit pas en pi\u{E8}ces",
        ),
        (
            (Dimension::Piece, Dimension::Volume),
            "des pi\u{E8}ces ne se convertissent pas en volume",
        ),
    ] {
        if never.1 == to && from.contains(&never.0) {
            clauses.push(said.to_string());
        }
    }
    comptoir_kernel::joined_in_french(&clauses)
}

/// A weight an article holds, which converts a mass to its pieces or to its litres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Weight {
    OfAPiece,
    OfALitre,
}

/// The weight a quantity of the dimension `from` needs to convert to the dimension `to`: none
/// inside a dimension, nor between a volume and pieces, which no weight converts.
fn needs(from: Dimension, to: Dimension) -> Option<Weight> {
    match (from, to) {
        (Dimension::Mass, Dimension::Piece) | (Dimension::Piece, Dimension::Mass) => {
            Some(Weight::OfAPiece)
        }
        (Dimension::Mass, Dimension::Volume) | (Dimension::Volume, Dimension::Mass) => {
            Some(Weight::OfALitre)
        }
        _ => None,
    }
}

/// A dimension as the wire names it.
pub(super) fn dimension_key(dimension: Dimension) -> String {
    match dimension {
        Dimension::Mass => "mass",
        Dimension::Volume => "volume",
        Dimension::Piece => "piece",
    }
    .to_string()
}

/// The identifier no article or no offer has, said: `Aucun article n'a l'identifiant ….`
fn no_article(id: Uuid) -> ErrorDto {
    ErrorDto::UnknownArticle {
        message: format!("Aucun article n'a l'identifiant {id}."),
    }
}

fn no_offer(id: Uuid) -> ErrorDto {
    ErrorDto::UnknownOffer {
        message: format!("Aucune offre n'a l'identifiant {id}."),
    }
}

/// The move of an offer the person at the station asks: the offer, the article it goes to and
/// the variant of that article, when it has variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfferMoveAsked {
    pub offer_id: Uuid,
    pub article_id: Uuid,
    pub variant_id: Option<Uuid>,
}

/// The refusal of a move, in French, on the field of the form it is about, the recipes pinned on
/// the offer named.
fn move_refused(refusal: Refusal<MoveOfferOutcome>, asked: OfferMoveAsked) -> ErrorDto {
    let field = move_field(refusal.outcome.field());
    match refusal.outcome {
        MoveOfferOutcome::UnknownOffer => no_offer(asked.offer_id),
        MoveOfferOutcome::UnknownArticle => no_article(asked.article_id),
        MoveOfferOutcome::SameArticle => ErrorDto::SameArticle {
            message: format!(
                "L'offre est d\u{E9}j\u{E0} sur cet article{BEFORE_A_COLON} choisis-en un autre."
            ),
            data: on_the_field(field),
        },
        MoveOfferOutcome::PreferredOfferWithOthers => ErrorDto::PreferredOfferWithOthers {
            message: format!(
                "L'offre retenue ne peut pas \u{EA}tre d\u{E9}plac\u{E9}e tant que son article ou sa variante a d'autres offres{BEFORE_A_COLON} retiens-en d'abord une autre."
            ),
            data: on_the_field(field),
        },
        MoveOfferOutcome::VariantRequired => ErrorDto::InvalidInput {
            message: format!("L'article a des variantes{BEFORE_A_COLON} choisis-en une."),
            data: InvalidInput {
                field: field.to_string(),
                reason: None,
            },
        },
        // An unknown object is said by its kind alone, as every command says it: the form
        // knows the field of `unknown_variant` is `variantId`.
        MoveOfferOutcome::UnknownVariant => ErrorDto::UnknownVariant {
            message: "Cette variante n'est pas une variante de l'article.".to_string(),
        },
        MoveOfferOutcome::PackDoesNotConvert { from, to } => ErrorDto::PackDoesNotConvert {
            message: format!(
                "Le conditionnement de l'offre ne se convertit pas dans l'unit\u{E9} de cet article{BEFORE_A_COLON} {}.",
                conversion_lacking(&[from], to)
            ),
            data: Box::new(PackNotConverting {
                field: field.to_string(),
                offer_id: Some(asked.offer_id.to_string()),
                line_id: None,
                from: dimension_key(from),
                to: dimension_key(to),
            }),
        },
        MoveOfferOutcome::OfferPinned { uses } => {
            let data = uses_of_an_article(&uses, &[]);
            ErrorDto::OfferPinned {
                message: format!(
                    "Cette offre ne peut pas \u{EA}tre d\u{E9}plac\u{E9}e tant qu'une recette est calcul\u{E9}e \u{E0} son prix{BEFORE_A_COLON} {}.",
                    data.uses_shown
                ),
                data,
            }
        }
    }
}

/// Moves an offer to another article, and to one of its variants when it has variants, its prices
/// with it, the change journaled with the actor of the ports; answers the offer as the list of the
/// offers of the article it went to answers it, with its unit price there. A move the domain
/// refuses is refused in French on its field, and nothing is kept.
pub async fn move_offer_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    asked: OfferMoveAsked,
) -> Result<OfferWithItsUnitPrice, ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E>,
    E: Display,
{
    let request = MoveOfferRequest {
        offer_id: asked.offer_id.into(),
        article_id: asked.article_id.into(),
        variant_id: asked.variant_id.map(Into::into),
        actor: ports.actor.clone(),
    };
    let move_ports = MoveOfferPorts {
        writes: ports.unit,
        pins: ports.uses,
    };
    let moved = move_offer(move_ports, request)
        .await
        .map_err(ErrorDto::database)?
        .map_err(|refusal| move_refused(refusal, asked))?;
    let offers = offers_of_article(ports, asked.article_id).await?;
    offers
        .iter()
        .find(|listed| listed.offer.id() == moved.id())
        .map(listed_offer)
        .ok_or_else(|| no_offer(asked.offer_id))
}

/// The unit price an offer gives an article as the line of what changes writes it: `8,90 € / kg`,
/// or `sans prix`.
pub(super) fn unit_price_shown(unit_price: &purchasing::ArticleUnitPrice) -> String {
    match unit_price {
        Ok(priced) => shown_amount_per_reference_unit(&priced.amount, priced.per.unit()),
        Err(_) => WITHOUT_A_PRICE.to_string(),
    }
}

/// How an article the pack converts to without a weight is dosed, as the note under the article
/// chosen says it, by the dimension of the pack: `se dose en grammes` for a pack of 10 kg.
fn dosed(pack: Dimension) -> &'static str {
    match pack {
        Dimension::Mass => "se dose en grammes",
        Dimension::Volume => "se dose en millilitres",
        Dimension::Piece => "se dose \u{E0} la pi\u{E8}ce",
    }
}

/// The lines of "Ce qui change" of a move: the article that gains the offer, then the article it
/// leaves.
fn articles_changed(
    moving: &OfferMove,
    gained: &purchasing::ArticleUnitPrice,
    kept: Option<&purchasing::ArticleUnitPrice>,
) -> Vec<ShownChange> {
    let to = moving.to.name().value().to_string();
    let from = moving.from.name().value().to_string();
    let gaining = if moving.offer.is_preferred() {
        let value = match gained {
            Ok(_) => format!("la retient, {}", unit_price_shown(gained)),
            Err(_) => "la retient".to_string(),
        };
        ShownChange {
            label: to,
            detail: Some("sans offre jusqu'ici".to_string()),
            value: Some(value),
        }
    } else if moving.offer.is_preferred_in_variant() {
        ShownChange {
            label: to,
            detail: Some("garde son offre retenue".to_string()),
            value: Some("la retient pour sa variante".to_string()),
        }
    } else {
        ShownChange {
            label: to,
            detail: Some("garde son offre retenue".to_string()),
            value: Some("une offre de plus".to_string()),
        }
    };
    let leaving = match kept {
        Some(unit_price) => ShownChange {
            label: from,
            detail: Some("garde son offre retenue".to_string()),
            value: Some(unit_price_shown(unit_price)),
        },
        None => ShownChange {
            label: from,
            detail: Some("n'a plus d'offre".to_string()),
            value: Some(WITHOUT_A_PRICE.to_string()),
        },
    };
    vec![gaining, leaving]
}

/// The recipes whose material misses an article today and none once the offer moved, in the order
/// Profitability gives them: what they lack besides, a working time or a setting of the venue, is
/// not the move's to give, so a recipe without steps is named too.
fn completed(recipes: &[RecipeAtAnotherPrice]) -> Vec<&RecipeAtAnotherPrice> {
    let misses_an_article = |total: &FullCostTotal| {
        total
            .missing
            .iter()
            .any(|cause| matches!(cause, FullCostCause::Article(_)))
    };
    recipes
        .iter()
        .filter(|recipe| misses_an_article(&recipe.before) && !misses_an_article(&recipe.after))
        .collect()
}

/// What moving an offer to an article would change, today at the venue, written nowhere, as the
/// sheet `Article-deplacer-offre` shows it: the article that gains the offer and whether it becomes
/// its preferred offer, with the unit price it gives it; the article it leaves and its preferred
/// offer kept; the recipes whose material misses no article once it moved. A move the domain
/// would refuse is refused as the move is, in French on its field.
pub async fn preview_offer_move_inner<P, R, I, A, V, E, M>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    moves: &M,
    asked: OfferMoveAsked,
    counted_parts: CountedParts,
) -> Result<ShownOfferMove, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    M: OfferMoveReading<Error = E>,
    E: Display,
{
    let request = PreviewOfferMoveRequest {
        offer_id: asked.offer_id.into(),
        article_id: asked.article_id.into(),
        variant_id: asked.variant_id.map(Into::into),
    };
    let moving = preview_offer_move(moves, request)
        .await
        .map_err(ErrorDto::database)?
        .map_err(|refusal| move_refused(refusal, asked))?;
    let today = ports.costs.station_time.today();
    let offers = ports
        .costs
        .purchasing
        .offers_of_article(moving.from.id(), &today)
        .await
        .map_err(ErrorDto::database)?;
    let current_of = |offer_id| {
        offers
            .iter()
            .find(|read| read.offer.id() == offer_id)
            .and_then(|read| read.current_price.as_ref())
    };
    let moved = offers
        .iter()
        .find(|read| read.offer.id() == moving.offer.id())
        .ok_or_else(|| no_offer(asked.offer_id))?;
    // Each offer converts as the article of its variant (`as_the_variant_of`): the moved one on
    // the variant it goes to, the preferred one kept on its own.
    let gained = unit_price_of(
        &as_the_variant_of(&moving.to, &moving.offer, &moving.to_variants),
        Some(&moving.offer),
        moved.current_price.as_ref(),
    );
    let kept = moving.preferred_kept.as_ref().map(|preferred| {
        unit_price_of(
            &as_the_variant_of(&moving.from, preferred, &moving.from_variants),
            Some(preferred),
            current_of(preferred.id()),
        )
    });
    let offer_to_cost = OfferToCost {
        id: Uuid::from(moving.offer.id()).into(),
        price: price_to_cost(&gained),
        priced_on: priced_on(&gained),
        variant_id: moving.offer.variant_id().map(|id| Uuid::from(id).into()),
        is_preferred: moving.offer.is_preferred(),
        is_preferred_in_variant: moving.offer.is_preferred_in_variant(),
    };
    let prices = PricesToChange::OfferMoved {
        offer: offer_to_cost,
        to: Uuid::from(moving.to.id()).into(),
    };
    let costs = costs_at_another_price(ports, prices, counted_parts).await?;
    let completed = completed(&costs.recipes);
    let to_name = moving.to.name().value();
    let mut changes = articles_changed(&moving, &gained, kept.as_ref());
    changes.extend(completed.iter().map(|recipe| ShownChange {
        label: recipe.name.clone(),
        detail: Some(to_name.to_string()),
        value: Some(NOW_COSTED.to_string()),
    }));
    let pack = moving.offer.pack();
    // An offer without a price goes without one: the text says so rather than its price.
    let text = match &moved.current_price {
        Some(price) => format!(
            "{}. Elle part avec son prix vers l'article que tu choisis.",
            starting_a_sentence(&pack_priced(price.amount(), pack))
        ),
        None => format!(
            "{}, {WITHOUT_A_PRICE}. Elle part vers l'article que tu choisis.",
            starting_a_sentence(&shown_pack(pack))
        ),
    };
    Ok(ShownOfferMove {
        offer_id: asked.offer_id.to_string(),
        article_id: asked.article_id.to_string(),
        title: format!("D\u{E9}placer l'offre de {}", moved.supplier_name.value()),
        text,
        note: format!(
            "Un article qui {}, comme le conditionnement de l'offre{BEFORE_A_COLON} {}.",
            dosed(pack.size().dimension()),
            shown_pack(pack)
        ),
        changes,
        becomes_preferred: moving.offer.is_preferred(),
        preferred_kept_offer_id: moving
            .preferred_kept
            .as_ref()
            .map(|offer| offer.id().to_string()),
        recipes_completed: completed
            .iter()
            .map(|recipe| Named {
                id: recipe.recipe_id.to_string(),
                name: recipe.name.clone(),
            })
            .collect(),
    })
}

/// The merge of two articles the person at the station asks: the article kept, the article merged
/// into it and the offer of either chosen as the preferred offer of the article kept, if one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArticleMergeAsked {
    pub kept_article_id: Uuid,
    pub merged_article_id: Uuid,
    pub preferred_offer_id: Option<Uuid>,
}

/// The refusal of a merge, in French, on the field of the form it is about, the channels named.
pub(super) fn merge_refused(
    refusal: Refusal<MergeArticlesOutcome>,
    asked: ArticleMergeAsked,
) -> ErrorDto {
    let field = merge_field(refusal.outcome.field());
    match refusal.outcome {
        MergeArticlesOutcome::UnknownArticle { field } => no_article(match field {
            ArticleMergeField::MergedArticleId => asked.merged_article_id,
            ArticleMergeField::KeptArticleId | ArticleMergeField::PreferredOfferId => {
                asked.kept_article_id
            }
        }),
        MergeArticlesOutcome::UnknownOffer => ErrorDto::UnknownOffer {
            message: "L'offre choisie n'est une offre d'aucun des deux articles.".to_string(),
        },
        MergeArticlesOutcome::SameArticle => ErrorDto::SameArticle {
            message: format!(
                "C'est le m\u{EA}me article{BEFORE_A_COLON} choisis-en un autre \u{E0} garder."
            ),
            data: on_the_field(field),
        },
        MergeArticlesOutcome::ArticlesOfDifferentTypes => ErrorDto::ArticlesOfDifferentTypes {
            message: format!(
                "Les deux articles ne sont pas du m\u{EA}me type{BEFORE_A_COLON} garde un article du m\u{EA}me type."
            ),
            data: on_the_field(field),
        },
        MergeArticlesOutcome::ArticleWithVariants { field: which } => {
            let article = match which {
                ArticleMergeField::MergedArticleId => "L'article fusionn\u{E9}",
                ArticleMergeField::KeptArticleId | ArticleMergeField::PreferredOfferId => {
                    "L'article gard\u{E9}"
                }
            };
            ErrorDto::ArticleWithVariants {
                message: format!(
                    "{article} a des variantes{BEFORE_A_COLON} un article qui en a ne se fusionne pas."
                ),
                data: on_the_field(field),
            }
        }
        MergeArticlesOutcome::PackDoesNotConvert { offer_id, from, to } => {
            ErrorDto::PackDoesNotConvert {
                message: format!(
                    "Le conditionnement d'une offre de l'article fusionn\u{E9} ne se convertit pas dans l'unit\u{E9} de l'article gard\u{E9}{BEFORE_A_COLON} {}.",
                    conversion_lacking(&[from], to)
                ),
                data: Box::new(PackNotConverting {
                    field: field.to_string(),
                    offer_id: Some(offer_id.to_string()),
                    line_id: None,
                    from: dimension_key(from),
                    to: dimension_key(to),
                }),
            }
        }
        MergeArticlesOutcome::QuantityDoesNotConvert {
            recipes,
            quantities,
            from,
            to,
        } => quantity_does_not_convert(field, &recipes, quantities, &from, to),
        MergeArticlesOutcome::ArticleOnAChannel { channels } => {
            let named = ChannelsNamed::of(
                channels
                    .iter()
                    .map(|channel| (channel.id.to_string(), channel.name.as_str())),
            );
            let (noun, from_them) = if channels.len() >= 2 {
                ("les canaux", "de ces canaux")
            } else {
                ("le canal", "de ce canal")
            };
            ErrorDto::ArticleOnAChannel {
                message: format!(
                    "L'article fusionn\u{E9} ne peut pas \u{EA}tre supprim\u{E9} tant qu'il est vendu ou emballe un produit sur {noun} {}{BEFORE_A_COLON} retire-le d'abord {from_them}.",
                    named.channels_shown
                ),
                data: ChannelsOfAField::on(field, named),
            }
        }
    }
}

/// The refusal of a merge whose article merged is held by recipes in a quantity the article kept
/// does not convert to its unit, in French: the recipes named, then what the article kept lacks,
/// `La quantité de l'article fusionné dans la recette « Omelette exemple » ne se convertit pas dans
/// l'unité de l'article gardé : il lui manque le poids d'une pièce.`, in the plural when several
/// quantities do not convert.
fn quantity_does_not_convert(
    field: &str,
    recipes: &[ArticleUse],
    quantities: usize,
    from: &[Dimension],
    to: Dimension,
) -> ErrorDto {
    let named: Vec<Named> = recipes.iter().map(recipe_named).collect();
    let names: Vec<&str> = named.iter().map(|recipe| recipe.name.as_str()).collect();
    let recipes_shown = listed_in_french(&names);
    let in_recipes = if named.len() >= 2 {
        format!("dans les recettes {recipes_shown}")
    } else {
        format!("dans la recette {recipes_shown}")
    };
    let said = if quantities >= 2 {
        format!(
            "Les quantit\u{E9}s de l'article fusionn\u{E9} {in_recipes} ne se convertissent pas"
        )
    } else {
        format!("La quantit\u{E9} de l'article fusionn\u{E9} {in_recipes} ne se convertit pas")
    };
    ErrorDto::QuantityDoesNotConvert {
        message: format!(
            "{said} dans l'unit\u{E9} de l'article gard\u{E9}{BEFORE_A_COLON} {}.",
            conversion_lacking(from, to)
        ),
        data: QuantitiesNotConverting {
            field: field.to_string(),
            recipes: named,
            recipes_shown,
        },
    }
}

/// An offer as a line of a merge names it: its supplier and its pack, `Grossiste exemple, carton
/// de 10 kg`.
fn offer_shown(offer: &purchasing::Offer, suppliers: &[Supplier]) -> String {
    let supplier = suppliers
        .iter()
        .find(|supplier| supplier.id() == offer.supplier_id())
        .map_or("", |supplier| supplier.name().value());
    format!("{supplier}, {}", shown_pack(offer.pack()))
}

fn recipe_named(used: &ArticleUse) -> Named {
    let id = match used {
        ArticleUse::Recipe { id, .. } => id.to_string(),
        ArticleUse::Offer { id, .. } => id.to_string(),
    };
    Named {
        id,
        name: used.name().to_string(),
    }
}

/// The line of a merge that says the offers it moves, by supplier and pack, `aucune` for none.
fn offers_moved_change(offers_moved: &[OfferMovedShown]) -> ShownChange {
    let moved: Vec<&str> = offers_moved
        .iter()
        .map(|offer| offer.shown.as_str())
        .collect();
    ShownChange {
        label: "Offres reprises".to_string(),
        detail: None,
        value: Some(if moved.is_empty() {
            NONE.to_string()
        } else {
            comptoir_kernel::joined_in_french(&moved)
        }),
    }
}

/// The line of a merge that says the offer the article kept prefers once merged, and whose it was.
fn preferred_offer_change(merge: &ArticleMerge, suppliers: &[Supplier]) -> ShownChange {
    let (kept, merged) = (merge.kept.name().value(), merge.merged.name().value());
    match &merge.preferred_offer {
        Some(preferred) => {
            let of_the_merged = merge
                .offers_moved
                .iter()
                .any(|offer| offer.id() == preferred.id());
            let supplier = suppliers
                .iter()
                .find(|supplier| supplier.id() == preferred.supplier_id())
                .map(|supplier| supplier.name().value().to_string());
            ShownChange {
                label: "Offre retenue".to_string(),
                detail: Some(format!(
                    "celle de {}",
                    if of_the_merged { merged } else { kept }
                )),
                value: supplier,
            }
        }
        None => ShownChange {
            label: "Offre retenue".to_string(),
            detail: None,
            value: Some(NONE.to_string()),
        },
    }
}

/// What a merge does, written: its lines, the offers moved by supplier and pack, the preferred
/// offer and the recipes that hold both articles said in one sentence.
fn merge_shown(
    merge: &ArticleMerge,
    suppliers: &[Supplier],
    costs: &[RecipeAtAnotherPrice],
) -> ShownArticleMerge {
    let (kept, merged) = (merge.kept.name().value(), merge.merged.name().value());
    let mut changes: Vec<ShownChange> = merge
        .recipes_following
        .iter()
        .map(|recipe| ShownChange {
            label: recipe.name().to_string(),
            detail: Some(format!("{merged} devient {kept}")),
            value: cost_after(recipe, costs),
        })
        .collect();
    let offers_moved: Vec<OfferMovedShown> = merge
        .offers_moved
        .iter()
        .map(|offer| OfferMovedShown {
            offer_id: offer.id().to_string(),
            shown: offer_shown(offer, suppliers),
        })
        .collect();
    changes.push(offers_moved_change(&offers_moved));
    changes.push(preferred_offer_change(merge, suppliers));
    let holding_both: Vec<&str> = merge
        .recipes_holding_both
        .iter()
        .map(ArticleUse::name)
        .collect();
    let holding_both_said = match holding_both.len() {
        0 => None,
        1 => Some(format!(
            "La recette {} contient les deux articles{BEFORE_A_COLON} elle gardera deux lignes de {kept}.",
            listed_in_french(&holding_both)
        )),
        _ => Some(format!(
            "Les recettes {} contiennent les deux articles{BEFORE_A_COLON} elles garderont deux lignes de {kept}.",
            listed_in_french(&holding_both)
        )),
    };
    let footnote = format!(
        "{} {UNDONE_FROM_ACTIVITE}",
        holding_both_said.as_deref().unwrap_or(HOLDING_BOTH)
    );
    ShownArticleMerge {
        kept_article_id: merge.kept.id().to_string(),
        merged_article_id: merge.merged.id().to_string(),
        title: format!("Fusionner {merged}"),
        text: format!(
            "{merged} dispara\u{EE}t{BEFORE_A_COLON} ses recettes et ses offres passent \u{E0} l'article que tu gardes."
        ),
        changes,
        offers_moved,
        preferred_offer_id: merge
            .preferred_offer
            .as_ref()
            .map(|offer| offer.id().to_string()),
        recipes_following: merge.recipes_following.iter().map(recipe_named).collect(),
        recipes_holding_both: merge
            .recipes_holding_both
            .iter()
            .map(recipe_named)
            .collect(),
        holding_both_said,
        note: format!(
            "Du m\u{EA}me type, {}. Ses offres et ses prix restent les siens.",
            type_said(merge.kept.article_type())
        ),
        footnote,
    }
}

/// The cost per unit a recipe that follows the article merged has once merged, as its line writes
/// it (`0,38 € / pièce`, after `au moins` when it misses something); none for a recipe the costs
/// do not reach.
fn cost_after(recipe: &ArticleUse, costs: &[RecipeAtAnotherPrice]) -> Option<String> {
    let ArticleUse::Recipe { id, .. } = recipe else {
        return None;
    };
    let id = id.to_string();
    costs
        .iter()
        .find(|costed| costed.recipe_id.to_string() == id)
        .map(|costed| {
            format!(
                "{} {}",
                per_unit_shown(&costed.after),
                shown_per_reference_unit(costed.after.per_unit.unit())
            )
        })
}

/// The costs of the recipes the merge reaches, today at the venue with the labour given, once the
/// article merged costs as the article kept at the preferred offer the merge gives it
/// (`PricesToChange::ArticlesMerged`).
async fn merge_costs<P, R, I, A, V, E>(
    costs: &FullCostsPorts<'_, P, R, I, A, V, E>,
    merge: &ArticleMerge,
    counted_parts: CountedParts,
) -> Result<Vec<RecipeAtAnotherPrice>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let prices = PricesToChange::ArticlesMerged {
        merged: Uuid::from(merge.merged.id()).into(),
        kept: Uuid::from(merge.kept.id()).into(),
        preferred_offer: merge
            .preferred_offer
            .as_ref()
            .map(|offer| Uuid::from(offer.id()).into()),
    };
    Ok(costs_at_another_price(costs, prices, counted_parts)
        .await?
        .recipes)
}

/// What merging an article into the one kept would change, written nowhere and read outside any
/// write unit, as the sheet `Article-fusionner` shows it: each recipe that follows with its cost
/// once merged, with the labour given. A merge the domain would refuse is refused as the merge is,
/// in French on its field.
pub async fn preview_article_merge_inner<U, A, R, C, E, P, RR, I, AA, V>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    costs: &FullCostsPorts<'_, P, RR, I, AA, V, E>,
    asked: ArticleMergeAsked,
    counted_parts: CountedParts,
) -> Result<ShownArticleMerge, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: ArticleMergeReading<Error = E>,
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    RR: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    AA: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    merge_previewed_with_its_costs(ports, costs, asked, counted_parts)
        .await?
        .map(|previewed| previewed.shown)
}

/// A merge as its preview reads it, for the inspector of its request (CPT-16.17): the preview as
/// the sheet shows it, the cost of each recipe it reaches before and after, and the two lines it
/// always says, the offers it moves and the offer kept, each by what it is rather than its words.
pub(super) struct MergePreviewed {
    pub(super) shown: ShownArticleMerge,
    pub(super) costs: Vec<RecipeAtAnotherPrice>,
    pub(super) offers_moved: ShownChange,
    pub(super) preferred_offer: ShownChange,
}

/// What merging an article into the one kept would change, as `preview_article_merge_inner` says
/// it, with the cost of each recipe it reaches before and after the merge (CPT-16.17, the request
/// of a merge): a refusal of the merge inside, a failure of the database outside.
pub(super) async fn merge_previewed_with_its_costs<U, A, R, C, E, P, RR, I, AA, V>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    costs: &FullCostsPorts<'_, P, RR, I, AA, V, E>,
    asked: ArticleMergeAsked,
    counted_parts: CountedParts,
) -> Result<Result<MergePreviewed, ErrorDto>, ErrorDto>
where
    U: PurchasingUnit<E>,
    R: ArticleMergeReading<Error = E>,
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    RR: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    AA: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let merge = match previewed_merge(ports, asked).await? {
        Ok(merge) => merge,
        Err(refusal) => return Ok(Err(merge_refused(refusal, asked))),
    };
    let recipes = match merge_costs(costs, &merge, counted_parts).await {
        Ok(recipes) => recipes,
        Err(failure @ ErrorDto::Database { .. }) => return Err(failure),
        Err(refused) => return Ok(Err(refused)),
    };
    let suppliers = ports
        .unit
        .list_suppliers()
        .await
        .map_err(ErrorDto::database)?;
    let offers_moved: Vec<OfferMovedShown> = merge
        .offers_moved
        .iter()
        .map(|offer| OfferMovedShown {
            offer_id: offer.id().to_string(),
            shown: offer_shown(offer, &suppliers),
        })
        .collect();
    Ok(Ok(MergePreviewed {
        shown: merge_shown(&merge, &suppliers, &recipes),
        offers_moved: offers_moved_change(&offers_moved),
        preferred_offer: preferred_offer_change(&merge, &suppliers),
        costs: recipes,
    }))
}

/// The merge as its preview reads it, outside any write unit, or the refusal of the domain.
async fn previewed_merge<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    asked: ArticleMergeAsked,
) -> Result<Result<ArticleMerge, Refusal<MergeArticlesOutcome>>, ErrorDto>
where
    R: ArticleMergeReading<Error = E>,
    E: Display,
{
    let request = PreviewArticleMergeRequest {
        kept_article_id: asked.kept_article_id.into(),
        merged_article_id: asked.merged_article_id.into(),
        preferred_offer_id: asked.preferred_offer_id.map(Into::into),
    };
    preview_article_merge(ports.uses_reading, request)
        .await
        .map_err(ErrorDto::database)
}

/// Merges an article into the one kept in one unit, each change journaled with the actor of the
/// ports: its offers moved, the offer chosen made preferred, every component that named it pointed
/// at the article kept, then the article merged deleted; answers what the merge did, as its preview
/// says it, the cost of each recipe that follows read as its preview reads it, just before the
/// merge. A merge the domain refuses is refused in French on its field, and nothing is kept.
pub async fn merge_articles_inner<U, A, R, C, E, P, RR, I, AA, V>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    costs: &FullCostsPorts<'_, P, RR, I, AA, V, E>,
    asked: ArticleMergeAsked,
    counted_parts: CountedParts,
) -> Result<ShownArticleMerge, ErrorDto>
where
    U: PurchasingUnit<E>,
    A: UsesPort<U::Stores, Error = E> + ArticleComponents<U::Stores, Error = E>,
    R: ArticleMergeReading<Error = E>,
    C: ArticleSales<U::Stores, Error = E>,
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    RR: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    AA: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    // A merge the preview refuses is refused by the merge too, which says it.
    let recipes = match previewed_merge(ports, asked).await? {
        Ok(previewed) => merge_costs(costs, &previewed, counted_parts).await?,
        Err(_) => Vec::new(),
    };
    let request = MergeArticlesRequest {
        kept_article_id: asked.kept_article_id.into(),
        merged_article_id: asked.merged_article_id.into(),
        preferred_offer_id: asked.preferred_offer_id.map(Into::into),
        actor: ports.actor.clone(),
    };
    let merge_ports = MergeArticlesPorts {
        writes: ports.unit,
        uses: ports.uses,
        sales: ports.sales,
    };
    let merge = merge_articles(merge_ports, request)
        .await
        .map_err(ErrorDto::database)?
        .map_err(|refusal| merge_refused(refusal, asked))?;
    let suppliers = ports
        .unit
        .list_suppliers()
        .await
        .map_err(ErrorDto::database)?;
    Ok(merge_shown(&merge, &suppliers, &recipes))
}

/// The Tauri commands of the move of an offer and of the merge of two articles, each its operation
/// on the Purchasing of the application, the actor of each write the one Purchasing is composed
/// with.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use super::super::ShownOn;
    use super::{ArticleMergeAsked, OfferMoveAsked};
    use crate::contract::{ErrorDto, OfferWithItsUnitPrice, ShownArticleMerge, ShownOfferMove};
    use crate::export::folder_of_the_data;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// Moves an offer to another article, and to one of its variants when it has variants.
    #[tauri::command]
    #[specta::specta]
    pub async fn move_offer(
        purchasing: State<'_, Purchasing>,
        offer_id: Uuid,
        article_id: Uuid,
        variant_id: Option<Uuid>,
    ) -> Result<OfferWithItsUnitPrice, ErrorDto> {
        let asked = OfferMoveAsked {
            offer_id,
            article_id,
            variant_id,
        };
        super::move_offer_inner(&purchasing.ports().await, asked).await
    }

    /// What moving an offer to an article would change, on the parts the station counts.
    #[tauri::command]
    #[specta::specta]
    pub async fn preview_offer_move(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        offer_id: Uuid,
        article_id: Uuid,
        variant_id: Option<Uuid>,
    ) -> Result<ShownOfferMove, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts;
        let asked = OfferMoveAsked {
            offer_id,
            article_id,
            variant_id,
        };
        super::preview_offer_move_inner(&ports, purchasing.uses_reading, asked, counted_parts).await
    }

    /// What merging an article into the one kept would change, on the parts the station
    /// counts.
    #[tauri::command]
    #[specta::specta]
    pub async fn preview_article_merge(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        kept_article_id: Uuid,
        merged_article_id: Uuid,
        preferred_offer_id: Option<Uuid>,
    ) -> Result<ShownArticleMerge, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts;
        let asked = ArticleMergeAsked {
            kept_article_id,
            merged_article_id,
            preferred_offer_id,
        };
        super::preview_article_merge_inner(&purchasing, &costs, asked, counted_parts).await
    }

    /// Merges an article into the one kept, on the parts the station counts.
    #[tauri::command]
    #[specta::specta]
    pub async fn merge_articles(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        kept_article_id: Uuid,
        merged_article_id: Uuid,
        preferred_offer_id: Option<Uuid>,
    ) -> Result<ShownArticleMerge, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let counted_parts = ShownOn::kept_in(folder_of_the_data(database.inner())).counted_parts;
        let asked = ArticleMergeAsked {
            kept_article_id,
            merged_article_id,
            preferred_offer_id,
        };
        super::merge_articles_inner(&purchasing, &costs, asked, counted_parts).await
    }
}
