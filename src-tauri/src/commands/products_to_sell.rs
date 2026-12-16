//! The reads of the screen Canaux beside the channels (CPT-13.11): the products a channel may still
//! sell whose name holds a search, each with the full cost one piece would have there; the choices
//! of VAT of a product on a channel; and its choices of packaging. Then the products a channel
//! sells, as its table shows them (CPT-13.5). Recipes, Purchasing and
//! Profitability meet here; every word and figure is written by the core, the interface shows
//! them. They write nothing.

use std::collections::HashMap;
use std::fmt::Display;

use comptoir_kernel::{
    Ratio, Unit, folded_for_a_search, in_french_order, joined_in_french, shown_amount,
    shown_amount_per_reference_unit, shown_count, shown_number, shown_quantity_value,
    shown_unit_price_amount,
};
use comptoir_profitability::{
    ApplianceReading, ArticleToSell, ChannelCostPart, CostBeforeTheChannel, FullCostPorts,
    FullCostToSell, FullCostsToSellPorts, Margin, ProductToSell, RecipeToSell, VatRateChoices,
    VatRatePorts, read_channels, read_full_costs_to_sell_on, read_the_venue, read_vat_rate_choices,
    unknown_channel_message,
};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, ArticleUnitPrice, OfferReading, ReadUnitPricePorts,
    list_articles, list_articles_with_their_unit_prices,
};
use comptoir_recipes::{CategoryReading, IngredientReading, RecipeReading, list_categories};
use uuid::Uuid;

use super::channels::{shown_rate, unknown_channel};
use super::component_proposals::{PROPOSALS_PER_KIND, holds, judged};
use super::full_costs::{
    at_least, counted_of, exact_margin, failure, left_out_said, margins_on_channel,
    missing_on_a_channel, product_of, refused, shown_margin, sold_product,
};
use crate::contract::{
    CountedParts, ErrorDto, ExactMargin, MarginStateShown, PackagingChoice, ProductProposal,
    ProductProposals, ProductSoldOnChannel, ProductsSoldOnChannel, ProductsSoldOnChannelWithExact,
    ShownMargin, SoldProduct, VatRateChoice, WithExact,
};
use crate::profitability::{FullCostsPorts, VenueReadings};
use crate::sales::type_to_sell;

/// The subtitle of an article resold as it is, before its price.
const RESOLD_AS_IT_IS: &str = "Revendu tel quel";

/// The subtitle of a recipe, before its category.
const RECIPE: &str = "Recette";

/// What a cost that misses something is said with, after the subtitle of its product.
const INCOMPLETE_COST: &str = "co\u{FB}t incomplet";

/// What the rate of a product without a VAT rate is said with, its margin being unknown.
const VAT_RATE_MISSING: &str = "TVA manquante";

/// What the section of a channel that sells nothing says of its products.
const NO_PRODUCT: &str = "aucun";

/// What a unit price or a cost is said with when there is none.
const WITHOUT_A_PRICE: &str = "sans prix";

/// The choice of no packaging, after the articles.
const NO_PACKAGING: &str = "aucun";

/// An amount for one piece, as a proposal and a choice of packaging write it: `1,10 € la pièce`.
fn per_piece(amount: &comptoir_kernel::Amount) -> String {
    format!("{} la pi\u{E8}ce", shown_unit_price_amount(amount))
}

/// A unit price of Purchasing as a choice of packaging writes it: for a piece, `0,28 € la pièce`;
/// for another unit, for its reference quantity, `2,50 € / kg`; `sans prix` without one.
fn unit_price_said(unit_price: &ArticleUnitPrice) -> String {
    match unit_price {
        Ok(priced) if priced.per.unit() == Unit::Piece => per_piece(&priced.amount),
        Ok(priced) => shown_amount_per_reference_unit(&priced.amount, priced.per.unit()),
        Err(_) => WITHOUT_A_PRICE.to_string(),
    }
}

