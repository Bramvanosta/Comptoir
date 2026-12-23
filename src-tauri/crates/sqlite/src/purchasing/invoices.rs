//! The invoices on SQLite (migration 0034): the invoice in `invoice`, its file in `invoice_file`,
//! its readings by AI in `invoice_reading` by their row of `ai_reading`, which holds their cost, its
//! lines in `invoice_line`, and the labels confirmed of each supplier in `invoice_label`. An invoice
//! is read in three statements whatever the number of invoices and of their lines (the invoices,
//! their lines, their readings), in one read transaction outside a unit; its file in one more, only
//! when it is asked. Each statement that writes an invoice tells its unit the rows it changed
//! (`SqliteStores::changed_invoice_rows`), so that the unit keeps an invoice not recorded without
//! an entry of the change journal (decisions.md, "The choices of the tickets of M5", 2). What the
//! reading proposes to create of a line, and the note of the offer of a line to create, are in the
//! columns of migration 0037.

use std::collections::HashMap;

use chrono::{DateTime, SecondsFormat, Utc};
use comptoir_journal::WriteId;
use comptoir_kernel::{
    Amount, CalendarDay, Name, Quantity, QuantityWireForm, Ratio, RatioWireForm, Unit,
};
use comptoir_purchasing::{
    Article, ArticleId, ArticleToCreate, ArticleType, Invoice, InvoiceDescription, InvoiceFile,
    InvoiceFileKind, InvoiceId, InvoiceLineDescription, InvoiceLineLink, InvoiceLineMatching,
    InvoiceLineProposal, InvoiceListing, InvoiceReadingFailure, InvoiceRepository, InvoiceState,
    LabelConfirmed, LabelConfirmedId, LabelLink, LeftBy, LinkedBy, ListedInvoice, Pack,
    PackDescription, ProposedKind, ReadingByAi, Supplier, SupplierId, VariantOfALine,
};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqliteConnection};
use uuid::Uuid;

use super::{articles, corrupted, id_of, suppliers};
use crate::rows::column_id_of;
use crate::{SqliteStores, SqliteWriteUnit};

/// The object a failure of a row names.
const INVOICE: &str = "invoice";

/// The columns of an invoice, in the order the statements read them.
macro_rules! invoice_columns {
    () => {
        concat!(
            "i.id, i.file_name, i.file_kind, i.state, i.failure, i.recorded_in, i.recorded_at, ",
            "i.supplier_id, i.supplier_written, i.supplier_proposed, i.number, i.date, ",
            "i.amount_excluding_vat_numerator, i.amount_excluding_vat_denominator, ",
            "i.vat_numerator, i.vat_denominator, ",
            "i.amount_including_vat_numerator, i.amount_including_vat_denominator, i.added_at"
        )
    };
}

/// The three statements that read the invoices of a condition on `invoice AS i`, the same
/// condition given the same values in each: the invoices, their lines in their order, and their
/// readings by AI in their order with their cost.
macro_rules! invoices_where {
    ($condition:literal) => {
        [
            concat!(
                "SELECT ",
                invoice_columns!(),
                " FROM invoice AS i WHERE ",
                $condition
            ),
            concat!(
                "SELECT l.id, l.invoice_id, l.label, l.quantity_numerator, ",
                "l.quantity_denominator, l.pack_name, l.unit_price_numerator, ",
                "l.unit_price_denominator, l.amount_numerator, l.amount_denominator, ",
                "l.vat_rate_numerator, l.vat_rate_denominator, l.article_proposed, l.link, ",
                "l.linked_by, l.left_by, l.offer_id, l.article_id, l.article_name, ",
                "l.article_type, l.article_unit, l.link_pack_size_numerator, ",
                "l.link_pack_size_denominator, l.link_pack_size_unit, l.link_pack_name, ",
                "l.link_note, l.proposed_kind, l.proposed_name, l.proposed_type, ",
                "l.proposed_unit, l.proposed_pack_size_numerator, ",
                "l.proposed_pack_size_denominator, l.proposed_pack_size_unit, ",
                "l.proposed_pack_name, l.proposed_reference, l.link_variant_id, ",
                "l.link_variant_name, l.link_variant_of_its_offers, l.link_brand, ",
                "l.link_range, l.link_label, l.proposed_variant, l.proposed_brand, ",
                "l.proposed_range, l.proposed_label, l.proposed_details, ",
                "l.proposed_variant_of_its_offers, l.proposed_resembles ",
                "FROM invoice_line AS l JOIN invoice AS i ON i.id = l.invoice_id WHERE ",
                $condition,
                " ORDER BY l.invoice_id, l.position"
            ),
            concat!(
                "SELECT r.invoice_id, r.id, a.cost_in_millionths_of_a_dollar ",
                "FROM invoice_reading AS r JOIN invoice AS i ON i.id = r.invoice_id ",
                "JOIN ai_reading AS a ON a.id = r.id WHERE ",
                $condition,
                " ORDER BY r.invoice_id, r.position"
            ),
        ]
    };
}

const OF_AN_IDENTIFIER: [&str; 3] = invoices_where!("i.id = ?");
const RECORDED_OF_A_SUPPLIER_AND_A_NUMBER: [&str; 3] =
    invoices_where!("i.state = 'recorded' AND i.supplier_id = ? AND i.number = ?");
const RECORDED_BETWEEN: [&str; 3] =
    invoices_where!("i.state = 'recorded' AND i.date >= ? AND i.date <= ?");
