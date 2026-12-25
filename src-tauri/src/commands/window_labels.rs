//! The window labels (CPT-26.11), the format "Étiquettes vitrine" of the sheet "Imprimer" of the
//! tab Étiquette (`AL-imprimer-vitrine`, `AL-R-ajouter`, `AL-R-vitrine`): the name and the
//! allergens of a product next to it, as R412-11 and R412-13 1° of the Code de la consommation ask
//! for a food sold non-prepacked. Eight labels of 105 × 74 mm to an A4 sheet, two by four, no side
//! margin, 0,5 mm at the top (AL, choice 25), each placed to the tenth of a millimetre; the
//! recipes in the order given, each with its number of labels, a sheet after the other once one is
//! full, from its first label (choice 31). A label gives the badge and the name of the recipe,
//! "Contient" with each allergen by its icon and its name as Annex II names it, gluten with its
//! cereals and fruits à coque with their nuts, and "Peut contenir" with the traces, without date
//! lines (choices 10, 27; "The reading of the Code de la consommation and of Annex V", 1); never
//! what a recipe does not contain (2). A recipe incomplete prints what is known, the sheet saying
//! what misses (choice 12). Typst lays the sheets out (`window_labels.typ`, `comptoir-typeset`);
//! the core holds the PDF as a document for "Imprimer" and "Enregistrer en PDF" (CPT-26.20), and
//! draws the sheet asked, its cuts marked, for the preview.

use std::fmt::Display;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_icons::IconKey;
use comptoir_kernel::{StationTime, joined_in_french};
use comptoir_labelling::{ArticleFactsToLabel, CompositionsToLabel, LabellingPorts};
use comptoir_recipes::{RecipeAndWhatItHoldsReading, list_categories, read_recipe};
use comptoir_typeset::{Date, Image, typeset};
use serde_json::{Value, json};

use super::InvoicePages;
use super::allergen_poster::{
    RECIPE_WITHOUT_ITS_ICON, RING, channels_of, hex_of, hue_of, icon_of, over,
};
use super::categories::category_of;
use super::recipe_label::{drawn, lowered, unknown_recipe};
use super::recipes::unknown_read;
use crate::contract::{ErrorDto, PagePicture, WindowLabelsOfARecipe, WindowLabelsWritten};
use crate::labelling::ReadOnce;
use crate::printing::{WrittenDocument, WrittenDocuments};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// The source of the sheets, which reads its data as `sys.inputs`.
const SOURCE: &str = include_str!("window_labels.typ");

/// The name of the document, and of the file the save dialog proposes.
const TITLE: &str = "\u{C9}tiquettes vitrine";

/// The labels of a recipe the sheet takes, at most.
const LABELS: std::ops::RangeInclusive<u32> = 1..=99;

/// What a number of labels outside them is refused with.
const LABELS_MESSAGE: &str = "De 1 \u{E0} 99 \u{E9}tiquettes par recette.";

/// The inks of a label (`winLabel` of `screens-al.mjs`): the text and the pills, the kickers, the
/// dashes of a trace; and the cuts of the preview, of a place filled and of a place left.
const INK: &str = "#231626";
const KICKER: &str = "#5e4c5b";
const CUT: &str = "#d8cfd5";
const EMPTY_CUT: &str = "#ece6ea";

/// A sheet of labels in tenths of a millimetre: its paper, the size of a label, where the first
/// is, and how many go across and down. One change here moves every label of the format, as Bram's
/// own sheets will ask (AL, choice 25, an open point of `questions.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabelSheet {
    pub paper: (u32, u32),
    pub label: (u32, u32),
    pub first: (u32, u32),
    pub across: u32,
    pub down: u32,
}

/// The window labels: 105 × 74 mm, two by four on an A4 sheet, no side margin, 0,5 mm at the top
/// (AL, choice 25), until Bram names his sheet.
pub const WINDOW_LABELS: LabelSheet = LabelSheet {
    paper: (2100, 2970),
    label: (1050, 740),
    first: (0, 5),
    across: 2,
    down: 4,
};

impl LabelSheet {
    /// How many labels a sheet holds.
    pub const fn per_sheet(&self) -> u32 {
        self.across * self.down
    }

    /// Where the label at `at` on its sheet is, its left and its top, in tenths of a millimetre:
    /// a line after the other, from the left.
    pub const fn place_of(&self, at: u32) -> (u32, u32) {
        (
            self.first.0 + (at % self.across) * self.label.0,
            self.first.1 + (at / self.across) * self.label.1,
        )
    }