/// What the full cost of a product to sell is made of, as the line of the popover says it: the
/// purchase price of an article, which counts no labour nor workshop, or the full cost per piece of
/// a recipe, then the flat amount of the channel when it has one; then what the parts counted
/// leave out of a recipe (`sans énergie`, `matière seule`).
fn detail_of(cost: &FullCostToSell, counted_parts: CountedParts) -> String {
    let flat_amount = cost
        .channel_costs
        .parts
        .iter()
        .find_map(|part| match part {
            ChannelCostPart::FlatAmount(amount) => Some(amount),
            ChannelCostPart::Packaging(_) => None,
        })
        .map(|amount| format!(" et le forfait de {} du canal", shown_amount(amount)))
        .unwrap_or_default();
    match (&cost.before_the_channel, left_out_said(counted_parts)) {
        (CostBeforeTheChannel::Article(_), _) => {
            format!("son prix d'achat{flat_amount}, sans main d'oeuvre ni atelier")
        }
        (CostBeforeTheChannel::Recipe(_), None) => {
            format!("son co\u{FB}t complet par pi\u{E8}ce{flat_amount}")
        }
        (CostBeforeTheChannel::Recipe(_), Some(left_out)) => {
            format!("son co\u{FB}t complet par pi\u{E8}ce{flat_amount}, {left_out}")
        }
    }
}

/// What the search keeps of a recipe or an article beside what Profitability reads of it: the key
/// of its icon, and the identifier and the name of its category, none for an article or a recipe
/// in none.
struct Listed {
    to_sell: ProductToSell,
    icon: String,
    category: Option<(String, String)>,
}

/// A product proposed with the full cost it would have on the channel, of the parts counted.
fn proposal_of(
    listed: &Listed,
    cost: &FullCostToSell,
    counted_parts: CountedParts,
) -> ProductProposal {
    let total = cost.total(counted_of(counted_parts));
    let is_incomplete = !total.is_complete();
    let subtitle_shown = match (&listed.to_sell, &cost.before_the_channel) {
        (ProductToSell::Article(_), CostBeforeTheChannel::Article(part)) => {
            let price = part.priced.as_ref().map_or_else(
                |_| WITHOUT_A_PRICE.to_string(),
                |priced| per_piece(&priced.cost),
            );
            format!("{RESOLD_AS_IT_IS}, {price}")
        }
        _ => match &listed.category {
            Some((_, name)) => format!("{RECIPE}, {name}"),
            None => RECIPE.to_string(),
        },
    };
    ProductProposal {
        product: sold_product(cost.product),
        name: listed.to_sell.name().to_string(),
        icon: listed.icon.clone(),
        category_id: listed.category.as_ref().map(|(id, _)| id.clone()),
        subtitle_shown,
        counted_parts,
        full_cost_shown: at_least(shown_amount(&total.per_piece), is_incomplete),
        full_cost_detail_shown: detail_of(cost, counted_parts),
        is_incomplete,
        missing: total
            .missing
            .iter()
            .map(|cause| missing_on_a_channel(cause, cost.product))
            .collect(),
    }
}

