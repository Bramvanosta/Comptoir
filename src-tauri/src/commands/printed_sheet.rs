//! The technical sheet of a recipe on paper (CPT-26.13), the format "Fiche technique" of the sheet
//! "Imprimer" of its page (`AL-R-fiche`): the tight sheet the page "Impression" draws (`print.mjs`,
//! `fiche`), for a binder. The head with the recipe's badge, its category, its name, its batch and
//! its times; the narrow column with "Bases à préparer", "À peser" and "Allergènes", each allergen
//! named with its cereals or its nuts ("Gluten (blé)"), a trace by its group alone after "Peut
//! contenir"; the method in the wide column, then "Notes"; a long method continues on the next page
//! under the name and "Déroulé, suite", the type never shrinking and a step never broken. No cost
//! on paper (Q-409), no "Matériel" (AL, choice 36), and nothing a recipe does not contain
//! (decisions.md, "The reading of the Code de la consommation and of Annex V", 2). Every word and
//! figure is the technical sheet's, `read_recipe_sheet`; Typst lays the pages out
//! (`printed_sheet.typ`, `comptoir-typeset`), and the core holds the PDF as a document for
//! "Imprimer" and "Enregistrer en PDF" (CPT-26.20), its first page drawn for the preview.

use std::collections::HashMap;
use std::fmt::Display;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use comptoir_icons::IconKey;
use comptoir_kernel::{
    Duration, StationTime, joined_in_french, said_day, shown_count, shown_duration,
};
use comptoir_labelling::{ArticleFactsToLabel, CompositionsToLabel, LabellingPorts};
use comptoir_profitability::{ApplianceReading, VenueReading};
use comptoir_purchasing::OfferReading;
use comptoir_recipes::{
    ApplianceOfAStep, ComponentRead, RecipeAndWhatItHoldsReading, RecipeWithComponents,
    list_categories, step_totals_of,
};
use comptoir_typeset::{Date, Image, typeset};
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::InvoicePages;
use super::allergen_poster::{
    FRAME, INK, Inks, KICKER, MUTED, RECIPE_WITHOUT_ITS_ICON, RING, RULE, channels_of, hue_of,
    in_words, over,
};
use super::categories::category_of;
use super::recipe_label::drawn;
use super::sheet::{Printing, sheet_with_its_recipe};
use crate::contract::{
    AllergenTag, ArticleType, ErrorDto, PagePicture, PrintColour, PrintedSheetWritten,
    ShownRecipeSheet,
};
use crate::labelling::ReadOnce;
use crate::printing::{WrittenDocument, WrittenDocuments};
use crate::recipes::{RecipesPorts, RecipesUnit};

/// The source of the sheet, which reads its data as `sys.inputs`.
const SOURCE: &str = include_str!("printed_sheet.typ");

/// The inks of the page "Impression" the poster does not use: the rules between the rows and the
/// steps, the border of a pill of a time, the box to tick and the lines of "Notes".
const LINE: &str = "#e6dbdf";
const PILL: &str = "#b9a6b3";
const TICK: &str = "#6b5868";
const NOTES_LINE: &str = "#e0d3d9";

/// The hand of the working time, which is no icon of the catalogue: the drawing of `hand` in
/// `packages/icons/src/icons.ts`, as the interface draws the pills of the times of a step.
const HAND: [&str; 4] = [
    "M18 11V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2",
    "M14 10V4a2 2 0 0 0-2-2a2 2 0 0 0-2 2v2",
    "M10 10.5V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2v8",
    "M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15",
];

/// The icon of an appliance with no appliance of the venue behind its name, and of a rest.
const FLAME: &str = "flame";
const SNOWFLAKE: &str = "snowflake";

/// The ground and the ink of a badge of each hue of the tokens of the application, the light ones
/// (`packages/ui/src/tokens.css`), by the name the catalogue of the icons gives it; grey otherwise.
fn hue_named(name: &str) -> (&'static str, &'static str) {
    match name {
        "amber" => ("#f9e9d1", "#9f6c1f"),
        "gold" => ("#f7eeca", "#987d0b"),
        "copper" => ("#f1e2d4", "#86552b"),
        "rose" => ("#f7dae2", "#983d55"),
        "lavender" => ("#e5e1f3", "#61548d"),
        "green" => ("#d8e9e1", "#376d54"),
        "blue" => ("#dce4f4", "#435e91"),
        "slate" => ("#e2dee6", "#554a64"),
        "signal" => ("#f8ead0", "#9d711e"),
        "red" => ("#f2d5ca", "#882e08"),
        _ => ("#e5e5e5", "#616161"),
    }
}

