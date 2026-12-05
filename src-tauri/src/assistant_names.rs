//! The names the screens say of the assistants, a preference of the station like its appearance
//! (docs/decisions.md, "An assistant named as the person chooses"): the journal keeps the name a
//! client declared when it connected, `local-agent-mode-comptoir`; the screens say `Claude` for a
//! client of Claude, and the name the person gave an assistant in Réglages before either. The
//! names given are kept by the shell in the folder of the data, beside the database and outside
//! it: never journaled, never exported nor imported.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use comptoir_journal::MAXIMUM_ACTOR_NAME_LENGTH;
use comptoir_kernel::fitted_line_of;

/// The name of the file, in the folder of the data, that keeps the names given.
pub const ASSISTANT_NAMES_FILE: &str = "assistant-names.json";

/// The name the screens say of a client of Claude, whatever the client declared.
const CLAUDE: &str = "Claude";

/// How the names a client of Claude declares begin (`claude-ai`, `claude-code`, `Claude Desktop`,
/// `local-agent-mode-comptoir`), compared without case.
const CLIENTS_OF_CLAUDE: [&str; 2] = ["claude", "local-agent-mode"];

/// The name the screens say of an assistant the person gave none: `Claude` for a client of Claude,
/// the name it declared otherwise.
pub fn name_by_default(declared: &str) -> String {
    let declared_lowercase = declared.to_lowercase();
    if CLIENTS_OF_CLAUDE
        .iter()
        .any(|start| declared_lowercase.starts_with(start))
    {
        CLAUDE.to_string()
    } else {
        declared.to_string()
    }
}

/// The names the person gave the assistants, each by the name it declared.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssistantNames {
    given: BTreeMap<String, String>,
}

impl AssistantNames {
    /// The name the person gave the assistant that declared `declared`, if any.
    pub fn given_to(&self, declared: &str) -> Option<&str> {
        self.given.get(declared).map(String::as_str)
    }

    /// The name the screens say of the assistant that declared `declared`: the one the person gave
    /// it, else its name by default.
    pub fn shown(&self, declared: &str) -> String {
        self.given_to(declared)
            .map_or_else(|| name_by_default(declared), str::to_string)
    }

    /// Gives `typed` to the assistant that declared `declared`, as the journal keeps the name of an
    /// actor: one line, cut to the longest name an actor may have. A name with nothing left, or the
    /// name the assistant has by default, takes the one given away.
    pub fn give(&mut self, declared: &str, typed: &str) {
        match fitted_line_of(typed, MAXIMUM_ACTOR_NAME_LENGTH) {
            Some(name) if name != name_by_default(declared) => {
                self.given.insert(declared.to_string(), name);
            }
            _ => {
                self.given.remove(declared);
            }
        }
    }
}

/// The names given, kept as one JSON object, each name declared to the name given, in
/// [`ASSISTANT_NAMES_FILE`] of the folder of the data. A file missing or that cannot be read gives
/// no name.
pub struct AssistantNamesFile {
    path: PathBuf,
}

impl AssistantNamesFile {
    /// The file in the folder of the data.
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(ASSISTANT_NAMES_FILE),
        }
    }

    /// The names kept; none before any is given, or when what is kept cannot be read.
    pub fn read(&self) -> AssistantNames {
        let given = std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|text| serde_json::from_str::<BTreeMap<String, String>>(&text).ok())
            .unwrap_or_default();
        AssistantNames { given }
    }

    /// Keeps the names, in place of the ones before.
    pub fn keep(&self, names: &AssistantNames) -> io::Result<()> {
        let text = serde_json::to_string_pretty(&names.given).map_err(io::Error::other)?;
        std::fs::write(&self.path, format!("{text}\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_of_claude_is_said_claude_whatever_it_declared() {
        for declared in [
            "local-agent-mode-comptoir",
            "claude-ai",
            "claude-code",
            "Claude Desktop",
        ] {
            assert_eq!(
                AssistantNames::default().shown(declared),
                "Claude",
                "{declared}"
            );
        }
    }

    #[test]
    fn another_assistant_is_said_by_the_name_it_declared() {
        assert_eq!(
            AssistantNames::default().shown("Assistant exemple"),
            "Assistant exemple"
        );
    }

    #[test]
    fn the_name_given_comes_before_claude_and_the_name_declared() {
        let mut names = AssistantNames::default();
        names.give("local-agent-mode-comptoir", "Claude du labo");
        names.give("Assistant exemple", "  Commis\n");

        assert_eq!(names.shown("local-agent-mode-comptoir"), "Claude du labo");
        assert_eq!(names.shown("Assistant exemple"), "Commis");
    }

    #[test]
    fn an_empty_name_or_the_name_by_default_takes_the_name_given_away() {
        let mut names = AssistantNames::default();
        names.give("Assistant exemple", "Commis");
        names.give("Assistant exemple", "   ");
        names.give("claude-code", "Commis");
        names.give("claude-code", "Claude");

        assert_eq!(names, AssistantNames::default());
    }

    #[test]
    fn the_names_kept_are_read_back_and_a_file_that_cannot_be_read_gives_none() {
        let folder = tempfile::tempdir().unwrap();
        let file = AssistantNamesFile::in_folder(folder.path());
        assert_eq!(file.read(), AssistantNames::default());

        let mut names = AssistantNames::default();
        names.give("Assistant exemple", "Commis");
        file.keep(&names).unwrap();
        assert_eq!(file.read(), names);

        std::fs::write(
            folder.path().join(ASSISTANT_NAMES_FILE),
            "Example: not JSON",
        )
        .unwrap();
        assert_eq!(file.read(), AssistantNames::default());
    }
}
