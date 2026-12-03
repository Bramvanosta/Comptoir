//! The preparation of a photo by `sips` (CPT-24.3 AC1), on macOS alone, on the fixtures of the
//! repository: images drawn for the tests, of no one.

#![cfg(target_os = "macos")]

use std::path::Path;
use std::process::Command;

use comptoir_assistant::{LONGEST_SIDE, PhotoUnreadable, prepare_photo};
use comptoir_lib::assistant::SipsPreparation;

fn fixture(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/photos")
        .join(name);
    std::fs::read(path).expect("a fixture")
}

/// The format, the width and the height `sips` reads of a JPEG made.
fn read_back(jpeg: &[u8]) -> (String, u32, u32) {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("made");
    std::fs::write(&path, jpeg).expect("written");
    let output = Command::new("sips")
        .args(["-g", "format", "-g", "pixelWidth", "-g", "pixelHeight"])
        .arg(&path)
        .output()
        .expect("sips runs");
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    let read = |name: &str| {
        text.lines()
            .find_map(|line| line.trim().strip_prefix(name))
            .map(|value| value.trim().to_string())
            .expect("a property")
    };
    (
        read("format:"),
        read("pixelWidth:").parse().expect("a width"),
        read("pixelHeight:").parse().expect("a height"),
    )
}

#[tokio::test]
async fn ac1_a_jpeg_png_heic_or_webp_larger_than_1568_pixels_is_made_a_jpeg_of_1568() {
    for name in [
        "landscape-2000x1200.jpg",
        "landscape-2000x1200.png",
        "landscape-2000x1200.heic",
        "landscape-2000x1200.webp",
    ] {
        let prepared = prepare_photo(&SipsPreparation, &fixture(name))
            .await
            .unwrap_or_else(|_| panic!("{name} made ready"));

        assert_eq!(
            read_back(prepared.jpeg()),
            ("jpeg".to_string(), LONGEST_SIDE, 940),
            "{name}"
        );
    }
}

#[tokio::test]
async fn a_photo_smaller_keeps_its_size() {
    let prepared = prepare_photo(&SipsPreparation, &fixture("small-800x480.jpg"))
        .await
        .expect("made ready");

    assert_eq!(read_back(prepared.jpeg()), ("jpeg".to_string(), 800, 480));
}

#[tokio::test]
async fn ac1_bytes_that_are_no_image_are_refused() {
    assert_eq!(
        prepare_photo(&SipsPreparation, b"pas une image, un texte").await,
        Err(PhotoUnreadable)
    );
}
