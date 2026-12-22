//! `InvoiceFileReading` on Anthropic's API: the key kept, the file made ready (a PDF sent as a
//! document, a photo made a JPEG of at most 1 568 pixels by the `PhotoPreparation` of IA1 and sent
//! as an image), one message with the names of the suppliers and of the articles of the station and
//! the schema of the answer, the answer read into an invoice as written. The model reads what the
//! invoice writes and proposes, beside it, the supplier and the article of each line among the
//! names given; the core reads every number (decisions.md, "The reading of a sheet proposes").
//! Any document of a supplier that gives prices of articles is read as an invoice, whatever its
//! kind; only one that gives no price is `not_an_invoice` (decisions.md, "Any document that gives
//! prices"). In the same message, the model proposes for each line what to create of it: an
//! article with its name, its type, what it is dosed in, its pack, its container and the reference
//! of the supplier, or a charge, or a discount, each part copied as printed (decisions.md, "The
//! article a line proposes").
//! The model, the larger one of the sheet's reading, is named here and in the sheet's adapter
//! alone, never on a screen. Each message Anthropic answers is kept as a reading by AI with what
//! it took and its cost, also when its answer is a failure, and its identifier is given back to be
//! kept with the invoice; a message that never reached Anthropic is none.

use claude_api::{
    Answered, Client, DocumentQuestion, Failure, ImageQuestion, MOST_PDF_PAGES, Usage,
};
use comptoir_assistant::{
    KeyStore, PhotoPreparation, ReadingLedger, ReadingTaken, keep_reading, prepare_photo,
};
use comptoir_purchasing::{
    InvoiceAsRead, InvoiceFile, InvoiceFileKind, InvoiceFileRead, InvoiceFileReading,
    InvoiceLineAsRead, InvoiceLineProposalAsRead, InvoiceNamesKnown, InvoiceReadingFailure,
    ReadingByAi,
};
use serde::Deserialize;
use serde_json::json;

use super::sheet_reading::{READING_MODEL, READING_PRICE, ReadingsKept};

/// The most tokens of an answer, its thinking included: an invoice of a hundred lines fits well
/// within.
const MAXIMUM_TOKENS: u32 = 16_000;

/// The reading on the API at a base, with the key of a store, a photo made ready by a preparation,
/// each reading kept in a ledger.
pub struct ClaudeInvoiceReading<S, L, P> {
    client: Client,
    keys: S,
    preparation: P,
    kept: ReadingsKept<L>,
}

impl<S: KeyStore, L: ReadingLedger, P: PhotoPreparation> ClaudeInvoiceReading<S, L, P> {
    /// The reading on the API at `base` (`claude_api::ANTHROPIC_API`, or a local server in a test),
    /// with the key `keys` keeps, a photo made ready by `preparation`, each reading kept as `kept`
    /// says.
    pub fn on(base: &str, keys: S, preparation: P, kept: ReadingsKept<L>) -> Self {
        Self {
            client: Client::new(base),
            keys,
            preparation,
            kept,
        }
    }

    /// Keeps the reading of a message that took `usage`, at the price of the model, and gives back
    /// its identifier and its cost; none when it was not kept, which is said on the standard error.
    async fn keep(&self, usage: Usage) -> Option<ReadingByAi> {
        let taken = ReadingTaken {
            model: READING_MODEL,
            input_tokens: usage.input_tokens,
            output_tokens: usage.output_tokens,
            cost: READING_PRICE.cost_of(usage),
        };
        let kept = &self.kept;
        match keep_reading(&kept.ledger, kept.clock.as_ref(), kept.ids.as_ref(), taken).await {
            Ok(reading) => Some(ReadingByAi {
                id: reading.id,
                cost: reading.cost,
            }),
            Err(error) => {
                eprintln!("comptoir: a reading by AI was not kept: {error}");
                None
            }
        }
    }

