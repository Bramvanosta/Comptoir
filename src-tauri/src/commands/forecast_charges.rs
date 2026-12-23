//! The operations of the charges and the staff of the forecast (CPT-27.22): list the charges by
//! kind with "Toi", the staff and the helpers, as `Previsionnel-charges` and
//! `Previsionnel-charges-personnel` draw them; read one charge's or one person's inspector; add,
//! change and delete a charge, give it or take from it a dated change; add, change and delete a
//! person of the staff. Each figure and sentence is written here, an amount of a list to the
//! euro, and nothing is said "hors taxes" at a venue not subject to VAT (Q-1103). Each write
//! answers what the screen shows next.

use std::fmt::Display;

use comptoir_forecast::{
    AddChargeChangeRequest, AddChargeRequest, AddStaffMemberRequest, AssumptionSource,
    ChangeChargeRequest, ChangeStaffMemberRequest, Charge, ChargeChange, ChargeChangeId,
    ChargeField, ChargeFigures, ChargeId, ChargeKind, ChargeOutcome, ChargeReading,
    ChargeWritePorts, ChargesOfTheYears, ContributionBase, DatedChange, Estimate, Forecast,
    ForecastReading, InTheScenario, JOURNALED_CHARGE, JOURNALED_STAFF_MEMBER, Month,
    ProductsForTheForecast, RemoveChargeChangeRequest, Sale, SaleId, SaleReading, SaleWay,
    SalesOfTheYear, SalesOfTheYearPorts, ScenarioReading, SharedSales, StaffMember,
    StaffMemberChange, StaffMemberId, StaffMemberRequest, StaffOutcome, StaffReading, VatPeriod,
    VenueVat, add_charge, add_charge_change, add_staff_member, change_charge, change_staff_member,
    delete_charge, delete_staff_member, list_charges, list_sales, list_staff, read_forecast,
    read_sales_of_the_year, remove_charge_change,
};
use comptoir_journal::{WriteFailure, WriteUnit};
use comptoir_kernel::{
    Amount, Ratio, Refusal, Sign, shown_amount, shown_amount_in_a_sentence,
    shown_amount_to_the_euro, shown_amount_value, shown_month_of_the_year,
    shown_number_to_the_unit, shown_range_to_the_euro,
};
use uuid::Uuid;

use super::forecast::{
    ForecastOperationPorts, ForecastStores, database, in_the_scenario_of, month_name, month_said,
    no_forecast, number, on, percent, source_key, source_of, source_said, twelve, typed_month,
    typed_percent,
};
use super::input::{name_refused, typed_euros, typed_number_in};
use crate::contract::Ratio as ExactRatio;
use crate::contract::{
    ChangeMonthShown, ChargeKindGiven, ChargeRow, ChargeRowOf, ChargeValueTone, ChargesSection,
    DatedChangeGiven, DatedChangeShown, EachMonthGiven, EachMonthShown, EachYearGiven,
    EachYearShown, ErrorDto, ExactForecastCharges, ExactListedCharge, ExactListedStaffMember,
    ExactStaffMember, ForecastChargeAddition, ForecastChargeChange, ForecastChargeKindShown,
    ForecastChargeWritten, ForecastLine, ShareOfSalesGiven, ShareOfSalesShown, SharedSaleShown,
    SharedSalesGiven, ShownForecastCharge, ShownForecastCharges, ShownStaffMember,
    StaffMemberAddition, StaffMemberChangeGiven, StaffMemberWritten, StartGiven, StartShown,
    WithExact, sentence_of,
};

/// What a setting of "Toi" says while the person has not given it.
const TO_GIVE: &str = "\u{E0} donner";

/// What a charge to estimate says while it has no amount.
const TO_ESTIMATE: &str = "\u{E0} estimer";

/// The months of a year, a whole one.
const MONTHS_IN_A_YEAR: i64 = 12;

/// The months of the three years of the forecast, which a dated change may count from.
pub(super) const MONTHS_OF_THE_THREE_YEARS: usize = 36;

/// The months of the first year, after which a dated change added is proposed.
const MONTHS_OF_THE_FIRST_YEAR: usize = 12;

/// The rows of more than two months said from the first to the last.
const MONTHS_SAID_ONE_BY_ONE: usize = 2;

/// A text with its first letter in lower case, as a source or a name is said inside a subtitle:
/// `contrat`, `salon de thé`.
pub(super) fn lower_first(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}

/// A month and its year, written short: `janv. 2029`.
pub(super) fn month_short(month: Month) -> String {
    month
        .first_day()
        .map_or_else(|| month.to_string(), |day| shown_month_of_the_year(&day))
}

/// The tone of a value whose source is still to estimate.
pub(super) fn tone_of(source: AssumptionSource) -> ChargeValueTone {
    match source {
        AssumptionSource::ToEstimate => ChargeValueTone::Warn,
        _ => ChargeValueTone::Plain,
    }
}

/// An amount kept as a row writes it, to the euro, `à estimer` for a charge to estimate that has
/// none yet.
pub(super) fn kept_said(amount: &Amount, source: AssumptionSource) -> String {
    if source == AssumptionSource::ToEstimate && amount.is_zero() {
        TO_ESTIMATE.to_string()
    } else {
        shown_amount_to_the_euro(amount)
    }
}

/// The range of an estimate, none when its low and its high amounts are the same.
pub(super) fn range_of(estimate: &Estimate) -> Option<String> {
    (estimate.low != estimate.high).then(|| shown_range_to_the_euro(&estimate.low, &estimate.high))
}

