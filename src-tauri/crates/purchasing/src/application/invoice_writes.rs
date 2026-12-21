//! How the change journal tells the recording of an invoice (CPT-29.4): the invoice, whose
//! recording alone is journaled (decisions.md, "The choices of the tickets of M5", 2), and the
//! labels its recording confirms for its supplier. The entry of an invoice holds every field a
//! person corrects or links, before and after, so that the undo of a recording puts the invoice
//! back to review as it was confirmed, and the undo of that undo compares the invoice as it is now
//! with what the undo left, the corrections and the discarding of an invoice being written outside
//! the journal.

use comptoir_journal::{
    FieldChange, Journaled, ObjectChange, UndoOutcome, ValuesBefore, journaled_quantity,
    journaled_ratio, undo_refused,
};
use comptoir_kernel::{Amount, Name, Ratio, Refusal, Unit};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::domain::article::ArticleType;
use crate::domain::invoice::{Invoice, InvoiceLine, InvoiceState};
use crate::domain::invoice_line_link::{
    ArticleToCreate, InvoiceLineLink, LabelConfirmed, LabelLink, LeftBy, LinkedBy, VariantOfALine,
};
use crate::domain::named;
use crate::domain::pack::{Pack, PackDescription};

/// The kind of object an invoice is in the change journal.
pub const INVOICE_OBJECT_KIND: &str = "invoice";

/// The kind of object a label confirmed is in the change journal: the label as printed of a line
/// of a supplier (glossary, "Label as printed").
pub const LABEL_CONFIRMED_OBJECT_KIND: &str = "invoice-label";

/// The kinds of the objects of an invoice recorded, which the undo of a write of Purchasing undoes
/// apart (`undo_purchasing_write`).
pub const INVOICE_KINDS: [&str; 2] = [INVOICE_OBJECT_KIND, LABEL_CONFIRMED_OBJECT_KIND];

/// The fields of an invoice the change journal tells: its state, and each field a person corrects
/// or links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InvoiceJournalField {
    State,
    Supplier,
    Number,
    Date,
    AmountExcludingVat,
    Vat,
    AmountIncludingVat,
    Lines,
}

/// Every field of an invoice, in the order the change journal lists them.
pub(crate) const INVOICE_FIELDS: [InvoiceJournalField; 8] = [
    InvoiceJournalField::State,
    InvoiceJournalField::Supplier,
    InvoiceJournalField::Number,
    InvoiceJournalField::Date,
    InvoiceJournalField::AmountExcludingVat,
    InvoiceJournalField::Vat,
    InvoiceJournalField::AmountIncludingVat,
    InvoiceJournalField::Lines,
];

fn name_of(field: InvoiceJournalField) -> &'static str {
    match field {
        InvoiceJournalField::State => "state",
        InvoiceJournalField::Supplier => "supplierId",
        InvoiceJournalField::Number => "number",
        InvoiceJournalField::Date => "date",
        InvoiceJournalField::AmountExcludingVat => "amountExcludingVat",
        InvoiceJournalField::Vat => "vat",
        InvoiceJournalField::AmountIncludingVat => "amountIncludingVat",
        InvoiceJournalField::Lines => "lines",
    }
}

fn amount_value(amount: Option<&Amount>) -> Value {
    journaled_ratio(amount.map(Amount::euros))
}

fn ratio_value(ratio: Option<&Ratio>) -> Value {
    journaled_ratio(ratio)
}

fn text_value(text: Option<&str>) -> Value {
    text.map_or(Value::Null, |text| json!(text))
}

