//! The product name the core writes in its texts is `productName` of `tauri.conf.json`, which
//! `build.rs` reads, and the texts that name the application say it.

use comptoir_lib::PRODUCT_NAME;
use comptoir_lib::contract::DATABASE_MESSAGE;
use comptoir_lib::startup::REFUSAL_TITLE;

#[test]
fn the_product_name_is_the_product_name_of_the_configuration() {
    let written = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tauri.conf.json"))
        .expect("the configuration of the application");
    let configuration: serde_json::Value =
        serde_json::from_str(&written).expect("the configuration, in JSON");

    assert_eq!(
        configuration
            .get("productName")
            .and_then(serde_json::Value::as_str),
        Some(PRODUCT_NAME)
    );
}

#[test]
fn the_texts_that_name_the_application_say_the_product_name() {
    assert!(
        REFUSAL_TITLE.starts_with(&format!("{PRODUCT_NAME} ne peut pas")),
        "{REFUSAL_TITLE}"
    );
    assert!(
        DATABASE_MESSAGE.contains(&format!("de {PRODUCT_NAME} n'ont pas")),
        "{DATABASE_MESSAGE}"
    );
}
