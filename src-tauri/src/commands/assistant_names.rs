//! The names the person gives the assistants in Réglages, kept by the shell in the folder of the
//! data (`crate::assistant_names`): the screens say an assistant by the name given before its own.

use std::path::Path;

use super::input::bounded;
use crate::assistant_names::AssistantNamesFile;
use crate::contract::ErrorDto;

/// The longest name declared or typed read, in UTF-16 code units: past it, the text is no name an
/// actor of the journal may have, nor one typed in a field.
const LONGEST_NAME_READ: usize = 1_000;

/// Gives `name` to the assistant that declared `declared`, kept in the folder of the data: a name
/// with nothing left, or its name by default, gives it back the name it has by default.
pub fn name_assistant_inner(folder: &Path, declared: &str, name: &str) -> Result<(), ErrorDto> {
    bounded("declared", declared, LONGEST_NAME_READ)?;
    bounded("name", name, LONGEST_NAME_READ)?;
    let file = AssistantNamesFile::in_folder(folder);
    let mut names = file.read();
    names.give(declared, name);
    file.keep(&names).map_err(ErrorDto::preference_not_kept)
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_sqlite::Database;
    use tauri::State;

    use crate::contract::ErrorDto;
    use crate::export::folder_of_the_data;

    /// Gives a name to an assistant, which the screens say from their next reading.
    #[tauri::command]
    #[specta::specta]
    pub async fn name_assistant(
        database: State<'_, Database>,
        declared: String,
        name: String,
    ) -> Result<(), ErrorDto> {
        super::name_assistant_inner(folder_of_the_data(database.inner()), &declared, &name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_given_is_kept_and_an_empty_one_gives_the_name_by_default_back() {
        let folder = tempfile::tempdir().unwrap();
        let file = AssistantNamesFile::in_folder(folder.path());

        name_assistant_inner(folder.path(), "Assistant exemple", "Commis").unwrap();
        assert_eq!(file.read().shown("Assistant exemple"), "Commis");

        name_assistant_inner(folder.path(), "Assistant exemple", "").unwrap();
        assert_eq!(file.read().shown("Assistant exemple"), "Assistant exemple");
    }
}
