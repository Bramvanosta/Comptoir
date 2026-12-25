//! What an article holds for its label on SQLite (migration 0046, CPT-26.16): its allergens and
//! traces in `article_allergen`, the kinds of its gluten and its fruits à coque in
//! `article_allergen_kind`, its values per 100 g in `article_values`, and, in its own row of
//! `article`, whether its allergens are typed and its name on the label. Read in the statement that
//! reads the article, each part as one column of JSON, so that a read of any number of articles is
//! one statement; written by the unit that writes the article.

use comptoir_kernel::{CalendarDay, Ratio, RatioWireForm};
use comptoir_purchasing::{
    Allergen, Allergens, Article, Cereal, LabelName, Nut, NutritionChange, NutritionValues,
    SourcedValues, ValuesField, ValuesSource,
};
use serde_json::{Value, json};
use sqlx::SqliteConnection;

use crate::rows::{column_id_of, corrupted};

/// The columns of the facts of an article read with its row: whether its allergens are typed, its
/// name on the label, then its allergens, their kinds and its values, each as JSON.
pub(super) type FactsColumns = (i64, Option<String>, String, String, Option<String>);

/// The columns the statement that reads articles selects for their facts, in the order of
/// `FactsColumns`, the article being `a`.
macro_rules! facts_columns {
    () => {
        concat!(
            "a.allergens_typed, a.label_name, ",
            "(SELECT json_group_array(json_array(g.allergen, g.presence)) ",
            "FROM article_allergen AS g WHERE g.id = a.id), ",
            "(SELECT json_group_array(json_array(k.allergen, k.kind)) ",
            "FROM article_allergen_kind AS k WHERE k.id = a.id), ",
            "(SELECT json_array(v.energy_numerator, v.energy_denominator, v.fat_numerator, ",
            "v.fat_denominator, v.saturates_numerator, v.saturates_denominator, ",
            "v.carbohydrate_numerator, v.carbohydrate_denominator, v.sugars_numerator, ",
            "v.sugars_denominator, v.protein_numerator, v.protein_denominator, v.salt_numerator, ",
            "v.salt_denominator, v.source, v.day, v.offer_id) ",
            "FROM article_values AS v WHERE v.id = a.id)"
        )
    };
}
pub(super) use facts_columns;

/// The article with the facts its columns hold, through the domain: a row it refuses fails the
/// read, naming the article and never a value.
pub(super) fn with_its_facts(
    article: Article,
    id: &str,
    columns: FactsColumns,
) -> Result<Article, sqlx::Error> {
    let (typed, label_name, allergens, kinds, values) = columns;
    let refused = |why: &str| corrupted("article", id, why);
    let allergens = allergens_of(typed, &allergens, &kinds).map_err(|why| refused(&why))?;
    let values = values.map(|values| values_of(id, &values)).transpose()?;
    let label_name = match label_name {
        Some(text) => match LabelName::parse(&text) {
            Ok(Some(name)) => Some(name),
            Ok(None) => return Err(refused("its name on the label is empty")),
            Err(refusal) => return Err(refused(&refusal.message)),
        },
        None => None,
    };
    article
        .with_allergens(allergens)
        .map_err(|refusal| refused(&refusal.message))?
        .with_values(values)
        .map_err(|refusal| refused(&refusal.message))?
        .with_label_name(label_name)
        .map_err(|refusal| refused(&refusal.message))
}

fn pairs_of(json: &str, what: &str) -> Result<Vec<(String, String)>, String> {
    serde_json::from_str(json).map_err(|_| format!("its {what} are not pairs of keys"))
}

