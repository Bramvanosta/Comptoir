//! The operations of the real spending per supplier (CPT-29.15): the spending of a period, read by
//! Purchasing (CPT-29.5) from the invoices recorded, and the spending of one supplier, each with
//! every figure, share, count and sentence written here in the words of the mockup `M5-depenses`;
//! the interface computes nothing. A venue not subject to VAT says nothing of VAT. They write
//! nothing.

use std::fmt::Display;

use comptoir_kernel::{
    Amount, CalendarDay, Ratio, StationTime, joined_in_french, share_for_drawing, shown_amount,
    shown_count, shown_percentage,
};
use comptoir_purchasing::{
    ArticleBought, ArticleReading, InvoiceListing, Month, OfferReading,
    ReadSpendingOfSupplierOutcome, ReadSpendingOfSupplierPorts, ReadSpendingOfSupplierRequest,
    ReadSpendingPorts, ReadSpendingRequest, RestBought, Spending, SpendingOfSupplier,
    SpendingPeriod, SupplierReading, SupplierSpending, VenueVat, read_spending,
    read_spending_of_supplier,
};
use uuid::Uuid;

use super::assistant::month_of;
use super::invoice_reviewed::packs_shown;
use super::invoices::with_a_capital;
use super::supplier_report::euros_of;
use crate::contract::{
    ErrorDto, ExactArticleBought, ExactMonthSpent, ExactSpending, ExactSpendingOfSupplier,
    ExactSupplierSpending, Ratio as ExactRatio, ShownSpending, ShownSpendingLine,
    ShownSpendingOfSupplier, ShownSupplierSpending, SpendingMonthChoice, SpendingPeriodChoice,
    SpendingPeriodGiven, WithExact, sentence_of,
};

/// What the amounts are said with at a venue subject to VAT.
const EXCLUDING_VAT: &str = "hors taxes";

/// The heading of the total of the list.
const TOTAL: &str = "Total";

/// The title of the months of a supplier.
const BY_MONTH: &str = "Par mois";

/// The title of what is bought from a supplier most.
const BOUGHT_MOST: &str = "Ce qui s'y ach\u{E8}te le plus";

/// The label of the other articles and the lines left, together.
const THE_REST: &str = "Le reste";

/// The label of the lines whose offer or article is gone since.
const GONE_SINCE: &str = "Offres supprim\u{E9}es depuis";

/// The percent a ratio is multiplied by to be written as a percentage.
const PERCENT: i32 = 100;

/// The period of the core a period given names.
fn period_of(given: SpendingPeriodGiven) -> SpendingPeriod {
    match given {
        SpendingPeriodGiven::Month => SpendingPeriod::Month,
        SpendingPeriodGiven::ThreeMonths => SpendingPeriod::ThreeMonths,
        SpendingPeriodGiven::TwelveMonths => SpendingPeriod::TwelveMonths,
    }
}

/// The period given a period of the core is.
fn period_given(period: SpendingPeriod) -> SpendingPeriodGiven {
    match period {
        SpendingPeriod::Month => SpendingPeriodGiven::Month,
        SpendingPeriod::ThreeMonths => SpendingPeriodGiven::ThreeMonths,
        SpendingPeriod::TwelveMonths => SpendingPeriodGiven::TwelveMonths,
    }
}

/// The month asked, as it travels (`2026-11`), none for the last month that has invoices; refused
/// on `month` when it is no month of the years 1 to 9999 written so.
fn month_asked(month: Option<&str>) -> Result<Option<Month>, ErrorDto> {
    let Some(text) = month else {
        return Ok(None);
    };
    let refused = || {
        ErrorDto::invalid_input(
            "month",
            &format!("the month {text} is not a month: write it as 2026-11"),
        )
    };
    let (year, month) = text.trim().split_once('-').ok_or_else(refused)?;
    let digits = |part: &str, length: usize| {
        part.len() == length && part.chars().all(|digit| digit.is_ascii_digit())
    };
    if !digits(year, 4) || !digits(month, 2) {
        return Err(refused());
    }
    let (year, month) = (
        year.parse().map_err(|_| refused())?,
        month.parse().map_err(|_| refused())?,
    );
    Month::of_the_year(year, month)
        .map(Some)
        .ok_or_else(refused)
}

/// A month as a sentence says it, with its year outside the year of today: `novembre`,
/// `décembre 2025`.
fn month_said(month: Month, today: &CalendarDay) -> String {
    let name = month_of(&month.first_day());
    if month.year() == today.year() {
        name.to_string()
    } else {
        format!("{name} {}", month.year())
    }
}