/// The hue and the icon of an article of each type, as the interface draws an article whose own
/// icon is not in the catalogue (`TYPE_SHOWN` of `apps/web/src/purchasing/article-types.ts`).
fn type_shown(article_type: ArticleType) -> (&'static str, &'static str) {
    match article_type {
        ArticleType::Ingredient => ("green", "wheat"),
        ArticleType::Packaging => ("blue", "package"),
        ArticleType::ResoldAsItIs => ("copper", "leaf"),
    }
}

/// The pages of the sheet, under its preview: `A4, une page`, `A4, deux pages`.
fn pages_shown(pages: usize) -> String {
    match pages {
        1 => "A4, une page".to_string(),
        pages => format!("A4, {} pages", in_words(pages)),
    }
}

/// What the sheet "Imprimer" says before printing: for each article whose allergens are not typed,
/// its name, then the allergens the sheet prints, those known (AL, choice 12); for a recipe complete
/// with none, that the sheet prints none; nothing otherwise.
fn said_of(sheet: &ShownRecipeSheet) -> Option<String> {
    let allergens = &sheet.allergens;
    let known = allergens.contained.len();
    if allergens.to_type.is_empty() {
        return (known == 0 && allergens.traces.is_empty()).then(|| {
            "Aucun allerg\u{E8}ne n'est tir\u{E9} de ses composants\u{A0}: la fiche n'en imprime aucun."
                .to_string()
        });
    }
    let names: Vec<&str> = (allergens.to_type.iter())
        .map(|article| article.label.as_str())
        .collect();
    let prints = match known {
        0 => "la fiche n'imprime aucun allerg\u{E8}ne.".to_string(),
        1 => "la fiche imprime le seul allerg\u{E8}ne connu.".to_string(),
        known => format!(
            "la fiche imprime les {} allerg\u{E8}nes connus.",
            in_words(known)
        ),
    };
    Some(format!(
        "{}, allerg\u{E8}nes pas saisis\u{A0}: {prints}",
        joined_in_french(&names)
    ))
}

/// The name of the file the save dialog proposes: `Tartelette citron meringuée, fiche
/// technique.pdf`, a character a file name cannot hold replaced by a dash.
fn file_name_of(recipe: &str) -> String {
    let name: String = format!("{recipe}, fiche technique")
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

/// The images the page draws, each an icon of SVG under its name.
#[derive(Default)]
struct Images {
    drawn: Vec<(String, String)>,
}

impl Images {
    /// The icon of the catalogue that has the key, or `otherwise`, in `colour`, kept under `name`;
    /// none when neither is in the catalogue.
    fn icon(&mut self, name: String, key: &str, otherwise: &str, colour: &str) -> Value {
        match IconKey::of(key).or_else(|| IconKey::of(otherwise)) {
            Some(icon) => {
                self.drawn.push((name.clone(), icon.svg(colour)));
                json!(name)
            }
            None => Value::Null,
        }
    }

    /// The hand of the working time in `colour`, kept under `name`.
    fn hand(&mut self, name: String, colour: &str) -> Value {
        let paths: String = HAND.iter().map(|d| format!("<path d=\"{d}\"/>")).collect();
        self.drawn.push((
            name.clone(),
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 \
                 24 24\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"1.75\" \
                 stroke-linecap=\"round\" stroke-linejoin=\"round\">{paths}</svg>"
            ),
        ));
        json!(name)
    }
}

/// A badge as the page draws it: its ground, its ring and its icon in the ink of its hue.
fn badge(
    inks: &Inks,
    images: &mut Images,
    name: String,
    (soft, ink): (&str, &str),
    key: &str,
    otherwise: &str,
) -> Value {
    json!({
        "soft": inks.of_hex(soft),
        "ring": inks.of(over(channels_of(soft), RING)),
        "icon": images.icon(name, key, otherwise, &inks.of_hex(ink)),
    })
}

/// A name and what follows it on its line as the technical sheet writes it, apart: `Beurre doux
/// 82 %` and `pour les moules` from `Beurre doux 82 %, pour les moules`.
fn name_and_note(shown: &str, note: Option<&str>) -> (String, Option<String>) {
    match note.and_then(|note| {
        shown
            .strip_suffix(&format!(", {note}"))
            .map(|name| (name, note))
    }) {
        Some((name, note)) => (name.to_string(), Some(note.to_string())),
        None => (shown.to_string(), None),
    }
}