/// What an amount kept outside its range says: `Hors de la fourchette, 120 à 240 €.`, `None`
/// within it.
pub(super) fn kept_outside_said(estimate: &Estimate) -> Option<String> {
    let outside = estimate.kept.compare(&estimate.low) == Sign::Negative
        || estimate.kept.compare(&estimate.high) == Sign::Positive;
    outside.then(|| {
        let range = range_of(estimate).unwrap_or_else(|| shown_amount_to_the_euro(&estimate.low));
        format!("Hors de la fourchette, {range}.")
    })
}

/// The months of the three years from the first, each as the wire writes it and said short, and
/// the one a dated change added proposes: the first month of the second year no change holds yet,
/// else the first month none holds.
fn change_months(first: Month, changes: &[DatedChange]) -> (Vec<ChangeMonthShown>, String) {
    let months: Vec<Month> = (0..MONTHS_OF_THE_THREE_YEARS)
        .filter_map(|at| first.after(at))
        .collect();
    let is_free = |month: &&Month| changes.iter().all(|change| change.from != **month);
    let proposed = (months.iter().skip(MONTHS_OF_THE_FIRST_YEAR).find(is_free))
        .or_else(|| months.iter().find(is_free))
        .unwrap_or(&first);
    (
        (months.iter())
            .map(|month| ChangeMonthShown {
                month: month.to_string(),
                shown: month_short(*month),
            })
            .collect(),
        proposed.to_string(),
    )
}

/// A dated change as a subtitle says it: `450 € dès janv. 2029`.
pub(super) fn change_said(change: &DatedChange) -> String {
    format!(
        "{} d\u{E8}s {}",
        shown_amount_in_a_sentence(&change.amount),
        month_short(change.from)
    )
}

/// The name of a month of the year from 1, January.
fn month_of_the_year(month: u32) -> &'static str {
    Month::of(2000, month).map_or("", month_name)
}

/// When a person of the staff works, as a subtitle says it: `juillet et août`, `de mars à
/// octobre`.
fn months_worked(hours: &[Ratio], months: &[Month]) -> String {
    let worked: Vec<&str> = (0..hours.len().min(months.len()))
        .filter(|&at| hours[at].sign() == Sign::Positive)
        .map(|at| month_name(months[at]))
        .collect();
    match worked.as_slice() {
        [] => "aucune heure".to_string(),
        [first, .., last] if worked.len() > MONTHS_SAID_ONE_BY_ONE => {
            format!("de {first} \u{E0} {last}")
        }
        _ => worked.join(" et "),
    }
}

/// A subtitle of its parts given, joined.
pub(super) fn joined(parts: impl IntoIterator<Item = Option<String>>) -> String {
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// The sales a share of sales is taken on, those of the forecast it names in its order.
fn shared_sales<'a>(sales: &'a [Sale], named: &[SaleId]) -> Vec<&'a Sale> {
    (named.iter())
        .filter_map(|id| sales.iter().find(|sale| sale.id() == *id))
        .collect()
}

/// The forecast, its charges, its staff, its sales and their first year, read together.
struct ChargesRead {
    forecast: Forecast,
    charges: Vec<Charge>,
    staff: Vec<StaffMember>,
    sales: Vec<Sale>,
    year: SalesOfTheYear,
    subject_to_vat: bool,
}

/// The charges read on `read`, the base scenario or a scenario.
async fn charges_read<R, U, P, V, N, E>(
    read: &R,
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ChargesRead, ErrorDto>
where
    R: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let Some(forecast) = database(read_forecast(read).await)? else {
        return Err(no_forecast());
    };
    let year_ports = SalesOfTheYearPorts {
        forecast: read,
        products: ports.products,
        venue: ports.venue,
    };
    let Some(year) = database(read_sales_of_the_year(year_ports).await)? else {
        return Err(no_forecast());
    };
    Ok(ChargesRead {
        forecast,
        charges: database(list_charges(read).await)?,
        staff: database(list_staff(read).await)?,
        sales: database(list_sales(read).await)?,
        year,
        subject_to_vat: database(ports.venue.venue_is_subject_to_vat().await)?,
    })
}

/// The charges of the base scenario, as a write answers them.
async fn base_charges_read<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
) -> Result<ChargesRead, ErrorDto>
where
    U: ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    charges_read(&InTheScenario::base(ports.unit), ports).await
}

impl ChargesRead {
    fn vat_rate_shown(&self, charge: &Charge) -> Option<String> {
        self.subject_to_vat.then(|| percent(charge.vat_rate()))
    }

    /// What the first year pays, start aside: the charges of each month as dated and those of
    /// each year, the staff and the helpers of the gatherings.
    fn of_the_first_year(&self) -> Amount {
        let of_the_years =
            ChargesOfTheYears::of(&self.forecast, &self.charges, &self.staff, &self.year);
        let charges = (of_the_years.charges.iter())
            .filter(|charge| {
                matches!(
                    charge.figures,
                    ChargeFigures::EachMonth(_) | ChargeFigures::EachYear { .. }
                )
            })
            .filter_map(|charge| charge.year(0))
            .fold(Amount::zero(), |total, amount| total.plus(&amount));
        let staff = (of_the_years.staff.iter()).fold(Amount::zero(), |total, member| {
            total.plus(&member.year(0).1)
        });
        let helpers = (self.year.sales.iter()).fold(Amount::zero(), |total, sale| {
            total.plus(&sale.year().helper)
        });
        charges.plus(&staff).plus(&helpers)
    }