/// `de` before a month, `d'` before a vowel: `de novembre`, `d'octobre`, `d'août`.
fn of_the(said: &str) -> String {
    if said.starts_with(['a', 'e', 'i', 'o', 'u', 'y', '\u{E2}', '\u{E9}']) {
        format!("d'{said}")
    } else {
        format!("de {said}")
    }
}

/// What a period says after a figure: `en novembre`, `sur 3 mois`, `sur 12 mois`.
fn over(period: SpendingPeriod, month: Month, today: &CalendarDay) -> String {
    match period {
        SpendingPeriod::Month => format!("en {}", month_said(month, today)),
        longer => format!("sur {} mois", longer.months()),
    }
}

/// The title of the purchases of a period: `Achats de novembre`, `Achats d'octobre`, `Achats sur
/// 3 mois`.
fn title_of(period: SpendingPeriod, month: Month, today: &CalendarDay) -> String {
    match period {
        SpendingPeriod::Month => format!("Achats {}", of_the(&month_said(month, today))),
        longer => format!("Achats {}", over(longer, month, today)),
    }
}

/// The share of a part, written: `55,3 %`.
fn share_shown(share: &Ratio) -> String {
    shown_percentage(&share.times(&Ratio::from(PERCENT)))
}

/// A count of invoices: `2 factures`, `aucune facture`.
fn invoices_shown(count: usize) -> String {
    if count == 0 {
        "aucune facture".to_string()
    } else {
        shown_count(as_u64(count), "facture", "factures")
    }
}

fn as_u64(count: usize) -> u64 {
    u64::try_from(count).expect("far fewer than 2^64")
}

/// A supplier in the list: with an invoice in the period, its share drawn and written and its
/// amount; without one, muted, nothing but `aucune facture`.
fn supplier_shown(one: &SupplierSpending, total: &Amount) -> ShownSupplierSpending {
    let has_no_invoice = one.invoice_count == 0;
    let share = (!has_no_invoice).then_some(one.share.as_ref()).flatten();
    ShownSupplierSpending {
        supplier_id: one.supplier.id().into(),
        name: one.supplier.name().value().to_string(),
        invoices_shown: invoices_shown(one.invoice_count),
        has_no_invoice,
        share_drawn: share.and_then(|_| share_for_drawing(one.amount.euros(), total.euros())),
        share_shown: share.map(share_shown),
        amount_shown: (!has_no_invoice).then(|| shown_amount(&one.amount)),
    }
}

/// The meta of the section: what the amounts are, then the invoices they are read from, `hors
/// taxes, d'après 6 factures lues`; without `hors taxes` at a venue not subject to VAT.
fn meta_of(spending: &Spending) -> String {
    let read_from = if spending.invoice_count == 0 {
        "aucune facture lue".to_string()
    } else {
        format!(
            "d'apr\u{E8}s {}",
            shown_count(
                as_u64(spending.invoice_count),
                "facture lue",
                "factures lues"
            )
        )
    };
    if spending.excluding_vat {
        format!("{EXCLUDING_VAT}, {read_from}")
    } else {
        read_from
    }
}

/// The months "Période" offers: every month that has an invoice, the earliest first, and the month
/// the period ends with in its place when it has none, so that the month "Période" names is always
/// among them, chosen: a month asked without an invoice (one whose invoices were undone since it
/// was chosen) reads as nothing bought.
fn months_offered(with_invoices: &[Month], chosen: Month) -> Vec<Month> {
    let mut offered = with_invoices.to_vec();
    if !offered.contains(&chosen) {
        let later = |one: &Month| (one.year(), one.month()) > (chosen.year(), chosen.month());
        let at = offered.iter().position(later).unwrap_or(offered.len());
        offered.insert(at, chosen);
    }
    offered
}

