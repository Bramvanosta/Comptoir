//! The operations of the supplier report (CPT-15.8): the report under Achats and the purchases of
//! one supplier, read by Purchasing (CPT-15.6) and composed here with what Recipes and
//! Profitability know of each article: the recipes that reach it at any depth, and how many of them
//! are under their target on the channel the station shows. Every figure, day, count and sentence
//! is written here, in the words of the mockups `Rapport-fournisseur`, `Rapport-un-fournisseur` and
//! `Rapport-prix-inchanges`; the interface computes nothing. They write nothing.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::fmt::Display;

use comptoir_kernel::{
    Amount, CalendarDay, Ratio as Exact, Sign, holds_the_search, in_french_order, said_day,
    said_day_beside, shown_amount, shown_amount_per_reference_unit, shown_count, shown_number,
    shown_per_reference_unit, shown_percentage, shown_reference_unit, shown_unit_price_amount,
};
use comptoir_profitability::{
    ApplianceReading, MarginState, Product, RecipeId, RecipeToCost, RecipesToCost, recipes_reaching,
};
use comptoir_purchasing::{
    self as purchasing, ArticleReading, ArticleType, ArticleUnitPrice, BoughtFromSupplier,
    ChangedPrice, CheaperElsewhere, EveryPurchasePrice, OfferBought, OfferReading, PriceChange,
    PurchasesOfSupplier, ReadPurchasesOfSupplierOutcome, ReadSupplierReportOutcome,
    SupplierReading, SupplierReport, SupplierReportPorts, read_purchases_of_supplier,
    read_supplier_report, report_day_by_default,
};
use comptoir_recipes::{IngredientReading, RecipeReading};
use uuid::Uuid;

use super::full_costs::{counted_of, margins_on_channel};
use super::input::typed_date;
use super::offers::{shown_pack, starting_a_sentence};
use super::purchase_prices::{PriceToShow, shown_purchase_prices};
use super::recipe_list::channel_shown_id;
use super::sidebar::ShownOn;
use crate::contract::{
    ChangedPriceShown, CheaperElsewhereShown, ErrorDto, ExactChangedPrice, ExactCheaperElsewhere,
    ExactCurvePrice, ExactOfferBought, ExactPriceCurve, ExactPurchasesOfSupplier,
    ExactSupplierReport, OfferBoughtShown, PriceCurve, PriceStanding, Ratio as ExactRatio,
    ReportDayChoice, ShownPurchasesOfSupplier, ShownSupplierReport, SupplierInTheReport, Tone,
    Toned, UnchangedPrices, WithExact, sentence_of,
};
use crate::profitability::{CostsPorts, FullCostsPorts, VenueReadings};

/// How many months "Depuis" offers: the first day of each of the twelve months before today's.
const MONTHS_OFFERED: u32 = 12;

/// The months of a year, back to a day of last year.
const MONTHS_IN_A_YEAR: u32 = 12;

/// What a supplier without a note is said with.
pub(super) const WITHOUT_A_NOTE: &str = "Sans note";

/// What a count of none of the other offers of a supplier says.
const NO_OTHER_OFFER: &str = "aucune";

/// What a count of none of the prices changed of a supplier says.
const NO_PRICE_CHANGED: &str = "aucun";

/// What the latest price of a supplier without any price up to today says.
const NO_PRICE: &str = "aucun prix";

/// What the change of an offer whose price did not move since the day says.
const UNCHANGED: &str = "inchang\u{E9}";

/// What the price of an offer without a current price says.
pub(super) const WITHOUT_A_PRICE: &str = "sans prix";

/// The word before the price of the pack of a preferred offer.
const PREFERRED: &str = "retenue";

/// The title of "Évolution des prix" when no offer has more than one price since the day.
const NO_PRICE_MOVED: &str = "Aucun prix n'a chang\u{E9}";

/// What "Évolution des prix" says of a supplier none of whose offers has a price.
const NO_OFFER_PRICED: &str = "Aucune offre n'a de prix.";

/// The percent a ratio is multiplied by to be written as a percentage.
pub(super) const PERCENT: i32 = 100;

/// The day the report is read since: the one asked, in the words a day is typed in or as the
/// wire writes it, refused on `since` when it is none; by default none, which the core reads as
/// the first day of the month two months before today's. A day typed without its year is the
/// latest such day not after today: `1er déc.` read in January is last December's. A day typed
/// with its year keeps it, and one after today is the core's to refuse.
fn day_asked(since: Option<&str>, today: &CalendarDay) -> Result<Option<CalendarDay>, ErrorDto> {
    let Some(text) = since else {
        return Ok(None);
    };
    let read = typed_date("since", text, today)?;
    if read.compare(today) != Sign::Positive {
        return Ok(Some(read));
    }
    // Read against a day of last year, a day without its year falls in last year; a day with its
    // year, or the 29 February of a year that has none, stays as first read.
    let a_year_before = today.first_day_of_the_month_before(MONTHS_IN_A_YEAR);
    let in_last_year = a_year_before.and_then(|day| typed_date("since", text, &day).ok());
    Ok(Some(in_last_year.unwrap_or(read)))
}