    fn row_of_a_charge(&self, charge: &Charge, subtitle: String) -> ChargeRow {
        ChargeRow {
            of: ChargeRowOf::Charge,
            id: Some(charge.id().to_string()),
            title: charge.name().value().to_string(),
            subtitle,
            range: None,
            value: String::new(),
            value_tone: tone_of(charge.source()),
            note: charge.note().map(|note| note.value().to_string()),
            vat_rate_shown: self.vat_rate_shown(charge),
        }
    }

    fn row(&self, charge: &Charge) -> ChargeRow {
        let source = charge.source();
        let said_source = lower_first(source_said(source));
        match charge.kind() {
            ChargeKind::EachMonth { estimate, changes } => ChargeRow {
                range: range_of(estimate),
                value: kept_said(&estimate.kept, source),
                ..self.row_of_a_charge(
                    charge,
                    joined(
                        std::iter::once(Some(said_source))
                            .chain(changes.iter().map(|change| Some(change_said(change)))),
                    ),
                )
            },
            ChargeKind::EachYear {
                estimate, month, ..
            } => ChargeRow {
                range: range_of(estimate),
                value: kept_said(&estimate.kept, source),
                ..self.row_of_a_charge(charge, format!("en {}", month_of_the_year(*month)))
            },
            ChargeKind::ShareOfSales { rate, sales } => {
                let subtitle = match sales {
                    SharedSales::Every => "toutes les ventes".to_string(),
                    SharedSales::Named(named) => {
                        let names: Vec<String> = (shared_sales(&self.sales, named).iter())
                            .map(|sale| lower_first(sale.name().value()))
                            .collect();
                        if names.is_empty() {
                            "aucune vente".to_string()
                        } else {
                            names.join(", ")
                        }
                    }
                };
                ChargeRow {
                    value: percent(rate),
                    ..self.row_of_a_charge(charge, subtitle)
                }
            }
            ChargeKind::Start {
                amount,
                is_a_charge,
            } => ChargeRow {
                value: kept_said(amount, source),
                ..self.row_of_a_charge(
                    charge,
                    if *is_a_charge {
                        "charge de l'ann\u{E9}e 1"
                    } else {
                        "tr\u{E9}sorerie seulement"
                    }
                    .to_string(),
                )
            },
        }
    }

    fn rows_of(&self, kind: fn(&ChargeKind) -> bool) -> Vec<ChargeRow> {
        (self.charges.iter())
            .filter(|charge| kind(charge.kind()))
            .map(|charge| self.row(charge))
            .collect()
    }

    /// "Toi": the contributions, the pay aimed for and the person's hours, and at a venue subject
    /// to VAT the rate of the purchases and the period of payment, each `à donner` until given.
    fn you(&self) -> Vec<ChargeRow> {
        let forecast = &self.forecast;
        let setting = |of, title: &str, subtitle: String, value: Option<String>, tone| ChargeRow {
            of,
            id: None,
            title: title.to_string(),
            subtitle,
            range: None,
            value_tone: if value.is_some() {
                ChargeValueTone::Plain
            } else {
                tone
            },
            value: value.unwrap_or_else(|| TO_GIVE.to_string()),
            note: None,
            vat_rate_shown: None,
        };
        let base = match forecast.contribution_base() {
            ContributionBase::Turnover => "sur le chiffre d'affaires",
            ContributionBase::Result => "sur le r\u{E9}sultat",
        };
        let drawn = match forecast.first_month_open() {
            Some(month) => format!(
                "net par mois, pr\u{E9}lev\u{E9}e d\u{E8}s {}",
                month_said(month)
            ),
            None => "net par mois".to_string(),
        };
        let hours = (self.hours_a_month())
            .map(|a_month| format!("{} h", shown_number_to_the_unit(&a_month)));
        let mut rows = vec![
            setting(
                ChargeRowOf::Contributions,
                "Cotisations",
                format!("{base}, de toi ou de ton comptable"),
                forecast.contribution_rate().map(percent),
                ChargeValueTone::Warn,
            ),
            setting(
                ChargeRowOf::NetPayAimedFor,
                "R\u{E9}mun\u{E9}ration vis\u{E9}e",
                drawn,
                forecast.net_pay_aimed_for().map(shown_amount_to_the_euro),
                ChargeValueTone::Warn,
            ),
            setting(
                ChargeRowOf::Hours,
                "Ton temps",
                "par mois, pour lire la charge de travail".to_string(),
                hours,
                ChargeValueTone::Plain,
            ),
        ];
        if self.subject_to_vat {
            rows.push(setting(
                ChargeRowOf::PurchasesVatRate,
                "TVA des achats",
                "sur les achats des recettes".to_string(),
                Some(percent(forecast.purchases_vat_rate())),
                ChargeValueTone::Plain,
            ));
            rows.push(setting(
                ChargeRowOf::VatPeriod,
                "Paiement de la TVA",
                "la TVA due, pay\u{E9}e le mois suivant".to_string(),
                Some(
                    match forecast.vat_period() {
                        VatPeriod::Month => "chaque mois",
                        VatPeriod::Quarter => "chaque trimestre",
                    }
                    .to_string(),
                ),
                ChargeValueTone::Plain,
            ));
        }
        rows
    }