/// The spending as Fournisseurs shows it, with its words.
fn spending_shown(spending: &Spending, today: &CalendarDay) -> ShownSpending {
    let (period, month) = (spending.period, spending.month);
    let periods = [
        SpendingPeriod::Month,
        SpendingPeriod::ThreeMonths,
        SpendingPeriod::TwelveMonths,
    ]
    .into_iter()
    .map(|offered| SpendingPeriodChoice {
        period: period_given(offered),
        shown: match offered {
            SpendingPeriod::Month => with_a_capital(&month_said(month, today)),
            longer => format!("{} mois", longer.months()),
        },
        is_chosen: offered == period,
    })
    .collect();
    let months = months_offered(&spending.months_with_invoices, month)
        .iter()
        .map(|one| SpendingMonthChoice {
            month: one.to_string(),
            shown: with_a_capital(&month_said(*one, today)),
            is_chosen: *one == month,
        })
        .collect();
    let subtitle = format!(
        "{}, {} d'achats {}",
        shown_count(
            as_u64(spending.suppliers.len()),
            "fournisseur",
            "fournisseurs"
        ),
        shown_amount(&spending.total),
        over(period, month, today)
    );
    ShownSpending {
        month: month.to_string(),
        period: period_given(period),
        periods,
        months,
        subtitle,
        title: title_of(period, month, today),
        meta: meta_of(spending),
        suppliers: spending
            .suppliers
            .iter()
            .map(|one| supplier_shown(one, &spending.total))
            .collect(),
        total_heading: TOTAL.to_string(),
        total_shown: shown_amount(&spending.total),
    }
}

/// The spending of a period, ending with the month asked (`2026-11`), by default the last month
/// that has an invoice recorded: one month, three or twelve. Every supplier with its count of
/// invoices, its share and its amount, those bought from first, and the total, with the words of
/// Fournisseurs; `null` when the station has no invoice recorded. A month not written as a month
/// is refused on `month`. Four reads whatever the number of suppliers and invoices: the suppliers,
/// the list of the invoices, the invoices of the period with their lines, and the venue.
pub async fn read_spending_inner<U, V, E>(
    unit: &U,
    venue: &V,
    station_time: &dyn StationTime,
    month: Option<String>,
    period: SpendingPeriodGiven,
) -> Result<Option<ShownSpending>, ErrorDto>
where
    U: SupplierReading<Error = E> + InvoiceListing<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = read_spending_with_exact_inner(unit, venue, station_time, month, period).await?;
    Ok(read.map(|read| read.shown))
}

/// A share of a total, exact, in percent.
fn percent_of(share: &Ratio) -> ExactRatio {
    ExactRatio::of(&share.times(&Ratio::from(PERCENT)))
}

/// The spending of a period, exact: its total and each supplier, its share only with an invoice,
/// as the list shows it.
fn exact_spending(spending: &Spending) -> ExactSpending {
    ExactSpending {
        total: euros_of(&spending.total),
        suppliers: spending
            .suppliers
            .iter()
            .map(|one| ExactSupplierSpending {
                supplier_id: one.supplier.id().to_string(),
                amount: euros_of(&one.amount),
                share_percent: exact_share(one),
            })
            .collect(),
    }
}

/// The share of a supplier, exact, in percent: none without an invoice or while the total is zero.
fn exact_share(one: &SupplierSpending) -> Option<ExactRatio> {
    (one.invoice_count > 0)
        .then_some(one.share.as_ref())
        .flatten()
        .map(percent_of)
}

/// The spending as `read_spending_inner` reads it, with its total and each supplier exact beside
/// it, in the same order (CPT-29.10).
pub async fn read_spending_with_exact_inner<U, V, E>(
    unit: &U,
    venue: &V,
    station_time: &dyn StationTime,
    month: Option<String>,
    period: SpendingPeriodGiven,
) -> Result<Option<WithExact<ShownSpending, ExactSpending>>, ErrorDto>
where
    U: SupplierReading<Error = E> + InvoiceListing<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = ReadSpendingRequest {
        month: month_asked(month.as_deref())?,
        period: period_of(period),
    };
    let ports = ReadSpendingPorts {
        suppliers: unit,
        invoices: unit,
        venue,
    };
    let spending = read_spending(ports, request)
        .await
        .map_err(ErrorDto::database)?;
    let today = station_time.today();
    Ok(spending.map(|spending| WithExact {
        shown: spending_shown(&spending, &today),
        exact: exact_spending(&spending),
    }))
}

/// The sentence under the figure of a supplier: its invoices and its share of the period, `2
/// factures, 55,3 % des achats du mois.`; without an invoice, `Aucune facture en novembre.`.
fn sentence_of_the_figure(of: &SpendingOfSupplier, today: &CalendarDay) -> String {
    let spending = &of.spending;
    if spending.invoice_count == 0 {
        return format!("Aucune facture {}.", over(of.period, of.month, today));
    }
    let counted = invoices_shown(spending.invoice_count);
    let of_the_purchases = match of.period {
        SpendingPeriod::Month => "des achats du mois".to_string(),
        longer => format!("des achats sur {} mois", longer.months()),
    };
    match &spending.share {
        Some(share) => format!("{counted}, {} {of_the_purchases}.", share_shown(share)),
        None => format!("{counted}."),
    }
}