    /// The message about the file, made ready: a PDF as it is, a photo made a JPEG.
    async fn ask(&self, key: &str, file: &InvoiceFile, question: &str) -> Answered {
        let schema = schema_of_an_invoice();
        if file.kind() == InvoiceFileKind::Pdf {
            let asked = DocumentQuestion {
                model: READING_MODEL,
                pdf: file.bytes(),
                most_pages: MOST_PDF_PAGES,
                question,
                schema: &schema,
                max_tokens: MAXIMUM_TOKENS,
            };
            return self.client.ask_about_a_pdf(key, &asked).await;
        }
        let Ok(photo) = prepare_photo(&self.preparation, file.bytes()).await else {
            return Answered {
                usage: None,
                answer: Err(Failure::OutOfLimits),
            };
        };
        let asked = ImageQuestion {
            model: READING_MODEL,
            jpeg: photo.jpeg(),
            question,
            schema: &schema,
            max_tokens: MAXIMUM_TOKENS,
        };
        self.client.ask_about_an_image(key, &asked).await
    }
}

/// The schema of the answer: whether the file gives prices of articles to read, whatever the kind
/// of the document, each part of it a text as written, an empty text where the document gives
/// none; beside the supplier and the article of each line, the name of the station proposed, empty
/// when none fits; and for each line what it proposes to create, its kind among three.
pub fn schema_of_an_invoice() -> serde_json::Value {
    let text = json!({ "type": "string" });
    let proposal = json!({
        "type": "object",
        "properties": {
            "kind": { "type": "string", "enum": ["article", "charge", "discount"] },
            "name": text,
            "variant": text,
            "type": text,
            "dosedIn": text,
            "packCount": text,
            "packSize": text,
            "packUnit": text,
            "packName": text,
            "brand": text,
            "range": text,
            "label": text,
            "details": text,
            "variantOfItsOffers": text,
            "resembles": text,
            "reference": text,
        },
        "required": [
            "kind", "name", "variant", "type", "dosedIn", "packCount", "packSize", "packUnit",
            "packName", "brand", "range", "label", "details", "variantOfItsOffers", "resembles",
            "reference"
        ],
        "additionalProperties": false,
    });
    json!({
        "type": "object",
        "properties": {
            "shows": { "type": "string", "enum": ["prices", "no_prices", "nothing"] },
            "supplier": {
                "type": "object",
                "properties": { "written": text, "proposed": text },
                "required": ["written", "proposed"],
                "additionalProperties": false,
            },
            "number": text,
            "date": text,
            "amountExcludingVat": text,
            "vat": text,
            "amountIncludingVat": text,
            "lines": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "label": text,
                        "quantity": text,
                        "pack": text,
                        "unitPrice": text,
                        "amount": text,
                        "vatRate": text,
                        "article": text,
                        "proposal": proposal,
                    },
                    "required": [
                        "label", "quantity", "pack", "unitPrice", "amount", "vatRate", "article",
                        "proposal"
                    ],
                    "additionalProperties": false,
                },
            },
        },
        "required": [
            "shows", "supplier", "number", "date", "amountExcludingVat", "vat",
            "amountIncludingVat", "lines"
        ],
        "additionalProperties": false,
    })
}

