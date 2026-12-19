//! The file of an invoice on macOS alone (CPT-29.14, AC1): the first page of the PDF of EX-2041
//! drawn by `sips`, a PNG whose longer side is `LONGEST_SIDE` at most, with its one page counted,
//! in a folder of its own under the temporary folder of the system and removed; what is not a PDF
//! draws nothing; a `sips` that does not end in its time is stopped and draws nothing. Then the
//! copy Aperçu opens, in the folder of its invoice written again at each opening and removed with
//! the invoice, opened by a double of `open` that opens nothing. The PDF is the committed
//! fictional example of the set.
#![cfg(target_os = "macos")]

use std::path::Path;
use std::time::{Duration, Instant};

use comptoir_assistant::LONGEST_SIDE;
use comptoir_example_data::{example_data, invoice_files};
use comptoir_lib::assistant::{PreviewOpening, SipsFirstPage};
use comptoir_lib::commands::{InvoiceFileOpening, InvoiceFirstPage};
use tempfile::TempDir;
use uuid::Uuid;

/// The width and height a PNG writes in its header.
fn size_of_png(png: &[u8]) -> (u32, u32) {
    let read = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().expect("four bytes"));
    (read(16), read(20))
}

/// The bytes of the PDF of EX-2041.
fn ex_2041() -> Vec<u8> {
    let set = example_data();
    invoice_files()
        .into_iter()
        .find(|file| file.name == set.invoice_to_read.file_name)
        .expect("the file of EX-2041")
        .bytes
}

#[tokio::test]
async fn cpt_29_14_ac1_the_first_page_of_ex_2041_is_drawn_as_a_png_by_sips_with_its_one_page() {
    let page = SipsFirstPage::default()
        .first_page_of(&ex_2041())
        .await
        .expect("the first page drawn");

    assert!(page.png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let (width, height) = size_of_png(&page.png);
    assert!(width > 0 && height > 0);
    assert!(width.max(height) <= LONGEST_SIDE);
    assert_eq!(page.pages, Some(1));
}

#[tokio::test]
async fn cpt_29_14_ac1_what_is_not_a_pdf_draws_no_page() {
    let drawn = SipsFirstPage::default().first_page_of(b"pas-un-pdf").await;

    assert_eq!(drawn, None);
}

/// A program at `path` that waits a minute whatever it is given, as a `sips` that never ends.
fn never_ending(path: &Path) {
    std::fs::write(path, "#!/bin/sh\nexec /bin/sleep 60\n").expect("the program written");
    let mut permissions = std::fs::metadata(path)
        .expect("its permissions")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    std::fs::set_permissions(path, permissions).expect("the program made runnable");
}

#[tokio::test]
async fn cpt_29_14_a_sips_that_does_not_end_in_its_time_is_stopped_and_draws_no_page() {
    let folder = TempDir::new().expect("a temporary folder");
    let program = folder.path().join("sips");
    never_ending(&program);
    let drawing = SipsFirstPage::of(&program, Duration::from_millis(300));
    let started = Instant::now();

    let drawn = drawing.first_page_of(&ex_2041()).await;

    assert_eq!(drawn, None);
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "stopped at its time"
    );
}

#[tokio::test]
async fn cpt_29_14_the_copy_apercu_opens_is_written_again_in_the_folder_of_its_invoice_and_removed()
{
    let folder = TempDir::new().expect("a temporary folder");
    let opening = PreviewOpening::of(folder.path(), Path::new("/usr/bin/true"));
    let invoice = Uuid::now_v7();
    let copy = opening.folder_of(invoice);

    opening
        .open_in_preview(invoice, "EX-2041.pdf", b"premier")
        .await
        .expect("opened");
    opening
        .open_in_preview(invoice, "EX-2041 corrig\u{E9}e.pdf", b"second")
        .await
        .expect("opened again");

    let names: Vec<String> = std::fs::read_dir(&copy)
        .expect("the folder of the invoice")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names, ["EX-2041 corrig\u{E9}e.pdf"]);
    assert_eq!(
        std::fs::read(copy.join("EX-2041 corrig\u{E9}e.pdf")).expect("the copy"),
        b"second"
    );
    assert_eq!(
        std::fs::read_dir(folder.path())
            .expect("the folder")
            .count(),
        1
    );

    opening.forget(invoice).await;

    assert!(!copy.exists());
}
