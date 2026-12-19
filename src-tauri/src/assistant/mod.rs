//! The assistant composed: its key kept in the Keychain of macOS and checked by Anthropic's API, a
//! photo made ready by `sips`, and a sheet and the file of an invoice read by Anthropic's API, each
//! reading kept with its cost: the adapters of the ports of `comptoir-assistant`, of the reading of
//! Recipes and of the reading of the invoices of Purchasing.

mod invoice_file;
mod invoice_reading;
mod key_check;
mod keychain;
mod photo;
mod sheet_reading;

pub use invoice_file::{PreviewOpening, SIPS_TIME_LIMIT, SipsFirstPage};
pub use invoice_reading::{
    ClaudeInvoiceReading, invoice_of, question_of as question_of_an_invoice, schema_of_an_invoice,
};
pub use key_check::ClaudeKeyCheck;
pub use keychain::Keychain;
pub use photo::SipsPreparation;
pub use sheet_reading::{
    ClaudeSheetReading, READING_MODEL, READING_PRICE, ReadingsKept, question_of, schema_of_a_sheet,
    sheet_of,
};

/// The service the key is kept under in the Keychain: the bundle identifier and `assistant`.
pub fn keychain_service() -> String {
    format!("{}.assistant", crate::IDENTIFIER)
}
