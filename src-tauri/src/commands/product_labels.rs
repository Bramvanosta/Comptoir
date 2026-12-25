//! The product labels (CPT-26.12), the format "Étiquettes produit" of the sheet "Imprimer" of the
//! tab Étiquette (`AL-imprimer-produit`, `AL-M7-produit-cookie`, `AL-M7-produit-tartelette`,
//! `AL-R-produit-court`, `AL-R-declaration-courte`, `AL-M8-deux-feuilles`): the label of a food
//! prepacked for direct sale, its name (R412-11 of the Code de la consommation) and its allergens
//! (article 44(1)(a) of Regulation (EU) 1169/2011) through its list of ingredients, its traces, and
//! its declaration per 100 g in the words of Annex XV, voluntary and following the regulation once
//! printed (article 36(1)). Twenty-one labels of 70 × 42,3 mm to an A4 sheet, three by seven, no
//! side margin, 0,45 mm at the top (AL, choice 25), each placed to the tenth of a millimetre; the
//! recipes in the order given, a recipe added starting at the pieces of its batch, at most what is
//! left of the sheet (choice 28); the foot gives the venue and the day the batch was made (choice
//! 29). Every text keeps an x-height of 1,2 mm at least (article 13(2), Annex IV), its type never
//! shrinking (choice 30): a label whose whole declaration does not fit takes the short one of
//! article 30(5)(b), and a label that does not fit even so is left at 0, said before printing
//! ("The reading of the Code de la consommation and of Annex V", 3). Whether a label fits is asked
//! of Typst, which lays it out alone in a page of its size: a page more says it does not. A recipe
//! incomplete prints what is known, the sheet saying what misses (choice 12). Typst lays the
//! sheets out (`product_labels.typ`, `comptoir-typeset`); the core holds the PDF as a document for
//! "Imprimer" and "Enregistrer en PDF" (CPT-26.20), and draws the sheet asked, its cuts marked, for
//! the preview.

use std::fmt::Display;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_kernel::{CalendarDay, Dimension, StationTime, shown_day};
use comptoir_labelling::{
    ArticleFactsToLabel, CompositionsToLabel, LabellingPorts, PerHundredGrams,
    read_ingredients_list,
};
use comptoir_profitability::VenueReading;
use comptoir_typeset::{Date, page_count, typeset};
use serde_json::{Map, Value, json};

use super::InvoicePages;
use super::input::typed_date;
use super::label_sheet::LabelSheet;
use super::recipe_label::{articles_to_type, drawn, lowered, product_label, unknown_recipe};
use super::venue::venue_name_of;
use crate::contract::{
    ErrorDto, PagePicture, ProductLabel, ProductLabelsOfARecipe, ProductLabelsOfARecipeShown,
    ProductLabelsWritten,
};
use crate::labelling::ReadOnce;
use crate::printing::{WrittenDocument, WrittenDocuments};

/// The source of the sheets, which reads its data as `sys.inputs`; it lays one label alone in a
/// page of its size when asked whether it fits.
const SOURCE: &str = include_str!("product_labels.typ");

/// The name of the document, and of the file the save dialog proposes.
const TITLE: &str = "\u{C9}tiquettes produit";

/// The labels of a recipe the sheet takes, at most; 0 keeps a recipe on the list, its label left
/// out.
const MOST_LABELS: u32 = 99;

/// What a number of labels above them is refused with.
const LABELS_MESSAGE: &str = "De 0 \u{E0} 99 \u{E9}tiquettes par recette.";

/// The inks of a label (`prodLabel` of `screens-al.mjs`): the text, the foot; and the cuts of the
/// preview, of a place filled and of a place left.
const INK: &str = "#231626";
const FOOT: &str = "#5e4c5b";
const CUT: &str = "#d8cfd5";
const EMPTY_CUT: &str = "#ece6ea";

/// The product labels: 70 × 42,3 mm, three by seven on an A4 sheet, no side margin, 0,45 mm at the
/// top (AL, choice 25), until Bram names his sheet.
pub const PRODUCT_LABELS: LabelSheet = LabelSheet {
    paper: (21_000, 29_700),
    label: (7000, 4230),
    first: (0, 45),
    across: 3,
    down: 7,
};

/// What a recipe's row says of a label printed with the short declaration.
const WITH_THE_SHORT_DECLARATION: &str = "avec la d\u{E9}claration courte";