/// The value of a field of an invoice as the change journal keeps it: its state by its word, its
/// supplier by its identifier, its date as the text of the day, an amount in the exact wire form
/// of a ratio, and its lines, each with every figure and what it is linked to.
fn value_of(invoice: &Invoice, field: InvoiceJournalField) -> Value {
    match field {
        InvoiceJournalField::State => json!(invoice.state().word()),
        InvoiceJournalField::Supplier => invoice
            .supplier_id()
            .map_or(Value::Null, |id| json!(id.to_string())),
        InvoiceJournalField::Number => text_value(invoice.number()),
        InvoiceJournalField::Date => invoice
            .date()
            .map_or(Value::Null, |day| json!(day.to_string())),
        InvoiceJournalField::AmountExcludingVat => amount_value(invoice.amount_excluding_vat()),
        InvoiceJournalField::Vat => amount_value(invoice.vat()),
        InvoiceJournalField::AmountIncludingVat => amount_value(invoice.amount_including_vat()),
        InvoiceJournalField::Lines => {
            Value::Array(invoice.lines().iter().map(line_value).collect())
        }
    }
}

/// How the change journal tells the changes of an invoice.
pub(crate) const JOURNALED_INVOICE: Journaled<Invoice, InvoiceJournalField> = Journaled {
    object_kind: INVOICE_OBJECT_KIND,
    name_of,
    value_of,
};

/// The change of an invoice from `before` to `after`, every field told, so that its values after
/// say the whole invoice.
pub(crate) fn invoice_changed(before: &Invoice, after: &Invoice) -> ObjectChange {
    JOURNALED_INVOICE.changed(before.id().to_string(), &INVOICE_FIELDS, before, after)
}

/// Whether the invoice is now as the values of the entry say it, after (`after`) or before: each
/// field the entry holds has that value.
pub(crate) fn is_as_journaled(invoice: &Invoice, fields: &[FieldChange], after: bool) -> bool {
    INVOICE_FIELDS.into_iter().all(|field| {
        let told = fields.iter().find(|told| told.name() == name_of(field));
        let value = told.and_then(|told| if after { told.after() } else { told.before() });
        value == Some(&value_of(invoice, field))
    })
}

fn line_value(line: &InvoiceLine) -> Value {
    json!({
        "id": line.id().to_string(),
        "label": line.label(),
        "quantity": ratio_value(line.quantity()),
        "packName": text_value(line.pack_name()),
        "unitPrice": amount_value(line.unit_price()),
        "amount": amount_value(line.amount()),
        "vatRate": ratio_value(line.vat_rate()),
        "articleProposed": text_value(line.article_proposed()),
        "link": link_value(line.link()),
    })
}

fn pack_values(pack: &Pack) -> (Value, Value) {
    (
        journaled_quantity(Some(pack.size())),
        text_value(pack.name()),
    )
}

fn link_value(link: &InvoiceLineLink) -> Value {
    match link {
        InvoiceLineLink::ToLink => json!({ "kind": link.word() }),
        InvoiceLineLink::Offer { offer_id, by } => json!({
            "kind": link.word(),
            "offerId": offer_id.to_string(),
            "by": by.word(),
        }),
        InvoiceLineLink::Article {
            article_id,
            pack,
            variant,
        } => {
            let (size, name) = pack_values(pack);
            let mut value = json!({
                "kind": link.word(),
                "articleId": article_id.to_string(),
                "packSize": size,
                "packName": name,
            });
            // Its variant only when it has one (CPT-20 of the acceptance of 0.3.0-rc.2), so that
            // an entry written before the variants reads as the line it told.
            let variant = match variant {
                Some(VariantOfALine::Existing(id)) => vec![("variantId", id.to_string())],
                Some(VariantOfALine::New(name)) => vec![("variantName", name.value().to_string())],
                Some(VariantOfALine::FirstVariants {
                    of_its_offers,
                    of_the_line,
                }) => vec![
                    ("variantName", of_the_line.value().to_string()),
                    ("variantOfItsOffers", of_its_offers.value().to_string()),
                ],
                None => Vec::new(),
            };
            if let Some(fields) = value.as_object_mut() {
                for (field, variant) in variant {
                    fields.insert(field.to_string(), json!(variant));
                }
            }
            value
        }
        InvoiceLineLink::ToCreate(to_create) => {
            let (size, name) = pack_values(&to_create.pack);
            let mut value = json!({
                "kind": link.word(),
                "name": to_create.name.value(),
                "type": to_create.article_type.word(),
                "unit": to_create.unit.name(),
                "packSize": size,
                "packName": name,
            });
            // The note of its offer only when it has one, so that an entry written before the
            // notes reads as the line it told.
            // So are its variant and the details of its offer (CPT-20 of the acceptance of
            // 0.3.0-rc.2).
            let variant = to_create
                .variant
                .as_ref()
                .map(|name| name.value().to_string());
            let optional = [
                ("note", &to_create.note),
                ("variant", &variant),
                ("brand", &to_create.brand),
                ("range", &to_create.range),
                ("label", &to_create.label),
            ];
            if let Some(fields) = value.as_object_mut() {
                for (field, text) in optional {
                    if let Some(text) = text {
                        fields.insert(field.to_string(), json!(text));
                    }
                }
            }
            value
        }
        InvoiceLineLink::Left { by } => json!({ "kind": link.word(), "by": by.word() }),
    }
}

