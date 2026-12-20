//! The reading tools of the invoices and of the spending (CPT-29.10), each named after the command
//! of its screen and calling the same operation (CPT-29.13, CPT-29.14, CPT-29.15) in its
//! `*_with_exact_inner` form: the list of the invoices by page (`list_invoices_with_exact_inner`),
//! one invoice with its lines and the price each wrote or matched
//! (`read_invoice_with_exact_inner`), and the spending of a period, with one supplier's when one
//! is asked (`read_spending_with_exact_inner`, `read_spending_of_supplier_with_exact_inner`). Every
//! figure and sentence is written by the core as the screen shows it, with the exact amounts
//! beside. An invoice is read and recorded by a person in the application: no tool sends a file,
//! reads one or records an invoice, and none answers the bytes of a file nor what its readings
//! cost. They write nothing.

use comptoir_sqlite::SqliteReadingLedger;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::answers::{IdInput, answer_of, input_of, input_schema_of, page_of, refused};
use super::server::ComptoirMcp;
use crate::commands::{
    list_invoices_with_exact_inner, read_invoice_with_exact_inner,
    read_spending_of_supplier_with_exact_inner, read_spending_with_exact_inner,
};
use crate::contract::{
    ErrorDto, ExactInvoices, ExactSpending, ExactSpendingOfSupplier, InvoiceFilter, ShownInvoice,
    ShownSpending, ShownSpendingOfSupplier, SpendingPeriodGiven, WithExact, present,
};
use crate::venue::VatOfTheVenue;

/// What the answer of `read_invoice` leaves out of the file of the invoice: what its readings
/// cost, which the application shows the person alone.
const COST_OF_THE_READINGS: &str = "costShown";

/// The invoices kept by a supplier and a search, by page.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct InvoicesInput {
    /// The identifier of a supplier, as a tool gave it, which keeps its invoices alone; left out,
    /// the invoices of every supplier.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub supplier_id: Option<Uuid>,
    /// A text the number of an invoice, the name of its supplier or the label of one of its lines
    /// holds, whatever its accents and the case of its letters; left out, every invoice.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub search: Option<String>,
    /// The mark of the next page, as the previous page gave it in `next`. Left out, or null, for
    /// the first page.
    #[serde(default)]
    pub after: Option<String>,
}

/// The spending of a period, and one supplier's.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SpendingInput {
    /// The month the period ends with, written `2026-11` (an example); left out, the last month
    /// that has an invoice recorded.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub month: Option<String>,
    /// How long the period is, ending with the month: `month`, `three_months` or `twelve_months`;
    /// left out, the month alone.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "SpendingPeriodGiven")]
    pub period: Option<SpendingPeriodGiven>,
    /// The identifier of a supplier, as a tool gave it, whose spending over the period is read
    /// besides: its months and what is bought there most; left out, none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub supplier_id: Option<Uuid>,
}

/// A page of the invoices, with the words of the list and the amount of each invoice of the page,
/// exact.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InvoicesPage {
    subtitle: String,
    amount_heading: String,
    invoices: Vec<ShownInvoice>,
    next: Option<String>,
    exact: ExactInvoices,
}

/// The spending of a period, and the spending of the supplier asked, `null` when none is asked;
/// each `null` when the station has no invoice recorded.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SpendingRead {
    spending: Option<WithExact<ShownSpending, ExactSpending>>,
    supplier: Option<WithExact<ShownSpendingOfSupplier, ExactSpendingOfSupplier>>,
}

/// The invoice as the tool answers it: as the operation reads it, without what its readings cost.
fn without_the_cost(read: impl Serialize) -> Result<Value, ErrorDto> {
    let mut value = serde_json::to_value(read).map_err(ErrorDto::database)?;
    if let Some(file) = value.get_mut("file").and_then(Value::as_object_mut) {
        file.remove(COST_OF_THE_READINGS);
    }
    Ok(value)
}

impl ComptoirMcp {
    /// The router of the reading tools of the invoices and of the spending.
    pub(super) fn invoice_tools() -> ToolRouter<Self> {
        Self::invoices_router()
    }
}

