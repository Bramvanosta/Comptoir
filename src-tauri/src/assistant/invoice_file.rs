//! The file of an invoice on macOS (CPT-29.14): the first page of a PDF drawn as a PNG by `sips`,
//! whose longer side is `LONGEST_SIDE` at most, as a photo is made ready, since WebKit on High
//! Sierra shows no PDF in a page, with the pages of the PDF; and the file opened in Aperçu by
//! `open`, written first to the folder of its invoice under the temporary folder of the system,
//! under the name it was given, the folder written again at each opening and removed with the
//! invoice discarded.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use comptoir_assistant::LONGEST_SIDE;
use uuid::Uuid;

use super::photo::{Scratch, size_of};
use crate::commands::{FirstPage, InvoiceFileOpening, InvoiceFirstPage};

/// How long `sips` is given to draw a first page, both its calls together: past it, it is stopped
/// and the page is not drawn.
pub const SIPS_TIME_LIMIT: Duration = Duration::from_secs(20);

/// How often a program run is asked whether it ended.
const POLL: Duration = Duration::from_millis(20);

/// The first page of a PDF drawn by `sips`, in a folder of its own removed once read, within a
/// time limit; and its pages counted.
pub struct SipsFirstPage {
    program: PathBuf,
    time_limit: Duration,
}

impl Default for SipsFirstPage {
    /// The `sips` of macOS, by its full path, within `SIPS_TIME_LIMIT`.
    fn default() -> Self {
        Self::of(Path::new("/usr/bin/sips"), SIPS_TIME_LIMIT)
    }
}

impl SipsFirstPage {
    /// A first page drawn by `program`, called as `sips` is, stopped past `time_limit`.
    pub fn of(program: &Path, time_limit: Duration) -> Self {
        Self {
            program: program.to_path_buf(),
            time_limit,
        }
    }

    /// The first page of the PDF as a PNG, waiting on `sips`; none when it draws nothing or takes
    /// longer than the time limit.
    fn first_page(&self, pdf: &[u8]) -> Option<Vec<u8>> {
        let until = Instant::now() + self.time_limit;
        let scratch =
            Scratch(std::env::temp_dir().join(format!("comptoir-page-{}", Uuid::now_v7())));
        std::fs::create_dir(&scratch.0).ok()?;
        let given = scratch.0.join("given.pdf");
        let drawn = scratch.0.join("drawn.png");
        let made = scratch.0.join("made.png");
        std::fs::write(&given, pdf).ok()?;
        let mut drawing = Command::new(&self.program);
        drawing
            .args(["-s", "format", "png"])
            .arg(&given)
            .arg("--out")
            .arg(&drawn);
        if !ended_within(&mut drawing, until)?.success() {
            return None;
        }
        let (width, height) = size_of(&drawn)?;
        if width.max(height) <= LONGEST_SIDE {
            return std::fs::read(&drawn).ok();
        }
        let mut resizing = Command::new(&self.program);
        resizing
            .args(["-Z", &LONGEST_SIDE.to_string()])
            .arg(&drawn)
            .arg("--out")
            .arg(&made);
        if !ended_within(&mut resizing, until)?.success() {
            return None;
        }
        std::fs::read(&made).ok()
    }
}

/// How the program ended, run without its output; none when it does not start, or when it runs
/// past `until`, stopped then.
fn ended_within(command: &mut Command, until: Instant) -> Option<ExitStatus> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    loop {
        if let Some(status) = child.try_wait().ok()? {
            return Some(status);
        }
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(POLL);
    }
}

/// The pages of a PDF, none when it cannot be read.
fn pages_of(pdf: &[u8]) -> Option<usize> {
    claude_api::pdf_as_sent(pdf, claude_api::MOST_PDF_PAGES)
        .ok()
        .map(|sent| sent.pages)
}

impl InvoiceFirstPage for SipsFirstPage {
    async fn first_page_of(&self, pdf: &[u8]) -> Option<FirstPage> {
        let pdf = pdf.to_vec();
        let drawing = Self::of(&self.program, self.time_limit);
        tokio::task::spawn_blocking(move || {
            let png = drawing.first_page(&pdf)?;
            Some(FirstPage {
                png,
                pages: pages_of(&pdf),
            })
        })
        .await
        .ok()
        .flatten()
    }
}

/// The file opened in Aperçu by `open -a Preview`, from the folder of its invoice.
pub struct PreviewOpening {
    folder: PathBuf,
    program: PathBuf,
}

impl Default for PreviewOpening {
    /// The `open` of macOS, from the temporary folder of the system.
    fn default() -> Self {
        Self::of(&std::env::temp_dir(), Path::new("/usr/bin/open"))
    }
}

impl PreviewOpening {
    /// The files written under `folder` and opened by `program`, called as `open` is.
    pub fn of(folder: &Path, program: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
            program: program.to_path_buf(),
        }
    }

    /// The folder the file of an invoice is written to.
    pub fn folder_of(&self, invoice_id: Uuid) -> PathBuf {
        self.folder.join(format!("comptoir-invoice-{invoice_id}"))
    }

    /// The file written to the folder of its invoice, written again whole, and opened in Aperçu,
    /// waiting on `open`.
    fn opened(&self, invoice_id: Uuid, name: &str, bytes: &[u8]) -> Result<(), String> {
        let folder = self.folder_of(invoice_id);
        match std::fs::remove_dir_all(&folder) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(error.to_string());
            }
            _ => {}
        }
        std::fs::create_dir(&folder).map_err(|error| error.to_string())?;
        let file = folder.join(file_name_of(name));
        std::fs::write(&file, bytes).map_err(|error| error.to_string())?;
        let output = Command::new(&self.program)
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
}

/// The name a file is written under: the name it was given, without a folder.
fn file_name_of(name: &str) -> &str {
    Path::new(name)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("facture")
}

impl InvoiceFileOpening for PreviewOpening {
    async fn open_in_preview(
        &self,
        invoice_id: Uuid,
        name: &str,
        bytes: &[u8],
    ) -> Result<(), String> {
        let (name, bytes) = (name.to_string(), bytes.to_vec());
        let opening = Self::of(&self.folder, &self.program);
        tokio::task::spawn_blocking(move || opening.opened(invoice_id, &name, &bytes))
            .await
            .map_err(|error| error.to_string())?
    }

    async fn forget(&self, invoice_id: Uuid) {
        let folder = self.folder_of(invoice_id);
        // A copy left behind is in the temporary folder, which macOS empties.
        let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(folder)).await;
    }
}