/// What a recipe's row says of a label that does not fit.
const DOES_NOT_FIT: &str = "ne tient pas sur l'\u{E9}tiquette";

/// The declaration a label prints, as it fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fit {
    /// Its whole declaration, or none for a recipe without one.
    Whole,
    /// The short declaration of article 30(5)(b).
    Short,
    /// Not even with the short declaration, or without a declaration to shorten: left out.
    Never,
}

/// A recipe of the sheet, read: its label, the declaration it prints, its labels and what the
/// sheet says of it.
struct RecipeOnTheSheet {
    id: uuid::Uuid,
    label: ProductLabel,
    fit: Fit,
    labels: u32,
    said: Vec<String>,
}

/// The whole declaration of a label, its short one when it has values per 100 g, and the
/// sentences of what misses.
struct LabelRead {
    label: ProductLabel,
    short: Option<String>,
    pieces: u32,
    missing: Option<String>,
}

/// The pieces of a batch, whole, for a yield in pieces; one for a yield in a mass or a volume.
fn pieces_of(quantity: &comptoir_kernel::Quantity) -> u32 {
    if quantity.dimension() != Dimension::Piece {
        return 1;
    }
    let value = quantity.value();
    let whole = value.numerator() / value.denominator();
    u32::try_from(whole).unwrap_or(MOST_LABELS).max(1)
}

/// What the sheet says before printing of a recipe incomplete: each article whose allergens or
/// values are not typed with what it misses, and the weight after baking still to type, its
/// labels printing what is known (AL, choice 12); nothing for a recipe complete.
fn missing_of(name: &str, missing: &[String]) -> Option<String> {
    (!missing.is_empty()).then(|| {
        format!(
            "{name}\u{A0}: {}. Ses \u{E9}tiquettes impriment ce qui est connu.",
            missing.join(" ; ")
        )
    })
}

/// The label of the recipe made on the day given, read from the labelling once; refused
/// `unknown_recipe` for a recipe the station does not have.
async fn label_read<LC, LA, E>(
    once: &ReadOnce<'_, LC, LA>,
    venue_name: Option<String>,
    id: uuid::Uuid,
    made: &CalendarDay,
) -> Result<LabelRead, ErrorDto>
where
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let drawn = drawn(once, id).await?.ok_or_else(|| unknown_recipe(id))?;
    let list = read_ingredients_list(
        LabellingPorts {
            compositions: once,
            articles: once,
        },
        id.into(),
    )
    .await
    .map_err(ErrorDto::database)?
    .ok_or_else(|| unknown_recipe(id))?;
    let values = drawn.values();
    let label = product_label(
        &drawn.composition,
        &drawn.allergens,
        values,
        &list,
        venue_name,
        made,
    );
    let short = values.and_then(|values| match &values.per_hundred_grams {
        PerHundredGrams::Given(hundred) => Some(format!(
            "Pour 100 g : {}.",
            hundred.written().declared_short()
        )),
        PerHundredGrams::WaitsForTheWeightAfterBaking | PerHundredGrams::NotAMass => None,
    });
    let mut missing: Vec<String> = (articles_to_type(&drawn).iter())
        .map(|article| {
            let line = article.line();
            format!("{}, {}", lowered(&line.label), line.detail)
        })
        .collect();
    if values.is_some_and(comptoir_labelling::DrawnValues::waits_for_the_weight_after_baking) {
        missing.push("poids apr\u{E8}s cuisson \u{E0} saisir".to_string());
    }
    Ok(LabelRead {
        missing: missing_of(&drawn.composition.name, &missing),
        pieces: pieces_of(&drawn.composition.r#yield),
        short,
        label,
    })
}

/// A label as the source reads it: its name, its list as runs, its traces, the declaration it
/// prints and its foot.
fn label_data(label: &ProductLabel, declaration: Option<&str>) -> Value {
    json!({
        "name": label.name,
        "list": label.list.iter().map(|run| json!({ "text": run.text, "bold": run.bold })).collect::<Vec<_>>(),
        "traces": label.traces,
        "declaration": declaration,
        "foot": label.foot,
    })
}

/// The data of a sheet or of a probe, as an object.
fn object(value: Value) -> Map<String, Value> {
    let Value::Object(data) = value else {
        unreachable!("the data of the source is an object")
    };
    data
}