    /// What a sheet is, under its preview: `A4, 8 étiquettes de 105 × 74 mm`.
    fn shown(&self) -> String {
        format!(
            "A4, {} \u{E9}tiquettes de {} \u{D7} {} mm",
            self.per_sheet(),
            millimetres(self.label.0),
            millimetres(self.label.1)
        )
    }

    /// How many sheets the labels take, one at least.
    fn sheets_for(&self, labels: u32) -> u32 {
        labels.div_ceil(self.per_sheet()).max(1)
    }

    /// How many labels are on the sheets, of how many places: `8 sur 8`, `12 sur 16, 2 feuilles`.
    fn count_shown(&self, labels: u32) -> String {
        let sheets = self.sheets_for(labels);
        let places = sheets * self.per_sheet();
        if sheets == 1 {
            format!("{labels} sur {places}")
        } else {
            format!("{labels} sur {places}, {sheets} feuilles")
        }
    }
}

/// A length in tenths of a millimetre, in millimetres as French writes them: `105`, `42,3`.
fn millimetres(tenths: u32) -> String {
    match tenths % 10 {
        0 => (tenths / 10).to_string(),
        tenth => format!("{},{tenth}", tenths / 10),
    }
}

/// What the sheet says before printing of a recipe: the articles whose allergens are not typed,
/// its labels printing what is known (AL, choice 12); or, complete with no allergen and no trace,
/// that its labels print none; nothing otherwise.
fn said_of(name: &str, allergens: &comptoir_labelling::RecipeAllergens) -> Option<String> {
    if allergens.to_complete.is_empty() {
        return (allergens.contained.is_empty() && allergens.traces.is_empty()).then(|| {
            format!(
                "{name}\u{A0}: aucun allerg\u{E8}ne n'est tir\u{E9} de ses composants, ses \u{E9}tiquettes n'en impriment aucun."
            )
        });
    }
    let names: Vec<String> = (allergens.to_complete.iter())
        .map(|article| lowered(&article.name))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    Some(format!(
        "{name}\u{A0}: {}, allerg\u{E8}nes pas saisis. Ses \u{E9}tiquettes impriment ce qui est connu.",
        joined_in_french(&names)
    ))
}

/// A recipe of the sheet, read: its name, its badge as the page draws it, its allergens and its
/// traces each with the image of its icon, and what the sheet says of it.
struct RecipeOnTheSheet {
    name: String,
    labels: u32,
    badge: Value,
    badge_svg: Option<String>,
    contained: Vec<Value>,
    traces: Vec<Value>,
    keys: Vec<&'static str>,
    said: Option<String>,
}

/// The name of the image of the icon of an allergen.
fn image_of(key: &str) -> String {
    format!("allergene-{key}.svg")
}

/// The name of the image of the badge of the recipe at `at`.
fn badge_image(at: usize) -> String {
    format!("badge-{at}.svg")
}

/// The recipe read from Recipes and its allergens through the labelling; refused `unknown_recipe`
/// for a recipe the station does not have.
async fn read_on_the_sheet<U, I, R, S, A, C, LC, LA, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    once: &ReadOnce<'_, LC, LA>,
    categories: &[comptoir_recipes::Category],
    asked: WindowLabelsOfARecipe,
    at: usize,
) -> Result<RecipeOnTheSheet, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let id = asked.recipe_id;
    let recipe = read_recipe(&ports.recipe_reading, id.into())
        .await
        .map_err(ErrorDto::database)?
        .map_err(unknown_read)?;
    let drawn = drawn(once, id).await?.ok_or_else(|| unknown_recipe(id))?;
    let allergens = &drawn.allergens;
    let category = recipe.category_id.and_then(|id| {
        (categories.iter())
            .find(|category| category.id() == id)
            .map(category_of)
    });
    let (soft, ink) = hue_of(category.as_ref().map(|category| category.colour));
    let badge_svg = IconKey::of(recipe.icon.name())
        .or_else(|| IconKey::of(RECIPE_WITHOUT_ITS_ICON))
        .map(|icon| icon.svg(ink));
    let name = recipe.name.value().to_string();
    let mut keys = Vec::new();
    let contained = (allergens.contained.iter())
        .map(|one| {
            let key = one.allergen.allergen.key();
            keys.push(key);
            json!({ "name": one.allergen.named(), "icon": image_of(key) })
        })
        .collect();
    let traces = (allergens.traces.iter())
        .map(|one| {
            let key = one.allergen.key();
            keys.push(key);
            json!({ "name": one.allergen.name(), "icon": image_of(key) })
        })
        .collect();
    Ok(RecipeOnTheSheet {
        said: said_of(&name, allergens),
        name,
        labels: asked.labels,
        badge: json!({
            "soft": soft,
            "ring": hex_of(over(channels_of(soft), RING)),
            "icon": badge_svg.as_ref().map(|_| badge_image(at)),
        }),
        badge_svg,
        contained,
        traces,
        keys,
    })
}