/// A day after today refused by the core, as the typed error.
fn after_today(message: &str) -> ErrorDto {
    ErrorDto::ReportDayAfterToday {
        message: sentence_of(message),
    }
}

/// A day as "Depuis" and a sentence say it: `le 1er sept. 2026`.
fn since_shown(day: &CalendarDay) -> String {
    format!("le {}", said_day(day))
}

/// A day as a line says it beside today: `le 1er sept.`, with its year when it is of another
/// year.
pub(super) fn the_day_beside(day: &CalendarDay, today: &CalendarDay) -> String {
    format!("le {}", said_day_beside(day, today))
}

/// The days "Depuis" offers, from the latest: the first day of each of the twelve months before
/// today's, the one read by default among them.
fn days_offered(today: &CalendarDay) -> Vec<ReportDayChoice> {
    let by_default = report_day_by_default(today);
    (1..=MONTHS_OFFERED)
        .filter_map(|months| today.first_day_of_the_month_before(months))
        .map(|day| ReportDayChoice {
            day: day.to_string(),
            shown: since_shown(&day),
            is_default: day.compare(&by_default) == Sign::Zero,
        })
        .collect()
}

/// A count written: `6`.
pub(super) fn number_shown(count: usize) -> String {
    shown_number(u64::try_from(count).unwrap_or(u64::MAX))
}

/// A count of things written with its noun: `16 offres retenues`.
pub(super) fn counted(count: usize, singular: &str, plural: &str) -> String {
    shown_count(u64::try_from(count).unwrap_or(u64::MAX), singular, plural)
}

/// A count in its plain tone, or the words of none in the muted tone.
fn count_or_none(count: usize, none: &str) -> Toned {
    if count == 0 {
        Toned {
            shown: none.to_string(),
            tone: Tone::Muted,
        }
    } else {
        Toned {
            shown: number_shown(count),
            tone: Tone::Plain,
        }
    }
}

/// The amount of a price in the unit of the figure: the unit price it gives the article (`3,20 €`)
/// with the unit it is for (`/ kg`), or the amount of the pack without a unit when the pack does
/// not convert.
pub(super) fn in_the_unit(
    unit_price: &ArticleUnitPrice,
    price: &purchasing::PurchasePrice,
) -> (String, Option<String>) {
    match unit_price {
        Ok(priced) => (
            shown_unit_price_amount(&priced.amount),
            Some(shown_per_reference_unit(priced.per.unit())),
        ),
        Err(_) => (shown_amount(price.amount()), None),
    }
}

/// The amount of a price in the unit of the figure, exact, for a difference.
fn figure_of(unit_price: &ArticleUnitPrice, price: &purchasing::PurchasePrice) -> Amount {
    unit_price
        .as_ref()
        .map_or_else(|_| price.amount().clone(), |priced| priced.amount.clone())
}

/// The change of a price since the day: its percentage over the price before with its sign
/// (`+14,3 %`, `-5,6 %`), or, from a price of zero, which no percentage compares with, the
/// difference in the unit of the figure (`+3,20 €`); a fall in the good tone.
fn change_shown(change: &PriceChange, before: &Amount, current: &Amount) -> Toned {
    let rises = change.current.amount().compare(change.before.amount()) == Sign::Positive;
    let written = change_percent(change).map_or_else(
        || shown_unit_price_amount(&current.minus(before)),
        |percent| shown_percentage(&percent),
    );
    Toned {
        shown: if rises {
            format!("+{written}")
        } else {
            written
        },
        tone: if rises { Tone::Plain } else { Tone::Good },
    }
}

/// The change of a price in percent of the price before, the figure its line writes; none from a
/// price of zero.
fn change_percent(change: &PriceChange) -> Option<Exact> {
    change
        .relative
        .as_ref()
        .map(|relative| relative.times(&Exact::from(PERCENT)))
}

/// A share of the preferred unit price in percent: what a difference with it writes; none against
/// a preferred unit price of zero.
pub(super) fn percent_of_the_preferred(difference: &Amount, preferred: &Amount) -> Option<Exact> {
    difference
        .euros()
        .divided_by(preferred.euros())
        .ok()
        .map(|share| share.times(&Exact::from(PERCENT)))
}

/// An amount in euros, exact.
pub(super) fn euros_of(amount: &Amount) -> ExactRatio {
    ExactRatio::of(amount.euros())
}

/// The unit price a price gives, exact, none when the pack does not convert.
pub(super) fn unit_price_of(unit_price: &ArticleUnitPrice) -> Option<ExactRatio> {
    unit_price
        .as_ref()
        .ok()
        .map(|priced| euros_of(&priced.amount))
}