/// The recipes and the articles whose name holds the search, already folded, each kind in the
/// order of French: every recipe with its category, then every article.
async fn listed_with_the_search<P, R, E>(
    articles: &P,
    recipes: &R,
    searched: &str,
) -> Result<Vec<Listed>, ErrorDto>
where
    P: ArticleReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    E: Display,
{
    let categories = list_categories(recipes).await.map_err(ErrorDto::database)?;
    let category_of: HashMap<String, String> = categories
        .iter()
        .map(|category| {
            let id = category.id().to_string();
            (id, category.name().value().to_string())
        })
        .collect();
    let mut found_recipes: Vec<Listed> = comptoir_recipes::list_recipes(recipes)
        .await
        .map_err(ErrorDto::database)?
        .into_iter()
        .filter(|recipe| holds(recipe.name.value(), searched))
        .map(|recipe| {
            let category = recipe.category_id.and_then(|id| {
                let id = id.to_string();
                category_of.get(&id).map(|name| (id, name.clone()))
            });
            Listed {
                to_sell: ProductToSell::Recipe(RecipeToSell {
                    id: Uuid::from(recipe.id).into(),
                    name: recipe.name.value().to_string(),
                    yield_unit: recipe.r#yield.quantity().unit(),
                }),
                icon: recipe.icon.name().to_string(),
                category,
            }
        })
        .collect();
    let mut found_articles: Vec<Listed> = list_articles(articles)
        .await
        .map_err(ErrorDto::database)?
        .into_iter()
        .filter(|article| holds(article.name().value(), searched))
        .map(|article| Listed {
            to_sell: ProductToSell::Article(ArticleToSell {
                id: Uuid::from(article.id()).into(),
                name: article.name().value().to_string(),
                article_type: type_to_sell(article.article_type()),
                unit: article.unit(),
            }),
            icon: article.icon().as_str().to_string(),
            category: None,
        })
        .collect();
    for found in [&mut found_recipes, &mut found_articles] {
        found.sort_by(|first, second| {
            in_french_order(first.to_sell.name(), second.to_sell.name()).into()
        });
    }
    found_recipes.extend(found_articles);
    Ok(found_recipes)
}

/// The products the channel that has the identifier may sell and does not sell yet whose name
/// holds the search, whatever its accents, its ligatures and its case, as a component is searched
/// (CPT-07.23): the recipes whose yield is a number of pieces, then the articles resold as they are
/// dosed in pieces, never a packaging, each kind in the order of French and bounded to
/// `PROPOSALS_PER_KIND`; each with the full cost one piece would have on the channel today at the
/// venue, sold without packaging, of the parts counted. The search is judged as that of a
/// component. A channel none has is refused on `channelId`. The reads do not grow with the
/// products: the recipes, the categories and the articles once each, then what the full costs
/// read.
pub async fn list_products_to_sell_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    search: String,
    counted_parts: CountedParts,
) -> Result<ProductProposals, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    judged(&search)?;
    let searched = folded_for_a_search(&search);
    let listed =
        listed_with_the_search(ports.costs.purchasing, ports.costs.recipes, &searched).await?;
    let products: Vec<ProductToSell> = listed.iter().map(|found| found.to_sell.clone()).collect();
    let (recipes, articles) = (
        ports.costs.recipes_to_cost(),
        ports.costs.articles_to_cost(),
    );
    let to_sell_ports = FullCostsToSellPorts {
        costs: FullCostPorts {
            recipes: &recipes,
            articles: &articles,
            charges: ports.venue,
            settings: ports.venue,
            kwh_prices: ports.venue,
            station_time: ports.costs.station_time,
        },
        channels: ports.venue,
        sales: ports.venue,
    };
    let costs = read_full_costs_to_sell_on(to_sell_ports, channel_id.into(), &products)
        .await
        .map_err(failure)?
        .map_err(|refusal| refused(&refusal))?;
    let (mut recipes_kept, mut articles_kept) = (0, 0);
    let mut proposals = Vec::new();
    for cost in &costs {
        let Some(found) = listed
            .iter()
            .find(|found| found.to_sell.product() == cost.product)
        else {
            continue;
        };
        let kept = match found.to_sell {
            ProductToSell::Recipe(_) => &mut recipes_kept,
            ProductToSell::Article(_) => &mut articles_kept,
        };
        if *kept < PROPOSALS_PER_KIND {
            *kept += 1;
            proposals.push(proposal_of(found, cost, counted_parts));
        }
    }
    let count = u64::try_from(proposals.len()).expect("a count of proposals fits a u64");
    Ok(ProductProposals {
        proposals,
        proposals_shown: shown_count(count, "proposition", "propositions"),
    })
}

/// A rate of VAT as its choice is sent, as typed: `5,5`.
fn sent(rate: &Ratio) -> String {
    shown_quantity_value(rate)
}

