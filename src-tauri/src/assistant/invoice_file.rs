//! The file of an invoice on macOS (CPT-29.14): the first page of a PDF drawn as a PNG by `sips`,
//! whose longer side is `LONGEST_SIDE` at most, as a photo is made ready, since WebKit on High
//! Sierra shows no PDF in a page; and the file opened in Aperçu by `open`, written first to a
//! folder of its own under the temporary folder of the system, under the name it was given.

use std::path::Path;
use std::process::Command;

use comptoir_assistant::LONGEST_SIDE;
use uuid::Uuid;

use super::photo::{Scratch, size_of};
use crate::commands::{InvoiceFileOpening, InvoiceFirstPage};

/// The first page of a PDF drawn by `sips`, in a folder of its own removed once read.
pub struct SipsFirstPage;

/// The first page of the PDF as a PNG, waiting on `sips`; none when it draws nothing.
fn first_page(pdf: &[u8]) -> Option<Vec<u8>> {
    let scratch = Scratch(std::env::temp_dir().join(format!("comptoir-page-{}", Uuid::now_v7())));
    std::fs::create_dir(&scratch.0).ok()?;
    let given = scratch.0.join("given.pdf");
    let drawn = scratch.0.join("drawn.png");
    let made = scratch.0.join("made.png");
    std::fs::write(&given, pdf).ok()?;
    let drew = Command::new("sips")
        .args(["-s", "format", "png"])
        .arg(&given)
        .arg("--out")
        .arg(&drawn)
        .output()
        .ok()?;
    if !drew.status.success() {
        return None;
    }
    let (width, height) = size_of(&drawn)?;
    if width.max(height) <= LONGEST_SIDE {
        return std::fs::read(&drawn).ok();
    }
    let resized = Command::new("sips")
        .args(["-Z", &LONGEST_SIDE.to_string()])
        .arg(&drawn)
        .arg("--out")
        .arg(&made)
        .output()
        .ok()?;
    if !resized.status.success() {
        return None;
    }
    std::fs::read(&made).ok()
}

impl InvoiceFirstPage for SipsFirstPage {
    async fn first_page_of(&self, pdf: &[u8]) -> Option<Vec<u8>> {
        let pdf = pdf.to_vec();
        tokio::task::spawn_blocking(move || first_page(&pdf))
            .await
            .ok()
            .flatten()
    }
}

/// The file opened in Aperçu by `open -a Preview`.
pub struct PreviewOpening;

/// The name a file is written under: the name it was given, without a folder.
fn file_name_of(name: &str) -> &str {
    Path::new(name)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("facture")
}

/// The file written to a folder of its own and opened in Aperçu, waiting on `open`.
fn opened(name: &str, bytes: &[u8]) -> Result<(), String> {
    let folder = std::env::temp_dir().join(format!("comptoir-invoice-{}", Uuid::now_v7()));
    std::fs::create_dir(&folder).map_err(|error| error.to_string())?;
    let file = folder.join(file_name_of(name));
    std::fs::write(&file, bytes).map_err(|error| error.to_string())?;
    let output = Command::new("/usr/bin/open")
        .args(["-a", "Preview"])
        .arg(&file)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

impl InvoiceFileOpening for PreviewOpening {
    async fn open_in_preview(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let (name, bytes) = (name.to_string(), bytes.to_vec());
        tokio::task::spawn_blocking(move || opened(&name, &bytes))
            .await
            .map_err(|error| error.to_string())?
    }
}
