//! The assistant inside the application: the key of its provider, a value whose last four
//! characters are the only part ever shown, the ports it is kept and checked through, and the use
//! cases that read the settings, save a key once the provider accepts it, and remove it. The
//! reading is on exactly while a key is kept. And the port a photo is made ready through, a JPEG
//! the provider reads without shrinking it. And the readings by AI, each kept with its model, its
//! tokens and its cost, and those of the month at the station.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::photo::{
    LONGEST_SIDE, MAXIMUM_PHOTO_BYTES, PhotoPreparation, PhotoUnreadable, PreparedPhoto,
    prepare_photo,
};
pub use application::ports::{KeyCheck, KeyCheckFailure, KeyStore, ReadingLedger};
pub use application::readings::{
    MONTHS_OF_THE_SPENDING, MonthOfReadings, ReadingTaken, ReadingsOfAMonth, keep_reading,
    readings_of_the_last_twelve_months, readings_of_the_month,
};
pub use application::settings::{
    AssistantSettings, SaveKeyOutcome, read_assistant_settings, remove_assistant_key,
    save_assistant_key,
};
pub use domain::api_key::{ApiKey, ApiKeyOutcome, MAXIMUM_KEY_LENGTH};
pub use domain::reading::AiReading;