/// The notes of the components of the recipe, by the identifier of each component.
fn notes_of(recipe: &RecipeWithComponents) -> HashMap<String, String> {
    (recipe.components.iter())
        .filter_map(|read| {
            let component = match read {
                ComponentRead::WithIngredient(one) => &one.component,
                ComponentRead::WithNestedRecipe(one) => &one.component,
            };
            component
                .note()
                .map(|note| (component.id().to_string(), note.to_string()))
        })
        .collect()
}

/// The times of the head, as the pills of the page say them: `Travail` and `40 min`, the time of
/// each appliance under its name with its icon, then `Repos`, each that is not nothing; and their
/// sum, from the start to the end (`3 h 05`), none when no step has a time.
fn times_of(
    recipe: &RecipeWithComponents,
    icons: &HashMap<Uuid, IconKey>,
) -> (Vec<(String, String, String)>, Option<String>) {
    let totals = step_totals_of(&recipe.steps, &recipe.appliances);
    let mut times = Vec::new();
    let mut sum = Duration::ZERO;
    let mut add = |icon: String, label: String, time: Duration| {
        if time.minutes() > 0 {
            sum = sum.plus(time);
            times.push((icon, label, shown_duration(&time)));
        }
    };
    add(
        "hand".to_string(),
        "Travail".to_string(),
        totals.working_time,
    );
    for total in &totals.appliance_times {
        let icon = (total.appliance_id)
            .and_then(|id| icons.get(&Uuid::from(id)))
            .map_or(FLAME, |icon| icon.as_str());
        add(
            icon.to_string(),
            total.appliance.value().to_string(),
            total.time,
        );
    }
    add(
        SNOWFLAKE.to_string(),
        "Repos".to_string(),
        totals.resting_time,
    );
    let sum = (sum.minutes() > 0).then(|| shown_duration(&sum));
    (times, sum)
}

/// The icon of the appliance a step uses, the flame for a name without an appliance.
fn appliance_icon(used: &ApplianceOfAStep, icons: &HashMap<Uuid, IconKey>) -> &'static str {
    (used.appliance_id())
        .and_then(|id| icons.get(&Uuid::from(id)))
        .map_or(FLAME, |icon| icon.as_str())
}

/// The pill of an allergen, its icon in the text's ink.
fn allergen_pill(inks: &Inks, images: &mut Images, tag: &AllergenTag, what: &str) -> Value {
    let icon = images.icon(
        format!("{what}-{}.svg", tag.key),
        &tag.icon,
        FLAME,
        &inks.of_hex(INK),
    );
    json!({ "name": tag.shown, "icon": icon })
}

