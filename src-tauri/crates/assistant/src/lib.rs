//! The assistant inside the application: the key of its provider, a value whose last four
//! characters are the only part ever shown, the ports it is kept and checked through, and the use
//! cases that read the settings, save a key once the provider accepts it, and remove it. The
//! reading is on exactly while a key is kept. And the port a photo is made ready through, a JPEG
//! the provider reads without shrinking it.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::photo::{
    LONGEST_SIDE, MAXIMUM_PHOTO_BYTES, PhotoPreparation, PhotoUnreadable, PreparedPhoto,
    prepare_photo,
};
pub use application::ports::{KeyCheck, KeyCheckFailure, KeyStore};
pub use application::settings::{
    AssistantSettings, SaveKeyOutcome, read_assistant_settings, remove_assistant_key,
    save_assistant_key,
};
pub use domain::api_key::{ApiKey, ApiKeyOutcome, MAXIMUM_KEY_LENGTH};