/// The sheets of window labels of the recipes given, in their order, each with its number of
/// labels, as a PDF; and the same sheets with their cuts marked, for the preview. Dated the day at
/// the station, the same recipes give the same bytes that day.
struct Sheets {
    pdf: Vec<u8>,
    outlined: Vec<u8>,
    sheets: u32,
    labels: u32,
    said: Option<String>,
}

/// The sheets written, as `Sheets` says; refused `invalid_input` on `labels` for a recipe of fewer
/// than 1 or more than 99 labels, `unknown_recipe` for a recipe the station does not have.
async fn sheets_of<U, I, R, S, A, C, LC, LA, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    station_time: &dyn StationTime,
    recipes: &[WindowLabelsOfARecipe],
) -> Result<Sheets, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    if recipes
        .iter()
        .any(|recipe| !LABELS.contains(&recipe.labels))
    {
        return Err(ErrorDto::invalid_input("labels", LABELS_MESSAGE));
    }
    let categories = list_categories(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    let once = ReadOnce::over(labelling.compositions, labelling.articles);
    let mut read = Vec::with_capacity(recipes.len());
    for (at, asked) in recipes.iter().enumerate() {
        read.push(read_on_the_sheet(ports, &once, &categories, *asked, at).await?);
    }

    let format = WINDOW_LABELS;
    let mut labels = Vec::new();
    let mut count: u32 = 0;
    for (at, recipe) in read.iter().enumerate() {
        for _ in 0..recipe.labels {
            let on_its_sheet = count % format.per_sheet();
            let (x, y) = format.place_of(on_its_sheet);
            labels.push(json!({
                "sheet": count / format.per_sheet(),
                "x": x,
                "y": y,
                "width": format.label.0,
                "height": format.label.1,
                "name": recipe.name,
                "badge": at,
                "contained": recipe.contained,
                "traces": recipe.traces,
            }));
            count += 1;
        }
    }
    let sheets = format.sheets_for(count);
    let places: Vec<Value> = (0..format.per_sheet())
        .map(|at| {
            let (x, y) = format.place_of(at);
            json!({ "x": x, "y": y, "width": format.label.0, "height": format.label.1 })
        })
        .collect();
    let data = |outlined: bool| {
        json!({
            "title": TITLE,
            "outlined": outlined,
            "paper": { "width": format.paper.0, "height": format.paper.1 },
            "sheets": sheets,
            "places": places,
            "labels": labels,
            "badges": read.iter().map(|recipe| recipe.badge.clone()).collect::<Vec<_>>(),
            "colours": {
                "ink": INK,
                "kicker": KICKER,
                "trace": KICKER,
                "cut": CUT,
                "empty-cut": EMPTY_CUT,
            },
        })
    };

    let mut keys: Vec<&str> = read.iter().flat_map(|recipe| recipe.keys.clone()).collect();
    keys.sort_unstable();
    keys.dedup();
    let icons: Vec<(String, String)> = (keys.iter())
        .map(|key| (image_of(key), icon_of(key).svg(INK)))
        .collect();
    let badges: Vec<(String, &String)> = (read.iter().enumerate())
        .filter_map(|(at, recipe)| recipe.badge_svg.as_ref().map(|svg| (badge_image(at), svg)))
        .collect();
    let images: Vec<Image<'_>> = (icons.iter())
        .map(|(name, svg)| (name, svg))
        .chain(badges.iter().map(|(name, svg)| (name, *svg)))
        .map(|(name, svg)| Image {
            name,
            bytes: svg.as_bytes(),
        })
        .collect();
    let today = station_time.today();
    let date = Date::new(
        today.year(),
        u8::try_from(today.month()).unwrap_or(1),
        u8::try_from(today.day()).unwrap_or(1),
    )
    .ok_or_else(|| ErrorDto::database("the day at the station is no date".to_string()))?;
    let write = |outlined: bool| {
        let data = data(outlined);
        let Value::Object(data) = data else {
            unreachable!("the data of the sheets is an object")
        };
        typeset(SOURCE, &data, &images, date).map_err(|e| ErrorDto::database(e.to_string()))
    };
    let said: Vec<String> = read
        .iter()
        .filter_map(|recipe| recipe.said.clone())
        .collect();
    Ok(Sheets {
        pdf: write(false)?,
        outlined: write(true)?,
        sheets,
        labels: count,
        said: (!said.is_empty()).then(|| said.join(" ")),
    })
}