/// The invoices to review with a line linked to an offer of the article, or to the article to gain
/// an offer of it (CPT-6).
const TO_REVIEW_HOLDING: [&str; 3] = invoices_where!(
    "i.state = 'to_review' AND EXISTS (SELECT 1 FROM invoice_line AS k \
     LEFT JOIN offer AS o ON o.id = k.offer_id WHERE k.invoice_id = i.id \
     AND ((k.link = 'offer' AND o.article_id = ?) OR (k.link = 'article' AND k.article_id = ?)))"
);

/// The list of the invoices: one statement, each invoice with the name of its supplier, the count
/// of its lines and of those still to link (linked to nothing, or to an offer or an article no
/// longer kept: an offer kept has its article, by its foreign key), and the labels of its lines in
/// their order, one per line of the text (a label is one line, `invoice_line_texts_one_line`),
/// never its file.
const LISTED: &str = "SELECT i.id, i.state, i.failure, i.recorded_in, i.recorded_at, \
     i.supplier_id, s.name, i.supplier_proposed, i.supplier_written, i.number, i.date, \
     i.amount_excluding_vat_numerator, i.amount_excluding_vat_denominator, \
     (SELECT count(*) FROM invoice_line AS l WHERE l.invoice_id = i.id) AS line_count, \
     (SELECT count(*) FROM invoice_line AS l WHERE l.invoice_id = i.id AND ( \
       l.link = 'to_link' \
       OR (l.link = 'offer' AND NOT EXISTS (SELECT 1 FROM offer AS o WHERE o.id = l.offer_id)) \
       OR (l.link = 'article' \
         AND NOT EXISTS (SELECT 1 FROM article AS a WHERE a.id = l.article_id)))) \
       AS lines_to_link, \
     i.file_name, i.file_kind, i.added_at, \
     i.amount_including_vat_numerator, i.amount_including_vat_denominator, \
     (SELECT group_concat(l.label, char(10) ORDER BY l.position) FROM invoice_line AS l \
      WHERE l.invoice_id = i.id) AS labels \
     FROM invoice AS i LEFT JOIN supplier AS s ON s.id = i.supplier_id";

/// A time as the tables keep it: RFC 3339 in UTC with nine digits, so that the texts sort as the
/// times.
fn written(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

/// The two columns of a ratio, none for none.
fn ratio_columns(ratio: Option<&Ratio>) -> (Option<String>, Option<String>) {
    match ratio {
        Some(ratio) => {
            let RatioWireForm {
                numerator,
                denominator,
            } = RatioWireForm::of(ratio);
            (Some(numerator), Some(denominator))
        }
        None => (None, None),
    }
}

fn amount_columns(amount: Option<&Amount>) -> (Option<String>, Option<String>) {
    ratio_columns(amount.map(Amount::euros))
}

/// What a row of an invoice is read with: the failure of a column names the invoice and the
/// column, never its value.
struct Columns<'a> {
    row: &'a SqliteRow,
    object: &'static str,
    id: String,
}

impl Columns<'_> {
    fn said(&self, why: &str) -> sqlx::Error {
        corrupted(self.object, &self.id, why)
    }

    fn text(&self, column: &str) -> Result<Option<String>, sqlx::Error> {
        self.row.try_get(column)
    }

    fn required(&self, column: &str) -> Result<String, sqlx::Error> {
        self.text(column)?
            .ok_or_else(|| self.said(&format!("its {column} is empty")))
    }

    fn uuid(&self, column: &str) -> Result<Option<Uuid>, sqlx::Error> {
        self.text(column)?
            .map(|text| column_id_of(self.object, column, &text))
            .transpose()
    }

    fn ratio(&self, prefix: &str) -> Result<Option<Ratio>, sqlx::Error> {
        let numerator = self.text(&format!("{prefix}_numerator"))?;
        let denominator = self.text(&format!("{prefix}_denominator"))?;
        match (numerator, denominator) {
            (None, None) => Ok(None),
            (Some(numerator), Some(denominator)) => RatioWireForm {
                numerator,
                denominator,
            }
            .read()
            .map(Some)
            .map_err(|refusal| self.said(&format!("its {prefix}: {}", refusal.message))),
            _ => Err(self.said(&format!("its {prefix} is half kept"))),
        }
    }

    fn amount(&self, prefix: &str) -> Result<Option<Amount>, sqlx::Error> {
        Ok(self.ratio(prefix)?.map(Amount::of_euros))
    }
}

/// The state an invoice's row holds.
fn state_of(columns: &Columns<'_>) -> Result<InvoiceState, sqlx::Error> {
    let failure = match columns.text("failure")? {
        Some(word) => Some(
            InvoiceReadingFailure::of_word(&word)
                .ok_or_else(|| columns.said("its failure is none of the product"))?,
        ),
        None => None,
    };
    match columns.required("state")?.as_str() {
        "to_read" => Ok(InvoiceState::ToRead { failure }),
        "to_review" => Ok(InvoiceState::ToReview),
        "recorded" => {
            let write = columns
                .uuid("recorded_in")?
                .ok_or_else(|| columns.said("it is recorded by no write"))?;
            let at = columns.required("recorded_at")?;
            let at = DateTime::parse_from_rfc3339(&at)
                .map_err(|_| columns.said("its time of recording is not in RFC 3339"))?
                .to_utc();
            Ok(InvoiceState::Recorded {
                write: WriteId::new(write),
                at,
            })
        }
        _ => Err(columns.said("its state is none of the product")),
    }
}

/// When the invoice's file came, as its row keeps it.
fn added_at_of(columns: &Columns<'_>) -> Result<DateTime<Utc>, sqlx::Error> {
    let at = columns.required("added_at")?;
    Ok(DateTime::parse_from_rfc3339(&at)
        .map_err(|_| columns.said("the time its file came is not in RFC 3339"))?
        .to_utc())
}

