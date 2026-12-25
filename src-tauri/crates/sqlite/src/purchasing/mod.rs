//! Purchasing on SQLite: the stores of the articles, the suppliers, the offers, the variants of the
//! articles, the purchase prices and the invoices with their labels confirmed, read and written through the transaction of a unit (`SqliteStores`), and their reads
//! outside any unit, on the pool of the write unit (`SqliteWriteUnit`). A unit holds the lock of writing from its first statement
//! (`BEGIN IMMEDIATE`), so a read for a change or kept from deletion is a plain read: no other unit
//! writes until it ends. A row is read back through the domain: a row the domain refuses is a
//! corrupted one, and its read fails rather than give a value half read.

mod article_facts;
mod articles;

pub(crate) use articles::give_each_article_its_icon;
mod invoices;
mod offers;
mod purchase_prices;
mod suppliers;
mod variants;

use crate::rows::{corrupted, id_of};