/// The window labels of the recipes given, as their PDF and the name of its file, and what the
/// sheet says before printing; refused as `sheets_of` refuses.
pub async fn window_labels_inner<U, I, R, S, A, C, LC, LA, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    station_time: &dyn StationTime,
    recipes: &[WindowLabelsOfARecipe],
) -> Result<(WrittenDocument, Option<String>), ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let sheets = sheets_of(ports, labelling, station_time, recipes).await?;
    Ok((
        WrittenDocument {
            file_name: format!("{TITLE}.pdf"),
            pdf: sheets.pdf,
        },
        sheets.said,
    ))
}

/// The window labels of the recipes given, written as `window_labels_inner` writes them and held
/// as a document for "Imprimer" and "Enregistrer en PDF", none held while no label is on the
/// sheet; the sheet asked, counted from 1, the last when there are fewer, drawn by `pages` with its
/// cuts for the preview, none when it could not be.
pub async fn write_window_labels_inner<U, I, R, S, A, C, LC, LA, P, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    station_time: &dyn StationTime,
    documents: &WrittenDocuments,
    pages: &P,
    recipes: &[WindowLabelsOfARecipe],
    sheet: u32,
) -> Result<WindowLabelsWritten, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    P: InvoicePages,
    E: Display,
{
    let sheets = sheets_of(ports, labelling, station_time, recipes).await?;
    let shown = sheet.clamp(1, sheets.sheets);
    let preview = pages
        .page_of(&sheets.outlined, usize::try_from(shown).unwrap_or(1))
        .await
        .map(|drawn| PagePicture {
            media_type: "image/png".to_string(),
            base64: BASE64.encode(drawn.png),
        });
    let document = (sheets.labels > 0).then(|| {
        documents
            .hold(WrittenDocument {
                file_name: format!("{TITLE}.pdf"),
                pdf: sheets.pdf,
            })
            .to_string()
    });
    Ok(WindowLabelsWritten {
        document,
        preview,
        sheet: shown,
        sheets: sheets.sheets,
        page_shown: WINDOW_LABELS.shown(),
        count_shown: WINDOW_LABELS.count_shown(sheets.labels),
        said: sheets.said,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_labels_are_two_by_four_from_half_a_millimetre_at_the_top() {
        let places: Vec<(u32, u32)> = (0..8).map(|at| WINDOW_LABELS.place_of(at)).collect();
        assert_eq!(
            places,
            [
                (0, 5),
                (1050, 5),
                (0, 745),
                (1050, 745),
                (0, 1485),
                (1050, 1485),
                (0, 2225),
                (1050, 2225)
            ]
        );
        assert_eq!(
            WINDOW_LABELS.shown(),
            "A4, 8 \u{E9}tiquettes de 105 \u{D7} 74 mm"
        );
    }

    #[test]
    fn the_count_says_the_labels_of_the_places_and_the_sheets_beyond_one() {
        assert_eq!(WINDOW_LABELS.count_shown(0), "0 sur 8");
        assert_eq!(WINDOW_LABELS.count_shown(1), "1 sur 8");
        assert_eq!(WINDOW_LABELS.count_shown(8), "8 sur 8");
        assert_eq!(WINDOW_LABELS.count_shown(12), "12 sur 16, 2 feuilles");
        assert_eq!(WINDOW_LABELS.count_shown(17), "17 sur 24, 3 feuilles");
    }

    #[test]
    fn a_length_is_written_in_millimetres_as_french_writes_them() {
        assert_eq!(millimetres(1050), "105");
        assert_eq!(millimetres(423), "42,3");
    }
}

/// The command of the window on the database of the station, the sheet drawn by `sips`.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_labelling::LabellingPorts;
    use comptoir_sqlite::Database;
    use tauri::State;

    use crate::assistant::SipsPages;
    use crate::contract::{ErrorDto, WindowLabelsOfARecipe, WindowLabelsWritten};
    use crate::labelling::LabellingOnSqlite;
    use crate::printing::WrittenDocuments;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;

    /// The window labels of the recipes given written, held for "Imprimer" and "Enregistrer en
    /// PDF", the sheet asked drawn.
    #[tauri::command]
    #[specta::specta]
    pub async fn write_window_labels(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        database: State<'_, Database>,
        documents: State<'_, WrittenDocuments>,
        labels: Vec<WindowLabelsOfARecipe>,
        sheet: u32,
    ) -> Result<WindowLabelsWritten, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        super::write_window_labels_inner(
            &recipes.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.station_time,
            documents.inner(),
            &SipsPages::default(),
            &labels,
            sheet,
        )
        .await
    }
}