#[tool_router(router = invoices_router)]
impl ComptoirMcp {
    /// `list_invoices_with_exact_inner`, by page.
    #[tool(
        name = "list_invoices",
        input_schema = input_schema_of::<InvoicesInput>(),
        title = "Invoices",
        description = "The supplier invoices as the application lists them, fifty a page, those of one supplier (`supplierId`) whose number, supplier or a label of a line holds `search`: those to read and to review first, then by date, the latest first. Each with its state (`to_read`, `waiting_for_the_network`, `failed`, `to_review`, `recorded`), its title, its supplier, its date, its count of lines and its amount, and what its state says; `subtitle` says the month of today with its invoices, `amountHeading` whether the amounts exclude VAT. Every figure and sentence is written as the application shows it (`310,50 €`), and `exact` gives the amount of each invoice of the page by `invoiceId`, in the same order, in euros, as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth, `null` before its reading. `read_invoice` reads one. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Invoices",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_invoices(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: InvoicesInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let ports = self.purchasing().ports().await;
        let filter = InvoiceFilter {
            supplier_id: input.supplier_id,
            search: input.search.unwrap_or_default(),
        };
        let read = async {
            let listed = list_invoices_with_exact_inner(
                ports.unit,
                &VatOfTheVenue(ports.unit),
                ports.station_time,
                filter,
            )
            .await?;
            let after = input.after.as_deref();
            let (invoices, next) = page_of(listed.shown.invoices, after)?;
            let (exact, _) = page_of(listed.exact.invoices, after)?;
            Ok(InvoicesPage {
                subtitle: listed.shown.subtitle,
                amount_heading: listed.shown.amount_heading,
                invoices,
                next,
                exact: ExactInvoices { invoices: exact },
            })
        };
        answer_of(read.await)
    }

    /// `read_invoice_with_exact_inner`, without what its readings cost.
    #[tool(
        name = "read_invoice",
        input_schema = input_schema_of::<IdInput>(),
        title = "An invoice and its lines",
        description = "One supplier invoice (`id`) as the application shows it: its state (`recorded` once a person recorded it), its title and its subtitle, its fields (its supplier, its number, its date and its amount), each line with its article and what it is linked to (`state`: `linked` to an offer, `to_gain_an_offer`, `to_create`, `to_link`, `left`), its quantity, its price compared with the price before (`price`) and what is said of it, and for a line to link what its reading proposes to create of it (`proposal`: an article, a charge or a discount, the name, type, unit, pack, container and note of an article, the article of the station of that name without an offer of the supplier, or the line that creates it), the total of the lines checked against the amount, and the name of its file and when it was read. Every figure and sentence is written as the application shows it, and `exact` gives the amount of the invoice and the total of its lines, and each line by `lineId` in the same order (its quantity, its unit price and its amount, and `price`, the price of one pack of its offer it gives, its unit price and the price before, in euros, with `wrote`, the purchase price the recording of this invoice wrote, its source the invoice, or `matched`, the purchase price of the offer it matched, for which nothing was written, each with its `purchasePriceId` and its `day`, and `toWrite`, whether recording an invoice to review would write it; `price` is `null` for a line that gives no price) as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. Never the file itself nor what its readings cost. An unknown invoice is refused (`unknown_invoice`). An invoice is read and recorded by a person in the application. Read only.",
        annotations(
            title = "An invoice and its lines",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_invoice(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let ports = self.purchasing().ports().await;
        let read = read_invoice_with_exact_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            &SqliteReadingLedger::on(self.database()),
            ports.station_time,
            input.id,
        )
        .await;
        answer_of(read.and_then(without_the_cost))
    }

    /// `read_spending_with_exact_inner`, then `read_spending_of_supplier_with_exact_inner` of the
    /// supplier asked.
    #[tool(
        name = "read_spending",
        input_schema = input_schema_of::<SpendingInput>(),
        title = "Spending per supplier",
        description = "What was spent at each supplier over a period, read from the invoices recorded, as the application shows it on Fournisseurs: the month the period ends with (`month`, `2026-11`, the last month that has an invoice recorded when left out) and its length (`period`: `month`, `three_months`, `twelve_months`), the months that have invoices to choose from, its title and its subtitle, each supplier with its count of invoices, its share and its amount, those bought from first, and the total (`spending`); with `supplierId`, that supplier's spending over the period besides (`supplier`): its amount and its sentence, its months and their total, and what is bought there most. Every figure and sentence is written as the application shows it (`561,30 €`, `55,3 %`), and `exact` gives, in the same order, the total and each supplier by `supplierId` (its amount, and its share in percent), and for the supplier its amount and share, each month by `month`, their total, each article bought most by `articleId`, the rest and the lines of an offer gone since, in euros, as an exact number, `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth. `spending` and `supplier` are `null` while the station has no invoice recorded. A month not written as `2026-11` is refused on `month`, then an unknown supplier (`unknown_supplier`). Read only.",
        annotations(
            title = "Spending per supplier",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_spending(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SpendingInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let ports = self.purchasing().ports().await;
        let venue = VatOfTheVenue(ports.unit);
        let period = input.period.unwrap_or(SpendingPeriodGiven::Month);
        let read = async {
            let spending = read_spending_with_exact_inner(
                ports.unit,
                &venue,
                ports.station_time,
                input.month.clone(),
                period,
            )
            .await?;
            let supplier = match input.supplier_id {
                Some(supplier_id) => {
                    read_spending_of_supplier_with_exact_inner(
                        ports.unit,
                        &venue,
                        ports.station_time,
                        supplier_id,
                        input.month,
                        period,
                    )
                    .await?
                }
                None => None,
            };
            Ok(SpendingRead { spending, supplier })
        };
        answer_of(read.await)
    }
}
