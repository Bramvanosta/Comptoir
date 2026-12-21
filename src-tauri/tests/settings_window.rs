//! What the window Réglages reads from the shell: the folder of the data written for a person, the
//! Desktop Extension of the local MCP server handed to Claude, and the entry another assistant is
//! given to start that server.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use comptoir_lib::commands::{
    install_in_claude_inner, read_assistant_entry_inner, read_data_folder_inner,
};
use comptoir_lib::contract::ErrorDto;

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

#[test]
fn cpt_31_the_desktop_extension_of_the_bundle_is_handed_to_claude() {
    let folder = tempfile::tempdir().expect("a folder");
    // Example: the extension of a bundle, its bytes no matter here.
    let extension = folder.path().join("comptoir.mcpb");
    std::fs::write(&extension, b"example").expect("the extension written");
    let opened = RefCell::new(Vec::<PathBuf>::new());

    let installed = install_in_claude_inner(&extension, |file| {
        opened.borrow_mut().push(file.to_path_buf());
        Ok(())
    });

    assert_eq!(installed, Ok(()));
    assert_eq!(opened.into_inner(), vec![extension]);
}

#[test]
fn cpt_31_a_bundle_without_the_extension_opens_nothing_and_says_macos_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut opened = false;

    let installed = install_in_claude_inner(&folder.path().join("comptoir.mcpb"), |_| {
        opened = true;
        Ok(())
    });

    assert!(matches!(installed, Err(ErrorDto::SystemRefused { .. })));
    assert!(!opened);
}

#[test]
fn cpt_31_what_claude_refuses_is_said_as_it_said_it() {
    let folder = tempfile::tempdir().expect("a folder");
    let extension = folder.path().join("comptoir.mcpb");
    std::fs::write(&extension, b"example").expect("the extension written");
    let refused = ErrorDto::system_refused("example: no application for the file");

    let installed = install_in_claude_inner(&extension, |_| Err(refused.clone()));

    assert_eq!(installed, Err(refused));
}
