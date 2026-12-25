//! Temporary, not committed: writes the PDFs of the example data into DUMP_DIR.
#[allow(dead_code)]
mod labelling_support;
use comptoir_lib::contract::PrintColour;
use labelling_support::{ExampleOnSqlite, recipe_of_the_set};

#[tokio::test]
async fn dump() {
    let Ok(dir) = std::env::var("DUMP_DIR") else { return };
    let on = ExampleOnSqlite::loaded().await;
    for (name, recipe) in [("tartelette", "Tartelette citron meringu\u{E9}e"), ("cookie", "Cookie chocolat"), ("paris", "Paris-brest individuel")] {
        for (c, colour) in [("c", PrintColour::Colour), ("nb", PrintColour::BlackAndWhite)] {
            let (doc, _, _) = on.printed_sheet(recipe_of_the_set(recipe), colour).await.expect("sheet");
            std::fs::write(format!("{dir}/fiche-{name}-{c}.pdf"), doc.pdf).unwrap();
        }
    }
}