fn allergens_of(typed: i64, allergens: &str, kinds: &str) -> Result<Allergens, String> {
    let allergens = pairs_of(allergens, "allergens")?;
    let kinds = pairs_of(kinds, "kinds of allergens")?;
    if typed == 0 {
        return if allergens.is_empty() && kinds.is_empty() {
            Ok(Allergens::NotTyped)
        } else {
            Err("its allergens are kept though it is not typed".to_string())
        };
    }
    let allergen = |key: &str| {
        Allergen::of_key(key).ok_or_else(|| "an allergen is none of Annex II".to_string())
    };
    let mut contained = Vec::new();
    let mut traces = Vec::new();
    for (key, presence) in &allergens {
        match presence.as_str() {
            "contained" => contained.push(allergen(key)?),
            "trace" => traces.push(allergen(key)?),
            _ => return Err("an allergen is neither contained nor a trace".to_string()),
        }
    }
    let mut cereals = Vec::new();
    let mut nuts = Vec::new();
    for (of, kind) in &kinds {
        let unknown = || "a kind of an allergen is none of Annex II".to_string();
        match of.as_str() {
            "gluten" => cereals.push(Cereal::of_key(kind).ok_or_else(unknown)?),
            "nuts" => nuts.push(Nut::of_key(kind).ok_or_else(unknown)?),
            _ => return Err(unknown()),
        }
    }
    Allergens::typed(contained, cereals, nuts, traces).map_err(|refusal| refusal.message)
}

/// The values, their source, their day and their offer the column holds: seven ratios as their
/// numerators and denominators, then the three.
fn values_of(id: &str, json: &str) -> Result<SourcedValues, sqlx::Error> {
    let refused = |why: &str| corrupted("article", id, why);
    let columns: Vec<Option<String>> =
        serde_json::from_str(json).map_err(|_| refused("its values are not texts"))?;
    let [figures @ .., source, day, offer] = columns.as_slice() else {
        return Err(refused("its values are not seventeen columns"));
    };
    if figures.len() != 2 * ValuesField::VALUES.len() {
        return Err(refused("its values are not seventeen columns"));
    }
    let mut ratios = Vec::new();
    for (pair, field) in figures.chunks(2).zip(ValuesField::VALUES) {
        let [Some(numerator), Some(denominator)] = pair else {
            return Err(refused("a value is half kept"));
        };
        let ratio = RatioWireForm {
            numerator: numerator.clone(),
            denominator: denominator.clone(),
        }
        .read()
        .map_err(|refusal| refused(&format!("its {}: {}", field.key(), refusal.message)))?;
        ratios.push(Some(ratio));
    }
    let given = |at: usize| ratios.get(at).cloned().flatten();
    let change = NutritionChange {
        energy: given(0),
        fat: given(1),
        saturates: given(2),
        carbohydrate: given(3),
        sugars: given(4),
        protein: given(5),
        salt: given(6),
    };
    let values = NutritionValues::typed(&change)
        .map_err(|refusal| refused(&refusal.message))?
        .ok_or_else(|| refused("its values are none of the seven"))?;
    let source = source
        .as_deref()
        .and_then(ValuesSource::of_key)
        .ok_or_else(|| refused("the source of its values is none of the four"))?;
    let day = day
        .as_deref()
        .and_then(|day| CalendarDay::parse(day).ok())
        .ok_or_else(|| refused("the day of its values is no calendar day"))?;
    let offer = offer
        .as_deref()
        .map(|offer| column_id_of("article_values", "offer_id", offer))
        .transpose()?;
    if offer.is_some() && !source.is_the_suppliers() {
        return Err(refused(
            "its values name an offer for a source that names none",
        ));
    }
    Ok(SourcedValues::of(
        values,
        source,
        day,
        offer.map(Into::into),
    ))
}

/// Whether the allergens of the article are typed, and its name on the label as typed, as the row
/// of the article keeps them.
pub(super) fn facts_of_the_row(article: &Article) -> (i64, Option<&str>) {
    (
        i64::from(article.allergens().is_typed()),
        article.label_name().map(LabelName::typed),
    )
}