    /// The staff paid by the hour, then the helper of each gathering that has one.
    fn staff_rows(&self) -> Vec<ChargeRow> {
        let months = self.forecast.months();
        let members = self.staff.iter().map(|member| ChargeRow {
            of: ChargeRowOf::StaffMember,
            id: Some(member.id().to_string()),
            title: member.name().value().to_string(),
            subtitle: joined([
                member.about().map(str::to_string),
                Some(months_worked(member.hours(), &months)),
            ]),
            range: None,
            value: format!("{} de l'heure", shown_amount(member.hourly_cost())),
            value_tone: tone_of(member.source()),
            note: member.note().map(|note| note.value().to_string()),
            vat_rate_shown: None,
        });
        let helpers = self.sales.iter().filter_map(|sale| {
            let SaleWay::Gathering {
                helper: Some(helper),
                ..
            } = sale.way()
            else {
                return None;
            };
            Some(ChargeRow {
                of: ChargeRowOf::Helper,
                id: Some(sale.id().to_string()),
                title: helper.name.clone(),
                subtitle: joined([
                    helper.description.clone(),
                    Some("\u{E0} chaque date".to_string()),
                ]),
                range: None,
                value: format!(
                    "{} par date",
                    shown_amount_in_a_sentence(&helper.cost_per_date)
                ),
                value_tone: ChargeValueTone::Plain,
                note: None,
                vat_rate_shown: None,
            })
        });
        members.chain(helpers).collect()
    }

    /// The person's hours of a month on average over the year, none until they are typed.
    fn hours_a_month(&self) -> Option<Ratio> {
        self.forecast.hours().map(|hours| {
            let year = (hours.iter()).fold(Ratio::zero(), |total, hours| total.plus(hours));
            year.times(&Ratio::of(1, MONTHS_IN_A_YEAR))
        })
    }

    /// The exact values of the charges listed: what the first year pays, each charge's amount
    /// kept or rate, the person's hours of a month and each person of the staff.
    fn exact_listed(&self) -> ExactForecastCharges {
        let exact = |amount: &Amount| ExactRatio::of(amount.euros());
        ExactForecastCharges {
            of_the_first_year: exact(&self.of_the_first_year()),
            charges: (self.charges.iter())
                .map(|charge| ExactListedCharge {
                    id: charge.id().to_string(),
                    value: match charge.kind() {
                        ChargeKind::EachMonth { estimate, .. }
                        | ChargeKind::EachYear { estimate, .. } => exact(&estimate.kept),
                        ChargeKind::ShareOfSales { rate, .. } => ExactRatio::of(rate),
                        ChargeKind::Start { amount, .. } => exact(amount),
                    },
                })
                .collect(),
            hours_a_month: self.hours_a_month().as_ref().map(ExactRatio::of),
            staff: (self.staff.iter())
                .map(|member| ExactListedStaffMember {
                    id: member.id().to_string(),
                    hourly_cost: exact(member.hourly_cost()),
                    year: exact(&member.cost_of_the_year()),
                })
                .collect(),
        }
    }

    /// The exact values of one person's inspector: their hours and their cost over the year.
    fn exact_member(&self, id: StaffMemberId) -> Result<ExactStaffMember, ErrorDto> {
        let Some(member) = self.staff.iter().find(|member| member.id() == id) else {
            return Err(unknown_staff_member());
        };
        Ok(ExactStaffMember {
            hours_of_the_year: ExactRatio::of(&member.hours_of_the_year()),
            cost_of_the_year: ExactRatio::of(member.cost_of_the_year().euros()),
        })
    }

    fn listed(&self) -> ShownForecastCharges {
        let section = |title: &str, subtitle: Option<String>, rows| ChargesSection {
            title: title.to_string(),
            subtitle,
            rows,
        };
        ShownForecastCharges {
            toolbar_subtitle: format!(
                "{} par an, hors d\u{E9}marrage",
                shown_amount_to_the_euro(&self.of_the_first_year())
            ),
            each_month: section(
                "Chaque mois",
                Some("celles de l'\u{E9}tablissement".to_string()),
                self.rows_of(|kind| matches!(kind, ChargeKind::EachMonth { .. })),
            ),
            each_year: section(
                "Chaque ann\u{E9}e",
                Some("pay\u{E9}es dans leur mois".to_string()),
                self.rows_of(|kind| matches!(kind, ChargeKind::EachYear { .. })),
            ),
            you: section(
                "Toi",
                Some(format!(
                    "ce que tu donnes, {} ne d\u{E9}cide aucun taux",
                    crate::PRODUCT_NAME
                )),
                self.you(),
            ),
            staff: section(
                "Le personnel",
                Some("cotisations comprises".to_string()),
                self.staff_rows(),
            ),
            shares_of_sales: section(
                "En part des ventes",
                None,
                self.rows_of(|kind| matches!(kind, ChargeKind::ShareOfSales { .. })),
            ),
            start: section(
                "Au d\u{E9}marrage",
                Some(format!("en {}", month_said(self.forecast.first_month()))),
                self.rows_of(|kind| matches!(kind, ChargeKind::Start { .. })),
            ),
        }
    }