/// The choices of VAT a pop-up offers, the channel's first said as such.
fn choices_of(choices: &VatRateChoices) -> Vec<VatRateChoice> {
    let own = choices.of_its_own.as_ref();
    let of_the_channel = choices.of_the_channel.as_ref().map(|rate| VatRateChoice {
        label_shown: format!("{}, celle du canal", shown_rate(rate).0),
        vat_rate: String::new(),
        is_the_channels: true,
        is_chosen: own.is_none_or(|own| own == rate),
    });
    let others = choices.others.iter().map(|rate| VatRateChoice {
        label_shown: shown_rate(rate).0,
        vat_rate: sent(rate),
        is_the_channels: false,
        is_chosen: own == Some(rate),
    });
    of_the_channel.into_iter().chain(others).collect()
}

/// The choices of VAT of a product on the channel that has the identifier (CPT-13.11): the default
/// rate of the channel first (`5,5 %, celle du canal`), sent empty so that the product takes it
/// again, then every other rate typed at the venue, on a channel or on a sale, each once, from the
/// lowest; the rate the product has there chosen, the channel's for a product without one of its
/// own or not sold there. None at a venue not subject to VAT (Q-1103). A channel none has is
/// refused on `channelId`, and a station without a venue yet.
pub async fn list_vat_rate_choices_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    product: SoldProduct,
) -> Result<Vec<VatRateChoice>, ErrorDto>
where
    V: VenueReadings<E>,
    E: Display,
{
    let vat_ports = VatRatePorts {
        venue: ports.venue,
        channels: ports.venue,
        sales: ports.venue,
    };
    let read = read_vat_rate_choices(vat_ports, channel_id.into(), product_of(product))
        .await
        .map_err(ErrorDto::database)?;
    let choices = read.map_err(|refusal| refused(&refusal))?;
    Ok(choices.as_ref().map(choices_of).unwrap_or_default())
}

/// The choices of packaging of a product on the channel that has the identifier (CPT-13.11): every
/// article of the type packaging, in the order of French, with its unit price today at the venue
/// written (`0,28 € la pièce`), then `aucun`; each article that packs the product there chosen,
/// `aucun` when none does or the product is not sold there. A channel none has is refused on
/// `channelId`. Four reads, whatever the number of articles and channels.
pub async fn list_packaging_choices_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    product: SoldProduct,
) -> Result<Vec<PackagingChoice>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let channels = read_channels(ports.venue)
        .await
        .map_err(ErrorDto::database)?;
    let channel_id = comptoir_profitability::ChannelId::from(channel_id);
    if !channels.iter().any(|channel| channel.id() == channel_id) {
        return Err(unknown_channel(
            "channelId",
            &unknown_channel_message(channel_id),
        ));
    }
    let sales = ports
        .venue
        .sales_of_product(product_of(product))
        .await
        .map_err(ErrorDto::database)?;
    let packing: Vec<Uuid> = sales
        .iter()
        .find(|sale| sale.channel_id() == channel_id)
        .map(|sale| {
            sale.packaging()
                .iter()
                .map(|packaging| Uuid::from(packaging.article_id))
                .collect()
        })
        .unwrap_or_default();
    let unit_price_ports = ReadUnitPricePorts {
        articles: ports.costs.purchasing,
        offers: ports.costs.purchasing,
        station_time: ports.costs.station_time,
    };
    let mut articles = list_articles_with_their_unit_prices(unit_price_ports)
        .await
        .map_err(ErrorDto::database)?;
    articles.retain(|read| read.article.article_type() == purchasing::ArticleType::Packaging);
    articles.sort_by(|first, second| {
        in_french_order(first.article.name().value(), second.article.name().value()).into()
    });
    let choices = articles.iter().map(|read| {
        let id = Uuid::from(read.article.id());
        PackagingChoice {
            article_id: Some(id.to_string()),
            name: read.article.name().value().to_string(),
            icon: Some(read.article.icon().as_str().to_string()),
            unit_price_shown: Some(unit_price_said(&read.unit_price)),
            is_chosen: packing.contains(&id),
        }
    });
    let none = PackagingChoice {
        article_id: None,
        name: NO_PACKAGING.to_string(),
        icon: None,
        unit_price_shown: None,
        is_chosen: packing.is_empty(),
    };
    Ok(choices.chain(std::iter::once(none)).collect())
}