fn day_of(columns: &Columns<'_>, column: &str) -> Result<Option<CalendarDay>, sqlx::Error> {
    columns
        .text(column)?
        .map(|text| {
            CalendarDay::parse(&text).map_err(|_| columns.said("its date is no calendar day"))
        })
        .transpose()
}

/// An invoice's row, read: its identifier and its description without its lines and readings.
fn invoice_of(row: &SqliteRow) -> Result<InvoiceDescription, sqlx::Error> {
    let id: String = row.try_get("id")?;
    let id = InvoiceId::from(id_of(INVOICE, &id)?);
    let columns = Columns {
        row,
        object: INVOICE,
        id: id.to_string(),
    };
    let file_kind = InvoiceFileKind::of_word(&columns.required("file_kind")?)
        .ok_or_else(|| columns.said("its file's kind is none of the product"))?;
    Ok(InvoiceDescription {
        id,
        file_name: columns.required("file_name")?,
        file_kind,
        added_at: added_at_of(&columns)?,
        state: state_of(&columns)?,
        readings: Vec::new(),
        supplier_id: columns.uuid("supplier_id")?.map(SupplierId::from),
        supplier_written: columns.text("supplier_written")?,
        supplier_proposed: columns.text("supplier_proposed")?,
        number: columns.text("number")?,
        date: day_of(&columns, "date")?,
        amount_excluding_vat: columns.amount("amount_excluding_vat")?,
        vat: columns.amount("vat")?,
        amount_including_vat: columns.amount("amount_including_vat")?,
        lines: Vec::new(),
    })
}

/// A size of a pack from its three columns of a prefix, none when they are empty.
fn size_of(columns: &Columns<'_>, prefix: &str) -> Result<Option<Quantity>, sqlx::Error> {
    let numerator = columns.text(&format!("{prefix}_numerator"))?;
    let denominator = columns.text(&format!("{prefix}_denominator"))?;
    let unit = columns.text(&format!("{prefix}_unit"))?;
    let (numerator, denominator, unit) = match (numerator, denominator, unit) {
        (None, None, None) => return Ok(None),
        (Some(numerator), Some(denominator), Some(unit)) => (numerator, denominator, unit),
        _ => return Err(columns.said(&format!("its {prefix} is half kept"))),
    };
    QuantityWireForm {
        value: RatioWireForm {
            numerator,
            denominator,
        },
        unit,
    }
    .read()
    .map(Some)
    .map_err(|refusal| columns.said(&format!("the size of its pack: {}", refusal.message)))
}

/// The pack of a link, from its columns.
fn link_pack_of(columns: &Columns<'_>) -> Result<Pack, sqlx::Error> {
    let size = size_of(columns, "link_pack_size")?
        .ok_or_else(|| columns.said("its link_pack_size is empty"))?;
    Pack::define(PackDescription {
        size,
        name: columns.text("link_pack_name")?,
    })
    .map_err(|refusal| columns.said(&refusal.message))
}

/// What a line's row says it is linked to.
fn link_of(columns: &Columns<'_>) -> Result<InvoiceLineLink, sqlx::Error> {
    let missing = || columns.said("what it is linked to is half kept");
    match columns.required("link")?.as_str() {
        "to_link" => Ok(InvoiceLineLink::ToLink),
        "offer" => {
            let by = match columns.required("linked_by")?.as_str() {
                "label" => LinkedBy::Label,
                "article_proposed" => LinkedBy::ArticleProposed,
                "person" => LinkedBy::Person,
                _ => return Err(columns.said("how it is linked is none of the product")),
            };
            let offer_id = columns.uuid("offer_id")?.ok_or_else(missing)?;
            Ok(InvoiceLineLink::Offer {
                offer_id: offer_id.into(),
                by,
            })
        }
        "article" => Ok(InvoiceLineLink::Article {
            article_id: columns.uuid("article_id")?.ok_or_else(missing)?.into(),
            pack: link_pack_of(columns)?,
            variant: link_variant_of(columns)?,
        }),
        "to_create" => {
            let name = Name::parse(&columns.required("article_name")?, "the name of an article")
                .map_err(|refusal| columns.said(&refusal.message))?;
            let word = columns.required("article_type")?;
            let article_type = ArticleType::ALL
                .into_iter()
                .find(|known| known.word() == word)
                .ok_or_else(|| columns.said("the type of its article is none of the product"))?;
            let unit = columns.required("article_unit")?;
            let unit = Unit::ALL
                .into_iter()
                .find(|known| known.name() == unit)
                .ok_or_else(|| columns.said("the unit of its article is none of the product"))?;
            Ok(InvoiceLineLink::ToCreate(ArticleToCreate {
                name,
                article_type,
                unit,
                variant: variant_name_of(columns, "link_variant_name")?,
                pack: link_pack_of(columns)?,
                brand: columns.text("link_brand")?,
                range: columns.text("link_range")?,
                label: columns.text("link_label")?,
                note: columns.text("link_note")?,
            }))
        }
        "left" => {
            let by = match columns.required("left_by")?.as_str() {
                "label" => LeftBy::Label,
                "discount" => LeftBy::Discount,
                "person" => LeftBy::Person,
                _ => return Err(columns.said("why it is left is none of the product")),
            };
            Ok(InvoiceLineLink::Left { by })
        }
        _ => Err(columns.said("what it is linked to is none of the product")),
    }
}

/// The name of a variant a column holds, none when it is empty.
fn variant_name_of(columns: &Columns<'_>, column: &str) -> Result<Option<Name>, sqlx::Error> {
    columns
        .text(column)?
        .map(|name| Name::parse(&name, "the name of a variant"))
        .transpose()
        .map_err(|refusal| columns.said(&refusal.message))
}