    /// One charge's inspector.
    fn inspector(&self, id: ChargeId) -> Result<ShownForecastCharge, ErrorDto> {
        let Some(charge) = self.charges.iter().find(|charge| charge.id() == id) else {
            return Err(unknown_charge());
        };
        let estimated = |estimate: &Estimate| {
            (
                shown_amount_value(&estimate.low),
                shown_amount_value(&estimate.high),
                shown_amount_value(&estimate.kept),
            )
        };
        let (subtitle, kind) = match charge.kind() {
            ChargeKind::EachMonth { estimate, changes } => {
                let (low, high, kept) = estimated(estimate);
                let (from_choices, from_proposed) =
                    change_months(self.forecast.first_month(), changes);
                (
                    "Charge de chaque mois",
                    ForecastChargeKindShown::EachMonth(EachMonthShown {
                        low,
                        high,
                        kept,
                        kept_said: kept_outside_said(estimate),
                        from_choices,
                        from_proposed,
                        changes: (changes.iter())
                            .map(|change| DatedChangeShown {
                                id: change.id.to_string(),
                                from: change.from.to_string(),
                                from_shown: month_short(change.from),
                                amount: shown_amount_value(&change.amount),
                                amount_shown: shown_amount_in_a_sentence(&change.amount),
                            })
                            .collect(),
                        changes_said: (!changes.is_empty()).then(|| {
                            format!(
                                "{} jusque-l\u{E0}.",
                                shown_amount_in_a_sentence(&estimate.kept)
                            )
                        }),
                    }),
                )
            }
            ChargeKind::EachYear {
                estimate,
                month,
                is_a_tax,
            } => {
                let (low, high, kept) = estimated(estimate);
                (
                    "Charge de chaque ann\u{E9}e",
                    ForecastChargeKindShown::EachYear(EachYearShown {
                        low,
                        high,
                        kept,
                        kept_said: kept_outside_said(estimate),
                        month: *month,
                        month_shown: month_of_the_year(*month).to_string(),
                        is_a_tax: *is_a_tax,
                    }),
                )
            }
            ChargeKind::ShareOfSales { rate, sales } => (
                "En part des ventes",
                ForecastChargeKindShown::ShareOfSales(ShareOfSalesShown {
                    rate: number(rate),
                    on_every_sale: *sales == SharedSales::Every,
                    sale_choices: (self.sales.iter())
                        .map(|sale| SharedSaleShown {
                            id: sale.id().to_string(),
                            name: sale.name().value().to_string(),
                        })
                        .collect(),
                    sales: match sales {
                        SharedSales::Every => Vec::new(),
                        SharedSales::Named(named) => (shared_sales(&self.sales, named).iter())
                            .map(|sale| SharedSaleShown {
                                id: sale.id().to_string(),
                                name: sale.name().value().to_string(),
                            })
                            .collect(),
                    },
                }),
            ),
            ChargeKind::Start {
                amount,
                is_a_charge,
            } => (
                "Au d\u{E9}marrage",
                ForecastChargeKindShown::Start(StartShown {
                    amount: shown_amount_value(amount),
                    is_a_charge: *is_a_charge,
                }),
            ),
        };
        Ok(ShownForecastCharge {
            id: charge.id().to_string(),
            name: charge.name().value().to_string(),
            subtitle: subtitle.to_string(),
            kind,
            source: source_key(charge.source()),
            source_shown: source_said(charge.source()).to_string(),
            note: charge.note().map(|note| note.value().to_string()),
            vat_rate: self.subject_to_vat.then(|| number(charge.vat_rate())),
            vat_rate_shown: self.vat_rate_shown(charge),
        })
    }

    /// One person's inspector.
    fn member(&self, id: StaffMemberId) -> Result<ShownStaffMember, ErrorDto> {
        let Some(member) = self.staff.iter().find(|member| member.id() == id) else {
            return Err(unknown_staff_member());
        };
        Ok(ShownStaffMember {
            id: member.id().to_string(),
            name: member.name().value().to_string(),
            description: member.about().map(str::to_string),
            subtitle: "Personnel, \u{E0} l'heure".to_string(),
            hourly_cost: shown_amount_value(member.hourly_cost()),
            hours: member.hours().iter().map(number).collect(),
            year: ForecastLine {
                label: "Sur l'ann\u{E9}e".to_string(),
                detail: Some(format!(
                    "{} h",
                    shown_number_to_the_unit(&member.hours_of_the_year())
                )),
                value: shown_amount_to_the_euro(&member.cost_of_the_year()),
            },
            source: source_key(member.source()),
            source_shown: source_said(member.source()).to_string(),
            note: member.note().map(|note| note.value().to_string()),
        })
    }
}

fn unknown_charge() -> ErrorDto {
    ErrorDto::UnknownCharge {
        message: sentence_of(comptoir_forecast::UNKNOWN_CHARGE_MESSAGE),
    }
}

fn unknown_staff_member() -> ErrorDto {
    ErrorDto::UnknownStaffMember {
        message: sentence_of(comptoir_forecast::UNKNOWN_STAFF_MEMBER_MESSAGE),
    }
}

// ---------- the charges ----------

/// The charges of the forecast by kind, "Toi", the staff and the helpers, with their words and
/// the toolbar's subtitle.
pub async fn list_forecast_charges_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<ShownForecastCharges, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    Ok(list_forecast_charges_with_exact_inner(ports, scenario)
        .await?
        .shown)
}

/// The charges as `list_forecast_charges_inner` lists them, with the exact values of their figures
/// beside them (CPT-27.17).
pub async fn list_forecast_charges_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownForecastCharges, ExactForecastCharges>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = charges_read(&in_the_scenario_of(ports.unit, scenario).await?, ports).await?;
    Ok(WithExact {
        shown: read.listed(),
        exact: read.exact_listed(),
    })
}