/// An article bought most: its name, the packs its lines counted, `30 plaques`, and its amount.
fn bought_shown(bought: &ArticleBought) -> ShownSpendingLine {
    let packs: Vec<String> = bought
        .packs
        .iter()
        .map(|one| packs_shown(&one.count, &one.pack))
        .collect();
    ShownSpendingLine {
        label: bought.article.name().value().to_string(),
        detail: (!packs.is_empty()).then(|| packs.join(", ")),
        amount_shown: shown_amount(&bought.amount),
    }
}

/// The rest of what is bought: the other articles by their count and the lines left by their
/// labels as printed, `2 articles et PARTICIPATION LIVRAISON`, their amount; then, apart, the
/// lines whose offer or article is gone since, by their count and their amount.
fn rest_shown(rest: &RestBought) -> Vec<ShownSpendingLine> {
    let mut lines = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    if rest.article_count > 0 {
        parts.push(shown_count(
            as_u64(rest.article_count),
            "article",
            "articles",
        ));
    }
    parts.extend(
        rest.lines_left
            .iter()
            .filter(|label| !label.trim().is_empty())
            .cloned(),
    );
    if rest.article_count > 0 || !rest.lines_left.is_empty() {
        lines.push(ShownSpendingLine {
            label: THE_REST.to_string(),
            detail: (!parts.is_empty()).then(|| joined_in_french(&parts)),
            amount_shown: shown_amount(&rest.amount.minus(&rest.lines_gone_amount)),
        });
    }
    if rest.lines_gone_count > 0 {
        lines.push(ShownSpendingLine {
            label: GONE_SINCE.to_string(),
            detail: Some(shown_count(
                as_u64(rest.lines_gone_count),
                "ligne",
                "lignes",
            )),
            amount_shown: shown_amount(&rest.lines_gone_amount),
        });
    }
    lines
}

/// The spending of one supplier as its inspector shows it, with its words.
fn spending_of_supplier_shown(
    of: &SpendingOfSupplier,
    today: &CalendarDay,
) -> ShownSpendingOfSupplier {
    let supplier = &of.spending.supplier;
    let months = of
        .months
        .iter()
        .map(|one| ShownSpendingLine {
            label: with_a_capital(&month_said(one.month, today)),
            detail: None,
            amount_shown: shown_amount(&one.amount),
        })
        .collect();
    let months_total = ShownSpendingLine {
        label: format!("Sur {} mois", of.months.len()),
        detail: None,
        amount_shown: shown_amount(&of.months_total),
    };
    let mut bought_most: Vec<ShownSpendingLine> = of.bought_most.iter().map(bought_shown).collect();
    if let Some(rest) = &of.rest {
        bought_most.extend(rest_shown(rest));
    }
    let nothing_bought_shown = bought_most
        .is_empty()
        .then(|| format!("Aucun achat {}.", over(of.period, of.month, today)));
    ShownSpendingOfSupplier {
        supplier_id: supplier.id().into(),
        name: supplier.name().value().to_string(),
        note: supplier.note().map(str::to_string),
        figure_title: title_of(of.period, of.month, today),
        amount_shown: shown_amount(&of.spending.amount),
        unit_shown: of.excluding_vat.then(|| EXCLUDING_VAT.to_string()),
        sentence: sentence_of_the_figure(of, today),
        months_title: BY_MONTH.to_string(),
        months,
        months_total,
        bought_most_title: BOUGHT_MOST.to_string(),
        bought_most_meta: match of.period {
            SpendingPeriod::Month => month_said(of.month, today),
            longer => over(longer, of.month, today),
        },
        bought_most,
        nothing_bought_shown,
    }
}

/// The spending of one supplier over the period asked as `read_spending_inner` reads it, with the
/// words of its inspector: its figure and its sentence, its months and their total, and what is
/// bought there most; `null` when the station has no invoice recorded. An unknown supplier is
/// refused `unknown_supplier`, and a month not written as a month on `month`. Six reads whatever
/// the number of suppliers, invoices, articles and offers: those of `read_spending_inner`, the
/// articles and every offer.
pub async fn read_spending_of_supplier_inner<U, V, E>(
    unit: &U,
    venue: &V,
    station_time: &dyn StationTime,
    supplier_id: Uuid,
    month: Option<String>,
    period: SpendingPeriodGiven,
) -> Result<Option<ShownSpendingOfSupplier>, ErrorDto>
where
    U: SupplierReading<Error = E>
        + InvoiceListing<Error = E>
        + ArticleReading<Error = E>
        + OfferReading<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = read_spending_of_supplier_with_exact_inner(
        unit,
        venue,
        station_time,
        supplier_id,
        month,
        period,
    )
    .await?;
    Ok(read.map(|read| read.shown))
}

