//! `PhotoPreparation` on macOS's `sips`: the photo written to a temporary folder, its size read,
//! made a JPEG whose longer side is `LONGEST_SIDE` at most, read back, and the folder removed.
//! `sips` reads JPEG, PNG, HEIC and WebP; what it cannot read is `PhotoUnreadable`.

use std::path::{Path, PathBuf};
use std::process::Command;

use comptoir_assistant::{LONGEST_SIDE, PhotoPreparation, PhotoUnreadable, PreparedPhoto};
use uuid::Uuid;

/// The quality of the JPEG made, out of 100: a sheet stays legible, the image small.
const JPEG_QUALITY: &str = "85";

/// The preparation by `sips`, in a folder of its own under the temporary folder of the system.
pub struct SipsPreparation;

/// A folder removed when it goes out of scope.
pub(super) struct Scratch(pub(super) PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The width and height `sips` reads of an image, or none when it reads no image.
pub(super) fn size_of(image: &Path) -> Option<(u32, u32)> {
    let output = Command::new("sips")
        .args(["-g", "pixelWidth", "-g", "pixelHeight"])
        .arg(image)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let read = |name: &str| {
        text.lines()
            .find_map(|line| line.trim().strip_prefix(name))
            .and_then(|value| value.trim().parse::<u32>().ok())
    };
    Some((read("pixelWidth:")?, read("pixelHeight:")?))
}

/// The photo made ready, waiting on `sips`.
fn prepared(bytes: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
    let scratch = Scratch(std::env::temp_dir().join(format!("comptoir-photo-{}", Uuid::now_v7())));
    std::fs::create_dir(&scratch.0).map_err(|_| PhotoUnreadable)?;
    let given = scratch.0.join("given");
    let made = scratch.0.join("made.jpg");
    std::fs::write(&given, bytes).map_err(|_| PhotoUnreadable)?;
    let (width, height) = size_of(&given).ok_or(PhotoUnreadable)?;
    let mut sips = Command::new("sips");
    sips.args(["-s", "format", "jpeg", "-s", "formatOptions", JPEG_QUALITY]);
    if width.max(height) > LONGEST_SIDE {
        sips.args(["-Z", &LONGEST_SIDE.to_string()]);
    }
    let status = sips
        .arg(&given)
        .arg("--out")
        .arg(&made)
        .output()
        .map_err(|_| PhotoUnreadable)?
        .status;
    if !status.success() {
        return Err(PhotoUnreadable);
    }
    std::fs::read(&made)
        .map(PreparedPhoto::of_jpeg)
        .map_err(|_| PhotoUnreadable)
}

impl PhotoPreparation for SipsPreparation {
    async fn prepare(&self, bytes: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
        let bytes = bytes.to_vec();
        tokio::task::spawn_blocking(move || prepared(&bytes))
            .await
            .map_err(|_| PhotoUnreadable)?
    }
}