/// The variant of an article a line is linked to, from its columns (CPT-20 of the acceptance of
/// 0.3.0-rc.2): one the article has, a new one, or its first variants; none for a row kept before.
fn link_variant_of(columns: &Columns<'_>) -> Result<Option<VariantOfALine>, sqlx::Error> {
    if let Some(id) = columns.uuid("link_variant_id")? {
        return Ok(Some(VariantOfALine::Existing(id.into())));
    }
    let Some(of_the_line) = variant_name_of(columns, "link_variant_name")? else {
        return Ok(None);
    };
    Ok(Some(
        match variant_name_of(columns, "link_variant_of_its_offers")? {
            Some(of_its_offers) => VariantOfALine::FirstVariants {
                of_its_offers,
                of_the_line,
            },
            None => VariantOfALine::New(of_the_line),
        },
    ))
}

/// What the reading proposed of a line, from its columns: none when it has no kind.
fn proposal_of(columns: &Columns<'_>) -> Result<Option<InvoiceLineProposal>, sqlx::Error> {
    let Some(kind) = columns.text("proposed_kind")? else {
        return Ok(None);
    };
    let kind = ProposedKind::of_word(&kind)
        .ok_or_else(|| columns.said("the kind proposed is none of the product"))?;
    let name = columns
        .text("proposed_name")?
        .map(|name| Name::parse(&name, "the name of an article"))
        .transpose()
        .map_err(|refusal| columns.said(&refusal.message))?;
    let article_type = columns
        .text("proposed_type")?
        .map(|word| {
            ArticleType::ALL
                .into_iter()
                .find(|known| known.word() == word)
                .ok_or_else(|| columns.said("the type proposed is none of the product"))
        })
        .transpose()?;
    let unit = columns
        .text("proposed_unit")?
        .map(|name| {
            Unit::ALL
                .into_iter()
                .find(|known| known.name() == name)
                .ok_or_else(|| columns.said("the unit proposed is none of the product"))
        })
        .transpose()?;
    Ok(Some(InvoiceLineProposal {
        kind,
        name,
        article_type,
        unit,
        pack_size: size_of(columns, "proposed_pack_size")?,
        pack_name: columns.text("proposed_pack_name")?,
        reference: columns.text("proposed_reference")?,
        variant: variant_name_of(columns, "proposed_variant")?,
        brand: columns.text("proposed_brand")?,
        range: columns.text("proposed_range")?,
        label: columns.text("proposed_label")?,
        details: columns.text("proposed_details")?,
        variant_of_its_offers: variant_name_of(columns, "proposed_variant_of_its_offers")?,
        resembles: columns
            .text("proposed_resembles")?
            .map(|name| Name::parse(&name, "the name of an article"))
            .transpose()
            .map_err(|refusal| columns.said(&refusal.message))?,
    }))
}

/// A line's row, read, with the identifier of its invoice.
fn line_of(row: &SqliteRow) -> Result<(String, InvoiceLineDescription), sqlx::Error> {
    let id: String = row.try_get("id")?;
    let id = id_of("invoice line", &id)?;
    let columns = Columns {
        row,
        object: "invoice line",
        id: id.to_string(),
    };
    let invoice_id = columns.required("invoice_id")?;
    Ok((
        invoice_id,
        InvoiceLineDescription {
            id: id.into(),
            label: columns.required("label")?,
            quantity: columns.ratio("quantity")?,
            pack_name: columns.text("pack_name")?,
            unit_price: columns.amount("unit_price")?,
            amount: columns.amount("amount")?,
            vat_rate: columns.ratio("vat_rate")?,
            article_proposed: columns.text("article_proposed")?,
            proposal: proposal_of(&columns)?,
            link: link_of(&columns)?,
        },
    ))
}

/// A reading's row, read, with the identifier of its invoice.
fn reading_of(row: &SqliteRow) -> Result<(String, ReadingByAi), sqlx::Error> {
    let invoice_id: String = row.try_get("invoice_id")?;
    let id: String = row.try_get("id")?;
    let cost: i64 = row.try_get("cost_in_millionths_of_a_dollar")?;
    let cost = u64::try_from(cost)
        .map_err(|_| corrupted("reading by AI", &id, "its cost is below zero"))?;
    Ok((
        invoice_id,
        ReadingByAi {
            id: id_of("reading by AI", &id)?,
            cost,
        },
    ))
}

/// The invoices of one of the three statements of `invoices_where!`, given the same values, read on
/// one connection: in a unit, or in a read transaction outside any.
async fn invoices_read(
    connection: &mut SqliteConnection,
    statements: [&'static str; 3],
    values: &[String],
) -> Result<Vec<Invoice>, sqlx::Error> {
    let [invoices, lines, readings] = statements;
    let read = async |connection: &mut SqliteConnection, statement: &'static str| {
        let query = values
            .iter()
            .fold(sqlx::query(statement), |query, value| query.bind(value));
        query.fetch_all(connection).await
    };
    let invoice_rows = read(connection, invoices).await?;
    let line_rows = read(connection, lines).await?;
    let reading_rows = read(connection, readings).await?;
    let mut lines_of: HashMap<String, Vec<InvoiceLineDescription>> = HashMap::new();
    for row in &line_rows {
        let (invoice_id, line) = line_of(row)?;
        lines_of.entry(invoice_id).or_default().push(line);
    }
    let mut readings_of: HashMap<String, Vec<ReadingByAi>> = HashMap::new();
    for row in &reading_rows {
        let (invoice_id, reading) = reading_of(row)?;
        readings_of.entry(invoice_id).or_default().push(reading);
    }
    invoice_rows
        .iter()
        .map(|row| {
            let mut description = invoice_of(row)?;
            let id = description.id.to_string();
            description.lines = lines_of.remove(&id).unwrap_or_default();
            description.readings = readings_of.remove(&id).unwrap_or_default();
            Invoice::define(description)
                .map_err(|refusal| corrupted(INVOICE, &id, &refusal.message))
        })
        .collect()
}

