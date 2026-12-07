//! The reading of the fictional sheet of the repository on Anthropic's API itself (CPT-24.3 AC4),
//! with a key given by the person who runs it, never in a check:
//!
//! COMPTOIR_LIVE_KEY=… cargo test --test sheet_reading_live -- --ignored --nocapture
//!
//! It costs one reading. Without the variable it does nothing.

use std::path::Path;

use std::sync::Arc;

use comptoir_assistant::testing::{InMemoryKeyStore, InMemoryReadingLedger};
use comptoir_assistant::{PreparedPhoto, prepare_photo};
use comptoir_lib::assistant::{ClaudeSheetReading, ReadingsKept};
use comptoir_recipes::{NamesKnown, read_recipe_sheet};

/// The photo made ready by `sips` on macOS, as it is elsewhere.
async fn ready(bytes: &[u8]) -> PreparedPhoto {
    #[cfg(target_os = "macos")]
    {
        prepare_photo(&comptoir_lib::assistant::SipsPreparation, bytes)
            .await
            .expect("made ready")
    }
    #[cfg(not(target_os = "macos"))]
    {
        struct AsItIs;
        impl comptoir_assistant::PhotoPreparation for AsItIs {
            async fn prepare(
                &self,
                bytes: &[u8],
            ) -> Result<PreparedPhoto, comptoir_assistant::PhotoUnreadable> {
                Ok(PreparedPhoto::of_jpeg(bytes.to_vec()))
            }
        }
        prepare_photo(&AsItIs, bytes).await.expect("as it is")
    }
}

#[tokio::test]
#[ignore = "calls Anthropic's API with the key of COMPTOIR_LIVE_KEY"]
async fn ac4_the_fictional_sheet_is_read_with_its_name_its_lines_and_its_steps() {
    let Ok(key) = std::env::var("COMPTOIR_LIVE_KEY") else {
        return;
    };
    let photo = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sheets/cake-citron.jpg"),
    )
    .expect("the fixture");
    let prepared = ready(&photo).await;
    let reading = ClaudeSheetReading::on(
        claude_api::ANTHROPIC_API,
        InMemoryKeyStore::holding(&key),
        ReadingsKept {
            ledger: InMemoryReadingLedger::default(),
            clock: Arc::new(comptoir_lib::adapters::SystemClock),
            ids: Arc::new(comptoir_lib::adapters::UuidV7Generator),
        },
    );
    let names = NamesKnown {
        articles: vec!["Farine T55".to_string(), "Sucre semoule".to_string()],
        recipes: Vec::new(),
        categories: vec!["Biscuits".to_string()],
        appliances: vec!["Four ventilé".to_string(), "Batteur mélangeur".to_string()],
    };

    let sheet = read_recipe_sheet(&reading, prepared.jpeg(), &names)
        .await
        .expect("a sheet");

    println!("{sheet:#?}");
    assert_eq!(sheet.name.kept(), Some("Cake citron pavot"));
    assert_eq!(sheet.lines.len(), 7);
    assert_eq!(sheet.steps.len(), 3);
}