/// The recipes that reach the article, at any depth, counted.
fn reaching(recipes: &[RecipeToCost], article: &purchasing::Article) -> Vec<RecipeId> {
    recipes_reaching(recipes, &[Uuid::from(article.id()).into()])
}

/// The type of an article as its line says it.
pub(super) fn type_said(article_type: ArticleType) -> &'static str {
    match article_type {
        ArticleType::Ingredient => "Ingr\u{E9}dient",
        ArticleType::Packaging => "Emballage",
        ArticleType::ResoldAsItIs => "Revendu tel quel",
    }
}

/// The price of a pack as a line says it, as the prices of an article say it: `plaque de 1 kg à
/// 9,40 €`, or for a pack without a name `500 g à 3,00 €`. Without an article before the pack, whose
/// gender is not known (G-25.20-3).
pub(super) fn pack_priced(amount: &Amount, pack: &purchasing::Pack) -> String {
    format!("{} \u{E0} {}", shown_pack(pack), shown_amount(amount))
}

/// The recipes reaching an article and those under their target on the channel shown, written:
/// `6, dont 1 sous l'objectif` in the bad tone, the count alone otherwise.
fn recipes_shown(reaching: &[RecipeId], under: &HashSet<RecipeId>) -> Toned {
    let under_count = reaching.iter().filter(|id| under.contains(id)).count();
    if under_count == 0 {
        Toned {
            shown: number_shown(reaching.len()),
            tone: Tone::Plain,
        }
    } else {
        Toned {
            shown: format!(
                "{}, dont {} sous l'objectif",
                number_shown(reaching.len()),
                number_shown(under_count)
            ),
            tone: Tone::Bad,
        }
    }
}

/// The order of the suppliers in the report, as the mockup lists them: the most preferred offers
/// first, then the latest price first, a supplier without one last, then the name in the order of
/// French.
fn in_the_order_of_the_report(first: &BoughtFromSupplier, second: &BoughtFromSupplier) -> Ordering {
    let by_preferred = second
        .preferred_offer_count
        .cmp(&first.preferred_offer_count);
    let by_latest = || match (&first.latest_price_on, &second.latest_price_on) {
        (Some(one), Some(other)) => other.compare(one).into(),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };
    let by_name = || {
        in_french_order(
            first.supplier.name().value(),
            second.supplier.name().value(),
        )
        .into()
    };
    by_preferred.then_with(by_latest).then_with(by_name)
}

/// What is bought from one supplier, as its line in the report shows it.
fn supplier_in_the_report(bought: &BoughtFromSupplier, today: &CalendarDay) -> SupplierInTheReport {
    SupplierInTheReport {
        id: bought.supplier.id().to_string(),
        name: bought.supplier.name().value().to_string(),
        note_shown: bought.supplier.note().unwrap_or(WITHOUT_A_NOTE).to_string(),
        preferred_offers_shown: number_shown(bought.preferred_offer_count),
        other_offers: count_or_none(bought.other_offer_count, NO_OTHER_OFFER),
        changed_prices: count_or_none(bought.changed_price_count, NO_PRICE_CHANGED),
        latest_price: Toned {
            shown: bought
                .latest_price_on
                .as_ref()
                .map_or_else(|| NO_PRICE.to_string(), |day| the_day_beside(day, today)),
            tone: Tone::Muted,
        },
    }
}

/// An article cheaper elsewhere, as "Moins cher ailleurs" says it.
fn cheaper_elsewhere_shown(cheaper: &CheaperElsewhere) -> CheaperElsewhereShown {
    let cheapest = &cheaper.cheapest_unit_price;
    let less = percent_of_the_preferred(&cheaper.difference, &cheaper.preferred_unit_price.amount)
        .map_or_else(
            || shown_unit_price_amount(&cheaper.difference),
            |percent| shown_percentage(&percent),
        );
    CheaperElsewhereShown {
        article_id: cheaper.article.id().to_string(),
        offer_id: cheaper.cheapest.offer.id().to_string(),
        name: cheaper.article.name().value().to_string(),
        icon: cheaper.article.icon().as_str().to_string(),
        said: format!(
            "{}, {} : {}, {less} de moins que l'offre retenue",
            cheaper.cheapest.supplier_name.value(),
            shown_pack(cheaper.cheapest.offer.pack()),
            shown_amount_per_reference_unit(&cheapest.amount, cheapest.per.unit()),
        ),
    }
}

/// An article cheaper elsewhere, exact.
fn exact_cheaper_elsewhere(cheaper: &CheaperElsewhere) -> ExactCheaperElsewhere {
    ExactCheaperElsewhere {
        offer_id: cheaper.cheapest.offer.id().to_string(),
        preferred_unit_price: euros_of(&cheaper.preferred_unit_price.amount),
        cheapest_unit_price: euros_of(&cheaper.cheapest_unit_price.amount),
        difference: euros_of(&cheaper.difference),
        difference_percent: percent_of_the_preferred(
            &cheaper.difference,
            &cheaper.preferred_unit_price.amount,
        )
        .map(|percent| ExactRatio::of(&percent)),
    }
}

