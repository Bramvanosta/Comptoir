//! The preferences of the station that the screens of the costs and the margins read: the parts
//! of a cost the figures count beside the material, its labour, its energy and its share of the
//! workshop (Q-405, Q-1006, decided on 2026-12-16), and the channel the lists show last chosen
//! (Q-1104). Both were "per account"; the application has no account, so they are kept by the shell
//! in the folder of the data, beside the database and outside it, as the appearance is (CPT-25.26,
//! P-9): never journaled, never exported nor imported.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::contract::CountedParts;

/// The name of the file, in the folder of the data, that keeps the parts the figures count.
pub const COUNTED_PARTS_FILE: &str = "counted-parts";

/// The name of the file that kept the parts the figures count, up to 0.2.0-rc.1: read while
/// the parts counted were never chosen, removed once they are.
pub const LABOUR_FILE: &str = "labour";

/// The name of the file, in the folder of the data, that keeps the channel last chosen.
pub const CHANNEL_FILE: &str = "channel";

/// The parts counted as [`COUNTED_PARTS_FILE`] keeps them: `{"labour":true,"energy":true,
/// "workshop":false}` (an example).
#[derive(Serialize, Deserialize)]
struct CountedPartsKept {
    labour: bool,
    energy: bool,
    workshop: bool,
}

/// The preferences kept in the folder of the data: the parts counted in [`COUNTED_PARTS_FILE`],
/// the identifier of the channel last chosen in [`CHANNEL_FILE`].
pub struct StationPreferencesFiles {
    counted_parts: PathBuf,
    labour: PathBuf,
    channel: PathBuf,
}

impl StationPreferencesFiles {
    /// The files in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            counted_parts: folder.join(COUNTED_PARTS_FILE),
            labour: folder.join(LABOUR_FILE),
            channel: folder.join(CHANNEL_FILE),
        }
    }

    /// The parts the figures count: as kept once chosen; before, as the labour file of 0.2.0-rc.1
    /// says, labour left out and the energy and the share of the workshop counted when it says
    /// `left_out`; every part otherwise, and when what is kept cannot be read.
    pub fn counted_parts(&self) -> CountedParts {
        match std::fs::read_to_string(&self.counted_parts) {
            Ok(text) => {
                serde_json::from_str::<CountedPartsKept>(&text).map_or(CountedParts::ALL, |kept| {
                    CountedParts {
                        labour: kept.labour,
                        energy: kept.energy,
                        workshop: kept.workshop,
                    }
                })
            }
            Err(_) => self.counted_parts_of_the_labour_file(),
        }
    }

    /// The parts counted as the labour file of 0.2.0-rc.1 says them.
    fn counted_parts_of_the_labour_file(&self) -> CountedParts {
        match std::fs::read_to_string(&self.labour)
            .as_deref()
            .map(str::trim)
        {
            Ok("left_out") => CountedParts {
                labour: false,
                ..CountedParts::ALL
            },
            _ => CountedParts::ALL,
        }
    }

    /// Keeps the parts counted, in place of what was kept before, the labour file of 0.2.0-rc.1
    /// removed once they are.
    pub fn keep_counted_parts(&self, counted: CountedParts) -> io::Result<()> {
        let kept = CountedPartsKept {
            labour: counted.labour,
            energy: counted.energy,
            workshop: counted.workshop,
        };
        let text = serde_json::to_string(&kept).map_err(io::Error::other)?;
        std::fs::write(&self.counted_parts, format!("{text}\n"))?;
        match std::fs::remove_file(&self.labour) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// The channel last chosen, by its identifier: none before one is chosen, and when what is
    /// kept cannot be read. Whether the channel still exists is the core's to say.
    pub fn channel(&self) -> Option<Uuid> {
        std::fs::read_to_string(&self.channel)
            .ok()
            .and_then(|text| Uuid::parse_str(text.trim()).ok())
    }

    /// Keeps the channel chosen, in place of the one before.
    pub fn keep_channel(&self, channel: Uuid) -> io::Result<()> {
        std::fs::write(&self.channel, format!("{}\n", channel.hyphenated()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_that_cannot_be_read_give_every_part_counted_and_no_channel() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(
            folder.path().join(COUNTED_PARTS_FILE),
            "Example: not the parts",
        )
        .unwrap();
        std::fs::write(folder.path().join(LABOUR_FILE), "left_out").unwrap();
        std::fs::write(
            folder.path().join(CHANNEL_FILE),
            "Example: not an identifier",
        )
        .unwrap();

        let files = StationPreferencesFiles::in_folder(folder.path());

        assert_eq!(files.counted_parts(), CountedParts::ALL);
        assert_eq!(files.channel(), None);
    }

    #[test]
    fn rc_2_counted_parts_the_labour_file_of_rc_1_is_read_until_the_parts_are_chosen() {
        let folder = tempfile::tempdir().unwrap();
        let files = StationPreferencesFiles::in_folder(folder.path());
        assert_eq!(files.counted_parts(), CountedParts::ALL, "no file");

        std::fs::write(folder.path().join(LABOUR_FILE), "left_out\n").unwrap();
        let without_labour = CountedParts {
            labour: false,
            ..CountedParts::ALL
        };
        assert_eq!(files.counted_parts(), without_labour);
        std::fs::write(folder.path().join(LABOUR_FILE), "included\n").unwrap();
        assert_eq!(files.counted_parts(), CountedParts::ALL);

        let energy_alone = CountedParts {
            labour: false,
            energy: true,
            workshop: false,
        };
        files.keep_counted_parts(energy_alone).unwrap();
        assert_eq!(files.counted_parts(), energy_alone);
        assert!(!folder.path().join(LABOUR_FILE).exists());
    }
}
