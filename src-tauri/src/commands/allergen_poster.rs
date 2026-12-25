//! The poster of the allergens of a recipe (CPT-26.10), the first format of the sheet "Imprimer" of
//! its tab Étiquette (`AL-R-affiche`, `AL-R-affiche-traces`): one A4 page, the page "Impression"
//! draws it (`print.mjs`, `poster`), put up where the room sees it as the written information of
//! R412-14 1° of the Code de la consommation. The venue and "Allergènes" at the top, the recipe's
//! badge, category and name, "Contient" with each allergen in a large box with its icon, its name
//! with its cereals or its nuts and what brings it, "Peut contenir" with the traces in dashed boxes,
//! and the foot, "à jour du" and "Imprimée le". What a recipe does not contain is never printed,
//! the recipe complete or not (decisions.md, "The reading of the Code de la consommation and of
//! Annex V", 2); a recipe incomplete prints what is known, the sheet saying what misses (AL,
//! choice 12). In colour or in greys alone, every colour having a second sign beside it (AL,
//! choice 34). Typst lays the page out (`allergen_poster.typ`, `comptoir-typeset`), the icons drawn
//! from the catalogue; the core holds the PDF as a document for "Imprimer" and "Enregistrer en PDF"
//! (CPT-26.20), and draws its page for the preview.

use std::fmt::Display;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_icons::IconKey;
use comptoir_kernel::{StationTime, joined_in_french, said_day};
use comptoir_labelling::{
    ArticleFactsToLabel, CompositionsToLabel, LabellingPorts, RecipeAllergens,
};
use comptoir_profitability::VenueReading;
use comptoir_recipes::{RecipeAndWhatItHoldsReading, list_categories, read_recipe};
use comptoir_typeset::{Date, Image, typeset};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::InvoicePages;
use super::categories::category_of;
use super::recipe_label::{drawn, lowered, unknown_recipe};
use super::recipes::unknown_read;
use super::venue::venue_name_of;
use crate::contract::{CategoryColour, ErrorDto, PagePicture, PosterWritten, PrintColour};
use crate::labelling::ReadOnce;
use crate::printing::{WrittenDocument, WrittenDocuments};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// The source of the poster, which reads its data as `sys.inputs`.
const SOURCE: &str = include_str!("allergen_poster.typ");

/// What the page of the poster is, under its preview.
const PAGE_SHOWN: &str = "A4, une recette par page";

/// The name of the image of the badge of the recipe.
const BADGE: &str = "badge.svg";

/// The icon of a recipe whose own is not in the catalogue, as the interface draws it.
pub(super) const RECIPE_WITHOUT_ITS_ICON: &str = "chef-hat";

/// The inks of the page "Impression" (`print.mjs`): the text, the boxes and the marks, the
/// kickers, the muted text and the rule of the foot.
pub(super) const INK: &str = "#231626";
pub(super) const FRAME: &str = "#3a1f3d";
pub(super) const KICKER: &str = "#6b5868";
pub(super) const MUTED: &str = "#5e4c5b";
pub(super) const RULE: &str = "#d9cbd2";

/// The ring a badge is drawn with on paper: the text's ink at 14 %, over its ground.
pub(super) const RING: ([u8; 3], f64) = ([0x23, 0x16, 0x26], 0.14);

/// The ground and the ink of a badge of each colour of a category, the light ones of the tokens of
/// the application (`packages/ui/src/tokens.css`, `--hue-<colour>-soft` and `--hue-<colour>-ink`);
/// a recipe in no category is in grey, as the interface draws it.
pub(super) fn hue_of(colour: Option<CategoryColour>) -> (&'static str, &'static str) {
    match colour {
        Some(CategoryColour::Amber) => ("#f9e9d1", "#9f6c1f"),
        Some(CategoryColour::Gold) => ("#f7eeca", "#987d0b"),
        Some(CategoryColour::Copper) => ("#f1e2d4", "#86552b"),
        Some(CategoryColour::Rose) => ("#f7dae2", "#983d55"),
        Some(CategoryColour::Lavender) => ("#e5e1f3", "#61548d"),
        Some(CategoryColour::Green) => ("#d8e9e1", "#376d54"),
        Some(CategoryColour::Blue) => ("#dce4f4", "#435e91"),
        Some(CategoryColour::Slate) => ("#e2dee6", "#554a64"),
        None => ("#e5e5e5", "#616161"),
    }
}

/// The three channels of a colour written `#rrggbb`.
pub(super) fn channels_of(hex: &str) -> [u8; 3] {
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or(0);
    [channel(1), channel(3), channel(5)]
}