/// The common data of the source: the colours, and the size of a label.
fn common(format: &LabelSheet) -> Value {
    json!({
        "title": TITLE,
        "label": { "width": format.label.0, "height": format.label.1 },
        "colours": { "ink": INK, "foot": FOOT, "cut": CUT, "empty-cut": EMPTY_CUT },
    })
}

/// Whether the label holds inside its size with the declaration given: laid out alone in a page
/// of its size, it takes one page.
fn fits(label: &ProductLabel, declaration: Option<&str>, date: Date) -> Result<bool, ErrorDto> {
    let mut data = object(common(&PRODUCT_LABELS));
    data.insert("probe".to_string(), label_data(label, declaration));
    page_count(SOURCE, &data, &[], date)
        .map(|pages| pages == 1)
        .map_err(|e| ErrorDto::database(e.to_string()))
}

/// The declaration a label prints: its whole one if it fits, the short one if that fits, or none.
fn fit_of(read: &LabelRead, date: Date) -> Result<Fit, ErrorDto> {
    if fits(&read.label, read.label.declaration.as_deref(), date)? {
        return Ok(Fit::Whole);
    }
    match &read.short {
        Some(short) if fits(&read.label, Some(short), date)? => Ok(Fit::Short),
        _ => Ok(Fit::Never),
    }
}

/// What the sheet says of a label printed with the short declaration, or left out.
fn fit_said(name: &str, fit: Fit, had_a_short: bool) -> Option<String> {
    match fit {
        Fit::Whole => None,
        Fit::Short => Some(format!(
            "{name}\u{A0}: avec toute sa d\u{E9}claration, elle ne tient pas. Elle s'imprime avec la \
             d\u{E9}claration courte\u{A0}: \u{E9}nergie, mati\u{E8}res grasses, acides gras \
             satur\u{E9}s, sucres et sel."
        )),
        Fit::Never if had_a_short => Some(format!(
            "{name}\u{A0}: m\u{EA}me avec la d\u{E9}claration courte, son \u{E9}tiquette ne tient \
             pas sans r\u{E9}duire le texte sous 1,2\u{A0}mm de hauteur de x. Elle n'est pas \
             imprim\u{E9}e."
        )),
        Fit::Never => Some(format!(
            "{name}\u{A0}: son \u{E9}tiquette ne tient pas sans r\u{E9}duire le texte sous \
             1,2\u{A0}mm de hauteur de x. Elle n'est pas imprim\u{E9}e."
        )),
    }
}

/// The sheets of product labels of the recipes given, in their order, as a PDF; and the same
/// sheets with their cuts marked, for the preview. The same recipes made the same day give the
/// same bytes.
struct Sheets {
    pdf: Vec<u8>,
    outlined: Vec<u8>,
    sheets: u32,
    labels: u32,
    made: CalendarDay,
    recipes: Vec<RecipeOnTheSheet>,
}