/// The names of the articles that pack a product on its channel, in their order, those without a
/// cost after those with one; none without packaging.
fn packaging_named(margin: &Margin) -> Option<String> {
    let costs = &margin.full_cost.channel_costs;
    let costed = costs.parts.iter().filter_map(|part| match part {
        ChannelCostPart::Packaging(part) => Some(part.article.name.as_str()),
        ChannelCostPart::FlatAmount(_) => None,
    });
    let missing = costs
        .missing
        .iter()
        .map(|missing| missing.article.name.as_str());
    let names: Vec<&str> = costed.chain(missing).collect();
    (!names.is_empty()).then(|| joined_in_french(&names))
}

/// Whether a margin is to look at, as the table marks it: under the target of its channel, its
/// cost incomplete, or its VAT rate missing.
fn is_to_look_at(state: MarginStateShown) -> bool {
    matches!(
        state,
        MarginStateShown::Under | MarginStateShown::Incomplete | MarginStateShown::NoVatRate
    )
}

/// The margin and the rate of a row as their cells write them: `au plus` before both when the
/// cost is incomplete; without a VAT rate, no margin and the rate said missing.
fn cells_of(shown: &ShownMargin) -> (Option<String>, String) {
    let at_most = |figure: &str| match &shown.at_most_shown {
        Some(words) => format!("{words} {figure}"),
        None => figure.to_string(),
    };
    let margin = shown.margin_shown.as_deref().map(at_most);
    let rate = shown
        .rate_shown
        .as_deref()
        .map_or_else(|| VAT_RATE_MISSING.to_string(), at_most);
    (margin, rate)
}

/// A product sold on the channel as its row shows it, by what the search keeps of it.
fn sold_on_channel(
    listed: &Listed,
    margin: &Margin,
    counted_parts: CountedParts,
) -> ProductSoldOnChannel {
    let shown = shown_margin(margin, counted_parts);
    let named = match (&listed.to_sell, &listed.category) {
        (ProductToSell::Article(_), _) => RESOLD_AS_IT_IS,
        (ProductToSell::Recipe(_), Some((_, name))) => name.as_str(),
        (ProductToSell::Recipe(_), None) => RECIPE,
    };
    let is_complete = margin
        .full_cost
        .total(counted_of(counted_parts))
        .is_complete();
    let subtitle_shown = if is_complete {
        named.to_string()
    } else {
        format!("{named}, {INCOMPLETE_COST}")
    };
    let (margin_cell_shown, rate_cell_shown) = cells_of(&shown);
    ProductSoldOnChannel {
        sale_id: margin.sale_id().to_string(),
        name: listed.to_sell.name().to_string(),
        icon: listed.icon.clone(),
        subtitle_shown,
        packaging_named: packaging_named(margin),
        margin_cell_shown,
        rate_cell_shown,
        is_to_look_at: is_to_look_at(shown.state),
        margin: shown,
    }
}

/// How many products a channel sells and how many to look at, as its section says it: `aucun`,
/// `5`, `5, dont 1 sous l'objectif` when every one to look at is under the target, `4, dont 3 à
/// regarder` otherwise.
fn products_said(products: &[ProductSoldOnChannel]) -> String {
    let count = |kept: usize| shown_number(u64::try_from(kept).expect("a count fits a u64"));
    if products.is_empty() {
        return NO_PRODUCT.to_string();
    }
    let to_look_at = products.iter().filter(|sold| sold.is_to_look_at).count();
    let under = products
        .iter()
        .filter(|sold| sold.margin.state == MarginStateShown::Under)
        .count();
    let all = count(products.len());
    match to_look_at {
        0 => all,
        _ if to_look_at == under => format!("{all}, dont {} sous l'objectif", count(under)),
        _ => format!("{all}, dont {} \u{E0} regarder", count(to_look_at)),
    }
}