/// The technical sheet of the recipe as a PDF, the name of its file, its count of pages and what
/// the sheet "Imprimer" says before printing; dated the day at the station, the same recipe gives
/// the same bytes that day. Refused `unknown_recipe` for a recipe the station does not have.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "the ports of the contexts it reads, and the data of every block of the page"
)]
pub async fn printed_sheet_inner<U, I, R, S, A, C, P, V, AP, LC, LA, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    offers: &P,
    venue: &V,
    appliances: &AP,
    station_time: &dyn StationTime,
    id: Uuid,
    colour: PrintColour,
) -> Result<(WrittenDocument, usize, Option<String>), ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    P: OfferReading<Error = E>,
    V: VenueReading<Error = E>,
    AP: ApplianceReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    E: Display,
{
    let once = ReadOnce::over(labelling.compositions, labelling.articles);
    let (sheet, recipe) = sheet_with_its_recipe(
        ports,
        labelling,
        offers,
        venue,
        station_time,
        Printing::Available,
        id,
    )
    .await?;
    let categories: HashMap<String, _> = (list_categories(ports.unit).await)
        .map_err(ErrorDto::database)?
        .iter()
        .map(|category| (category.id().to_string(), category_of(category)))
        .collect();
    let icons: HashMap<Uuid, IconKey> = (appliances.list_appliances().await)
        .map_err(ErrorDto::database)?
        .iter()
        .map(|appliance| (Uuid::from(appliance.id()), appliance.icon()))
        .collect();
    let notes = notes_of(&recipe);
    let today = station_time.today();
    let inks = Inks { colour };
    let mut images = Images::default();
    let text_ink = inks.of_hex(INK);
    let frame = inks.of_hex(FRAME);

    let category = (sheet.category_id.as_ref()).and_then(|id| categories.get(id));
    let hue_of_a_recipe = |category_id: Option<&String>| {
        hue_of(
            category_id
                .and_then(|id| categories.get(id))
                .map(|category| category.colour),
        )
    };
    let head_badge = badge(
        &inks,
        &mut images,
        "badge.svg".to_string(),
        hue_of_a_recipe(sheet.category_id.as_ref()),
        &sheet.icon,
        RECIPE_WITHOUT_ITS_ICON,
    );
    let (times, sum) = times_of(&recipe, &icons);
    let times: Vec<Value> = (times.into_iter().enumerate())
        .map(|(at, (icon, label, value))| {
            let name = format!("time-{at}.svg");
            let icon = if icon == "hand" {
                images.hand(name, &text_ink)
            } else {
                images.icon(name, &icon, FLAME, &text_ink)
            };
            json!({ "icon": icon, "label": label, "value": value })
        })
        .collect();
    let batch = format!("{} par fourn\u{E9}e", sheet.batch_shown);
    let subtitle = match &sum {
        Some(sum) => format!("{batch}, {sum} du d\u{E9}but \u{E0} la fin"),
        None => batch,
    };

    let bases: Vec<Value> = (sheet.bases.iter().enumerate())
        .map(|(at, base)| {
            let (name, note) =
                name_and_note(&base.name_shown, notes.get(&base.id).map(String::as_str));
            json!({
                "badge": badge(
                    &inks,
                    &mut images,
                    format!("base-{at}.svg"),
                    hue_of_a_recipe(base.category_id.as_ref()),
                    &base.icon,
                    RECIPE_WITHOUT_ITS_ICON,
                ),
                "name": name,
                "note": note,
                "quantity": base.quantity_shown,
            })
        })
        .collect();
    let weighed: Vec<Value> = (sheet.ingredients.iter().enumerate())
        .map(|(at, ingredient)| {
            let (name, note) = name_and_note(
                &ingredient.name_shown,
                notes.get(&ingredient.id).map(String::as_str),
            );
            let (type_hue, type_icon) = type_shown(ingredient.article_type);
            let hue = IconKey::of(&ingredient.icon).map_or(type_hue, IconKey::hue);
            json!({
                "badge": badge(
                    &inks,
                    &mut images,
                    format!("ingredient-{at}.svg"),
                    hue_named(hue),
                    &ingredient.icon,
                    type_icon,
                ),
                "name": name,
                "note": note,
                "quantity": ingredient.quantity_shown,
            })
        })
        .collect();

    let allergens = &sheet.allergens;
    let contained: Vec<Value> = (allergens.contained.iter())
        .map(|tag| allergen_pill(&inks, &mut images, tag, "contient"))
        .collect();
    let traces: Vec<Value> = (allergens.traces.iter())
        .map(|tag| allergen_pill(&inks, &mut images, tag, "peut-contenir"))
        .collect();

    let steps: Vec<Value> = (sheet.steps.iter().zip(&recipe.steps).enumerate())
        .map(|(at, (shown, step))| {
            let mut tags = Vec::new();
            if let Some(time) = &shown.working_time {
                tags.push(json!({
                    "icon": images.hand(format!("step-{at}-working.svg"), &text_ink),
                    "label": format!("Travail {}", time.shown),
                }));
            }
            if let (Some(appliance), Some(used)) = (&shown.appliance, step.appliance()) {
                let key = appliance_icon(&used.appliance, &icons);
                tags.push(json!({
                    "icon": images.icon(format!("step-{at}-appliance.svg"), key, FLAME, &text_ink),
                    "label": format!("{} {}", appliance.name, appliance.time.shown),
                }));
            }
            if let Some(time) = &shown.resting_time {
                tags.push(json!({
                    "icon": images.icon(format!("step-{at}-resting.svg"), SNOWFLAKE, FLAME, &text_ink),
                    "label": format!("Repos {}", time.shown),
                }));
            }
            json!({ "number": shown.number, "text": shown.text, "tags": tags })
        })
        .collect();

    // The day the recipe or one of its bases last changed, as the poster dates its foot.
    let up_to_date = (drawn(&once, id).await?)
        .and_then(|drawn| drawn.allergens.up_to_date())
        .map_or_else(
            || "fiche technique".to_string(),
            |day| format!("fiche {day}"),
        );
    let name = sheet.name.clone();
    let foot = match &sheet.venue_name {
        Some(venue) => format!("{venue}, {name}, {up_to_date}"),
        None => format!("{name}, {up_to_date}"),
    };
    let count = |length: usize| u64::try_from(length).expect("a count fits a u64");
    let mut data = Map::new();
    data.insert(
        "title".to_string(),
        json!(format!("{name}, fiche technique")),
    );
    data.insert(
        "kicker".to_string(),
        json!(category.map_or_else(
            || "Fiche technique".to_string(),
            |category| format!("{}, fiche technique", category.name)
        )),
    );
    data.insert("name".to_string(), json!(name));
    data.insert("subtitle".to_string(), json!(subtitle));
    data.insert("badge".to_string(), head_badge);
    data.insert("times".to_string(), Value::Array(times));
    data.insert(
        "bases".to_string(),
        json!({
            "title": "Bases \u{E0} pr\u{E9}parer",
            "meta": shown_count(count(bases.len()), "fiche \u{E0} part", "fiches \u{E0} part"),
            "rows": bases,
        }),
    );
    data.insert(
        "weighed".to_string(),
        json!({
            "title": "\u{C0} peser",
            "meta": sheet.ingredients_shown,
            "rows": weighed,
        }),
    );
    data.insert(
        "allergens".to_string(),
        json!({
            "title": "Allerg\u{E8}nes",
            "meta": allergens.count_shown,
            "contained": contained,
            "traces": traces,
        }),
    );
    data.insert(
        "method".to_string(),
        json!({
            "title": "D\u{E9}roul\u{E9}",
            "meta": shown_count(count(steps.len()), "\u{E9}tape", "\u{E9}tapes"),
            "steps": steps,
        }),
    );
    data.insert("foot".to_string(), json!(foot));
    data.insert(
        "printed".to_string(),
        json!(format!("Imprim\u{E9}e le {}", said_day(&today))),
    );
    data.insert(
        "colours".to_string(),
        json!({
            "ink": text_ink,
            "frame": frame,
            "kicker": inks.of_hex(KICKER),
            "muted": inks.of_hex(MUTED),
            "rule": inks.of_hex(RULE),
            "line": inks.of_hex(LINE),
            "pill": inks.of_hex(PILL),
            "tick": inks.of_hex(TICK),
            "notes": inks.of_hex(NOTES_LINE),
        }),
    );

    let images: Vec<Image<'_>> = (images.drawn.iter())
        .map(|(name, svg)| Image {
            name,
            bytes: svg.as_bytes(),
        })
        .collect();
    let date = Date::new(
        today.year(),
        u8::try_from(today.month()).unwrap_or(1),
        u8::try_from(today.day()).unwrap_or(1),
    )
    .ok_or_else(|| ErrorDto::database("the day at the station is no date".to_string()))?;
    let pdf =
        typeset(SOURCE, &data, &images, date).map_err(|e| ErrorDto::database(e.to_string()))?;
    let pages = lopdf::Document::load_mem(&pdf)
        .map(|document| document.get_pages().len())
        .map_err(|e| ErrorDto::database(format!("the sheet written is no PDF: {e}")))?;
    Ok((
        WrittenDocument {
            file_name: file_name_of(&sheet.name),
            pdf,
        },
        pages,
        said_of(&sheet),
    ))
}