/// An offer whose price changed, exact.
fn exact_changed_price(changed: &ChangedPrice) -> ExactChangedPrice {
    ExactChangedPrice {
        offer_id: changed.offer.id().to_string(),
        amount: euros_of(changed.change.current.amount()),
        amount_before: euros_of(changed.change.before.amount()),
        unit_price: unit_price_of(&changed.current_unit_price),
        unit_price_before: unit_price_of(&changed.unit_price_before),
        change_percent: change_percent(&changed.change).map(|percent| ExactRatio::of(&percent)),
    }
}

/// An offer whose price changed, as its line in "Prix changés" shows it.
fn changed_price_shown(
    changed: &ChangedPrice,
    recipes: Toned,
    today: &CalendarDay,
) -> ChangedPriceShown {
    let PriceChange {
        before, current, ..
    } = &changed.change;
    let (price, per) = in_the_unit(&changed.current_unit_price, current);
    let (price_before, _) = in_the_unit(&changed.unit_price_before, before);
    ChangedPriceShown {
        offer_id: changed.offer.id().to_string(),
        article_id: changed.article.id().to_string(),
        name: changed.article.name().value().to_string(),
        icon: changed.article.icon().as_str().to_string(),
        pack: shown_pack(changed.offer.pack()),
        supplier_id: changed.offer.supplier_id().to_string(),
        supplier_name: changed.supplier_name.value().to_string(),
        price,
        per,
        before: format!(
            "{price_before} avant {}",
            the_day_beside(current.date(), today)
        ),
        change: change_shown(
            &changed.change,
            &figure_of(&changed.unit_price_before, before),
            &figure_of(&changed.current_unit_price, current),
        ),
        recipes,
    }
}

/// The recipes under their target on the channel the station shows, with the labour it keeps:
/// none at a station without a channel.
async fn under_their_target<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    shown_on: ShownOn,
) -> Result<HashSet<RecipeId>, ErrorDto>
where
    P: ArticleReading<Error = E> + OfferReading<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let Some(channel) = channel_shown_id(ports, shown_on.channel_id).await? else {
        return Ok(HashSet::new());
    };
    let counted = counted_of(shown_on.counted_parts);
    let margins = margins_on_channel(ports, channel, shown_on.counted_parts).await?;
    Ok(margins
        .iter()
        .filter(|margin| {
            margin
                .total(counted)
                .is_ok_and(|total| total.state == MarginState::Under)
        })
        .filter_map(|margin| match margin.product() {
            Product::Recipe(id) => Some(id),
            Product::Article(_) => None,
        })
        .collect())
}

/// Every recipe as the costs read it, to count those that reach an article.
async fn every_recipe<P, R, I, A>(
    ports: &CostsPorts<'_, P, R, I, A>,
) -> Result<Vec<RecipeToCost>, ErrorDto>
where
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
    A: ApplianceReading<Error = R::Error>,
    R::Error: Display,
{
    ports
        .recipes_to_cost()
        .every_recipe_to_cost()
        .await
        .map_err(ErrorDto::database)
}

/// The words of the counts of the report: the subtitle, and the metas of its three sections.
fn subtitle_of(report: &SupplierReport) -> String {
    let changed = report.changed_prices.len();
    let changed_said = if changed == 0 {
        "aucun prix chang\u{E9}".to_string()
    } else {
        counted(changed, "prix chang\u{E9}", "prix chang\u{E9}s")
    };
    format!(
        "{}, {changed_said} depuis {}",
        counted(report.suppliers.len(), "fournisseur", "fournisseurs"),
        the_day_beside(&report.since, &report.today)
    )
}

/// The meta of "Prix changés": the prices kept, and how many of them rose (`4, dont 4 en hausse`).
fn changed_prices_meta(changed: &[&ChangedPrice]) -> String {
    let rises = changed
        .iter()
        .filter(|one| {
            one.change
                .current
                .amount()
                .compare(one.change.before.amount())
                == Sign::Positive
        })
        .count();
    if rises == 0 {
        number_shown(changed.len())
    } else {
        format!(
            "{}, dont {} en hausse",
            number_shown(changed.len()),
            number_shown(rises)
        )
    }
}