/// The invoices read in one read transaction outside any unit, so that an invoice and its lines
/// are read at one time.
async fn invoices_outside_a_unit(
    unit: &SqliteWriteUnit,
    statements: [&'static str; 3],
    values: &[String],
) -> Result<Vec<Invoice>, sqlx::Error> {
    let mut reading = unit.pool().begin().await?;
    let read = invoices_read(&mut reading, statements, values).await;
    // A rollback that fails leaves the transaction to be rolled back when it is dropped.
    let _ = reading.rollback().await;
    read
}

/// A listed invoice's row, read.
fn listed_of(row: &SqliteRow) -> Result<ListedInvoice, sqlx::Error> {
    let id: String = row.try_get("id")?;
    let id = InvoiceId::from(id_of(INVOICE, &id)?);
    let columns = Columns {
        row,
        object: INVOICE,
        id: id.to_string(),
    };
    let supplier_id = columns.uuid("supplier_id")?.map(SupplierId::from);
    let supplier_name = columns.text("name")?;
    let supplier = match (supplier_id, supplier_name) {
        (Some(supplier_id), Some(name)) => Some((
            supplier_id,
            Name::parse(&name, "the name of a supplier")
                .map_err(|refusal| columns.said(&refusal.message))?,
        )),
        _ => None,
    };
    let line_count: i64 = row.try_get("line_count")?;
    let line_count = usize::try_from(line_count)
        .map_err(|_| columns.said("its count of lines is below zero"))?;
    // As many labels as lines: none contains a line feed, an empty one included.
    let labels = match columns.text("labels")? {
        Some(labels) if line_count > 0 => labels.split('\n').map(str::to_string).collect(),
        _ => Vec::new(),
    };
    let lines_to_link: i64 = row.try_get("lines_to_link")?;
    let lines_to_link = usize::try_from(lines_to_link)
        .map_err(|_| columns.said("its count of lines to link is below zero"))?;
    let file_kind = InvoiceFileKind::of_word(&columns.required("file_kind")?)
        .ok_or_else(|| columns.said("its file's kind is none of the product"))?;
    Ok(ListedInvoice {
        id,
        file_name: columns.required("file_name")?,
        file_kind,
        added_at: added_at_of(&columns)?,
        state: state_of(&columns)?,
        supplier,
        supplier_proposed: columns.text("supplier_proposed")?,
        supplier_written: columns.text("supplier_written")?,
        number: columns.text("number")?,
        date: day_of(&columns, "date")?,
        line_count,
        lines_to_link,
        amount_excluding_vat: columns.amount("amount_excluding_vat")?,
        amount_including_vat: columns.amount("amount_including_vat")?,
        labels,
    })
}

impl InvoiceListing for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn find_invoice(&self, id: InvoiceId) -> Result<Option<Invoice>, sqlx::Error> {
        let found = invoices_outside_a_unit(self, OF_AN_IDENTIFIER, &[id.to_string()]).await?;
        Ok(found.into_iter().next())
    }

    async fn find_invoice_file(&self, id: InvoiceId) -> Result<Option<InvoiceFile>, sqlx::Error> {
        let row: Option<(String, Vec<u8>)> =
            sqlx::query_as("SELECT name, bytes FROM invoice_file WHERE id = ?")
                .bind(id.to_string())
                .fetch_optional(self.pool())
                .await?;
        row.map(|(name, bytes)| {
            InvoiceFile::of(&name, bytes)
                .map_err(|refusal| corrupted("invoice file", &id.to_string(), &refusal.message))
        })
        .transpose()
    }

    async fn list_invoices(&self) -> Result<Vec<ListedInvoice>, sqlx::Error> {
        let rows = sqlx::query(LISTED).fetch_all(self.pool()).await?;
        rows.iter().map(listed_of).collect()
    }

    async fn recorded_invoices_between(
        &self,
        from: &CalendarDay,
        to: &CalendarDay,
    ) -> Result<Vec<Invoice>, sqlx::Error> {
        let values = [from.to_string(), to.to_string()];
        invoices_outside_a_unit(self, RECORDED_BETWEEN, &values).await
    }

    async fn invoices_to_review_holding(
        &self,
        article_id: ArticleId,
    ) -> Result<Vec<Invoice>, sqlx::Error> {
        let values = [article_id.to_string(), article_id.to_string()];
        invoices_outside_a_unit(self, TO_REVIEW_HOLDING, &values).await
    }
}

/// The invoices to read and why their last reading failed: one statement on the table of the
/// invoices alone, which reads no line, no file and no invoice read, so that what it reads grows
/// with the invoices not read yet, never with those recorded.
const TO_READ: &str = "SELECT id, failure FROM invoice WHERE state = 'to_read' ORDER BY id";

