use comptoir_journal::{Journaled, journaled_quantity, journaled_ratio};
use comptoir_kernel::{Name, Refusal};
use serde_json::{Value, json};

use super::article_ports::{ArticleReading, ArticleUse};
use crate::domain::allergen::Allergens;
use crate::domain::article::{Article, ArticleDefinitionOutcome, ArticleField, ArticleId};
use crate::domain::nutrition::{SourcedValues, ValuesField};

/// The kind of object an article is in the change journal.
pub const ARTICLE_OBJECT_KIND: &str = "article";

fn name_of(field: ArticleField) -> &'static str {
    match field {
        ArticleField::Name => "name",
        ArticleField::Type => "type",
        ArticleField::Unit => "unit",
        ArticleField::PieceWeight => "pieceWeight",
        ArticleField::LitreWeight => "litreWeight",
        ArticleField::Icon => "icon",
        ArticleField::Allergens => "allergens",
        ArticleField::Traces => "traces",
        ArticleField::Nutrition => "nutrition",
        ArticleField::ValuesSource => "valuesSource",
        ArticleField::LabelName => "labelName",
    }
}

/// The value of a field of an article as the change journal keeps it: the name as it is written,
/// the type and the unit by their word, a weight in the exact wire form of a quantity, or `null`
/// when the article has none, the icon by its key; its allergens as the keys of those it contains,
/// of the cereals of its gluten and of the nuts of its fruits à coque, `{"contained": ["gluten"],
/// "cereals": ["wheat"], "nuts": []}`, and its traces as their keys, `["nuts"]`, each in the order
/// of Annex II, both `null` while they are not typed; its values as the exact wire form of each,
/// `{"energy": {"numerator": "565", "denominator": "1"}, "fat": ..., "salt": ...}`, their source
/// as its key with its day and its offer, `{"source": "supplier_label", "day": "2026-11-30",
/// "offerId": "..."}`, both `null` while they are not typed, and its name on the label as typed,
/// its asterisks kept, or `null` when its name stands for it.
fn value_of(article: &Article, field: ArticleField) -> Value {
    match field {
        ArticleField::Name => json!(article.name().value()),
        ArticleField::Type => json!(article.article_type().word()),
        ArticleField::Unit => json!(article.unit().name()),
        ArticleField::PieceWeight => journaled_quantity(article.piece_weight()),
        ArticleField::LitreWeight => journaled_quantity(article.litre_weight()),
        ArticleField::Icon => json!(article.icon().as_str()),
        ArticleField::Allergens => journaled_allergens(article.allergens()),
        ArticleField::Traces => journaled_traces(article.allergens()),
        ArticleField::Nutrition => article.values().map_or(Value::Null, journaled_values),
        ArticleField::ValuesSource => article.values().map_or(Value::Null, journaled_source),
        ArticleField::LabelName => article
            .label_name()
            .map_or(Value::Null, |name| json!(name.typed())),
    }
}

fn journaled_values(values: &SourcedValues) -> Value {
    let values = values.values();
    let fields = ValuesField::VALUES.into_iter().map(|field| {
        (
            field.key().to_string(),
            journaled_ratio(values.value(field)),
        )
    });
    Value::Object(fields.collect())
}

fn journaled_source(values: &SourcedValues) -> Value {
    json!({
        "source": values.source().key(),
        "day": values.day().to_string(),
        "offerId": values.offer().map(|offer| offer.to_string()),
    })
}

fn journaled_allergens(allergens: &Allergens) -> Value {
    allergens.as_typed().map_or(Value::Null, |typed| {
        let contained: Vec<&str> = typed.contained().iter().map(|a| a.key()).collect();
        let cereals: Vec<&str> = typed.cereals().iter().map(|c| c.key()).collect();
        let nuts: Vec<&str> = typed.nuts().iter().map(|n| n.key()).collect();
        json!({ "contained": contained, "cereals": cereals, "nuts": nuts })
    })
}

fn journaled_traces(allergens: &Allergens) -> Value {
    allergens.as_typed().map_or(Value::Null, |typed| {
        let traces: Vec<&str> = typed.traces().iter().map(|a| a.key()).collect();
        json!(traces)
    })
}

/// How the change journal tells the changes of an article.
pub const JOURNALED_ARTICLE: Journaled<Article, ArticleField> = Journaled {
    object_kind: ARTICLE_OBJECT_KIND,
    name_of,
    value_of,
};

/// The refusal of a definition, as the outcome of a use case that refuses it.
pub fn refused<O: From<ArticleDefinitionOutcome>>(
    refusal: Refusal<ArticleDefinitionOutcome>,
) -> Refusal<O> {
    Refusal {
        outcome: refusal.outcome.into(),
        message: refusal.message,
    }
}

pub fn unknown_article_message(id: ArticleId) -> String {
    format!("no article has the identifier {id}")
}

/// The uses as a message names them, each once, in their order.
pub fn said_uses(uses: &[ArticleUse]) -> Vec<String> {
    uses.iter().map(ArticleUse::said).collect()
}

/// The message of the refusal of a name an article has already, which names that article as it is
/// written, and that article. It is read once the unit that refused has ended; when it is gone by
/// then, the name asked for stands for it.
pub async fn name_already_used<R: ArticleReading>(
    articles: &R,
    name: &Name,
) -> Result<(String, Option<Box<Article>>), R::Error> {
    let existing = articles.find_article_by_name(name).await?;
    let said = existing.as_ref().map_or(name, Article::name).value();
    Ok((
        format!("the name is already used by the article \"{said}\""),
        existing.map(Box::new),
    ))
}