/// The supplier report as its screen shows it, since the day asked (`since`, typed or as the wire
/// writes it) or by default since the first day of the month two months before today's, on today
/// at the venue: the choices of "Depuis", the subtitle, what is bought from each supplier in the
/// order of the mockup (the most preferred offers, then the latest price, then the name), and the
/// articles cheaper elsewhere and the prices changed whose article holds `search`, folded as the
/// list of the articles searches. Each price changed counts the recipes that reach its article at
/// any depth, and those of them under their target on the channel the station shows, with the
/// labour it keeps (`shown_on`). A day that is none is refused on `since`, and a day after today
/// (`report_day_after_today`). The reads do not grow with the suppliers, the offers and the
/// recipes.
pub async fn read_supplier_report_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    since: Option<String>,
    search: String,
    shown_on: ShownOn,
) -> Result<ShownSupplierReport, ErrorDto>
where
    P: ArticleReading<Error = E>
        + OfferReading<Error = E>
        + SupplierReading<Error = E>
        + EveryPurchasePrice<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    Ok(
        read_supplier_report_with_exact_inner(ports, since, search, shown_on)
            .await?
            .shown,
    )
}

/// The supplier report as `read_supplier_report_inner` reads it, with the exact amounts of its
/// articles cheaper elsewhere and of its prices changed beside it, in the same order (CPT-16.5).
pub async fn read_supplier_report_with_exact_inner<P, R, I, A, V, E>(
    ports: &FullCostsPorts<'_, P, R, I, A, V, E>,
    since: Option<String>,
    search: String,
    shown_on: ShownOn,
) -> Result<WithExact<ShownSupplierReport, ExactSupplierReport>, ErrorDto>
where
    P: ArticleReading<Error = E>
        + OfferReading<Error = E>
        + SupplierReading<Error = E>
        + EveryPurchasePrice<Error = E>,
    R: RecipeReading<Error = E>,
    I: IngredientReading<Error = E>,
    A: ApplianceReading<Error = E>,
    V: VenueReadings<E>,
    E: Display,
{
    let costs = &ports.costs;
    let today = costs.station_time.today();
    let since = day_asked(since.as_deref(), &today)?;
    let read = read_supplier_report(
        SupplierReportPorts {
            suppliers: costs.purchasing,
            articles: costs.purchasing,
            offers: costs.purchasing,
            prices: costs.purchasing,
            station_time: costs.station_time,
        },
        since,
    )
    .await
    .map_err(ErrorDto::database)?;
    let report = read.map_err(|refusal| match refusal.outcome {
        ReadSupplierReportOutcome::ReportDayAfterToday => after_today(&refusal.message),
    })?;
    let changed: Vec<&ChangedPrice> = report
        .changed_prices
        .iter()
        .filter(|one| holds_the_search(one.article.name().value(), &search))
        .collect();
    let (recipes, under) = if changed.is_empty() {
        (Vec::new(), HashSet::new())
    } else {
        (
            every_recipe(costs).await?,
            under_their_target(ports, shown_on).await?,
        )
    };
    let cheaper_kept: Vec<&CheaperElsewhere> = report
        .cheaper_elsewhere
        .iter()
        .filter(|one| holds_the_search(one.article.name().value(), &search))
        .collect();
    let cheaper: Vec<CheaperElsewhereShown> = cheaper_kept
        .iter()
        .map(|one| cheaper_elsewhere_shown(one))
        .collect();
    let exact = ExactSupplierReport {
        cheaper_elsewhere: cheaper_kept
            .iter()
            .map(|one| exact_cheaper_elsewhere(one))
            .collect(),
        changed_prices: changed.iter().map(|one| exact_changed_price(one)).collect(),
    };
    let mut suppliers: Vec<&BoughtFromSupplier> = report.suppliers.iter().collect();
    suppliers.sort_by(|first, second| in_the_order_of_the_report(first, second));
    let preferred: usize = suppliers.iter().map(|one| one.preferred_offer_count).sum();
    let shown = ShownSupplierReport {
        since: report.since.to_string(),
        since_shown: since_shown(&report.since),
        choices: days_offered(&report.today),
        subtitle: subtitle_of(&report),
        suppliers_shown: counted(preferred, "offre retenue", "offres retenues"),
        suppliers: suppliers
            .iter()
            .map(|bought| supplier_in_the_report(bought, &report.today))
            .collect(),
        cheaper_elsewhere_shown: number_shown(cheaper.len()),
        cheaper_elsewhere: cheaper,
        changed_prices_shown: changed_prices_meta(&changed),
        changed_prices: changed
            .iter()
            .map(|one| {
                let reaching = reaching(&recipes, &one.article);
                changed_price_shown(one, recipes_shown(&reaching, &under), &report.today)
            })
            .collect(),
    };
    Ok(WithExact { shown, exact })
}