/// The sheets written, as `Sheets` says, the batch made on the day typed in `made`, today at the
/// station without one; refused `invalid_input` on `labels` for a recipe of more than 99 labels,
/// on `made` for a text that is no day, `unknown_recipe` for a recipe the station does not have.
async fn sheets_of<LC, LA, V, E>(
    labelling: LabellingPorts<'_, LC, LA>,
    venue: &V,
    station_time: &dyn StationTime,
    recipes: &[ProductLabelsOfARecipe],
    made: Option<&str>,
) -> Result<Sheets, ErrorDto>
where
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    V: VenueReading<Error = E>,
    E: Display,
{
    if (recipes.iter()).any(|recipe| recipe.labels.is_some_and(|labels| labels > MOST_LABELS)) {
        return Err(ErrorDto::invalid_input("labels", LABELS_MESSAGE));
    }
    let today = station_time.today();
    let made = match made {
        Some(text) => typed_date("made", text, &today)?,
        None => today,
    };
    let date = Date::new(
        made.year(),
        u8::try_from(made.month()).unwrap_or(1),
        u8::try_from(made.day()).unwrap_or(1),
    )
    .ok_or_else(|| ErrorDto::database("the day the batch was made is no date".to_string()))?;
    let venue_name = venue_name_of(venue).await?;
    let once = ReadOnce::over(labelling.compositions, labelling.articles);
    let format = PRODUCT_LABELS;

    let mut read: Vec<RecipeOnTheSheet> = Vec::with_capacity(recipes.len());
    let mut count: u32 = 0;
    for asked in recipes {
        let label = label_read(&once, venue_name.clone(), asked.recipe_id, &made).await?;
        let fit = fit_of(&label, date)?;
        let left = format.per_sheet() - count % format.per_sheet();
        let labels = match (fit, asked.labels) {
            (Fit::Never, _) => 0,
            (_, Some(labels)) => labels,
            (_, None) => label.pieces.min(left),
        };
        count += labels;
        let mut said: Vec<String> = label.missing.iter().cloned().collect();
        said.extend(fit_said(&label.label.name, fit, label.short.is_some()));
        read.push(RecipeOnTheSheet {
            id: asked.recipe_id,
            fit,
            labels,
            said,
            label: label.label,
        });
        // The short declaration kept beside the label it is printed on.
        if fit == Fit::Short {
            let last = read.last_mut().expect("the recipe just read");
            last.label.declaration = label.short;
        }
    }

    let mut labels = Vec::new();
    let mut at_on_the_sheets: u32 = 0;
    for (at, recipe) in read.iter().enumerate() {
        for _ in 0..recipe.labels {
            let (x, y) = format.place_of(at_on_the_sheets % format.per_sheet());
            labels.push(json!({
                "sheet": at_on_the_sheets / format.per_sheet(),
                "x": x,
                "y": y,
                "recipe": at,
            }));
            at_on_the_sheets += 1;
        }
    }
    let sheets = format.sheets_for(count);
    let recipes_data: Vec<Value> = (read.iter())
        .map(|recipe| label_data(&recipe.label, recipe.label.declaration.as_deref()))
        .collect();
    let write = |outlined: bool| {
        let mut data = object(common(&format));
        data.insert(
            "sheet".to_string(),
            json!({
                "outlined": outlined,
                "paper": { "width": format.paper.0, "height": format.paper.1 },
                "sheets": sheets,
                "places": format.places(),
                "labels": labels,
                "recipes": recipes_data,
            }),
        );
        typeset(SOURCE, &data, &[], date).map_err(|e| ErrorDto::database(e.to_string()))
    };
    Ok(Sheets {
        pdf: write(false)?,
        outlined: write(true)?,
        sheets,
        labels: count,
        made,
        recipes: read,
    })
}

/// The product labels of the recipes given made on the day typed, as their PDF and the name of
/// its file, each recipe as its row shows it, and what the sheet says before printing; refused as
/// `sheets_of` refuses.
pub async fn product_labels_inner<LC, LA, V, E>(
    labelling: LabellingPorts<'_, LC, LA>,
    venue: &V,
    station_time: &dyn StationTime,
    recipes: &[ProductLabelsOfARecipe],
    made: Option<&str>,
) -> Result<
    (
        WrittenDocument,
        Vec<ProductLabelsOfARecipeShown>,
        Vec<String>,
    ),
    ErrorDto,
>
where
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    V: VenueReading<Error = E>,
    E: Display,
{
    let sheets = sheets_of(labelling, venue, station_time, recipes, made).await?;
    let (shown, said) = rows_of(&sheets.recipes);
    Ok((
        WrittenDocument {
            file_name: format!("{TITLE}.pdf"),
            pdf: sheets.pdf,
        },
        shown,
        said,
    ))
}

/// Each recipe as its row shows it, and the sentences of the sheet, in the order of the recipes.
fn rows_of(recipes: &[RecipeOnTheSheet]) -> (Vec<ProductLabelsOfARecipeShown>, Vec<String>) {
    let shown = (recipes.iter())
        .map(|recipe| ProductLabelsOfARecipeShown {
            recipe_id: recipe.id,
            labels: recipe.labels,
            shown: match recipe.fit {
                Fit::Whole => None,
                Fit::Short => Some(WITH_THE_SHORT_DECLARATION.to_string()),
                Fit::Never => Some(DOES_NOT_FIT.to_string()),
            },
            does_not_fit: recipe.fit == Fit::Never,
        })
        .collect();
    let said = recipes
        .iter()
        .flat_map(|recipe| recipe.said.clone())
        .collect();
    (shown, said)
}

