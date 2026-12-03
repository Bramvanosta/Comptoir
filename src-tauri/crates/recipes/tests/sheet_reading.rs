//! The reading of a sheet behind its port (CPT-24.3 AC2): a photo of no recipe, or of nothing the
//! reading made out, is a failure, never an empty sheet. Examples on a fictional sheet.

use comptoir_journal::testing::at_once;
use comptoir_recipes::testing::ScriptedSheetReading;
use comptoir_recipes::{
    LineAsRead, NamesKnown, PhotoShows, ReadingFailure, SheetAsRead, StepAsRead, read_recipe_sheet,
};

const JPEG: &[u8] = b"\xff\xd8 exemple";

fn a_sheet(shows: PhotoShows) -> SheetAsRead {
    SheetAsRead {
        shows,
        name: Some("Cake citron pavot".to_string()),
        r#yield: Some("2 cakes".to_string()),
        lines: vec![LineAsRead {
            written: "250 g farine".to_string(),
            quantity: Some("250".to_string()),
            unit: Some("g".to_string()),
            name: Some("farine".to_string()),
            note: None,
            is_legible: true,
        }],
        steps: vec![StepAsRead {
            text: "Cuire.".to_string(),
            times: vec!["45 min four ventilé".to_string()],
        }],
    }
}

#[test]
fn ac2_the_sheet_read_is_answered_and_the_reading_is_given_the_photo_and_the_names() {
    let reading = ScriptedSheetReading::answering(Ok(a_sheet(PhotoShows::ARecipe)));
    let names = NamesKnown {
        articles: vec!["Farine T55".to_string()],
        recipes: vec!["Crème citron".to_string()],
    };

    let read = at_once(read_recipe_sheet(&reading, JPEG, &names));

    assert_eq!(read, Ok(a_sheet(PhotoShows::ARecipe)));
    assert_eq!(reading.given(), vec![(JPEG.to_vec(), names)]);
}

#[test]
fn a_photo_of_no_recipe_or_of_nothing_is_a_failure() {
    for (shows, failure) in [
        (PhotoShows::NotARecipe, ReadingFailure::NotARecipe),
        (PhotoShows::Nothing, ReadingFailure::PhotoUnreadable),
    ] {
        let reading = ScriptedSheetReading::answering(Ok(a_sheet(shows)));

        assert_eq!(
            at_once(read_recipe_sheet(&reading, JPEG, &NamesKnown::default())),
            Err(failure)
        );
    }
}

#[test]
fn ac3_a_failure_of_the_reading_is_answered_as_it_is() {
    let reading = ScriptedSheetReading::answering(Err(ReadingFailure::ProviderBusy));

    assert_eq!(
        at_once(read_recipe_sheet(&reading, JPEG, &NamesKnown::default())),
        Err(ReadingFailure::ProviderBusy)
    );
}