/// What the model is asked: to read the prices a document of a supplier gives, whatever its kind
/// (an invoice, a proforma, a quote, an order confirmation, a delivery note with its prices, a
/// price list), every figure as printed, and to propose beside it a supplier and an article among
/// the names of the station, never to compute nor to convert; and, for each line, what to create
/// of it, copied from the line. The forms are described in words, with no figure nor pack as an
/// example, so that no figure of an invoice of the example set, nor of any other, leads the
/// reading. The name proposed is the product alone, a known article when it is the same product;
/// what changes its use is its variant; its brand, its range and its label are details of its
/// offer, and what else is printed goes to the note with the reference (CPT-20 of the acceptance
/// of 0.3.0-rc.2; decisions.md, "The reading fills the article, its variant and the offer"). The
/// article is the base product and a form such as broken pieces its variant, written cleanly; a
/// finer detail such as a grain size goes to the note (CPT-40 of the acceptance of 0.3.0-rc.3;
/// decisions.md, "The base product, its form as the variant"). The page of the product is never
/// asked: the reading leaves it empty.
pub fn question_of(names: &InvoiceNamesKnown) -> String {
    format!(
        "The file is a document of a supplier of a pastry shop, in French, read for the prices of \
         the articles it gives: an invoice, a proforma, a quote, an order confirmation, a delivery \
         note with its prices, a price list, or any other document. Read it whatever its kind: \
         what matters is the prices it gives, never whether it is an invoice. Read what it \
         writes, every figure as it is printed, never computed, converted nor rounded: a date \
         keeps its day, month and year as printed, an amount its decimal comma and its two \
         decimals.\n\
         - shows: \"prices\" when it gives a price of at least one article, whatever the kind of \
         the document; \"no_prices\" when it can be made out but gives no price of an article; \
         \"nothing\" when nothing can be made out.\n\
         - supplier: written: the name of the supplier as the document writes it; proposed: when \
         it is clearly one of the known suppliers below, that known name as it is, else empty.\n\
         - number: the number of the document as written, whatever its kind. date: the date of \
         the document as written.\n\
         - amountExcludingVat, vat, amountIncludingVat: the totals of the document as written, \
         without the currency.\n\
         - lines: each line of the document that gives an article or a charge, in order, a \
         delivery charge or a discount too. label: \
         the text of the line as printed. quantity: the count as printed. pack: the word of the \
         pack the line counts in as printed, empty when it prints none. unitPrice and amount: \
         excluding VAT, as printed, without the currency, a discount keeping its minus sign. \
         vatRate: the rate of VAT of the line as printed, without the percent sign, empty when \
         the document gives none. article: when the line is clearly one of the known articles \
         below, that known name as it is, else empty. proposal: what to create of the line, \
         copied from it, never computed nor converted. kind: \"article\" for a product bought, \
         \"charge\" for a delivery, a transport, a fee or a deposit, \"discount\" for a \
         discount or a credit; for a charge or a discount, every other part of the proposal is \
         empty. name: the base product alone, generic, in French, in sentence case, as a recipe \
         asks for it: without its form, its brand, its range, its label, its size, its \
         packaging, its container nor its count of items, so that broken pieces of a biscuit \
         are named by the biscuit; when it is the same product as one of the known articles \
         below, whatever its brand, that known name as it is. variant: the one thing that \
         tells it from the other products of that name and changes its use in a recipe: a \
         form, such as broken pieces, powder or whole, or else a type of flour, a percentage \
         of cocoa or of fat, or the dimensions of a box when that is what differs; one of the \
         known variants of that article below when it is that one, else written in French in \
         sentence case as a recipe writes it, a word printed in capitals or cut short written \
         out in full, its figures as printed; empty when nothing printed changes its use. \
         Never in the variant: its colour nor its material, a size that changes nothing of its \
         use, such as the size of a bag or the grain size of broken pieces, nor a reference; \
         they go to details or to reference. variantOfItsOffers: when \
         name is a known article without variants and variant is given, the variant its known \
         offers are, read in their details below, such as another percentage, else empty. \
         resembles: when the line may be one of the known articles below but you are not sure, \
         that known name as it is, and name is then the product the line prints; else empty. \
         type: \"ingredient\" for \
         what goes into a recipe, \"packaging\" for what holds or wraps what is sold, such as a \
         box, a bag or a cup, \"resold_as_it_is\" for a product sold as it is bought; empty \
         when the line could be more than one. dosedIn: \"gram\" for what is weighed, \
         \"litre\" for a liquid measured by its volume, \"piece\" for what is counted. One \
         pack is what the quantity of the line counts: a line counted in a unit of weight or of \
         volume is a pack of one of that unit; a line counted in packs is one of them, never \
         multiplied by the quantity. packCount: the count of items in one pack as printed, \
         empty when it prints none. packSize: the size of one item as printed, with its decimal \
         comma, empty when it prints none. packUnit: the unit of packSize, or \"piece\" when \
         the items are counted: one of \"g\", \"kg\", \"ml\", \"cl\", \"dl\", \"l\", \
         \"piece\"; empty when the line prints none. packName: the French word for the \
         container of one pack, in lower case and singular, empty when the line prints none. \
         brand: the brand of the product as printed. range: the range of the product at its \
         brand as printed, such as the name of a line of products. label: a label of quality \
         as printed, such as organic or a protected origin, in French and in lower case. \
         details: what else the line prints of the product that changes nothing of its use, \
         such as its colour, its material, the size of a bag or the grain size of broken \
         pieces, in French and in lower case, empty when it prints nothing more. reference: the reference or the code of the product at the supplier as printed, empty \
         when it prints none.\n\
         Write an empty text for any part the document does not give. Never invent a figure.\n\
         Known suppliers: {}\nKnown articles: {}\nKnown variants of the known articles: {}\n\
         Details of the offers of the known articles without variants: {}",
        listed(&names.suppliers),
        listed(&names.articles),
        listed_of(&names.variants),
        listed_of(&names.offer_details),
    )
}