impl SqliteWriteUnit {
    /// Every invoice to read, with why its last reading failed, none for one never read or cut by
    /// quitting, in the order of their identifiers, which the station makes in the order the files
    /// came (CPT-29.10): what the readings ask again at a start, after an import and every minute.
    pub async fn invoices_to_read(
        &self,
    ) -> Result<Vec<(InvoiceId, Option<InvoiceReadingFailure>)>, sqlx::Error> {
        let rows: Vec<(String, Option<String>)> =
            sqlx::query_as(TO_READ).fetch_all(self.pool()).await?;
        rows.into_iter()
            .map(|(id, failure)| {
                let invoice = InvoiceId::from(id_of(INVOICE, &id)?);
                let failure = match failure {
                    Some(word) => Some(InvoiceReadingFailure::of_word(&word).ok_or_else(|| {
                        corrupted(INVOICE, &id, "its failure is none of the product")
                    })?),
                    None => None,
                };
                Ok((invoice, failure))
            })
            .collect()
    }
}

/// The values of the columns of an invoice, in the order of `UPDATE` and `INSERT` below.
fn invoice_values(invoice: &Invoice) -> Vec<Option<String>> {
    let (failure, recorded_in, recorded_at) = match invoice.state() {
        InvoiceState::ToRead { failure } => (failure.map(|f| f.word().to_string()), None, None),
        InvoiceState::ToReview => (None, None, None),
        InvoiceState::Recorded { write, at } => (None, Some(write.to_string()), Some(written(*at))),
    };
    let (excluding_numerator, excluding_denominator) =
        amount_columns(invoice.amount_excluding_vat());
    let (vat_numerator, vat_denominator) = amount_columns(invoice.vat());
    let (including_numerator, including_denominator) =
        amount_columns(invoice.amount_including_vat());
    vec![
        Some(invoice.file_name().to_string()),
        Some(invoice.file_kind().word().to_string()),
        Some(invoice.state().word().to_string()),
        failure,
        recorded_in,
        recorded_at,
        invoice.supplier_id().map(|id| id.to_string()),
        invoice.supplier_written().map(str::to_string),
        invoice.supplier_proposed().map(str::to_string),
        invoice.number().map(str::to_string),
        invoice.date().map(ToString::to_string),
        excluding_numerator,
        excluding_denominator,
        vat_numerator,
        vat_denominator,
        including_numerator,
        including_denominator,
        Some(written(invoice.added_at())),
    ]
}

/// The values of the columns of what a line is linked to, in the order of `INSERT_LINE`, from
/// `link`.
fn link_values(link: &InvoiceLineLink) -> [Option<String>; 13] {
    let mut values: [Option<String>; 13] = Default::default();
    let pack_values = |values: &mut [Option<String>; 13], pack: &Pack| {
        let QuantityWireForm { value, unit } = QuantityWireForm::of(pack.size());
        values[8] = Some(value.numerator);
        values[9] = Some(value.denominator);
        values[10] = Some(unit);
        values[11] = pack.name().map(str::to_string);
    };
    values[0] = Some(link.word().to_string());
    match link {
        InvoiceLineLink::ToLink => {}
        InvoiceLineLink::Offer { offer_id, by } => {
            values[1] = Some(by.word().to_string());
            values[3] = Some(offer_id.to_string());
        }
        InvoiceLineLink::Article {
            article_id, pack, ..
        } => {
            values[4] = Some(article_id.to_string());
            pack_values(&mut values, pack);
        }
        InvoiceLineLink::ToCreate(to_create) => {
            values[5] = Some(to_create.name.value().to_string());
            values[6] = Some(to_create.article_type.word().to_string());
            values[7] = Some(to_create.unit.name().to_string());
            pack_values(&mut values, &to_create.pack);
            values[12].clone_from(&to_create.note);
        }
        InvoiceLineLink::Left { by } => {
            values[2] = Some(by.word().to_string());
        }
    }
    values
}

const INSERT_LINE: &str = "INSERT INTO invoice_line (id, invoice_id, position, label, \
     quantity_numerator, quantity_denominator, pack_name, unit_price_numerator, \
     unit_price_denominator, amount_numerator, amount_denominator, vat_rate_numerator, \
     vat_rate_denominator, article_proposed, link, linked_by, left_by, offer_id, article_id, \
     article_name, article_type, article_unit, link_pack_size_numerator, \
     link_pack_size_denominator, link_pack_size_unit, link_pack_name, link_note, proposed_kind, \
     proposed_name, proposed_type, proposed_unit, proposed_pack_size_numerator, \
     proposed_pack_size_denominator, proposed_pack_size_unit, proposed_pack_name, \
     proposed_reference, link_variant_id, link_variant_name, link_variant_of_its_offers, \
     link_brand, link_range, link_label, proposed_variant, proposed_brand, proposed_range, \
     proposed_label, proposed_details, proposed_variant_of_its_offers, proposed_resembles) \
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, \
     ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";

/// The values of the columns of the variant and the details of what a line is linked to, in the
/// order of `INSERT_LINE` (CPT-20 of the acceptance of 0.3.0-rc.2).
fn link_variant_values(link: &InvoiceLineLink) -> [Option<String>; 6] {
    let name = |name: &Name| Some(name.value().to_string());
    match link {
        InvoiceLineLink::Article {
            variant: Some(VariantOfALine::Existing(id)),
            ..
        } => [Some(id.to_string()), None, None, None, None, None],
        InvoiceLineLink::Article {
            variant: Some(VariantOfALine::New(of_the_line)),
            ..
        } => [None, name(of_the_line), None, None, None, None],
        InvoiceLineLink::Article {
            variant:
                Some(VariantOfALine::FirstVariants {
                    of_its_offers,
                    of_the_line,
                }),
            ..
        } => [
            None,
            name(of_the_line),
            name(of_its_offers),
            None,
            None,
            None,
        ],
        InvoiceLineLink::ToCreate(to_create) => [
            None,
            to_create.variant.as_ref().and_then(name),
            None,
            to_create.brand.clone(),
            to_create.range.clone(),
            to_create.label.clone(),
        ],
        _ => Default::default(),
    }
}

