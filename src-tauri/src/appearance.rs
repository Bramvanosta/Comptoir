//! The appearance of the window, a preference of the station (docs/decisions.md, "The redesign on
//! Prune A, lot 12", P-1 and P-9): Automatique follows the system, Clair and Sombre hold the window
//! in one whatever the system. It is kept by the shell in the folder of the data, beside the
//! database and outside it: never journaled, never exported nor imported. macOS 10.13 has no dark
//! appearance: the window stays light there and the setting is hidden.

use std::io;
use std::path::{Path, PathBuf};

use crate::contract::Appearance;

/// The name of the file, in the folder of the data, that keeps the appearance chosen.
pub const APPEARANCE_FILE: &str = "appearance";

/// The ground of the window in the light appearance, before its page draws: the `--bg` of the
/// tokens in light, as `backgroundColor` of the window in `tauri.conf.json`.
pub const LIGHT_GROUND: &str = "#fbf4f1";

/// The ground of the window in the dark appearance: the `--bg` of the tokens in dark.
pub const DARK_GROUND: &str = "#1b1220";

/// What the system draws the window in, once the appearance chosen is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    /// The ground of the window in this theme, as a colour of six hexadecimal digits.
    pub fn ground(self) -> &'static str {
        match self {
            Self::Light => LIGHT_GROUND,
            Self::Dark => DARK_GROUND,
        }
    }

    /// The ground of the window in this theme as its red, green and blue.
    pub fn ground_channels(self) -> (u8, u8, u8) {
        let hex = self.ground().trim_start_matches('#');
        let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or(0);
        (channel(0), channel(2), channel(4))
    }
}

/// Whether the appearance may be chosen on macOS `major.minor`: from 10.14, the first with a dark
/// appearance.
pub fn appearance_is_choosable_on_macos(major: isize, minor: isize) -> bool {
    (major, minor) >= (10, 14)
}

/// Whether the ground of a window may be set on macOS `major.minor`: from 10.14. Wry sets it
/// through the key `drawsBackground` of `WKWebViewConfiguration`, which the WebKit of High Sierra
/// does not have: the window then fails as it is built, and the application closes at launch.
pub fn ground_is_settable_on_macos(major: isize, minor: isize) -> bool {
    (major, minor) >= (10, 14)
}

/// The theme the window is held in for the appearance chosen, none to follow the system. Where the
/// appearance cannot be chosen, the system is followed whatever was kept: it is light there.
pub fn theme_of(chosen: Appearance, choosable: bool) -> Option<Theme> {
    match (chosen, choosable) {
        (_, false) | (Appearance::Automatic, true) => None,
        (Appearance::Light, true) => Some(Theme::Light),
        (Appearance::Dark, true) => Some(Theme::Dark),
    }
}

/// The appearance kept as one word, `automatic`, `light` or `dark`, in [`APPEARANCE_FILE`] of the
/// folder of the data. A file missing or that cannot be read follows the system.
pub struct AppearanceFile {
    path: PathBuf,
}

impl AppearanceFile {
    /// The file in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(APPEARANCE_FILE),
        }
    }

    /// The appearance kept; Automatique before any is chosen, or when what is kept cannot be read.
    pub fn read(&self) -> Appearance {
        match std::fs::read_to_string(&self.path)
            .as_deref()
            .map(str::trim)
        {
            Ok("light") => Appearance::Light,
            Ok("dark") => Appearance::Dark,
            _ => Appearance::Automatic,
        }
    }

    /// Keeps the appearance chosen, in place of the one before.
    pub fn keep(&self, chosen: Appearance) -> io::Result<()> {
        let word = match chosen {
            Appearance::Automatic => "automatic",
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        };
        std::fs::write(&self.path, format!("{word}\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_appearance_comes_with_macos_10_14() {
        assert!(!appearance_is_choosable_on_macos(10, 13));
        assert!(appearance_is_choosable_on_macos(10, 14));
        assert!(appearance_is_choosable_on_macos(11, 0));
    }

    #[test]
    fn the_ground_of_a_window_is_set_from_macos_10_14() {
        assert!(!ground_is_settable_on_macos(10, 13));
        assert!(ground_is_settable_on_macos(10, 14));
        assert!(ground_is_settable_on_macos(26, 0));
    }

    #[test]
    fn the_ground_is_read_as_its_channels() {
        assert_eq!(Theme::Light.ground_channels(), (0xfb, 0xf4, 0xf1));
        assert_eq!(Theme::Dark.ground_channels(), (0x1b, 0x12, 0x20));
    }

    #[test]
    fn a_file_that_cannot_be_read_follows_the_system() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(
            folder.path().join(APPEARANCE_FILE),
            "Example: a word unknown",
        )
        .unwrap();
        assert_eq!(
            AppearanceFile::in_folder(folder.path()).read(),
            Appearance::Automatic
        );
    }
}
