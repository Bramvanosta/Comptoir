use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use comptoir_kernel::{Amount, CalendarDay, Ratio, Sign, compare_texts, in_french_order};

use super::invoice_ports::{InvoiceListing, ListedInvoice, VenueVat};
use super::supplier_ports::SupplierReading;
use crate::domain::invoice::{Invoice, InvoiceLine};
use crate::domain::spending::{Month, SpendingPeriod};
use crate::domain::supplier::{Supplier, SupplierId};

/// What the real spending reads, outside any unit: the suppliers, the invoices and whether the
/// venue is subject to VAT.
pub struct ReadSpendingPorts<'a, S, I, V> {
    pub suppliers: &'a S,
    pub invoices: &'a I,
    pub venue: &'a V,
}

/// The period asked: the month it ends with, none for the last month that has invoices, and how
/// long it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadSpendingRequest {
    pub month: Option<Month>,
    pub period: SpendingPeriod,
}

/// What was bought from one supplier over the period, from its invoices recorded dated in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierSpending {
    pub supplier: Supplier,
    /// How many of its invoices recorded are dated in the period.
    pub invoice_count: usize,
    /// The sum of their amounts, excluding VAT at a venue subject to VAT, including it at one that
    /// is not.
    pub amount: Amount,
    /// Its amount over the period's total, exact; none while the total is zero.
    pub share: Option<Ratio>,
}

/// The real spending of a period, read from the invoices recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spending {
    /// The month the period ends with.
    pub month: Month,
    pub period: SpendingPeriod,
    /// The first day of the period and its last, both included.
    pub from: CalendarDay,
    pub to: CalendarDay,
    /// Every month that has an invoice recorded, to choose from, the earliest first.
    pub months_with_invoices: Vec<Month>,
    /// Whether the amounts exclude VAT: the venue is subject to VAT.
    pub excluding_vat: bool,
    /// Every supplier: those bought from in the period first, by their amount, the largest first,
    /// then those without an invoice in it, each in the order of French of their names.
    pub suppliers: Vec<SupplierSpending>,
    /// How many invoices recorded the period counts, of the suppliers of the station.
    pub invoice_count: usize,
    /// The sum of their amounts.
    pub total: Amount,
}

/// The amount of a line as the spending counts it: its amount as printed, else its quantity times
/// its unit price to the cent, else nothing; including its VAT at a venue not subject to VAT, its
/// amount times one plus its rate, rounded to the cent half away from zero, as the price a line
/// gives is (a line without a rate counted as printed).
pub(crate) fn line_amount(line: &InvoiceLine, excluding_vat: bool) -> Amount {
    let printed = line.amount().cloned().or_else(|| {
        let (quantity, unit_price) = (line.quantity()?, line.unit_price()?);
        Some(Amount::of_cents(
            unit_price.times(quantity).rounded_to_cents(),
        ))
    });
    let printed = printed.unwrap_or_else(Amount::zero);
    match line.vat_rate() {
        Some(rate) if !excluding_vat => {
            let with_its_vat = printed.times(&Ratio::one().plus(&rate.times(&Ratio::of(1, 100))));
            Amount::of_cents(with_its_vat.rounded_to_cents())
        }
        _ => printed,
    }
}

/// The amount of an invoice as the spending counts it: the one it prints, excluding VAT at a venue
/// subject to VAT, including it at one that is not; the sum of its lines as the spending counts
/// them when it prints none.
pub(crate) fn invoice_amount(invoice: &Invoice, excluding_vat: bool) -> Amount {
    let printed = if excluding_vat {
        invoice.amount_excluding_vat()
    } else {
        invoice.amount_including_vat()
    };
    printed.cloned().unwrap_or_else(|| {
        invoice.lines().iter().fold(Amount::zero(), |sum, line| {
            sum.plus(&line_amount(line, excluding_vat))
        })
    })
}

/// The months that have an invoice recorded of a supplier the station has, the earliest first,
/// read from the list of the invoices: a month made only of invoices of a supplier deleted since
/// is none of them.
async fn months_with_invoices<I: InvoiceListing>(
    invoices: &I,
    suppliers: &[Supplier],
) -> Result<Vec<Month>, I::Error> {
    let listed = invoices.list_invoices().await?;
    let ids: HashSet<SupplierId> = suppliers.iter().map(Supplier::id).collect();
    let of_the_station = |invoice: &&ListedInvoice| {
        invoice
            .supplier
            .as_ref()
            .is_some_and(|(id, _)| ids.contains(id))
    };
    let mut months: Vec<Month> = listed
        .iter()
        .filter(|invoice| invoice.state.is_recorded())
        .filter(of_the_station)
        .filter_map(|invoice| invoice.date.as_ref().map(Month::of))
        .collect();
    months.sort_by(|first, second| first.compare(second).into());
    months.dedup();
    Ok(months)
}

/// The period read, ending with the month asked, else the last month that has invoices: its
/// months, the latest first; none when no invoice of a supplier the station has is recorded.
pub(crate) struct PeriodRead {
    pub month: Month,
    pub months: Vec<Month>,
    pub months_with_invoices: Vec<Month>,
}