/// The product labels of the recipes given, written as `product_labels_inner` writes them and
/// held as a document for "Imprimer" and "Enregistrer en PDF", none held while no label is on the
/// sheet; the sheet asked, counted from 1, the last when there are fewer, drawn by `pages` with its
/// cuts for the preview, none when it could not be.
#[allow(
    clippy::too_many_arguments,
    reason = "the ports, the documents held, the pages drawn and the three choices of the sheet"
)]
pub async fn write_product_labels_inner<LC, LA, V, P, E>(
    labelling: LabellingPorts<'_, LC, LA>,
    venue: &V,
    station_time: &dyn StationTime,
    documents: &WrittenDocuments,
    pages: &P,
    recipes: &[ProductLabelsOfARecipe],
    made: Option<&str>,
    sheet: u32,
) -> Result<ProductLabelsWritten, ErrorDto>
where
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    V: VenueReading<Error = E>,
    P: InvoicePages,
    E: Display,
{
    let sheets = sheets_of(labelling, venue, station_time, recipes, made).await?;
    let shown = sheet.clamp(1, sheets.sheets);
    let preview = pages
        .page_of(&sheets.outlined, usize::try_from(shown).unwrap_or(1))
        .await
        .map(|drawn| PagePicture {
            media_type: "image/png".to_string(),
            base64: BASE64.encode(drawn.png),
        });
    let (rows, said) = rows_of(&sheets.recipes);
    let document = (sheets.labels > 0).then(|| {
        documents
            .hold(WrittenDocument {
                file_name: format!("{TITLE}.pdf"),
                pdf: sheets.pdf,
            })
            .to_string()
    });
    Ok(ProductLabelsWritten {
        document,
        preview,
        sheet: shown,
        sheets: sheets.sheets,
        page_shown: PRODUCT_LABELS.shown(),
        count_shown: PRODUCT_LABELS.count_shown(sheets.labels),
        made_shown: shown_day(&sheets.made),
        recipes: rows,
        said,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_product_labels_are_three_by_seven_from_0_45_mm_at_the_top() {
        let places: Vec<(u32, u32)> = (0..21).map(|at| PRODUCT_LABELS.place_of(at)).collect();
        assert_eq!(&places[..4], [(0, 45), (7000, 45), (14_000, 45), (0, 4275)]);
        assert_eq!(places[20], (14_000, 45 + 6 * 4230));
        assert_eq!(
            PRODUCT_LABELS.shown(),
            "A4, 21 \u{E9}tiquettes de 70 \u{D7} 42,3 mm"
        );
        assert_eq!(PRODUCT_LABELS.count_shown(21), "21 sur 21");
        assert_eq!(PRODUCT_LABELS.count_shown(36), "36 sur 42, 2 feuilles");
    }

    #[test]
    fn a_batch_gives_its_whole_pieces_and_a_mass_one_label() {
        use comptoir_kernel::{Quantity, Ratio, Unit};
        assert_eq!(pieces_of(&Quantity::of(Ratio::from(12), Unit::Piece)), 12);
        assert_eq!(pieces_of(&Quantity::of(Ratio::of(25, 2), Unit::Piece)), 12);
        assert_eq!(pieces_of(&Quantity::of(Ratio::from(1), Unit::Kilogram)), 1);
    }
}

/// The command of the window on the database of the station, the sheet drawn by `sips`.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_labelling::LabellingPorts;
    use comptoir_sqlite::Database;
    use tauri::State;

    use crate::assistant::SipsPages;
    use crate::contract::{ErrorDto, ProductLabelsOfARecipe, ProductLabelsWritten};
    use crate::labelling::LabellingOnSqlite;
    use crate::printing::WrittenDocuments;
    use crate::purchasing::Purchasing;

    /// The product labels of the recipes given written, made on the day typed, held for
    /// "Imprimer" and "Enregistrer en PDF", the sheet asked drawn.
    #[tauri::command]
    #[specta::specta]
    pub async fn write_product_labels(
        purchasing: State<'_, Purchasing>,
        database: State<'_, Database>,
        documents: State<'_, WrittenDocuments>,
        labels: Vec<ProductLabelsOfARecipe>,
        made: Option<String>,
        sheet: u32,
    ) -> Result<ProductLabelsWritten, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        super::write_product_labels_inner(
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.unit,
            purchasing.station_time,
            documents.inner(),
            &SipsPages::default(),
            &labels,
            made.as_deref(),
            sheet,
        )
        .await
    }
}