/// An offer of one supplier, as its line in "Ce qui s'achète ici" shows it.
fn offer_bought_shown(
    bought: &OfferBought,
    recipes: &[RecipeToCost],
    today: &CalendarDay,
) -> OfferBoughtShown {
    let article = &bought.article;
    let subtitle = if bought.article_offer_count > 1 {
        format!(
            "{}, {}",
            type_said(article.article_type()),
            counted(bought.article_offer_count, "offre", "offres")
        )
    } else {
        type_said(article.article_type()).to_string()
    };
    let pack_price = bought.current_price.as_ref().map_or_else(
        || WITHOUT_A_PRICE.to_string(),
        |price| pack_priced(price.amount(), bought.offer.pack()),
    );
    let detail = if bought.offer.is_preferred() {
        format!("{PREFERRED}, {pack_price}")
    } else {
        pack_price
    };
    let in_the_unit_now = bought
        .current_price
        .as_ref()
        .map(|price| in_the_unit(&bought.unit_price, price));
    let change = bought.change.as_ref().map_or_else(
        || Toned {
            shown: UNCHANGED.to_string(),
            tone: Tone::Muted,
        },
        |change| {
            change_shown(
                change,
                &first_figure(bought).unwrap_or_else(|| change.before.amount().clone()),
                &figure_of(&bought.unit_price, &change.current),
            )
        },
    );
    OfferBoughtShown {
        offer_id: bought.offer.id().to_string(),
        article_id: article.id().to_string(),
        name: article.name().value().to_string(),
        icon: article.icon().as_str().to_string(),
        subtitle,
        pack: starting_a_sentence(&shown_pack(bought.offer.pack())),
        detail,
        price: in_the_unit_now.as_ref().map(|(price, _)| price.clone()),
        per: in_the_unit_now.and_then(|(_, per)| per),
        price_since: bought
            .current_price
            .as_ref()
            .map(|price| format!("depuis {}", the_day_beside(price.date(), today))),
        change,
        recipes_shown: number_shown(reaching(recipes, article).len()),
    }
}

/// The amount in the unit of the figure of the price the change of an offer starts from: the
/// first of its prices since the day.
fn first_figure(bought: &OfferBought) -> Option<Amount> {
    bought
        .prices_since
        .first()
        .map(|first| figure_of(&first.unit_price, &first.price))
}

/// The curve of the prices of an offer since the day, its last price current, as the price
/// history of an article sends it; none for an offer with one price or none since the day.
fn curve_of(
    bought: &OfferBought,
    since: &CalendarDay,
    today: &CalendarDay,
) -> Option<(PriceCurve, ExactPriceCurve)> {
    let [.., last] = bought.prices_since.as_slice() else {
        return None;
    };
    if bought.prices_since.len() < 2 {
        return None;
    }
    let per = match &last.unit_price {
        Ok(priced) => Some(shown_reference_unit(priced.per.unit())),
        Err(_) => None,
    };
    let to_show: Vec<PriceToShow<'_>> = bought
        .prices_since
        .iter()
        .enumerate()
        .map(|(place, one)| PriceToShow {
            source: None,
            price: &one.price,
            standing: if place + 1 == bought.prices_since.len() {
                PriceStanding::Current
            } else {
                PriceStanding::Past
            },
            figure: if per.is_some() {
                figure_of(&one.unit_price, &one.price)
            } else {
                one.price.amount().clone()
            },
        })
        .collect();
    let exact = ExactPriceCurve {
        offer_id: bought.offer.id().to_string(),
        prices: to_show
            .iter()
            .map(|one| ExactCurvePrice {
                id: one.price.id().to_string(),
                amount: euros_of(one.price.amount()),
                figure: euros_of(&one.figure),
            })
            .collect(),
    };
    let shown = PriceCurve {
        offer_id: bought.offer.id().to_string(),
        name: bought.article.name().value().to_string(),
        label: format!(
            "{}, {}, depuis {}",
            bought.article.name().value(),
            shown_pack(bought.offer.pack()),
            the_day_beside(since, today)
        ),
        prices: shown_purchase_prices(to_show, per, today),
    };
    Some((shown, exact))
}

/// An offer of one supplier, exact: the amount of its pack today, the unit price it gives, and its
/// change since the day in percent.
fn exact_offer_bought(bought: &OfferBought) -> ExactOfferBought {
    ExactOfferBought {
        offer_id: bought.offer.id().to_string(),
        amount: bought
            .current_price
            .as_ref()
            .map(|price| euros_of(price.amount())),
        unit_price: bought
            .current_price
            .as_ref()
            .and_then(|_| unit_price_of(&bought.unit_price)),
        change_percent: bought
            .change
            .as_ref()
            .and_then(change_percent)
            .map(|percent| ExactRatio::of(&percent)),
    }
}

/// What "Évolution des prix" says when no offer has more than one price since the day: from the
/// earliest day the prices of the offers count from.
fn unchanged_of(purchases: &PurchasesOfSupplier) -> UnchangedPrices {
    let earliest = purchases
        .offers
        .iter()
        .filter_map(|bought| bought.prices_since.first())
        .map(|first| *first.price.date())
        .min_by(|one, other| one.compare(other).into());
    UnchangedPrices {
        title: NO_PRICE_MOVED.to_string(),
        text: earliest.map_or_else(
            || NO_OFFER_PRICED.to_string(),
            |day| format!("Un seul prix par offre, depuis {}.", since_shown(&day)),
        ),
    }
}

