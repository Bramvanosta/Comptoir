//! What the window Réglages reads from the shell: the folder of the data written for a person, and
//! the entry an assistant is given to start the local MCP server.

use std::path::Path;

use comptoir_lib::commands::{read_assistant_entry_inner, read_data_folder_inner};

#[test]
fn cpt_25_28_ac2_the_folder_of_the_data_is_written_from_the_home_folder() {
    // Examples: a fictional home folder and the folder of the data under it.
    let home = Path::new("/Users/exemple");
    let folder = Path::new("/Users/exemple/Library/Application Support/com.exemple.comptoir");

    assert_eq!(
        read_data_folder_inner(folder, Some(home)),
        Ok("~/Library/Application Support/com.exemple.comptoir".to_string())
    );
}

#[test]
fn cpt_25_28_ac2_a_folder_outside_the_home_folder_is_written_whole() {
    let folder = Path::new("/Volumes/Exemple/Comptoir");

    assert_eq!(
        read_data_folder_inner(folder, Some(Path::new("/Users/exemple"))),
        Ok("/Volumes/Exemple/Comptoir".to_string())
    );
    assert_eq!(
        read_data_folder_inner(folder, None),
        Ok("/Volumes/Exemple/Comptoir".to_string())
    );
}

#[test]
fn cpt_25_28_ac2_the_entry_names_the_server_comptoir_and_its_binary_in_the_bundle() {
    let server = Path::new("/Applications/Comptoir.app/Contents/MacOS/comptoir-mcp");

    assert_eq!(
        read_assistant_entry_inner(server),
        Ok(
            "\"comptoir\": {\n  \"command\": \"/Applications/Comptoir.app/Contents/MacOS/comptoir-mcp\"\n}"
                .to_string()
        )
    );
}

#[test]
fn cpt_25_28_ac2_the_entry_pasted_into_mcp_servers_is_json() {
    // Example: a path with a quote and a backslash, which the entry escapes.
    let server = Path::new("/Users/exemple/Un \"dossier\" \\ à part/comptoir-mcp");
    let entry = read_assistant_entry_inner(server).expect("the entry");

    let configuration: serde_json::Value =
        serde_json::from_str(&format!("{{{entry}}}")).expect("the entry inside an object is JSON");
    assert_eq!(
        configuration["comptoir"]["command"],
        "/Users/exemple/Un \"dossier\" \\ à part/comptoir-mcp"
    );
}