fn unreadable(what: &str) -> Refusal<UndoOutcome> {
    undo_refused(
        UndoOutcome::Unreadable,
        format!("the entry of the invoice does not hold {what} as it is journaled"),
    )
}

/// The fields of a value of an object, each as a value before, so that `ValuesBefore` reads them.
fn as_fields(value: &Map<String, Value>) -> Vec<FieldChange> {
    value
        .iter()
        .map(|(name, value)| FieldChange::deleted(name, value.clone()))
        .collect()
}

fn pack_of(values: &ValuesBefore<'_>) -> Result<Pack, Refusal<UndoOutcome>> {
    Pack::define(PackDescription {
        size: values.quantity("packSize")?,
        name: values.optional_text("packName")?.map(str::to_string),
    })
    .map_err(|_| unreadable("the pack of a line"))
}

/// The variant of an article a line is linked to, as the change journal keeps it: none in an entry
/// written before the variants.
fn variant_of(values: &ValuesBefore<'_>) -> Result<Option<VariantOfALine>, Refusal<UndoOutcome>> {
    let named = |name: &str| {
        Name::parse(name, named::OF_A_VARIANT).map_err(|_| unreadable("the variant of a line"))
    };
    if let Some(name) = values.optional_text("variantName")? {
        let of_the_line = named(name)?;
        return Ok(Some(match values.optional_text("variantOfItsOffers")? {
            Some(first) => VariantOfALine::FirstVariants {
                of_its_offers: named(first)?,
                of_the_line,
            },
            None => VariantOfALine::New(of_the_line),
        }));
    }
    if values.optional_text("variantId")?.is_some() {
        return Ok(Some(VariantOfALine::Existing(
            values.uuid("variantId")?.into(),
        )));
    }
    Ok(None)
}

/// What a line is linked to, as the change journal keeps it (`link_value`).
fn link_of(value: &Value) -> Result<InvoiceLineLink, Refusal<UndoOutcome>> {
    let object = value
        .as_object()
        .ok_or_else(|| unreadable("what a line is linked to"))?;
    let fields = as_fields(object);
    let values = ValuesBefore::of(INVOICE_OBJECT_KIND, "a line", &fields);
    let word = |field: &str| values.text(field);
    Ok(match word("kind")? {
        "to_link" => InvoiceLineLink::ToLink,
        "offer" => InvoiceLineLink::Offer {
            offer_id: values.uuid("offerId")?.into(),
            by: match word("by")? {
                "label" => LinkedBy::Label,
                "article_proposed" => LinkedBy::ArticleProposed,
                "person" => LinkedBy::Person,
                _ => return Err(unreadable("how a line was linked")),
            },
        },
        "article" => InvoiceLineLink::Article {
            article_id: values.uuid("articleId")?.into(),
            pack: pack_of(&values)?,
            variant: variant_of(&values)?,
        },
        "to_create" => {
            let name = Name::parse(word("name")?, named::OF_AN_ARTICLE)
                .map_err(|_| unreadable("the name of an article to create"))?;
            let article_type = ArticleType::ALL
                .into_iter()
                .find(|kind| kind.word() == word("type").unwrap_or_default())
                .ok_or_else(|| unreadable("the type of an article to create"))?;
            let unit = Unit::ALL
                .into_iter()
                .find(|unit| unit.name() == word("unit").unwrap_or_default())
                .ok_or_else(|| unreadable("the unit of an article to create"))?;
            InvoiceLineLink::ToCreate(ArticleToCreate {
                name,
                article_type,
                unit,
                variant: values
                    .optional_text("variant")?
                    .map(|name| Name::parse(name, named::OF_A_VARIANT))
                    .transpose()
                    .map_err(|_| unreadable("the variant of an article to create"))?,
                pack: pack_of(&values)?,
                brand: values.optional_text("brand")?.map(str::to_string),
                range: values.optional_text("range")?.map(str::to_string),
                label: values.optional_text("label")?.map(str::to_string),
                note: values.optional_text("note")?.map(str::to_string),
            })
        }
        "left" => InvoiceLineLink::Left {
            by: match word("by")? {
                "label" => LeftBy::Label,
                "discount" => LeftBy::Discount,
                "person" => LeftBy::Person,
                _ => return Err(unreadable("why a line was left")),
            },
        },
        _ => return Err(unreadable("what a line is linked to")),
    })
}