/// One charge's inspector: its amounts, its dated changes, its source, its note and its rate of
/// VAT.
pub async fn read_forecast_charge_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<ShownForecastCharge, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    charges_read(&in_the_scenario_of(ports.unit, scenario).await?, ports)
        .await?
        .inspector(id.into())
}

async fn written_charge<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: ChargeId,
) -> Result<ForecastChargeWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = base_charges_read(ports).await?;
    Ok(ForecastChargeWritten {
        charge: read.inspector(id)?,
        charges: read.listed(),
    })
}

/// A refusal of a charge as the typed error, on its field, the name typed telling why a name is
/// refused; the amount of a dated change on `amount`.
fn charge_refused(refusal: &Refusal<ChargeOutcome>, typed_name: &str) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    let name_of = JOURNALED_CHARGE.name_of;
    match refusal.outcome {
        ChargeOutcome::InvalidName => name_refused("name", typed_name, &refusal.message),
        ChargeOutcome::InvalidNote => ErrorDto::invalid_input("note", &refusal.message),
        ChargeOutcome::InvalidVatRate => ErrorDto::InvalidVatRate {
            message,
            data: on("vatRate"),
        },
        ChargeOutcome::InvalidAmount(ChargeField::Changes) => ErrorDto::InvalidAmount {
            message,
            data: on("amount"),
        },
        ChargeOutcome::InvalidAmount(field) => ErrorDto::InvalidAmount {
            message,
            data: on(name_of(field)),
        },
        ChargeOutcome::InvalidRange => ErrorDto::InvalidRange {
            message,
            data: on("low"),
        },
        ChargeOutcome::InvalidRate => ErrorDto::InvalidRate {
            message,
            data: on("rate"),
        },
        ChargeOutcome::InvalidMonth => ErrorDto::InvalidMonth {
            message,
            data: on("month"),
        },
        ChargeOutcome::MonthAlreadyChanged => ErrorDto::MonthAlreadyChanged {
            message,
            data: on("from"),
        },
        ChargeOutcome::SaleListedTwice => ErrorDto::SaleListedTwice {
            message,
            data: on("sales"),
        },
        ChargeOutcome::NameTaken => ErrorDto::NameTaken {
            message,
            data: on("name"),
        },
        ChargeOutcome::NoForecast => ErrorDto::NoForecast { message },
        ChargeOutcome::UnknownCharge => ErrorDto::UnknownCharge { message },
        ChargeOutcome::UnknownSale => ErrorDto::UnknownSale { message },
        ChargeOutcome::UnknownChange => ErrorDto::UnknownChange { message },
        ChargeOutcome::NotAChargeOfEachMonth => ErrorDto::NotAChargeOfEachMonth { message },
    }
}

/// What a write of a charge did, or its refusal as the typed error.
pub(super) fn charge_written<T, E: Display>(
    done: Result<Result<T, Refusal<ChargeOutcome>>, WriteFailure<E>>,
    typed_name: &str,
) -> Result<T, ErrorDto> {
    database(done)?.map_err(|refusal| charge_refused(&refusal, typed_name))
}

/// An estimate as typed.
fn estimate_of(low: &str, kept: &str, high: &str) -> Result<Estimate, ErrorDto> {
    Ok(Estimate {
        low: typed_euros("low", low)?,
        kept: typed_euros("kept", kept)?,
        high: typed_euros("high", high)?,
    })
}

/// The kind of a charge as typed, a charge of each month with the dated changes given.
fn kind_of(given: ChargeKindGiven, changes: Vec<DatedChange>) -> Result<ChargeKind, ErrorDto> {
    Ok(match given {
        ChargeKindGiven::EachMonth(EachMonthGiven { low, kept, high }) => ChargeKind::EachMonth {
            estimate: estimate_of(&low, &kept, &high)?,
            changes,
        },
        ChargeKindGiven::EachYear(EachYearGiven {
            low,
            kept,
            high,
            month,
            is_a_tax,
        }) => ChargeKind::EachYear {
            estimate: estimate_of(&low, &kept, &high)?,
            month,
            is_a_tax,
        },
        ChargeKindGiven::ShareOfSales(ShareOfSalesGiven { rate, sales }) => {
            ChargeKind::ShareOfSales {
                rate: typed_percent("rate", &rate)?,
                sales: match sales {
                    SharedSalesGiven::Every => SharedSales::Every,
                    SharedSalesGiven::Named { sales } => {
                        SharedSales::Named(sales.into_iter().map(SaleId::from).collect())
                    }
                },
            }
        }
        ChargeKindGiven::Start(StartGiven {
            amount,
            is_a_charge,
        }) => ChargeKind::Start {
            amount: typed_euros("amount", &amount)?,
            is_a_charge,
        },
    })
}

fn vat_rate_of(text: &str) -> Result<Ratio, ErrorDto> {
    typed_percent("vatRate", text)
}

/// Adds a charge as typed, and answers the charges listed again with its inspector.
pub async fn add_forecast_charge_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    addition: ForecastChargeAddition,
) -> Result<ForecastChargeWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = AddChargeRequest {
        id: ports.ids.new_id().into(),
        name: addition.name.clone(),
        kind: kind_of(addition.kind, Vec::new())?,
        source: source_of(addition.source),
        note: addition.note,
        vat_rate: addition.vat_rate.as_deref().map(vat_rate_of).transpose()?,
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    let charge = charge_written(add_charge(writes, request).await, &addition.name)?;
    written_charge(ports, charge.id()).await
}