impl PeriodRead {
    pub(crate) async fn read<I: InvoiceListing>(
        invoices: &I,
        suppliers: &[Supplier],
        request: &ReadSpendingRequest,
    ) -> Result<Option<Self>, I::Error> {
        let months_with_invoices = months_with_invoices(invoices, suppliers).await?;
        let Some(last) = months_with_invoices.last().copied() else {
            return Ok(None);
        };
        let month = request.month.unwrap_or(last);
        Ok(Some(Self {
            months: request.period.months_ending_with(month),
            month,
            months_with_invoices,
        }))
    }

    /// The first day of its earliest month.
    pub(crate) fn from(&self) -> CalendarDay {
        self.months
            .last()
            .unwrap_or_else(|| panic!("a period holds its month at least"))
            .first_day()
    }

    /// The last day of its month.
    pub(crate) fn to(&self) -> CalendarDay {
        self.month.last_day()
    }
}

/// Whether a day is in the period from one day to the other, both included.
pub(crate) fn is_between(day: &CalendarDay, from: &CalendarDay, to: &CalendarDay) -> bool {
    day.compare(from) != Sign::Negative && day.compare(to) != Sign::Positive
}

/// The spending of each supplier over the period, from the invoices recorded read, and the
/// period's count and total: an invoice of a supplier the station no longer has is left out.
pub(crate) fn spending_of_each(
    suppliers: Vec<Supplier>,
    invoices: &[Invoice],
    (from, to): (&CalendarDay, &CalendarDay),
    excluding_vat: bool,
) -> (Vec<SupplierSpending>, usize, Amount) {
    let mut of_each: Vec<SupplierSpending> = suppliers
        .into_iter()
        .map(|supplier| SupplierSpending {
            supplier,
            invoice_count: 0,
            amount: Amount::zero(),
            share: None,
        })
        .collect();
    let at: HashMap<SupplierId, usize> = of_each
        .iter()
        .enumerate()
        .map(|(at, one)| (one.supplier.id(), at))
        .collect();
    for invoice in invoices {
        if !invoice
            .date()
            .is_some_and(|date| is_between(date, from, to))
        {
            continue;
        }
        let Some(&at) = invoice.supplier_id().and_then(|id| at.get(&id)) else {
            continue;
        };
        let one = &mut of_each[at];
        one.invoice_count += 1;
        one.amount = one.amount.plus(&invoice_amount(invoice, excluding_vat));
    }
    let total = of_each
        .iter()
        .fold(Amount::zero(), |sum, one| sum.plus(&one.amount));
    let invoice_count = of_each.iter().map(|one| one.invoice_count).sum();
    for one in &mut of_each {
        one.share = one.amount.euros().divided_by(total.euros()).ok();
    }
    of_each.sort_by(by_spending);
    (of_each, invoice_count, total)
}

/// The order of the suppliers: those bought from first, the largest amount first, then those
/// without an invoice; then the name in the order of French, then the identifier as it is written,
/// so that two never swap.
fn by_spending(first: &SupplierSpending, second: &SupplierSpending) -> Ordering {
    let bought_from = |one: &SupplierSpending| one.invoice_count > 0;
    let by_bought = bought_from(second).cmp(&bought_from(first));
    let by_amount = || Ordering::from(second.amount.compare(&first.amount));
    let by_name = || {
        in_french_order(
            first.supplier.name().value(),
            second.supplier.name().value(),
        )
        .into()
    };
    let by_id = || {
        compare_texts(
            &first.supplier.id().to_string(),
            &second.supplier.id().to_string(),
        )
        .into()
    };
    by_bought
        .then_with(by_amount)
        .then_with(by_name)
        .then_with(by_id)
}

/// The real spending of a period, ending with the month asked or by default the last month that
/// has an invoice recorded: one month, three or twelve (decisions.md, "The choices of the tickets
/// of M5", 13). Each supplier with its invoices recorded dated in the period, their count, their
/// amount, excluding VAT at a venue subject to VAT, including it at one that is not, and its share
/// of the period's total, exact; those bought from first by their amount, then those without an
/// invoice in the period by their name. None when the station has no invoice recorded of a supplier
/// it has. Four reads whatever the number of suppliers and invoices: the suppliers, the list of the
/// invoices, the
/// invoices recorded of the period with their lines, and the venue; they are not one unit, and an
/// invoice recorded between them is counted at the next read.
pub async fn read_spending<S, I, V>(
    ports: ReadSpendingPorts<'_, S, I, V>,
    request: ReadSpendingRequest,
) -> Result<Option<Spending>, S::Error>
where
    S: SupplierReading,
    I: InvoiceListing<Error = S::Error>,
    V: VenueVat<Error = S::Error>,
{
    let suppliers = ports.suppliers.list_suppliers().await?;
    let Some(period) = PeriodRead::read(ports.invoices, &suppliers, &request).await? else {
        return Ok(None);
    };
    let (from, to) = (period.from(), period.to());
    let invoices = ports.invoices.recorded_invoices_between(&from, &to).await?;
    let excluding_vat = ports.venue.venue_is_subject_to_vat().await?;
    let (suppliers, invoice_count, total) =
        spending_of_each(suppliers, &invoices, (&from, &to), excluding_vat);
    Ok(Some(Spending {
        month: period.month,
        period: request.period,
        from,
        to,
        months_with_invoices: period.months_with_invoices,
        excluding_vat,
        suppliers,
        invoice_count,
        total,
    }))
}
