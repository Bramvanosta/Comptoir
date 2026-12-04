//! The Keychain adapter on the Keychain of the session (CPT-24.1 AC5), run by hand on a Mac: it
//! writes to the login Keychain, so no check runs it (`cargo test --test keychain_on_macos --
//! --ignored`). It keeps a fictional key under a service of its own, beside the application's, and
//! removes it.

#![cfg(target_os = "macos")]

use comptoir_assistant::{ApiKey, KeyStore};
use comptoir_lib::assistant::{Keychain, keychain_service};

/// An example of a key, fictional.
const KEY: &str = "sk-ant-exemple-2222-fictive-k3y5";

#[tokio::test]
#[ignore = "writes to the login Keychain of the session"]
async fn ac5_a_key_kept_is_in_the_keychain_under_its_service_and_removed_from_it() {
    let service = format!("{}.check", keychain_service());
    let keychain = Keychain::under(service.clone());
    let key = ApiKey::parse(KEY).expect("an example of a key");

    keychain.keep_key(&key).await.expect("kept");
    let found = std::process::Command::new("security")
        // Its attributes alone: reading the secret from another program asks the person first.
        .args(["find-generic-password", "-s", &service])
        .output()
        .expect("security runs");
    let read = keychain.read_key().await.expect("read");
    keychain.remove_key().await.expect("removed");

    let attributes = String::from_utf8_lossy(&found.stdout);
    println!("{attributes}");
    assert!(found.status.success(), "the item is in the Keychain");
    assert!(attributes.contains(&format!("\"svce\"<blob>=\"{service}\"")));
    assert!(attributes.contains("\"acct\"<blob>=\"anthropic\""));
    assert!(
        !attributes.contains(KEY),
        "the attributes never hold the key"
    );
    assert_eq!(read, Some(key));
    assert_eq!(keychain.read_key().await.expect("read"), None);
    keychain.remove_key().await.expect("removing none succeeds");
}