/// The texts of each article as the question lists them, `Farine exemple: T45, T55`, `none` when
/// no article has any.
fn listed_of(of_the_articles: &[(String, Vec<String>)]) -> String {
    let listed: Vec<String> = of_the_articles
        .iter()
        .filter(|(_, texts)| !texts.is_empty())
        .map(|(article, texts)| format!("{article}: {}", texts.join(", ")))
        .collect();
    listed_texts(&listed)
}

/// The names of a kind as the question lists them, `none` when there is none.
fn listed(names: &[String]) -> String {
    listed_texts(names)
}

fn listed_texts(names: &[String]) -> String {
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join(" | ")
    }
}

#[derive(Deserialize)]
struct AnswerOfAnInvoice {
    shows: String,
    supplier: AnswerOfASupplier,
    number: String,
    date: String,
    #[serde(rename = "amountExcludingVat")]
    amount_excluding_vat: String,
    vat: String,
    #[serde(rename = "amountIncludingVat")]
    amount_including_vat: String,
    lines: Vec<AnswerOfALine>,
}

#[derive(Deserialize)]
struct AnswerOfASupplier {
    written: String,
    proposed: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnswerOfALine {
    label: String,
    quantity: String,
    pack: String,
    unit_price: String,
    amount: String,
    vat_rate: String,
    article: String,
    /// None from an answer that proposes nothing: the line is read without a proposal.
    #[serde(default)]
    proposal: Option<AnswerOfAProposal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnswerOfAProposal {
    kind: String,
    name: String,
    #[serde(rename = "type")]
    article_type: String,
    dosed_in: String,
    pack_count: String,
    pack_size: String,
    pack_unit: String,
    pack_name: String,
    /// Empty from an answer before the variant and the details of the offer (CPT-20 of the
    /// acceptance of 0.3.0-rc.2).
    #[serde(default)]
    variant: String,
    #[serde(default)]
    brand: String,
    #[serde(default)]
    range: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    details: String,
    #[serde(default)]
    variant_of_its_offers: String,
    #[serde(default)]
    resembles: String,
    reference: String,
}

impl AnswerOfAProposal {
    /// The proposal as read, each part none when empty.
    fn into_as_read(self) -> InvoiceLineProposalAsRead {
        InvoiceLineProposalAsRead {
            kind: given(self.kind),
            name: given(self.name),
            variant: given(self.variant),
            brand: given(self.brand),
            range: given(self.range),
            label: given(self.label),
            details: given(self.details),
            variant_of_its_offers: given(self.variant_of_its_offers),
            resembles: given(self.resembles),
            article_type: given(self.article_type),
            dosed_in: given(self.dosed_in),
            pack_count: given(self.pack_count),
            pack_size: given(self.pack_size),
            pack_unit: given(self.pack_unit),
            pack_name: given(self.pack_name),
            reference: given(self.reference),
        }
    }
}

/// A text of the answer, none when it is empty.
fn given(text: String) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// The invoice an answer holds, as written, or why it holds none: `not_an_invoice` for a file
/// that gives no price to read, or `file_unreadable` for a file of which nothing can be made out
/// and an answer that does not fit the schema, never half an invoice.
pub fn invoice_of(answer: serde_json::Value) -> Result<InvoiceAsRead, InvoiceReadingFailure> {
    let Ok(answer) = serde_json::from_value::<AnswerOfAnInvoice>(answer) else {
        eprintln!("comptoir: the answer of the reading of an invoice does not fit its schema");
        return Err(InvoiceReadingFailure::FileUnreadable);
    };
    match answer.shows.as_str() {
        "prices" => {}
        "no_prices" => return Err(InvoiceReadingFailure::NotAnInvoice),
        "nothing" => return Err(InvoiceReadingFailure::FileUnreadable),
        _ => {
            eprintln!("comptoir: the answer of the reading of an invoice does not fit its schema");
            return Err(InvoiceReadingFailure::FileUnreadable);
        }
    }
    Ok(InvoiceAsRead {
        is_an_invoice: true,
        supplier_written: given(answer.supplier.written),
        supplier_proposed: given(answer.supplier.proposed),
        number: given(answer.number),
        date: given(answer.date),
        amount_excluding_vat: given(answer.amount_excluding_vat),
        vat: given(answer.vat),
        amount_including_vat: given(answer.amount_including_vat),
        lines: answer
            .lines
            .into_iter()
            .map(|line| InvoiceLineAsRead {
                label: line.label.trim().to_string(),
                quantity: given(line.quantity),
                pack_name: given(line.pack),
                unit_price: given(line.unit_price),
                amount: given(line.amount),
                vat_rate: given(line.vat_rate),
                article_proposed: given(line.article),
                proposal: line.proposal.map(AnswerOfAProposal::into_as_read),
            })
            .collect(),
    })
}

/// The failure of the reading a failure of the API is.
fn failure_of(failure: Failure) -> InvoiceReadingFailure {
    match failure {
        Failure::KeyRefused => InvoiceReadingFailure::KeyRefused,
        Failure::NoCredit => InvoiceReadingFailure::NoCredit,
        Failure::Busy => InvoiceReadingFailure::ProviderBusy,
        Failure::Unreachable => InvoiceReadingFailure::ProviderUnreachable,
        Failure::Unexpected | Failure::Declined | Failure::Cut | Failure::OutOfLimits => {
            eprintln!("comptoir: the reading of an invoice failed: {failure:?}");
            InvoiceReadingFailure::FileUnreadable
        }
    }
}

impl<S: KeyStore, L: ReadingLedger, P: PhotoPreparation> InvoiceFileReading
    for ClaudeInvoiceReading<S, L, P>
{
    async fn read_invoice_file(
        &self,
        file: &InvoiceFile,
        names: &InvoiceNamesKnown,
    ) -> InvoiceFileRead {
        let key = match self.keys.read_key().await {
            Ok(Some(key)) => key,
            Ok(None) => {
                return InvoiceFileRead {
                    answer: Err(InvoiceReadingFailure::KeyMissing),
                    reading: None,
                };
            }
            Err(error) => {
                eprintln!("comptoir: the Keychain refused a request: {error}");
                return InvoiceFileRead {
                    answer: Err(InvoiceReadingFailure::KeyMissing),
                    reading: None,
                };
            }
        };
        let answered = self.ask(key.as_sent(), file, &question_of(names)).await;
        let reading = match answered.usage {
            Some(usage) => self.keep(usage).await,
            None => None,
        };
        let answer = answered.answer.map_err(failure_of).and_then(invoice_of);
        InvoiceFileRead { answer, reading }
    }
}