/// The spending of one supplier, exact: its amount and its share, its months and their total,
/// what is bought there most, the rest without the lines gone since and those lines, as its
/// inspector shows them.
fn exact_spending_of_supplier(of: &SpendingOfSupplier) -> ExactSpendingOfSupplier {
    let rest = of.rest.as_ref();
    ExactSpendingOfSupplier {
        amount: euros_of(&of.spending.amount),
        share_percent: exact_share(&of.spending),
        months: of
            .months
            .iter()
            .map(|one| ExactMonthSpent {
                month: one.month.to_string(),
                amount: euros_of(&one.amount),
            })
            .collect(),
        months_total: euros_of(&of.months_total),
        bought_most: of
            .bought_most
            .iter()
            .map(|bought| ExactArticleBought {
                article_id: bought.article.id().to_string(),
                amount: euros_of(&bought.amount),
            })
            .collect(),
        rest: rest
            .filter(|rest| rest.article_count > 0 || !rest.lines_left.is_empty())
            .map(|rest| euros_of(&rest.amount.minus(&rest.lines_gone_amount))),
        lines_gone: rest
            .filter(|rest| rest.lines_gone_count > 0)
            .map(|rest| euros_of(&rest.lines_gone_amount)),
    }
}

/// The spending of one supplier as `read_spending_of_supplier_inner` reads it, with its figures
/// exact beside it, in the same order (CPT-29.10).
pub async fn read_spending_of_supplier_with_exact_inner<U, V, E>(
    unit: &U,
    venue: &V,
    station_time: &dyn StationTime,
    supplier_id: Uuid,
    month: Option<String>,
    period: SpendingPeriodGiven,
) -> Result<Option<WithExact<ShownSpendingOfSupplier, ExactSpendingOfSupplier>>, ErrorDto>
where
    U: SupplierReading<Error = E>
        + InvoiceListing<Error = E>
        + ArticleReading<Error = E>
        + OfferReading<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = ReadSpendingOfSupplierRequest {
        supplier_id: supplier_id.into(),
        month: month_asked(month.as_deref())?,
        period: period_of(period),
    };
    let ports = ReadSpendingOfSupplierPorts {
        suppliers: unit,
        invoices: unit,
        articles: unit,
        offers: unit,
        venue,
        station_time,
    };
    let read = read_spending_of_supplier(ports, request)
        .await
        .map_err(ErrorDto::database)?;
    let spending = read.map_err(|refusal| match refusal.outcome {
        ReadSpendingOfSupplierOutcome::UnknownSupplier => ErrorDto::UnknownSupplier {
            message: sentence_of(&refusal.message),
        },
    })?;
    let today = station_time.today();
    Ok(spending.map(|of| WithExact {
        shown: spending_of_supplier_shown(&of, &today),
        exact: exact_spending_of_supplier(&of),
    }))
}

/// The Tauri commands of the spending, on Purchasing and the venue of the application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ErrorDto, ShownSpending, ShownSpendingOfSupplier, SpendingPeriodGiven};
    use crate::purchasing::Purchasing;
    use crate::venue::VatOfTheVenue;

    /// The spending of a period: `read_spending_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_spending(
        purchasing: State<'_, Purchasing>,
        month: Option<String>,
        period: SpendingPeriodGiven,
    ) -> Result<Option<ShownSpending>, ErrorDto> {
        let ports = purchasing.ports().await;
        super::read_spending_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            ports.station_time,
            month,
            period,
        )
        .await
    }

    /// The spending of one supplier: `read_spending_of_supplier_inner`.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_spending_of_supplier(
        purchasing: State<'_, Purchasing>,
        supplier_id: Uuid,
        month: Option<String>,
        period: SpendingPeriodGiven,
    ) -> Result<Option<ShownSpendingOfSupplier>, ErrorDto> {
        let ports = purchasing.ports().await;
        super::read_spending_of_supplier_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            ports.station_time,
            supplier_id,
            month,
            period,
        )
        .await
    }
}