/// Changes the fields given of a charge, each as typed, a charge of each month given its kind
/// again keeping its dated changes, and answers the charges listed again with its inspector.
pub async fn change_forecast_charge_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    change: ForecastChargeChange,
) -> Result<ForecastChargeWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let id = ChargeId::from(id);
    let changes = match change.kind {
        Some(ChargeKindGiven::EachMonth(_)) => {
            let charges = database(list_charges(ports.unit).await)?;
            (charges.iter())
                .find(|charge| charge.id() == id)
                .map(|charge| charge.changes().to_vec())
                .unwrap_or_default()
        }
        _ => Vec::new(),
    };
    let typed_name = change.name.clone().unwrap_or_default();
    let request = ChangeChargeRequest {
        id,
        change: ChargeChange {
            name: change.name,
            kind: change.kind.map(|kind| kind_of(kind, changes)).transpose()?,
            source: change.source.map(source_of),
            note: change.note,
            vat_rate: change.vat_rate.as_deref().map(vat_rate_of).transpose()?,
        },
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    charge_written(change_charge(writes, request).await, &typed_name)?;
    written_charge(ports, id).await
}

/// Gives a charge of each month another amount from a month on, as typed, and answers the charges
/// listed again with its inspector.
pub async fn add_charge_change_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    charge: Uuid,
    change: DatedChangeGiven,
) -> Result<ForecastChargeWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = AddChargeChangeRequest {
        charge: charge.into(),
        change: DatedChange {
            id: ports.ids.new_id().into(),
            from: typed_month("from", &change.from)?,
            amount: typed_euros("amount", &change.amount)?,
        },
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    charge_written(add_charge_change(writes, request).await, "")?;
    written_charge(ports, charge.into()).await
}

/// Takes a dated change from a charge, and answers the charges listed again with its inspector.
pub async fn remove_charge_change_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    charge: Uuid,
    change: Uuid,
) -> Result<ForecastChargeWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = RemoveChargeChangeRequest {
        charge: charge.into(),
        change: ChargeChangeId::from(change),
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    charge_written(remove_charge_change(writes, request).await, "")?;
    written_charge(ports, charge.into()).await
}

/// Deletes a charge with its dated changes at once, undone from its banner or from Activité, and
/// answers the charges listed again.
pub async fn delete_forecast_charge_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownForecastCharges, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = comptoir_forecast::ChargeRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    charge_written(delete_charge(writes, request).await, "")?;
    Ok(base_charges_read(ports).await?.listed())
}

// ---------- the staff ----------

/// One person's inspector: their hourly cost, their hours of each month and their year.
pub async fn read_staff_member_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<ShownStaffMember, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    Ok(read_staff_member_with_exact_inner(ports, id, scenario)
        .await?
        .shown)
}

/// One person's inspector as `read_staff_member_inner` reads it, with the exact values of their
/// year beside it (CPT-27.17).
pub async fn read_staff_member_with_exact_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    scenario: Option<Uuid>,
) -> Result<WithExact<ShownStaffMember, ExactStaffMember>, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ScenarioReading<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = charges_read(&in_the_scenario_of(ports.unit, scenario).await?, ports).await?;
    Ok(WithExact {
        shown: read.member(id.into())?,
        exact: read.exact_member(id.into())?,
    })
}

async fn written_member<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: StaffMemberId,
) -> Result<StaffMemberWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let read = base_charges_read(ports).await?;
    Ok(StaffMemberWritten {
        member: read.member(id)?,
        charges: read.listed(),
    })
}

/// A refusal of a person of the staff as the typed error, on its field.
fn staff_refused(refusal: &Refusal<StaffOutcome>, typed_name: &str) -> ErrorDto {
    let message = sentence_of(&refusal.message);
    match refusal.outcome {
        StaffOutcome::InvalidName => name_refused("name", typed_name, &refusal.message),
        StaffOutcome::InvalidNote => ErrorDto::invalid_input("note", &refusal.message),
        StaffOutcome::InvalidDescription => ErrorDto::InvalidDescription {
            message,
            data: on("description"),
        },
        StaffOutcome::InvalidAmount(field) => ErrorDto::InvalidAmount {
            message,
            data: on((JOURNALED_STAFF_MEMBER.name_of)(field)),
        },
        StaffOutcome::NameTaken => ErrorDto::NameTaken {
            message,
            data: on("name"),
        },
        StaffOutcome::NoForecast => ErrorDto::NoForecast { message },
        StaffOutcome::UnknownStaffMember => ErrorDto::UnknownStaffMember { message },
    }
}

pub(super) fn staff_written<T, E: Display>(
    done: Result<Result<T, Refusal<StaffOutcome>>, WriteFailure<E>>,
    typed_name: &str,
) -> Result<T, ErrorDto> {
    database(done)?.map_err(|refusal| staff_refused(&refusal, typed_name))
}

fn hours_of(texts: &[String]) -> Result<[Ratio; 12], ErrorDto> {
    twelve("hours", texts, |field, text| {
        typed_number_in(field, text, "h")
    })
}