/// The parts of the facts of an article kept beside its row, as JSON lists, the allergens and their kinds
/// each written by one statement whatever the number of their rows, the values as their columns.
fn rows_of_its_facts(article: &Article) -> (Value, Value, Option<Vec<Option<String>>>) {
    let (allergens, kinds) = match article.allergens().as_typed() {
        Some(typed) => {
            let contained = typed.contained().into_iter().map(|a| (a, "contained"));
            let traces = typed.traces().into_iter().map(|a| (a, "trace"));
            let allergens: Vec<Value> = contained
                .chain(traces)
                .map(|(allergen, presence)| json!([allergen.key(), presence]))
                .collect();
            let cereals = typed
                .cereals()
                .into_iter()
                .map(|cereal| json!([Allergen::Gluten.key(), cereal.key()]));
            let nuts = typed
                .nuts()
                .into_iter()
                .map(|nut| json!([Allergen::Nuts.key(), nut.key()]));
            (allergens, cereals.chain(nuts).collect())
        }
        None => (Vec::new(), Vec::new()),
    };
    let values = article.values().map(|sourced| {
        let figures = sourced.values();
        let mut columns = Vec::new();
        for field in ValuesField::VALUES {
            let ratio: &Ratio = figures.value(field).expect("one of the seven");
            let RatioWireForm {
                numerator,
                denominator,
            } = RatioWireForm::of(ratio);
            columns.push(Some(numerator));
            columns.push(Some(denominator));
        }
        columns.push(Some(sourced.source().key().to_string()));
        columns.push(Some(sourced.day().to_string()));
        columns.push(sourced.offer().map(|offer| offer.to_string()));
        columns
    });
    (Value::from(allergens), Value::from(kinds), values)
}

/// Takes away the facts of the article kept beside its row: its kinds, its allergens, its values.
pub(super) async fn remove_the_facts(
    connection: &mut SqliteConnection,
    id: &str,
) -> Result<(), sqlx::Error> {
    for statement in [
        "DELETE FROM article_allergen_kind WHERE id = ?",
        "DELETE FROM article_allergen WHERE id = ?",
        "DELETE FROM article_values WHERE id = ?",
    ] {
        sqlx::query(statement)
            .bind(id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

/// Writes the facts of the article beside its row, which holds none yet: one statement per part
/// it has.
pub(super) async fn write_the_facts(
    connection: &mut SqliteConnection,
    article: &Article,
) -> Result<(), sqlx::Error> {
    let id = article.id().to_string();
    let (allergens, kinds, values) = rows_of_its_facts(article);
    if allergens.as_array().is_some_and(|rows| !rows.is_empty()) {
        sqlx::query(
            "INSERT INTO article_allergen (id, allergen, presence) \
             SELECT ?, json_extract(value, '$[0]'), json_extract(value, '$[1]') FROM json_each(?)",
        )
        .bind(&id)
        .bind(allergens.to_string())
        .execute(&mut *connection)
        .await?;
    }
    if kinds.as_array().is_some_and(|rows| !rows.is_empty()) {
        sqlx::query(
            "INSERT INTO article_allergen_kind (id, allergen, kind) \
             SELECT ?, json_extract(value, '$[0]'), json_extract(value, '$[1]') FROM json_each(?)",
        )
        .bind(&id)
        .bind(kinds.to_string())
        .execute(&mut *connection)
        .await?;
    }
    if let Some(values) = values {
        let mut insert = sqlx::query(
            "INSERT INTO article_values (id, energy_numerator, energy_denominator, \
             fat_numerator, fat_denominator, saturates_numerator, saturates_denominator, \
             carbohydrate_numerator, carbohydrate_denominator, sugars_numerator, \
             sugars_denominator, protein_numerator, protein_denominator, salt_numerator, \
             salt_denominator, source, day, offer_id) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id);
        for column in values {
            insert = insert.bind(column);
        }
        insert.execute(&mut *connection).await?;
    }
    Ok(())
}