/// The invoice in the state given, each of its lines linked as the values of the entry say, before
/// or after (`after`): what the undo of a recording puts back, and the undo of that undo.
pub(crate) fn linked_as_journaled(
    invoice: &Invoice,
    fields: &[FieldChange],
    after: bool,
    state: InvoiceState,
) -> Result<Invoice, Refusal<UndoOutcome>> {
    let told = fields
        .iter()
        .find(|told| told.name() == name_of(InvoiceJournalField::Lines));
    let lines = told
        .and_then(|told| if after { told.after() } else { told.before() })
        .and_then(Value::as_array)
        .ok_or_else(|| unreadable("its lines"))?;
    let mut linked = invoice.in_the_state(state);
    for line in lines {
        let id = line
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok())
            .ok_or_else(|| unreadable("the identifier of a line"))?;
        let link = link_of(line.get("link").unwrap_or(&Value::Null))?;
        linked = linked
            .with_line_linked(id.into(), link)
            .ok_or_else(|| unreadable("a line the invoice has"))?;
    }
    Ok(linked)
}

/// The fields of a label confirmed the change journal tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LabelField {
    Supplier,
    Label,
    Offer,
}

/// Every field of a label confirmed, in the order the change journal lists them.
pub(crate) const LABEL_FIELDS: [LabelField; 3] =
    [LabelField::Supplier, LabelField::Label, LabelField::Offer];

fn label_name_of(field: LabelField) -> &'static str {
    match field {
        LabelField::Supplier => "supplierId",
        LabelField::Label => "label",
        LabelField::Offer => "offerId",
    }
}

/// The value of a field of a label confirmed: its supplier by its identifier, its label as
/// printed, and the offer it links, `null` for a line left.
fn label_value_of(label: &LabelConfirmed, field: LabelField) -> Value {
    match field {
        LabelField::Supplier => json!(label.supplier_id.to_string()),
        LabelField::Label => json!(label.label),
        LabelField::Offer => match label.link {
            LabelLink::Offer(offer_id) => json!(offer_id.to_string()),
            LabelLink::Left => Value::Null,
        },
    }
}

/// How the change journal tells the changes of a label confirmed.
pub(crate) const JOURNALED_LABEL: Journaled<LabelConfirmed, LabelField> = Journaled {
    object_kind: LABEL_CONFIRMED_OBJECT_KIND,
    name_of: label_name_of,
    value_of: label_value_of,
};

/// The label confirmed the values before of an entry say.
pub(crate) fn label_of(values: &ValuesBefore<'_>) -> Result<LabelConfirmed, Refusal<UndoOutcome>> {
    Ok(LabelConfirmed {
        id: values.id()?.into(),
        supplier_id: values.uuid("supplierId")?.into(),
        label: values.text("label")?.to_string(),
        link: match values.optional_uuid("offerId")? {
            Some(offer_id) => LabelLink::Offer(offer_id.into()),
            None => LabelLink::Left,
        },
    })
}