/// Adds a person paid by the hour as typed, and answers the charges listed again with their
/// inspector.
pub async fn add_staff_member_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    addition: StaffMemberAddition,
) -> Result<StaffMemberWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = AddStaffMemberRequest {
        id: ports.ids.new_id().into(),
        name: addition.name.clone(),
        description: addition.description,
        hourly_cost: typed_euros("hourlyCost", &addition.hourly_cost)?,
        hours: hours_of(&addition.hours)?,
        source: source_of(addition.source),
        note: addition.note,
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    let member = staff_written(add_staff_member(writes, request).await, &addition.name)?;
    written_member(ports, member.id()).await
}

/// Changes the fields given of a person of the staff, each as typed, and answers the charges
/// listed again with their inspector.
pub async fn change_staff_member_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
    change: StaffMemberChangeGiven,
) -> Result<StaffMemberWritten, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let typed_name = change.name.clone().unwrap_or_default();
    let request = ChangeStaffMemberRequest {
        id: id.into(),
        change: StaffMemberChange {
            name: change.name,
            description: change.description,
            hourly_cost: (change.hourly_cost)
                .map(|text| typed_euros("hourlyCost", &text))
                .transpose()?,
            hours: change.hours.map(|hours| hours_of(&hours)).transpose()?,
            source: change.source.map(source_of),
            note: change.note,
        },
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    staff_written(change_staff_member(writes, request).await, &typed_name)?;
    written_member(ports, id.into()).await
}

/// Deletes a person of the staff at once, undone from its banner or from Activité, and answers
/// the charges listed again.
pub async fn delete_staff_member_inner<U, P, V, N, E>(
    ports: &ForecastOperationPorts<'_, U, P, V, N>,
    id: Uuid,
) -> Result<ShownForecastCharges, ErrorDto>
where
    U: WriteUnit<Error = E>
        + ForecastReading<Error = E>
        + SaleReading<Error = E>
        + ChargeReading<Error = E>
        + StaffReading<Error = E>,
    U::Stores: ForecastStores<E>,
    P: ProductsForTheForecast<Error = E>,
    V: VenueVat<Error = E>,
    E: Display,
{
    let request = StaffMemberRequest {
        id: id.into(),
        actor: ports.actor.clone(),
    };
    let writes = ChargeWritePorts { writes: ports.unit };
    staff_written(delete_staff_member(writes, request).await, "")?;
    Ok(base_charges_read(ports).await?.listed())
}

/// The Tauri commands of the charges and the staff of the forecast, each its operation on the
/// forecast of the application read with Purchasing, Recipes and the venue.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{
        DatedChangeGiven, ErrorDto, ForecastChargeAddition, ForecastChargeChange,
        ForecastChargeWritten, ShownForecastCharge, ShownForecastCharges, ShownStaffMember,
        StaffMemberAddition, StaffMemberChangeGiven, StaffMemberWritten,
    };
    use crate::forecast::ForecastOfTheStation;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;
    use crate::venue::VenueSettings;

    /// The charges by kind, "Toi", the staff and the helpers.
    #[tauri::command]
    #[specta::specta]
    pub async fn list_forecast_charges(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastCharges, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::list_forecast_charges_inner(&ports, scenario).await
        })
    }

    /// One charge's inspector.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_forecast_charge(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        scenario: Option<Uuid>,
    ) -> Result<ShownForecastCharge, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_forecast_charge_inner(&ports, id, scenario).await
        })
    }

    /// Adds a charge.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_forecast_charge(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        addition: ForecastChargeAddition,
    ) -> Result<ForecastChargeWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_forecast_charge_inner(&ports, addition).await
        })
    }

    /// Changes a charge.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_forecast_charge(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        change: ForecastChargeChange,
    ) -> Result<ForecastChargeWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_forecast_charge_inner(&ports, id, change).await
        })
    }

    /// Gives a charge of each month a dated change.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_charge_change(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        charge_id: Uuid,
        change: DatedChangeGiven,
    ) -> Result<ForecastChargeWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_charge_change_inner(&ports, charge_id, change).await
        })
    }

    /// Takes a dated change from a charge.
    #[tauri::command]
    #[specta::specta]
    pub async fn remove_charge_change(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        charge_id: Uuid,
        change_id: Uuid,
    ) -> Result<ForecastChargeWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::remove_charge_change_inner(&ports, charge_id, change_id).await
        })
    }

    /// Deletes a charge.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_forecast_charge(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownForecastCharges, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::delete_forecast_charge_inner(&ports, id).await
        })
    }

    /// One person's inspector.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_staff_member(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        scenario: Option<Uuid>,
    ) -> Result<ShownStaffMember, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::read_staff_member_inner(&ports, id, scenario).await
        })
    }

    /// Adds a person of the staff paid by the hour.
    #[tauri::command]
    #[specta::specta]
    pub async fn add_staff_member(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        addition: StaffMemberAddition,
    ) -> Result<StaffMemberWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::add_staff_member_inner(&ports, addition).await
        })
    }

    /// Changes a person of the staff.
    #[tauri::command]
    #[specta::specta]
    pub async fn change_staff_member(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
        change: StaffMemberChangeGiven,
    ) -> Result<StaffMemberWritten, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::change_staff_member_inner(&ports, id, change).await
        })
    }

    /// Deletes a person of the staff.
    #[tauri::command]
    #[specta::specta]
    pub async fn delete_staff_member(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        venue: State<'_, VenueSettings>,
        forecast: State<'_, ForecastOfTheStation>,
        id: Uuid,
    ) -> Result<ShownForecastCharges, ErrorDto> {
        crate::forecast_ports!(purchasing, recipes, venue, forecast, |ports| {
            super::delete_staff_member_inner(&ports, id).await
        })
    }
}
