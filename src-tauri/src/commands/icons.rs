//! `search_icons`: the icons of the catalogue a text finds, which the grid of the badge of a
//! recipe or an article proposes to choose from.

use comptoir_icons::proposed;

use crate::contract::{ErrorDto, FoundIcon, FoundIcons};

/// The icons proposed for a text, in the order of `comptoir_icons::proposed`: the icon it suggests
/// as a name, then those it finds whole, then those each of its words finds; the whole catalogue
/// when it is empty. The grid, scrolled since the acceptance of 0.1.0-rc.5, shows every one; it
/// asks with the name of its object while nothing is typed.
pub fn search_icons_inner(text: &str) -> Result<FoundIcons, ErrorDto> {
    Ok(FoundIcons {
        icons: proposed(text)
            .into_iter()
            .map(|icon| FoundIcon {
                key: icon.as_str().to_string(),
                name: icon.name().to_string(),
            })
            .collect(),
    })
}

#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use crate::contract::{ErrorDto, FoundIcons};

    /// The icons of the catalogue a text finds.
    #[tauri::command]
    #[specta::specta]
    pub async fn search_icons(text: String) -> Result<FoundIcons, ErrorDto> {
        super::search_icons_inner(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::search_icons_inner;

    fn keys(text: &str) -> Vec<String> {
        search_icons_inner(text)
            .expect("a search of the icons")
            .icons
            .into_iter()
            .map(|icon| icon.key)
            .collect()
    }

    #[test]
    fn cpt_25_24_a_search_proposes_the_icons_of_a_name_and_nothing_typed_the_whole_catalogue() {
        assert_eq!(
            keys("tarte"),
            ["tarte", "pizza", "cercle", "tartelette"].map(String::from)
        );
        assert_eq!(keys("Flan vanille"), ["flan", "vanille"].map(String::from));
        assert_eq!(keys("").len(), comptoir_icons::proposed("").len());
        assert!(keys("").len() > 100);
        assert!(keys("exemple introuvable").is_empty());
    }

    #[test]
    fn cpt_25_24_an_icon_found_has_its_name_in_french() {
        let found = search_icons_inner("croissant").expect("a search of the icons");
        assert_eq!(found.icons[0].name, "Croissant");
    }
}