/// The values of the columns of the variant and the details the reading proposed of a line, in
/// the order of `INSERT_LINE`, all none when it proposed nothing.
fn proposal_variant_values(proposal: Option<&InvoiceLineProposal>) -> [Option<String>; 7] {
    let Some(proposal) = proposal else {
        return Default::default();
    };
    let name = |name: &Option<Name>| name.as_ref().map(|name| name.value().to_string());
    [
        name(&proposal.variant),
        proposal.brand.clone(),
        proposal.range.clone(),
        proposal.label.clone(),
        proposal.details.clone(),
        name(&proposal.variant_of_its_offers),
        name(&proposal.resembles),
    ]
}

/// The values of the columns of what the reading proposed of a line, in the order of
/// `INSERT_LINE`, all none when it proposed nothing.
fn proposal_values(proposal: Option<&InvoiceLineProposal>) -> [Option<String>; 9] {
    let Some(proposal) = proposal else {
        return Default::default();
    };
    let size = proposal.pack_size.as_ref().map(QuantityWireForm::of);
    let (numerator, denominator, unit) = match size {
        Some(QuantityWireForm { value, unit }) => {
            (Some(value.numerator), Some(value.denominator), Some(unit))
        }
        None => (None, None, None),
    };
    [
        Some(proposal.kind.word().to_string()),
        proposal.name.as_ref().map(|name| name.value().to_string()),
        proposal.article_type.map(|kind| kind.word().to_string()),
        proposal.unit.map(|unit| unit.name().to_string()),
        numerator,
        denominator,
        unit,
        proposal.pack_name.clone(),
        proposal.reference.clone(),
    ]
}

impl SqliteStores {
    /// Runs a statement that writes an invoice, and counts the rows it changed as the invoice's.
    async fn invoice_written(
        &mut self,
        query: sqlx::query::Query<'_, sqlx::Sqlite, sqlx::sqlite::SqliteArguments>,
    ) -> Result<u64, sqlx::Error> {
        let rows = query.execute(self.connection()).await?.rows_affected();
        self.changed_invoice_rows(rows);
        Ok(rows)
    }

    /// Writes the lines and the readings of the invoice, which has none kept.
    async fn insert_lines_and_readings(&mut self, invoice: &Invoice) -> Result<(), sqlx::Error> {
        let invoice_id = invoice.id().to_string();
        for (position, line) in invoice.lines().iter().enumerate() {
            let position = i64::try_from(position).unwrap_or(i64::MAX);
            let (quantity_numerator, quantity_denominator) = ratio_columns(line.quantity());
            let (price_numerator, price_denominator) = amount_columns(line.unit_price());
            let (amount_numerator, amount_denominator) = amount_columns(line.amount());
            let (rate_numerator, rate_denominator) = ratio_columns(line.vat_rate());
            let query = sqlx::query(INSERT_LINE)
                .bind(line.id().to_string())
                .bind(&invoice_id)
                .bind(position)
                .bind(line.label().to_string())
                .bind(quantity_numerator)
                .bind(quantity_denominator)
                .bind(line.pack_name().map(str::to_string))
                .bind(price_numerator)
                .bind(price_denominator)
                .bind(amount_numerator)
                .bind(amount_denominator)
                .bind(rate_numerator)
                .bind(rate_denominator)
                .bind(line.article_proposed().map(str::to_string));
            let query = link_values(line.link())
                .into_iter()
                .chain(proposal_values(line.proposal()))
                .chain(link_variant_values(line.link()))
                .chain(proposal_variant_values(line.proposal()))
                .fold(query, |query, value| query.bind(value));
            self.invoice_written(query).await?;
        }
        for (position, reading) in invoice.readings().iter().enumerate() {
            let position = i64::try_from(position).unwrap_or(i64::MAX);
            let query = sqlx::query(
                "INSERT INTO invoice_reading (id, invoice_id, position) VALUES (?, ?, ?)",
            )
            .bind(reading.id.hyphenated().to_string())
            .bind(&invoice_id)
            .bind(position);
            self.invoice_written(query).await?;
        }
        Ok(())
    }

    /// Removes the lines and the readings of the invoice.
    async fn delete_lines_and_readings(&mut self, id: &str) -> Result<(), sqlx::Error> {
        for statement in [
            "DELETE FROM invoice_line WHERE invoice_id = ?",
            "DELETE FROM invoice_reading WHERE invoice_id = ?",
        ] {
            self.invoice_written(sqlx::query(statement).bind(id.to_string()))
                .await?;
        }
        Ok(())
    }
}