/// The purchases of one supplier as its screen shows them, since the day asked (`since`, typed or
/// as the wire writes it) or by default since the day of the report, on today at the venue: its
/// subtitle, each of its offers with its article, its pack and its price, its change since the day
/// and the count of the recipes that reach its article at any depth; the curve of each offer with
/// more than one price since the day, or what is said when there is none. A day that is none is
/// refused on `since`, a day after today (`report_day_after_today`), then an unknown supplier
/// (`unknown_supplier`). The reads do not grow with the offers and the recipes.
pub async fn read_purchases_of_supplier_inner<P, R, I, A>(
    ports: &CostsPorts<'_, P, R, I, A>,
    supplier_id: Uuid,
    since: Option<String>,
) -> Result<ShownPurchasesOfSupplier, ErrorDto>
where
    P: ArticleReading<Error = R::Error>
        + OfferReading<Error = R::Error>
        + SupplierReading<Error = R::Error>
        + EveryPurchasePrice<Error = R::Error>,
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
    A: ApplianceReading<Error = R::Error>,
    R::Error: Display,
{
    Ok(
        read_purchases_of_supplier_with_exact_inner(ports, supplier_id, since)
            .await?
            .shown,
    )
}

/// The purchases of one supplier as `read_purchases_of_supplier_inner` reads them, with the exact
/// amounts of its offers and of the prices of its curves beside them, in the same order
/// (CPT-16.5).
pub async fn read_purchases_of_supplier_with_exact_inner<P, R, I, A>(
    ports: &CostsPorts<'_, P, R, I, A>,
    supplier_id: Uuid,
    since: Option<String>,
) -> Result<WithExact<ShownPurchasesOfSupplier, ExactPurchasesOfSupplier>, ErrorDto>
where
    P: ArticleReading<Error = R::Error>
        + OfferReading<Error = R::Error>
        + SupplierReading<Error = R::Error>
        + EveryPurchasePrice<Error = R::Error>,
    R: RecipeReading,
    I: IngredientReading<Error = R::Error>,
    A: ApplianceReading<Error = R::Error>,
    R::Error: Display,
{
    let today = ports.station_time.today();
    let since = day_asked(since.as_deref(), &today)?;
    let read = read_purchases_of_supplier(
        SupplierReportPorts {
            suppliers: ports.purchasing,
            articles: ports.purchasing,
            offers: ports.purchasing,
            prices: ports.purchasing,
            station_time: ports.station_time,
        },
        supplier_id.into(),
        since,
    )
    .await
    .map_err(ErrorDto::database)?;
    let purchases = read.map_err(|refusal| match refusal.outcome {
        ReadPurchasesOfSupplierOutcome::ReportDayAfterToday => after_today(&refusal.message),
        ReadPurchasesOfSupplierOutcome::UnknownSupplier => ErrorDto::UnknownSupplier {
            message: sentence_of(&refusal.message),
        },
    })?;
    let recipes = if purchases.offers.is_empty() {
        Vec::new()
    } else {
        every_recipe(ports).await?
    };
    let PurchasesOfSupplier {
        supplier,
        since,
        today,
        offers,
    } = &purchases;
    let preferred = offers
        .iter()
        .filter(|bought| bought.offer.is_preferred())
        .count();
    let preferred_said = if preferred == 0 {
        "aucune offre retenue".to_string()
    } else {
        counted(preferred, "offre retenue", "offres retenues")
    };
    let (curves, exact_curves): (Vec<PriceCurve>, Vec<ExactPriceCurve>) = offers
        .iter()
        .filter_map(|bought| curve_of(bought, since, today))
        .unzip();
    let exact = ExactPurchasesOfSupplier {
        offers: offers.iter().map(exact_offer_bought).collect(),
        curves: exact_curves,
    };
    let shown = ShownPurchasesOfSupplier {
        supplier_id: supplier.id().to_string(),
        name: supplier.name().value().to_string(),
        subtitle: format!(
            "{}, {preferred_said}",
            supplier.note().unwrap_or(WITHOUT_A_NOTE)
        ),
        since: since.to_string(),
        since_shown: the_day_beside(since, today),
        offers_shown: counted(offers.len(), "offre", "offres"),
        offers: offers
            .iter()
            .map(|bought| offer_bought_shown(bought, &recipes, today))
            .collect(),
        unchanged: curves.is_empty().then(|| unchanged_of(&purchases)),
        curves,
    };
    Ok(WithExact { shown, exact })
}