/// The products sold on the channel that has the identifier as its table shows them (CPT-13.5),
/// today at the venue, of the parts counted: those to look at first (under the target,
/// incomplete, or without a VAT rate), then the others, each in the order the products of a
/// channel are listed, each with its name, its icon, its subtitle and its packaging named, its
/// margin and its rate as their cells write them; how many there are; and whether the venue is
/// subject to VAT, a station without a venue yet being so. A channel none has is refused on
/// `id`, and a station without a venue yet when something is sold on it. The reads do not grow
/// with the products: the margins, then the venue, the recipes, the categories and the articles
/// once each.
pub async fn read_products_sold_on_channel_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    counted_parts: CountedParts,
) -> Result<ProductsSoldOnChannel, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let read =
        read_products_sold_on_channel_with_exact_inner(ports, channel_id, counted_parts).await?;
    Ok(ProductsSoldOnChannel {
        subject_to_vat: read.subject_to_vat,
        products_shown: read.products_shown,
        products: read
            .products
            .into_iter()
            .map(|product| product.shown)
            .collect(),
    })
}

/// The products sold on a channel as `read_products_sold_on_channel_inner` reads them, each with
/// the exact values of its margin beside it.
pub async fn read_products_sold_on_channel_with_exact_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    channel_id: Uuid,
    counted_parts: CountedParts,
) -> Result<ProductsSoldOnChannelWithExact, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E> + CategoryReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let margins = margins_on_channel(ports, channel_id, counted_parts).await?;
    let venue = read_the_venue(ports.venue)
        .await
        .map_err(ErrorDto::database)?;
    let listed = if margins.is_empty() {
        Vec::new()
    } else {
        listed_with_the_search(ports.costs.purchasing, ports.costs.recipes, "").await?
    };
    let products: Vec<WithExact<ProductSoldOnChannel, ExactMargin>> = margins
        .iter()
        .filter_map(|margin| {
            listed
                .iter()
                .find(|found| found.to_sell.product() == margin.product())
                .map(|found| WithExact {
                    shown: sold_on_channel(found, margin, counted_parts),
                    exact: exact_margin(margin, counted_parts),
                })
        })
        .collect();
    let shown: Vec<ProductSoldOnChannel> = products
        .iter()
        .map(|product| product.shown.clone())
        .collect();
    Ok(ProductsSoldOnChannelWithExact {
        subject_to_vat: venue.as_ref().is_none_or(|venue| venue.is_subject_to_vat()),
        products_shown: products_said(&shown),
        products,
    })
}

/// The Tauri commands of what the screen Canaux reads beside the channels, each its operation on
/// the Purchasing, the Recipes and the venue settings of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        CountedParts, ErrorDto, PackagingChoice, ProductProposals, ProductsSoldOnChannel,
        SoldProduct, VatRateChoice,
    };
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The products a channel may still sell whose name holds the search, of the parts
    /// counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_products_to_sell(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        search: String,
        counted_parts: CountedParts,
    ) -> Result<ProductProposals, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_products_to_sell_inner(&ports, channel_id, search, counted_parts).await
    }

    /// The choices of VAT of a product on a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_vat_rate_choices(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
    ) -> Result<Vec<VatRateChoice>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_vat_rate_choices_inner(&ports, channel_id, product).await
    }

    /// The choices of packaging of a product on a channel.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_packaging_choices(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        product: SoldProduct,
    ) -> Result<Vec<PackagingChoice>, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::list_packaging_choices_inner(&ports, channel_id, product).await
    }

    /// The products sold on a channel as its table shows them, of the parts counted.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_products_sold_on_channel(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        channel_id: Uuid,
        counted_parts: CountedParts,
    ) -> Result<ProductsSoldOnChannel, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        super::read_products_sold_on_channel_inner(&ports, channel_id, counted_parts).await
    }
}
