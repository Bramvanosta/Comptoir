//! When a price grows old, a preference of the station (docs/decisions.md, "The trial of the
//! assistant on real recipes"): a purchase price older than this number of days is said old by the
//! articles, their offers and the recipes, and still counted in the cost. It is kept by the shell
//! in the folder of the data, beside the database and outside it, as the appearance is: never
//! journaled, never exported nor imported.

use std::io;
use std::path::{Path, PathBuf};

/// The name of the file, in the folder of the data, that keeps the number of days.
pub const OLD_PRICE_FILE: &str = "old-price-after";

/// The number of days after which a price is old, before any is set.
pub const DEFAULT_OLD_PRICE_DAYS: u32 = 90;

/// The most days that may be set: ten years.
pub const MOST_OLD_PRICE_DAYS: u32 = 3650;

/// The number of days kept as its digits in [`OLD_PRICE_FILE`] of the folder of the data. A file
/// missing, or one that does not hold a number the setting accepts, keeps the default.
pub struct OldPriceFile {
    path: PathBuf,
}

impl OldPriceFile {
    /// The file in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(OLD_PRICE_FILE),
        }
    }

    /// The number of days kept; 90 before any is set, or when what is kept cannot be read.
    pub fn read(&self) -> u32 {
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|kept| days_of(kept.trim()))
            .unwrap_or(DEFAULT_OLD_PRICE_DAYS)
    }

    /// Keeps the number of days set, in place of the one before.
    pub fn keep(&self, days: u32) -> io::Result<()> {
        std::fs::write(&self.path, format!("{days}\n"))
    }
}

/// The number of days a text holds, a whole number from 1 to [`MOST_OLD_PRICE_DAYS`], spaces
/// around it ignored; none for any other text.
pub fn days_of(typed: &str) -> Option<u32> {
    typed
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|days| (1..=MOST_OLD_PRICE_DAYS).contains(days))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_of_days_is_a_whole_number_from_one_to_ten_years() {
        assert_eq!(days_of(" 90 "), Some(90));
        assert_eq!(days_of("1"), Some(1));
        assert_eq!(days_of("3650"), Some(3650));
        for refused in ["0", "3651", "-5", "12,5", "", "Example: quatre-vingt-dix"] {
            assert_eq!(days_of(refused), None, "{refused}");
        }
    }

    #[test]
    fn the_days_kept_are_read_and_a_file_that_cannot_be_read_keeps_the_default() {
        let folder = tempfile::tempdir().unwrap();
        let file = OldPriceFile::in_folder(folder.path());
        assert_eq!(file.read(), DEFAULT_OLD_PRICE_DAYS);
        file.keep(30).unwrap();
        assert_eq!(file.read(), 30);
        std::fs::write(folder.path().join(OLD_PRICE_FILE), "Example: a word").unwrap();
        assert_eq!(file.read(), DEFAULT_OLD_PRICE_DAYS);
    }
}