/// A colour written `#rrggbb`.
pub(super) fn hex_of([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// A channel of a colour rounded half up from its value on 0 to 255.
fn rounded(value: f64) -> u8 {
    // A value on 0 to 255, rounded: it fits a byte.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let channel = value.round().clamp(0.0, 255.0) as u8;
    channel
}

/// The colour of `ink` at `share` over `ground`.
pub(super) fn over(ground: [u8; 3], (ink, share): ([u8; 3], f64)) -> [u8; 3] {
    let mixed =
        |at: usize| rounded(f64::from(ground[at]) * (1.0 - share) + f64::from(ink[at]) * share);
    [mixed(0), mixed(1), mixed(2)]
}

/// The grey a colour prints as in black and white: its luminance, as the page "Impression" draws it
/// (CSS `grayscale(1)`, the weights of Rec. 709 on the channels of sRGB).
fn grey_of(colour: [u8; 3]) -> [u8; 3] {
    let [red, green, blue] = colour.map(f64::from);
    let grey = rounded(0.2126 * red + 0.7152 * green + 0.0722 * blue);
    [grey, grey, grey]
}

/// The colours of the page, in colour or in greys alone.
pub(super) struct Inks {
    pub(super) colour: PrintColour,
}

impl Inks {
    /// A colour of the page as this print takes it, written `#rrggbb`.
    pub(super) fn of(&self, colour: [u8; 3]) -> String {
        match self.colour {
            PrintColour::Colour => hex_of(colour),
            PrintColour::BlackAndWhite => hex_of(grey_of(colour)),
        }
    }

    pub(super) fn of_hex(&self, hex: &str) -> String {
        self.of(channels_of(hex))
    }
}

/// The French word of a number of allergens, from one to fourteen, as a sentence writes it.
pub(super) fn in_words(count: usize) -> String {
    const WORDS: [&str; 14] = [
        "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
        "douze", "treize", "quatorze",
    ];
    count
        .checked_sub(1)
        .and_then(|at| WORDS.get(at))
        .map_or_else(|| count.to_string(), |word| (*word).to_string())
}

/// What the sheet says before printing: for each article whose allergens are not typed, its name
/// and what it misses, then what the poster prints, the allergens known (AL, choice 12); for a
/// recipe complete with none, that the poster prints none; nothing otherwise.
fn said_of(allergens: &RecipeAllergens) -> Option<String> {
    let known = allergens.contained.len();
    if allergens.to_complete.is_empty() {
        return (known == 0 && allergens.traces.is_empty()).then(|| {
            "Aucun allerg\u{E8}ne n'est tir\u{E9} de ses composants\u{A0}: l'affiche n'en imprime aucun."
                .to_string()
        });
    }
    let names: Vec<&str> = (allergens.to_complete.iter())
        .map(|article| article.name.as_str())
        .collect();
    let prints = match known {
        0 => "L'affiche n'imprime aucun allergène.".to_string(),
        1 => "L'affiche imprime le seul allergène connu.".to_string(),
        known => format!(
            "L'affiche imprime les {} allergènes connus.",
            in_words(known)
        ),
    };
    Some(format!(
        "{}, allergènes pas saisis. {prints}",
        joined_in_french(&names)
    ))
}

/// The name of the file the save dialog proposes: `Allergènes, Tartelette citron meringuée.pdf`,
/// a character a file name cannot hold replaced by a dash.
fn file_name_of(recipe: &str) -> String {
    let name: String = format!("Allerg\u{E8}nes, {recipe}")
        .chars()
        .map(|c| {
            if matches!(c, '/' | ':' | '\\') {
                '-'
            } else {
                c
            }
        })
        .collect();
    format!("{name}.pdf")
}

/// An allergen or a trace on the poster: its name, what brings it and the image of its icon.
struct Entry {
    name: String,
    brought: String,
    image: String,
    svg: String,
}

impl Entry {
    fn json(&self) -> Value {
        json!({ "name": self.name, "brought": self.brought, "icon": self.image })
    }
}

/// The poster of the recipe, as its PDF, the name of its file and what the sheet says before
/// printing; dated the day at the station, the same recipe gives the same bytes that day. Refused
/// `unknown_recipe` for a recipe the station does not have.
pub async fn allergen_poster_inner<U, I, R, S, A, C, LC, LA, V, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    venue: &V,
    station_time: &dyn StationTime,
    id: Uuid,
    colour: PrintColour,
) -> Result<(WrittenDocument, Option<String>), ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    V: VenueReading<Error = E>,
    E: Display,
{
    let recipe = read_recipe(&ports.recipe_reading, id.into())
        .await
        .map_err(ErrorDto::database)?
        .map_err(unknown_read)?;
    let categories = list_categories(ports.unit)
        .await
        .map_err(ErrorDto::database)?;
    let category = recipe.category_id.and_then(|id| {
        (categories.iter())
            .find(|category| category.id() == id)
            .map(category_of)
    });
    let once = ReadOnce::over(labelling.compositions, labelling.articles);
    let drawn = drawn(&once, id).await?.ok_or_else(|| unknown_recipe(id))?;
    let allergens = &drawn.allergens;
    let name = recipe.name.value().to_string();
    let venue_name = venue_name_of(venue).await?;
    let today = station_time.today();
    let inks = Inks { colour };

    let mark = inks.of_hex("#ffffff");
    let frame = inks.of_hex(FRAME);
    let contained: Vec<Entry> = (allergens.contained.iter())
        .map(|one| {
            let key = one.allergen.allergen.key();
            Entry {
                name: one.allergen.named(),
                brought: one.brought_by.components_written.clone(),
                image: format!("contient-{key}.svg"),
                svg: icon_of(key).svg(&mark),
            }
        })
        .collect();
    let traces: Vec<Entry> = (allergens.traces.iter())
        .map(|one| {
            let key = one.allergen.key();
            Entry {
                name: one.allergen.name().to_string(),
                brought: format!(
                    "traces possibles, {}",
                    lowered(&one.brought_by.components_written)
                ),
                image: format!("peut-contenir-{key}.svg"),
                svg: icon_of(key).svg(&frame),
            }
        })
        .collect();

    let (soft, ink) = hue_of(category.as_ref().map(|category| category.colour));
    let badge_icon =
        IconKey::of(recipe.icon.name()).or_else(|| IconKey::of(RECIPE_WITHOUT_ITS_ICON));
    let badge_svg = badge_icon.map(|icon| icon.svg(&inks.of_hex(ink)));

    let foot = {
        let what = format!("allerg\u{E8}nes de {name}");
        let mut foot = match &venue_name {
            Some(venue) => format!("{venue}, {what}"),
            None => with_a_capital(&what),
        };
        if let Some(day) = allergens.up_to_date() {
            foot.push_str(", ");
            foot.push_str(&day);
        }
        foot
    };
    let mut data = Map::new();
    data.insert(
        "title".to_string(),
        json!(format!("Allerg\u{E8}nes, {name}")),
    );
    data.insert(
        "venue".to_string(),
        json!(venue_name.clone().unwrap_or_default()),
    );
    data.insert(
        "category".to_string(),
        json!(
            category
                .as_ref()
                .map(|category| category.name.clone())
                .unwrap_or_default()
        ),
    );
    data.insert("name".to_string(), json!(name));
    data.insert(
        "badge".to_string(),
        json!({
            "soft": inks.of_hex(soft),
            "ring": inks.of(over(channels_of(soft), RING)),
            "icon": badge_svg.as_ref().map(|_| BADGE),
        }),
    );
    data.insert(
        "contained".to_string(),
        Value::Array(contained.iter().map(Entry::json).collect()),
    );
    data.insert(
        "traces".to_string(),
        Value::Array(traces.iter().map(Entry::json).collect()),
    );
    data.insert("foot".to_string(), json!(foot));
    data.insert(
        "printed".to_string(),
        json!(format!("Imprim\u{E9}e le {}", said_day(&today))),
    );
    data.insert(
        "colours".to_string(),
        json!({
            "ink": inks.of_hex(INK),
            "frame": frame,
            "kicker": inks.of_hex(KICKER),
            "muted": inks.of_hex(MUTED),
            "rule": inks.of_hex(RULE),
        }),
    );

    let mut images: Vec<Image<'_>> = (contained.iter().chain(traces.iter()))
        .map(|entry| Image {
            name: &entry.image,
            bytes: entry.svg.as_bytes(),
        })
        .collect();
    if let Some(svg) = &badge_svg {
        images.push(Image {
            name: BADGE,
            bytes: svg.as_bytes(),
        });
    }
    let date = Date::new(
        today.year(),
        u8::try_from(today.month()).unwrap_or(1),
        u8::try_from(today.day()).unwrap_or(1),
    )
    .ok_or_else(|| ErrorDto::database("the day at the station is no date".to_string()))?;
    let pdf =
        typeset(SOURCE, &data, &images, date).map_err(|e| ErrorDto::database(e.to_string()))?;
    Ok((
        WrittenDocument {
            file_name: file_name_of(recipe.name.value()),
            pdf,
        },
        said_of(allergens),
    ))
}

/// The icon of an allergen of the catalogue, by the key both contexts list the fourteen under.
pub(super) fn icon_of(key: &str) -> IconKey {
    comptoir_purchasing::Allergen::of_key(key)
        .unwrap_or_else(|| panic!("Purchasing knows no allergen {key}"))
        .icon()
}

/// A line with its first letter a capital: `Allergènes de Tartelette citron meringuée`.
fn with_a_capital(line: &str) -> String {
    let mut letters = line.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// The poster of the recipe written, as `allergen_poster_inner` writes it, and held as a document
/// for "Imprimer" and "Enregistrer en PDF"; its page drawn by `pages` for the preview, none when
/// it could not be.
#[allow(
    clippy::too_many_arguments,
    reason = "the ports of the three contexts it reads"
)]
pub async fn write_allergen_poster_inner<U, I, R, S, A, C, LC, LA, V, P, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    venue: &V,
    station_time: &dyn StationTime,
    documents: &WrittenDocuments,
    pages: &P,
    id: Uuid,
    colour: PrintColour,
) -> Result<PosterWritten, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    V: VenueReading<Error = E>,
    P: InvoicePages,
    E: Display,
{
    let (document, said) =
        allergen_poster_inner(ports, labelling, venue, station_time, id, colour).await?;
    let preview = pages
        .page_of(&document.pdf, 1)
        .await
        .map(|drawn| PagePicture {
            media_type: "image/png".to_string(),
            base64: BASE64.encode(drawn.png),
        });
    let held = documents.hold(document);
    Ok(PosterWritten {
        document: held.to_string(),
        preview,
        page_shown: PAGE_SHOWN.to_string(),
        said,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The light value of a token of the application, as `tokens.css` writes it first.
    fn token(name: &str) -> String {
        const TOKENS: &str = include_str!("../../../packages/ui/src/tokens.css");
        let start = format!("--{name}: ");
        let line = (TOKENS.lines())
            .find_map(|line| line.trim().strip_prefix(start.as_str()))
            .unwrap_or_else(|| panic!("tokens.css has no {name}"));
        line.trim_end_matches(';').to_string()
    }

    #[test]
    fn the_badge_of_each_colour_takes_the_light_tokens_of_the_application() {
        let colours = [
            (Some(CategoryColour::Amber), "amber"),
            (Some(CategoryColour::Gold), "gold"),
            (Some(CategoryColour::Copper), "copper"),
            (Some(CategoryColour::Rose), "rose"),
            (Some(CategoryColour::Lavender), "lavender"),
            (Some(CategoryColour::Green), "green"),
            (Some(CategoryColour::Blue), "blue"),
            (Some(CategoryColour::Slate), "slate"),
            (None, "grey"),
        ];
        for (colour, name) in colours {
            let (soft, ink) = hue_of(colour);
            assert_eq!(soft, token(&format!("hue-{name}-soft")), "{name}");
            assert_eq!(ink, token(&format!("hue-{name}-ink")), "{name}");
        }
    }

    #[test]
    fn black_and_white_prints_each_colour_as_its_luminance() {
        let inks = Inks {
            colour: PrintColour::BlackAndWhite,
        };
        assert_eq!(inks.of_hex(FRAME), "#272727");
        assert_eq!(inks.of_hex("#ffffff"), "#ffffff");
        let colour = Inks {
            colour: PrintColour::Colour,
        };
        assert_eq!(colour.of_hex(FRAME), FRAME);
    }

    #[test]
    fn the_file_proposed_is_named_after_the_recipe_without_a_slash() {
        assert_eq!(
            file_name_of("Tartelette citron meringu\u{E9}e"),
            "Allerg\u{E8}nes, Tartelette citron meringu\u{E9}e.pdf"
        );
        assert_eq!(
            file_name_of("Th\u{E9} 1/2"),
            "Allerg\u{E8}nes, Th\u{E9} 1-2.pdf"
        );
    }
}

/// The command of the window on the database of the station: the recipe read from Recipes, its
/// allergens through the unit of Purchasing, at the station Purchasing is composed with, the page
/// drawn by `sips`.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_labelling::LabellingPorts;
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use crate::assistant::SipsPages;
    use crate::contract::{ErrorDto, PosterWritten, PrintColour};
    use crate::labelling::LabellingOnSqlite;
    use crate::printing::WrittenDocuments;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;

    /// The poster of the allergens of a recipe written, held for "Imprimer" and "Enregistrer en
    /// PDF", its page drawn.
    #[tauri::command]
    #[specta::specta]
    pub async fn write_allergen_poster(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        database: State<'_, Database>,
        documents: State<'_, WrittenDocuments>,
        recipe_id: Uuid,
        colour: PrintColour,
    ) -> Result<PosterWritten, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        super::write_allergen_poster_inner(
            &recipes.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.unit,
            purchasing.station_time,
            documents.inner(),
            &SipsPages::default(),
            recipe_id,
            colour,
        )
        .await
    }
}
