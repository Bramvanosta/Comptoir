use std::future::Future;

/// The most bytes a photo given to the reading may have: a photo of an iPhone is a few.
pub const MAXIMUM_PHOTO_BYTES: usize = 30 * 1024 * 1024;

/// The longest side, in pixels, of a photo made ready: what the provider reads without shrinking
/// it, so that a larger photo costs more for nothing.
pub const LONGEST_SIDE: u32 = 1568;

/// A photo made ready for the reading: a JPEG whose longer side is at most `LONGEST_SIDE`.
#[derive(Clone, PartialEq, Eq)]
pub struct PreparedPhoto(Vec<u8>);

impl std::fmt::Debug for PreparedPhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "PreparedPhoto({} bytes)", self.0.len())
    }
}

impl PreparedPhoto {
    /// The JPEG an adapter made.
    pub fn of_jpeg(jpeg: Vec<u8>) -> Self {
        Self(jpeg)
    }

    pub fn jpeg(&self) -> &[u8] {
        &self.0
    }
}

/// The bytes given are no image the station can read, or too many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhotoUnreadable;

/// Makes a photo ready: a JPEG, PNG, HEIC or WebP made a JPEG of `LONGEST_SIDE` at most. On macOS,
/// `sips`; in memory in the tests.
pub trait PhotoPreparation: Send + Sync {
    fn prepare(
        &self,
        bytes: &[u8],
    ) -> impl Future<Output = Result<PreparedPhoto, PhotoUnreadable>> + Send;
}

/// The photo made ready, or refused without asking the preparation when it is empty or larger than
/// `MAXIMUM_PHOTO_BYTES`.
pub async fn prepare_photo<P: PhotoPreparation>(
    preparation: &P,
    bytes: &[u8],
) -> Result<PreparedPhoto, PhotoUnreadable> {
    if bytes.is_empty() || bytes.len() > MAXIMUM_PHOTO_BYTES {
        return Err(PhotoUnreadable);
    }
    preparation.prepare(bytes).await
}