/// The Tauri commands of the supplier report, each its operation on the Purchasing, the Recipes
/// and the venue settings of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use super::ShownOn;
    use crate::contract::{ErrorDto, ShownPurchasesOfSupplier, ShownSupplierReport};
    use crate::export::folder_of_the_data;
    use crate::profitability::{CostsPorts, FullCostsPorts};
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The supplier report since a day, `null` for the day by default, its articles kept by a
    /// search; the recipes under their target counted on the channel and with the labour the
    /// station keeps.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_supplier_report(
        database: State<'_, Database>,
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        since: Option<String>,
        search: String,
    ) -> Result<ShownSupplierReport, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        let venue = venue.ports().await;
        let ports = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let shown_on = ShownOn::kept_in(folder_of_the_data(database.inner()));
        super::read_supplier_report_inner(&ports, since, search, shown_on).await
    }

    /// The purchases of one supplier since a day, `null` for the day by default.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_purchases_of_supplier(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        supplier_id: Uuid,
        since: Option<String>,
    ) -> Result<ShownPurchasesOfSupplier, ErrorDto> {
        let (purchasing, recipes) = (purchasing.ports().await, recipes.ports());
        super::read_purchases_of_supplier_inner(
            &CostsPorts::of(&purchasing, &recipes),
            supplier_id,
            since,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use comptoir_kernel::{Quantity, Unit};
    use comptoir_purchasing::{
        PackDescription, PurchasePrice, PurchasePriceDescription, price_change_since,
    };

    use super::*;

    // Examples, on a fictional offer: its prices, the day they count from and today.
    const SINCE: &str = "2026-09-01";
    const TODAY: &str = "2026-11-30";

    fn day(text: &str) -> CalendarDay {
        CalendarDay::parse(text).expect("an example day")
    }

    fn euros(text: &str) -> Amount {
        Amount::parse(text).expect("an example amount")
    }

    fn price(number: u128, date: &str, amount: &str) -> PurchasePrice {
        PurchasePrice::define(PurchasePriceDescription {
            id: Uuid::from_u128(number).into(),
            offer_id: Uuid::from_u128(0xf1).into(),
            date: day(date),
            amount: euros(amount),
            invoice_id: None,
        })
        .expect("an example price")
    }

    /// The change of an offer priced `before` on 4 September and `current` on 17 November, its
    /// figures the amounts of its pack.
    fn changed(before: &str, current: &str) -> Toned {
        let prices = [
            price(1, "2026-09-04", before),
            price(2, "2026-11-17", current),
        ];
        let change =
            price_change_since(&prices, &day(SINCE), &day(TODAY)).expect("an example change");
        change_shown(&change, &euros(before), &euros(current))
    }

    #[test]
    fn a_change_is_said_with_its_sign_a_fall_in_the_good_tone_and_from_zero_in_euros() {
        let table = [
            (("2,80", "3,20"), ("+14,3\u{A0}%", Tone::Plain)),
            (("3,20", "2,80"), ("-12,5\u{A0}%", Tone::Good)),
            (("0", "3,20"), ("+3,20\u{A0}\u{20AC}", Tone::Plain)),
        ];

        for ((before, current), (shown, tone)) in table {
            assert_eq!(
                changed(before, current),
                Toned {
                    shown: shown.to_string(),
                    tone,
                },
                "from {before} to {current}"
            );
        }
    }

    #[test]
    fn a_day_typed_without_its_year_is_the_latest_such_day_not_after_today() {
        let today = day("2027-01-15");
        let asked = |text: &str| {
            day_asked(Some(text), &today)
                .expect("a day")
                .expect("a day asked")
                .to_string()
        };

        assert_eq!(asked("1er d\u{E9}c."), "2026-12-01", "last year's");
        assert_eq!(asked("1/12"), "2026-12-01", "last year's");
        assert_eq!(asked("15 janv."), "2027-01-15", "today");
        assert_eq!(asked("1er janv."), "2027-01-01", "this year's");
        assert_eq!(asked("1er d\u{E9}c. 2027"), "2027-12-01", "its year kept");
        assert_eq!(asked("2027-12-01"), "2027-12-01", "its year kept");
        assert_eq!(day_asked(None, &today), Ok(None));
    }

    #[test]
    fn the_price_of_a_pack_is_said_without_an_article_with_its_name_or_its_size_alone() {
        let pack = |value: i32, unit: Unit, name: Option<&str>| {
            purchasing::Pack::define(PackDescription {
                size: Quantity::of(value, unit),
                name: name.map(str::to_string),
            })
            .expect("an example pack")
        };

        let named = pack_priced(&euros("9,40"), &pack(1, Unit::Kilogram, Some("plaque")));
        let nameless = pack_priced(&euros("3"), &pack(500, Unit::Gram, None));

        assert_eq!(named, "plaque de 1 kg \u{E0} 9,40\u{A0}\u{20AC}");
        assert_eq!(nameless, "500 g \u{E0} 3,00\u{A0}\u{20AC}");
    }
}