/// The unit holds the lock of writing: an invoice read for a change is kept from any other change.
impl InvoiceRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_invoice_for_change(
        &mut self,
        id: InvoiceId,
    ) -> Result<Option<Invoice>, sqlx::Error> {
        let found = invoices_read(self.connection(), OF_AN_IDENTIFIER, &[id.to_string()]).await?;
        Ok(found.into_iter().next())
    }

    /// An invoice under an identifier one has already is refused by the primary key, and fails the
    /// unit.
    async fn add_invoice(
        &mut self,
        invoice: &Invoice,
        file: &InvoiceFile,
    ) -> Result<(), sqlx::Error> {
        let query = invoice_values(invoice).into_iter().fold(
            sqlx::query(
                "INSERT INTO invoice (file_name, file_kind, state, failure, recorded_in, \
                 recorded_at, supplier_id, supplier_written, supplier_proposed, number, date, \
                 amount_excluding_vat_numerator, amount_excluding_vat_denominator, \
                 vat_numerator, vat_denominator, amount_including_vat_numerator, \
                 amount_including_vat_denominator, added_at, id) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            ),
            |query, value| query.bind(value),
        );
        self.invoice_written(query.bind(invoice.id().to_string()))
            .await?;
        let query = sqlx::query("INSERT INTO invoice_file (id, name, bytes) VALUES (?, ?, ?)")
            .bind(invoice.id().to_string())
            .bind(file.name().to_string())
            .bind(file.bytes().to_vec());
        self.invoice_written(query).await?;
        self.insert_lines_and_readings(invoice).await
    }

    async fn replace_invoice(&mut self, invoice: &Invoice) -> Result<bool, sqlx::Error> {
        let id = invoice.id().to_string();
        let query = invoice_values(invoice).into_iter().fold(
            sqlx::query(
                "UPDATE invoice SET file_name = ?, file_kind = ?, state = ?, failure = ?, \
                 recorded_in = ?, recorded_at = ?, supplier_id = ?, supplier_written = ?, \
                 supplier_proposed = ?, number = ?, date = ?, \
                 amount_excluding_vat_numerator = ?, amount_excluding_vat_denominator = ?, \
                 vat_numerator = ?, vat_denominator = ?, amount_including_vat_numerator = ?, \
                 amount_including_vat_denominator = ?, added_at = ? WHERE id = ?",
            ),
            |query, value| query.bind(value),
        );
        if self.invoice_written(query.bind(id.clone())).await? == 0 {
            return Ok(false);
        }
        self.delete_lines_and_readings(&id).await?;
        self.insert_lines_and_readings(invoice).await?;
        Ok(true)
    }

    async fn remove_invoice(&mut self, id: InvoiceId) -> Result<bool, sqlx::Error> {
        let id = id.to_string();
        self.delete_lines_and_readings(&id).await?;
        self.invoice_written(sqlx::query("DELETE FROM invoice_file WHERE id = ?").bind(id.clone()))
            .await?;
        let removed = self
            .invoice_written(sqlx::query("DELETE FROM invoice WHERE id = ?").bind(id))
            .await?;
        Ok(removed == 1)
    }

    async fn find_recorded_invoice(
        &mut self,
        supplier_id: SupplierId,
        number: &str,
    ) -> Result<Option<Invoice>, sqlx::Error> {
        let values = [supplier_id.to_string(), number.to_string()];
        let found = invoices_read(
            self.connection(),
            RECORDED_OF_A_SUPPLIER_AND_A_NUMBER,
            &values,
        )
        .await?;
        Ok(found.into_iter().next())
    }
}

type LabelRow = (String, String, String, Option<String>);

/// The label confirmed a row holds.
fn label_of((id, supplier_id, label, offer_id): LabelRow) -> Result<LabelConfirmed, sqlx::Error> {
    const LABEL: &str = "invoice_label";
    let id_read = id_of(LABEL, &id)?;
    let supplier_id = column_id_of(LABEL, "supplier_id", &supplier_id)?;
    let link = match offer_id {
        Some(offer_id) => LabelLink::Offer(column_id_of(LABEL, "offer_id", &offer_id)?.into()),
        None => LabelLink::Left,
    };
    Ok(LabelConfirmed {
        id: LabelConfirmedId::from(id_read),
        supplier_id: supplier_id.into(),
        label,
        link,
    })
}

fn label_offer(label: &LabelConfirmed) -> Option<String> {
    match label.link {
        LabelLink::Offer(offer_id) => Some(offer_id.to_string()),
        LabelLink::Left => None,
    }
}

/// The labels confirmed are journaled with the recording that writes them: their writes count no
/// row of an invoice.
impl InvoiceLineMatching for SqliteStores {
    type Error = sqlx::Error;

    async fn supplier_by_name(&mut self, name: &Name) -> Result<Option<Supplier>, sqlx::Error> {
        suppliers::find_by_name(self.connection(), name).await
    }

    async fn article_by_name(&mut self, name: &Name) -> Result<Option<Article>, sqlx::Error> {
        articles::find_by_name(self.connection(), name).await
    }

    async fn labels_confirmed_for(
        &mut self,
        supplier_id: SupplierId,
    ) -> Result<Vec<LabelConfirmed>, sqlx::Error> {
        let rows: Vec<LabelRow> = sqlx::query_as(
            "SELECT id, supplier_id, label, offer_id FROM invoice_label WHERE supplier_id = ?",
        )
        .bind(supplier_id.to_string())
        .fetch_all(self.connection())
        .await?;
        rows.into_iter().map(label_of).collect()
    }

    async fn find_label_confirmed_for_change(
        &mut self,
        id: LabelConfirmedId,
    ) -> Result<Option<LabelConfirmed>, sqlx::Error> {
        let row: Option<LabelRow> = sqlx::query_as(
            "SELECT id, supplier_id, label, offer_id FROM invoice_label WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(self.connection())
        .await?;
        row.map(label_of).transpose()
    }

    async fn keep_label_confirmed(&mut self, label: &LabelConfirmed) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO invoice_label (id, supplier_id, label, offer_id) VALUES (?, ?, ?, ?) \
             ON CONFLICT (id) DO UPDATE SET supplier_id = excluded.supplier_id, \
             label = excluded.label, offer_id = excluded.offer_id",
        )
        .bind(label.id.to_string())
        .bind(label.supplier_id.to_string())
        .bind(&label.label)
        .bind(label_offer(label))
        .execute(self.connection())
        .await?;
        Ok(())
    }

    async fn remove_label_confirmed(&mut self, id: LabelConfirmedId) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM invoice_label WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}