/// The technical sheet of the recipe written, as `printed_sheet_inner` writes it, and held as a
/// document for "Imprimer" and "Enregistrer en PDF"; its first page drawn by `pages` for the
/// preview, none when it could not be.
#[allow(
    clippy::too_many_arguments,
    reason = "the ports of the contexts it reads"
)]
pub async fn write_printed_sheet_inner<U, I, R, S, A, C, P, V, AP, LC, LA, D, E>(
    ports: &RecipesPorts<'_, U, I, R, S, A, C>,
    labelling: LabellingPorts<'_, LC, LA>,
    offers: &P,
    venue: &V,
    appliances: &AP,
    station_time: &dyn StationTime,
    documents: &WrittenDocuments,
    pages: &D,
    id: Uuid,
    colour: PrintColour,
) -> Result<PrintedSheetWritten, ErrorDto>
where
    U: RecipesUnit<E>,
    S: RecipeAndWhatItHoldsReading<Error = E>,
    P: OfferReading<Error = E>,
    V: VenueReading<Error = E>,
    AP: ApplianceReading<Error = E>,
    LC: CompositionsToLabel<Error = E>,
    LA: ArticleFactsToLabel<Error = E>,
    D: InvoicePages,
    E: Display,
{
    let (document, count, said) = printed_sheet_inner(
        ports,
        labelling,
        offers,
        venue,
        appliances,
        station_time,
        id,
        colour,
    )
    .await?;
    let preview = pages
        .page_of(&document.pdf, 1)
        .await
        .map(|drawn| PagePicture {
            media_type: "image/png".to_string(),
            base64: BASE64.encode(drawn.png),
        });
    let held = documents.hold(document);
    Ok(PrintedSheetWritten {
        document: held.to_string(),
        preview,
        page_shown: pages_shown(count),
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
    fn a_badge_takes_the_light_tokens_of_its_hue() {
        for name in [
            "amber", "gold", "copper", "rose", "lavender", "green", "blue", "slate", "signal",
            "red", "grey",
        ] {
            let (soft, ink) = hue_named(name);
            assert_eq!(soft, token(&format!("hue-{name}-soft")), "{name}");
            assert_eq!(ink, token(&format!("hue-{name}-ink")), "{name}");
        }
    }

    #[test]
    fn the_hand_is_the_one_the_interface_draws() {
        const ICONS: &str = include_str!("../../../packages/icons/src/icons.ts");
        let hand = ICONS
            .split("\"hand\": [")
            .nth(1)
            .and_then(|after| after.split("\n ],").next())
            .expect("icons.ts draws the hand");
        for d in HAND {
            assert!(hand.contains(&format!("\"d\": \"{d}\"")), "{d}");
        }
    }

    #[test]
    fn the_file_proposed_is_named_after_the_recipe_without_a_slash() {
        assert_eq!(
            file_name_of("Tartelette citron meringu\u{E9}e"),
            "Tartelette citron meringu\u{E9}e, fiche technique.pdf"
        );
        assert_eq!(
            file_name_of("Th\u{E9} 1/2"),
            "Th\u{E9} 1-2, fiche technique.pdf"
        );
    }

    #[test]
    fn a_name_and_its_note_are_read_apart() {
        assert_eq!(
            name_and_note("Beurre doux 82 %, pour les moules", Some("pour les moules")),
            (
                "Beurre doux 82 %".to_string(),
                Some("pour les moules".to_string())
            )
        );
        assert_eq!(
            name_and_note("Cr\u{E8}me citron", None),
            ("Cr\u{E8}me citron".to_string(), None)
        );
    }

    #[test]
    fn the_pages_are_said_in_words() {
        assert_eq!(pages_shown(1), "A4, une page");
        assert_eq!(pages_shown(2), "A4, deux pages");
    }
}

/// The command of the window on the database of the station: the sheet read from Recipes, its
/// allergens through the unit of Purchasing, its appliances from Profitability, at the station
/// Purchasing is composed with, the page drawn by `sips`.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use comptoir_labelling::LabellingPorts;
    use comptoir_sqlite::Database;
    use tauri::State;
    use uuid::Uuid;

    use crate::assistant::SipsPages;
    use crate::contract::{ErrorDto, PrintColour, PrintedSheetWritten};
    use crate::labelling::LabellingOnSqlite;
    use crate::printing::WrittenDocuments;
    use crate::purchasing::Purchasing;
    use crate::recipes::Recipes;

    /// The technical sheet of a recipe written as a PDF, held for "Imprimer" and "Enregistrer en
    /// PDF", its first page drawn.
    #[tauri::command]
    #[specta::specta]
    pub async fn write_printed_sheet(
        purchasing: State<'_, Purchasing>,
        recipes: State<'_, Recipes>,
        database: State<'_, Database>,
        documents: State<'_, WrittenDocuments>,
        recipe_id: Uuid,
        colour: PrintColour,
    ) -> Result<PrintedSheetWritten, ErrorDto> {
        let purchasing = purchasing.ports().await;
        let on = LabellingOnSqlite::on(purchasing.unit, &database, purchasing.station_time);
        let (compositions, articles) = (on.compositions(), on.facts());
        super::write_printed_sheet_inner(
            &recipes.ports(),
            LabellingPorts {
                compositions: &compositions,
                articles: &articles,
            },
            purchasing.unit,
            purchasing.unit,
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
