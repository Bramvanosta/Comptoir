//! The file of an invoice on macOS (CPT-29.14): a page of a PDF drawn as a PNG by `sips`, whose
//! longer side is `LONGEST_SIDE` at most, as a photo is made ready, since WebKit on High Sierra
//! shows no PDF in a page, with the pages of the PDF; `sips` draws the first page of what it is
//! given, so another page is first kept alone in a PDF of its own (the preview's pages, an addition
//! of the acceptance of 0.3.0-rc.2); and the file opened in Aperçu by
//! `open`, written first to the folder of its invoice under the temporary folder of the system,
//! under the name it was given, the folder written again at each opening and removed with the
//! invoice discarded.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use comptoir_assistant::LONGEST_SIDE;
use uuid::Uuid;

use super::photo::{Scratch, size_of};
use crate::commands::{DrawnPage, InvoiceFileOpening, InvoicePages};

/// How long `sips` is given to draw a page, both its calls together: past it, it is stopped and the
/// page is not drawn.
pub const SIPS_TIME_LIMIT: Duration = Duration::from_secs(20);

/// How often a program run is asked whether it ended.
const POLL: Duration = Duration::from_millis(20);

/// A page of a PDF drawn by `sips`, in a folder of its own removed once read, within a time limit;
/// and its pages counted.
pub struct SipsPages {
    program: PathBuf,
    time_limit: Duration,
}

impl Default for SipsPages {
    /// The `sips` of macOS, by its full path, within `SIPS_TIME_LIMIT`.
    fn default() -> Self {
        Self::of(Path::new("/usr/bin/sips"), SIPS_TIME_LIMIT)
    }
}

impl SipsPages {
    /// A page drawn by `program`, called as `sips` is, stopped past `time_limit`.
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

/// The PDF with only its page `page`, counted from 1, the others and what they alone held taken
/// out; none when it cannot be read or has no such page.
fn only_the_page(pdf: &[u8], page: usize) -> Option<Vec<u8>> {
    let mut document = lopdf::Document::load_mem(pdf).ok()?;
    let numbers: Vec<u32> = document.get_pages().keys().copied().collect();
    let kept = u32::try_from(page).ok()?;
    if !numbers.contains(&kept) {
        return None;
    }
    let others: Vec<u32> = numbers
        .into_iter()
        .filter(|number| *number != kept)
        .collect();
    document.delete_pages(&others);
    document.prune_objects();
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).ok()?;
    Some(bytes)
}

/// The page asked, the last when the PDF has fewer, the first when its pages are not counted.
fn page_within(page: usize, pages: Option<usize>) -> usize {
    pages.map_or(1, |pages| page.clamp(1, pages.max(1)))
}

impl InvoicePages for SipsPages {
    async fn page_of(&self, pdf: &[u8], page: usize) -> Option<DrawnPage> {
        let pdf = pdf.to_vec();
        let drawing = Self::of(&self.program, self.time_limit);
        tokio::task::spawn_blocking(move || {
            let pages = pages_of(&pdf);
            let page = page_within(page, pages);
            let png = if page == 1 {
                drawing.first_page(&pdf)?
            } else {
                drawing.first_page(&only_the_page(&pdf, page)?)?
            };
            Some(DrawnPage { png, page, pages })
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

#[cfg(test)]
mod tests {
    use lopdf::{Document, Object, dictionary};

    use super::*;

    /// The widths of the pages of the PDF of the tests, each its own, in points.
    const WIDTHS: [i64; 3] = [100, 200, 300];

    /// A PDF of three empty pages, 100, 200 and 300 points wide, all 400 high, so that a page
    /// drawn or kept says which it is by its width.
    fn three_pages() -> Vec<u8> {
        let mut document = Document::with_version("1.5");
        let tree = document.new_object_id();
        let pages: Vec<Object> = WIDTHS
            .iter()
            .map(|width| {
                let box_of_the_page: Vec<Object> =
                    vec![0.into(), 0.into(), (*width).into(), 400.into()];
                document
                    .add_object(dictionary! {
                        "Type" => "Page",
                        "Parent" => tree,
                        "MediaBox" => box_of_the_page,
                    })
                    .into()
            })
            .collect();
        document.objects.insert(
            tree,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => pages,
                "Count" => 3,
            }),
        );
        let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
        document.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        document.save_to(&mut bytes).expect("the PDF of the test");
        bytes
    }

    /// The widths of the pages of a PDF, in their order.
    fn widths_of(pdf: &[u8]) -> Vec<i64> {
        let document = Document::load_mem(pdf).expect("a PDF");
        document
            .get_pages()
            .values()
            .map(|id| {
                let page = document.get_dictionary(*id).expect("a page");
                let media = page
                    .get(b"MediaBox")
                    .and_then(Object::as_array)
                    .expect("its box");
                media[2].as_i64().expect("its width")
            })
            .collect()
    }

    #[test]
    fn the_preview_s_pages_the_second_page_is_kept_alone() {
        let kept = only_the_page(&three_pages(), 2).expect("the page kept");

        assert_eq!(widths_of(&kept), [200]);
    }

    #[test]
    fn the_preview_s_pages_a_page_the_pdf_does_not_have_keeps_nothing() {
        assert_eq!(only_the_page(&three_pages(), 4), None);
        assert_eq!(only_the_page(&three_pages(), 0), None);
        assert_eq!(only_the_page(b"pas-un-pdf", 1), None);
    }

    #[test]
    fn the_preview_s_pages_a_page_asked_beyond_the_last_is_the_last() {
        assert_eq!(page_within(5, Some(3)), 3);
        assert_eq!(page_within(0, Some(3)), 1);
        assert_eq!(page_within(2, None), 1);
        assert_eq!(page_within(2, Some(3)), 2);
    }

    /// The width a PNG writes in its header.
    #[cfg(target_os = "macos")]
    fn width_of_png(png: &[u8]) -> u32 {
        u32::from_be_bytes(png[16..20].try_into().expect("four bytes"))
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn the_preview_s_pages_sips_draws_the_page_asked_with_the_pages_counted() {
        let drawing = SipsPages::default();
        let pdf = three_pages();

        let first = drawing.page_of(&pdf, 1).await.expect("the first page");
        let second = drawing.page_of(&pdf, 2).await.expect("the second page");
        let beyond = drawing.page_of(&pdf, 9).await.expect("the last page");

        assert_eq!((first.page, first.pages), (1, Some(3)));
        assert_eq!((second.page, second.pages), (2, Some(3)));
        assert_eq!((beyond.page, beyond.pages), (3, Some(3)));
        let widths = [&first, &second, &beyond].map(|drawn| width_of_png(&drawn.png));
        assert!(widths[0] < widths[1] && widths[1] < widths[2], "{widths:?}");
    }
}
