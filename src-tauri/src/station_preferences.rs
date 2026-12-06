//! The preferences of the station that the screens of the costs and the margins read: whether the
//! figures count labour (Q-405, Q-1006) and the channel the lists show last chosen (Q-1104). Both
//! were "per account"; the application has no account, so they are kept by the shell in the folder
//! of the data, beside the database and outside it, as the appearance is (CPT-25.26, P-9): never
//! journaled, never exported nor imported.

use std::io;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::contract::Labour;

/// The name of the file, in the folder of the data, that keeps whether the figures count labour.
pub const LABOUR_FILE: &str = "labour";

/// The name of the file, in the folder of the data, that keeps the channel last chosen.
pub const CHANNEL_FILE: &str = "channel";

/// The preferences kept in the folder of the data: labour as one word, `included` or `left_out`,
/// in [`LABOUR_FILE`]; the identifier of the channel last chosen in [`CHANNEL_FILE`].
pub struct StationPreferencesFiles {
    labour: PathBuf,
    channel: PathBuf,
}

impl StationPreferencesFiles {
    /// The files in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            labour: folder.join(LABOUR_FILE),
            channel: folder.join(CHANNEL_FILE),
        }
    }

    /// Whether the figures count labour: included until it is left out, and when what is kept
    /// cannot be read.
    pub fn labour(&self) -> Labour {
        match std::fs::read_to_string(&self.labour)
            .as_deref()
            .map(str::trim)
        {
            Ok("left_out") => Labour::LeftOut,
            _ => Labour::Included,
        }
    }

    /// Keeps whether the figures count labour, in place of what was kept before.
    pub fn keep_labour(&self, labour: Labour) -> io::Result<()> {
        let word = match labour {
            Labour::Included => "included",
            Labour::LeftOut => "left_out",
        };
        std::fs::write(&self.labour, format!("{word}\n"))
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
    fn files_that_cannot_be_read_give_labour_included_and_no_channel() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join(LABOUR_FILE), "Example: a word unknown").unwrap();
        std::fs::write(
            folder.path().join(CHANNEL_FILE),
            "Example: not an identifier",
        )
        .unwrap();

        let files = StationPreferencesFiles::in_folder(folder.path());

        assert_eq!(files.labour(), Labour::Included);
        assert_eq!(files.channel(), None);
    }
}
