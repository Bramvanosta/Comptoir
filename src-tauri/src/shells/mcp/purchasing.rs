//! The tools of Purchasing: its articles with their unit prices, an article with its offers, its
//! variants and its facts for the label (CPT-26.14), the purchase prices of an offer and the
//! suppliers, read in pages; the articles, their variants, the suppliers, the offers and the
//! purchase prices created and changed, never deleted (Q-209). Each tool converts its input and
//! calls the same `*_inner` operation as the command of the application, on the Purchasing the
//! assistant writes (`ComptoirMcp::purchasing`), so every write is journaled with the name its
//! client declared. An amount or a quantity is taken as the decimal text a person types, which the
//! operation reads as it reads what the window sends. Beside the date of each price a read answers
//! stands its age today, `daysOld`, which the window says old past the days the station sets.

use comptoir_kernel::CalendarDay;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::answers::{
    IdInput, PageInput, QuantityInput, answer_of, input_of, input_schema_of, page_of, refused,
};
use super::server::ComptoirMcp;
use crate::commands::{
    add_offer_inner, add_purchase_price_inner, add_variant_inner, change_article_inner,
    change_offer_inner, change_supplier_inner, change_variant_inner, choose_preferred_offer_inner,
    choose_variant_for_article_inner, correct_purchase_price_inner, create_article_inner,
    create_supplier_inner, create_variants_inner, list_articles_inner,
    list_offers_and_variants_of_article_inner, list_purchase_prices_of_offer_inner,
    list_suppliers_inner, read_article_facts_with_exact_inner, read_article_inner,
    read_unit_price_of_article_inner,
};
use crate::contract::{
    Article, ArticleChange, ArticleCreation, ArticleFactsRead, ArticleOnItsPage, ArticleType,
    ArticleUnitPrice, ErrorDto, ExactArticleFacts, ListedArticle, ListedSupplier, OfferAddition,
    OfferChange, OfferWithItsUnitPrice, PreferredOfferChoice, PurchasePrice, PurchasePriceAddition,
    PurchasePriceCorrection, SupplierChange, SupplierCreation, TypedValues, Unit, Variant,
    VariantAddition, VariantChange, VariantsCreation, WithExact, given, present,
};

/// The purchase prices of one offer, by page.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct OfferPricesInput {
    /// The identifier of the offer, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub offer_id: Uuid,
    /// The mark of the next page, as the previous page gave it in `next`. Left out, or null, for
    /// the first page.
    #[serde(default)]
    pub after: Option<String>,
}

/// A new article.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ArticleCreationInput {
    pub name: String,
    #[serde(rename = "type")]
    pub article_type: ArticleType,
    /// The unit the article is counted in, which its unit price is for.
    pub unit: Unit,
    /// What a piece of it weighs, a mass above zero; left out when it is not known.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub piece_weight: Option<QuantityInput>,
    /// What a litre of it weighs, a mass above zero; left out when it is not known.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub litre_weight: Option<QuantityInput>,
    /// The key of its icon in the catalogue of the icons, as an article read gives it (`beurre`,
    /// `citron`); left out for the icon its name suggests.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub icon: Option<String>,
}

/// A change of an article: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ArticleChangeInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(rename = "type", default, deserialize_with = "present")]
    #[schemars(with = "ArticleType")]
    pub article_type: Option<ArticleType>,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Unit")]
    pub unit: Option<Unit>,
    /// What a piece of it weighs; `null` removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<QuantityInput>")]
    pub piece_weight: Option<Option<QuantityInput>>,
    /// What a litre of it weighs; `null` removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<QuantityInput>")]
    pub litre_weight: Option<Option<QuantityInput>>,
    /// The key of its icon in the catalogue of the icons, as an article read gives it (`beurre`,
    /// `citron`).
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub icon: Option<String>,
    /// The keys of the allergens of Annex II it contains (`gluten`, `milk`), as `read_article`
    /// offers them in `facts.form.allergenChoices`, replacing those typed; `[]` for none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<String>")]
    pub allergens: Option<Vec<String>>,
    /// The keys of the cereals of its gluten (`wheat`), at least one when it contains gluten, as
    /// `facts.form.cerealChoices` offers them.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<String>")]
    pub cereals: Option<Vec<String>>,
    /// The keys of the nuts of its fruits à coque (`hazelnuts`), at least one when it contains
    /// them, as `facts.form.nutChoices` offers them.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<String>")]
    pub nut_kinds: Option<Vec<String>>,
    /// The keys of the allergens it may hold as traces, none it contains; `[]` for none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "Vec<String>")]
    pub traces: Option<Vec<String>>,
    /// Its seven values per 100 g, given together with `valuesSource`; `{}` takes its values away.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "ValuesInput")]
    pub nutrition: Option<ValuesInput>,
    /// Where its values come from, a key of `facts.form.sourceChoices` (`supplier_label`,
    /// `reference_table`).
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub values_source: Option<String>,
    /// Its name on the label, its allergens marked between asterisks (`*beurre* doux`); empty for
    /// its name.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub label_name: Option<String>,
}

/// The seven values per 100 g of an article, each a decimal text such as `8,1`, all seven given
/// together: a value left out is refused `incomplete_values` on its key.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct ValuesInput {
    /// The energy in kcal.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub energy: Option<String>,
    /// The fat in grams.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub fat: Option<String>,
    /// Of the fat, the saturates in grams.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub saturates: Option<String>,
    /// The carbohydrate in grams.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub carbohydrate: Option<String>,
    /// Of the carbohydrate, the sugars in grams.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub sugars: Option<String>,
    /// The protein in grams.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub protein: Option<String>,
    /// The salt in grams.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub salt: Option<String>,
}

impl From<ValuesInput> for TypedValues {
    fn from(input: ValuesInput) -> Self {
        Self {
            energy: input.energy,
            fat: input.fat,
            saturates: input.saturates,
            carbohydrate: input.carbohydrate,
            sugars: input.sugars,
            protein: input.protein,
            salt: input.salt,
        }
    }
}

/// A new supplier.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SupplierCreationInput {
    pub name: String,
    /// A note of at most 2000 characters, which may hold line breaks.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub note: Option<String>,
}

/// A change of a supplier: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct SupplierChangeInput {
    /// The identifier of the supplier, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub name: Option<String>,
    /// The note; `null` or empty removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub note: Option<Option<String>>,
}

/// A new offer of an article.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct OfferAdditionInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The identifier of the supplier, as a tool gave it; it does not change afterwards.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub supplier_id: Uuid,
    /// The quantity the pack is sold in, above zero, in any unit.
    pub pack_size: QuantityInput,
    /// What the pack is called, such as `sac`; left out when it has no name.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub pack_name: Option<String>,
    /// The brand of the product, such as `Marque exemple`, one line of 60 characters at most; left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub brand: Option<String>,
    /// The range of the product, such as `Inaya 65 %, pistoles`, one line of 60 characters at most; left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub range: Option<String>,
    /// Its label as a free text, such as `bio` or `Label Rouge`, one line of 60 characters at most; left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub label: Option<String>,
    /// The address of the page of the product at the supplier, `https://` or `http://`; left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub link: Option<String>,
    /// A note on the offer, such as `Épuisé en décembre`, one line of 120 characters at most; left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub note: Option<String>,
    /// The identifier of the variant of the article the offer belongs to, as `read_article` gives
    /// it: required when the article has variants, left out when it has none.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub variant_id: Option<Uuid>,
    /// Its first price, added with the offer in one write: the offer is not added when the price
    /// is refused. Left out for an offer without a price yet.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "FirstPriceInput")]
    pub price: Option<FirstPriceInput>,
}

/// The first price of an offer added with it.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct FirstPriceInput {
    /// The day the price applies from, `2025-11-12` for example: 2000-01-01 or later, tomorrow at
    /// the latest.
    pub date: String,
    /// The amount of the pack in euros, excluding tax, zero or more, as a decimal text such as
    /// `9,40`.
    pub amount: String,
}

/// A change of the pack and the details of an offer: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct OfferChangeInput {
    /// The identifier of the offer, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub pack_size: Option<QuantityInput>,
    /// What the pack is called; `null` or empty removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub pack_name: Option<Option<String>>,
    /// The brand of the product, such as `Marque exemple`, one line of 60 characters at most; `null` or empty removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub brand: Option<Option<String>>,
    /// The range of the product, such as `Inaya 65 %, pistoles`, one line of 60 characters at most; `null` or empty removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub range: Option<Option<String>>,
    /// Its label as a free text, such as `bio` or `Label Rouge`, one line of 60 characters at most; `null` or empty removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub label: Option<Option<String>>,
    /// The address of the page of the product at the supplier, `https://` or `http://`; `null` or empty removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub link: Option<Option<String>>,
    /// A note on the offer, such as `Épuisé en décembre`, one line of 120 characters at most; `null` or empty removes it.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<String>")]
    pub note: Option<Option<String>>,
}

/// The offer of an article that becomes its preferred one.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PreferredOfferInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The identifier of one of its offers, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub offer_id: Uuid,
}

/// The first two variants of an article that has none.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct VariantsCreationInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// The name of the variant every current offer of the article goes into, such as `64 %`.
    pub first_name: String,
    /// The name of a second variant, without offer yet, such as `70 %`.
    pub name: String,
    /// What a piece of the second variant weighs when it weighs otherwise than its article, a mass
    /// above zero; left out for the article's.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub piece_weight: Option<QuantityInput>,
    /// What a litre of the second variant weighs when it weighs otherwise than its article, a mass
    /// above zero; left out for the article's.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub litre_weight: Option<QuantityInput>,
}

/// A new variant of an article that has variants.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct VariantAdditionInput {
    /// The identifier of the article, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub article_id: Uuid,
    /// Its name, unique among the variants of the article whatever the case of its letters.
    pub name: String,
    /// What a piece of it weighs when it weighs otherwise than its article, a mass above zero; left
    /// out for the article's.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub piece_weight: Option<QuantityInput>,
    /// What a litre of it weighs when it weighs otherwise than its article, a mass above zero; left
    /// out for the article's.
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "QuantityInput")]
    pub litre_weight: Option<QuantityInput>,
}

/// A change of a variant: only the fields given change.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct VariantChangeInput {
    /// The identifier of the variant, as `read_article` gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "String")]
    pub name: Option<String>,
    /// What a piece of it weighs; `null` removes it, so that the article's counts.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<QuantityInput>")]
    pub piece_weight: Option<Option<QuantityInput>>,
    /// What a litre of it weighs; `null` removes it, so that the article's counts.
    #[serde(default, deserialize_with = "given")]
    #[schemars(with = "Option<QuantityInput>")]
    pub litre_weight: Option<Option<QuantityInput>>,
}

/// A new purchase price of an offer.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PurchasePriceAdditionInput {
    /// The identifier of the offer, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub offer_id: Uuid,
    /// The day the price applies from, `2025-11-12` for example: 2000-01-01 or later, tomorrow at
    /// the latest, one price per day.
    pub date: String,
    /// The amount of the pack in euros, excluding tax, zero or more, as a decimal text such as
    /// `9,40`.
    pub amount: String,
}

/// A correction of the amount of a purchase price.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(crate = "rmcp::schemars")]
pub struct PurchasePriceCorrectionInput {
    /// The identifier of the purchase price, as a tool gave it.
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Uuid,
    /// The amount of the pack in euros, excluding tax, zero or more, as a decimal text such as
    /// `9,40`.
    pub amount: String,
}

/// A page of the articles.
#[derive(Debug, Serialize)]
struct ArticlesPage {
    articles: Vec<ListedArticle>,
    next: Option<String>,
}

/// A page of the suppliers.
#[derive(Debug, Serialize)]
struct SuppliersPage {
    suppliers: Vec<ListedSupplier>,
    next: Option<String>,
}

/// A page of the purchase prices of an offer.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PurchasePricesPage {
    prices: Vec<AgedPurchasePrice>,
    current_price_id: Option<String>,
    today: String,
    next: Option<String>,
}

/// A purchase price and how many days before today its date is, none for today or a day after.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgedPurchasePrice {
    #[serde(flatten)]
    price: PurchasePrice,
    days_old: u32,
}

/// An article with its unit price today, its offers and its variants, and its facts for the
/// label with the exact values of its values per 100 g.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ArticleWithItsOffers {
    article: Article,
    unit_price: ArticleUnitPrice,
    offers: Vec<OfferWithItsUnitPrice>,
    variants: Vec<Variant>,
    #[serde(flatten)]
    facts: WithExact<ArticleFactsRead, ExactArticleFacts>,
}

/// The key of the age of a price answered beside its date.
const DAYS_OLD: &str = "daysOld";

/// The answer of an operation as `answer_of` gives it, with beside the date of each price it holds
/// how many days before `today` that date is, `daysOld`: beside `priceDate`, the day of the price
/// behind a unit price, and in a `currentPrice`, beside its `date`.
fn aged_answer_of<T: Serialize>(
    answered: Result<T, ErrorDto>,
    today: &CalendarDay,
) -> Result<CallToolResult, ErrorData> {
    match answered {
        Ok(answer) => {
            let mut value = serde_json::to_value(answer)
                .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
            with_days_old(&mut value, today);
            answer_of(Ok::<_, ErrorDto>(value))
        }
        Err(refusal) => refused(&refusal),
    }
}

fn with_days_old(value: &mut Value, today: &CalendarDay) {
    let day_of = |text: Option<&Value>| text.and_then(Value::as_str).map(CalendarDay::parse);
    match value {
        Value::Object(object) => {
            if let Some(Ok(day)) = day_of(object.get("priceDate")) {
                object.insert(DAYS_OLD.to_string(), day.days_before(today).into());
            }
            if let Some(Value::Object(current)) = object.get_mut("currentPrice")
                && let Some(Ok(day)) = day_of(current.get("date"))
            {
                current.insert(DAYS_OLD.to_string(), day.days_before(today).into());
            }
            object
                .values_mut()
                .for_each(|value| with_days_old(value, today));
        }
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| with_days_old(value, today)),
        _ => {}
    }
}

impl ComptoirMcp {
    /// The router of the tools of Purchasing.
    pub(super) fn purchasing_tools() -> ToolRouter<Self> {
        Self::purchasing_router()
    }

    /// Today at the venue, which the age of a price is counted to.
    async fn today(&self) -> CalendarDay {
        self.purchasing().ports().await.station_time.today()
    }

    /// The article that has the identifier as `read_article` answers it: the article, its unit
    /// price today, its offers and its variants.
    async fn article_with_its_offers(&self, id: Uuid) -> Result<ArticleWithItsOffers, ErrorDto> {
        let purchasing = self.purchasing();
        let ports = purchasing.ports().await;
        let article = read_article_inner(&ports, id).await?;
        let unit_price = read_unit_price_of_article_inner(&ports, id).await?;
        let listed = list_offers_and_variants_of_article_inner(&ports, id).await?;
        let facts = read_article_facts_with_exact_inner(&ports, id).await?;
        Ok(ArticleWithItsOffers {
            article,
            unit_price,
            offers: listed.offers,
            variants: listed.variants,
            facts,
        })
    }

    /// The article an operation on its variants answered, read again as `read_article` answers
    /// it, or the refusal of the operation.
    async fn article_after(
        &self,
        written: Result<ArticleOnItsPage, ErrorDto>,
    ) -> Result<CallToolResult, ErrorData> {
        let answered = match written.map(|article| Uuid::parse_str(&article.id)) {
            Ok(Ok(id)) => self.article_with_its_offers(id).await,
            Ok(Err(e)) => return Err(ErrorData::internal_error(e.to_string(), None)),
            Err(refusal) => Err(refusal),
        };
        aged_answer_of(answered, &self.today().await)
    }
}

#[tool_router(router = purchasing_router)]
impl ComptoirMcp {
    /// `list_articles_inner`, by page.
    #[tool(
        name = "list_articles",
        input_schema = input_schema_of::<PageInput>(),
        title = "Articles and their unit prices",
        description = "The articles bought, sorted by name, fifty a page: each with its type, its unit, its weights, how many offers it has, its preferred offer and its unit price today (`unitPrice`: `outcome` `priced` with the amount for the quantity `per`, the `priceDate` of the price it comes from and `daysOld`, how many days before today that date is, or `not_priced` with its `reason`: `no_offer`, `no_price`, `pack_does_not_convert`). `read_article` reads the offers and the variants of one. An exact number is given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth: a quantity under 0,005 reads 0,00 beside its exact ratio. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Articles and their unit prices",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_articles(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = list_articles_inner(&self.purchasing().ports().await).await;
        let page = listed.and_then(|listed| {
            let (articles, next) = page_of(listed.articles, input.after.as_deref())?;
            Ok(ArticlesPage { articles, next })
        });
        aged_answer_of(page, &self.today().await)
    }

    /// `read_article_inner`, `read_unit_price_of_article_inner` and
    /// `list_offers_of_article_inner`.
    #[tool(
        name = "read_article",
        input_schema = input_schema_of::<IdInput>(),
        title = "An article and its offers",
        description = "One article, its unit price today (or why it has none) and its offers, the preferred one first, each with its supplier, its pack, its details (brand, range, label, link, note), its current price, the unit price it gives, its variant (`variantId`, null for an article without variants) and whether it is the preferred offer of that variant. And its variants (`variants`, none for an article without variants), the variant for the article first: each with its name, how many offers it has, whether it is the variant for the article (whose preferred offer is the article's), its own weights (null where the article's count) and the unit price at its preferred offer (null without offer). And its facts for the label (`facts`, null for a packaging), as its page shows them: its allergens (`state` `not_typed`, said `Pas saisis`, or `typed` with their count, the tags of those it contains, a gluten or fruits à coque followed by its cereals or its nuts (`Gluten (blé)`), and of its traces), its values per 100 g (`not_typed`, or `typed` with their lines and their source, the offer and the day), and in `form` its name on the label as typed, the keys of its allergens, cereals, nuts and traces, its seven values as typed and the key of their source, with every key `change_article` takes (`allergenChoices`, `cerealChoices`, `nutChoices`, `sourceChoices`); `exact.values` gives its seven values as exact numbers, null while they are not typed. Beside the date of a price stands `daysOld`, how many days before today it is. An exact number is given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth: a quantity under 0,005 reads 0,00 beside its exact ratio. Read only.",
        annotations(
            title = "An article and its offers",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn read_article(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let read = self.article_with_its_offers(input.id).await;
        aged_answer_of(read, &self.today().await)
    }

    /// `list_purchase_prices_of_offer_inner`, by page.
    #[tool(
        name = "list_purchase_prices_of_offer",
        input_schema = input_schema_of::<OfferPricesInput>(),
        title = "Purchase prices of an offer",
        description = "The dated purchase prices of one offer, the latest first, fifty a page, a price dated after today included, each with `daysOld`, how many days before today its date is (0 for today or a day after); `currentPriceId` names the current price, the latest dated today or before, and `today` is the day it is read for. An amount is in euros, excluding tax, given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the cent. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Purchase prices of an offer",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_purchase_prices_of_offer(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: OfferPricesInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed =
            list_purchase_prices_of_offer_inner(&self.purchasing().ports().await, input.offer_id)
                .await;
        let today = self.today().await;
        answer_of(listed.and_then(|listed| {
            let (prices, next) = page_of(listed.prices, input.after.as_deref())?;
            let prices = prices
                .into_iter()
                .map(|price| AgedPurchasePrice {
                    days_old: CalendarDay::parse(&price.date)
                        .map(|day| day.days_before(&today))
                        .unwrap_or_default(),
                    price,
                })
                .collect();
            Ok(PurchasePricesPage {
                prices,
                current_price_id: listed.current_price_id,
                today: listed.today,
                next,
            })
        }))
    }

    /// `list_suppliers_inner`, by page.
    #[tool(
        name = "list_suppliers",
        input_schema = input_schema_of::<PageInput>(),
        title = "Suppliers",
        description = "The suppliers, sorted by name, fifty a page, each with its note and how many offers it has. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
        annotations(
            title = "Suppliers",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    pub async fn list_suppliers(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PageInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let listed = list_suppliers_inner(&self.purchasing().ports().await).await;
        answer_of(listed.and_then(|listed| {
            let (suppliers, next) = page_of(listed.suppliers, input.after.as_deref())?;
            Ok(SuppliersPage { suppliers, next })
        }))
    }

    /// `create_article_inner`.
    #[tool(
        name = "create_article",
        input_schema = input_schema_of::<ArticleCreationInput>(),
        title = "Create an article",
        description = "Creates an article, its name unique whatever the case of its letters. A weight is a mass above zero, in grams or kilograms, its value a decimal text. Its icon is the one its name suggests unless one is given. Answers the article. Kept in the change journal with your name.",
        annotations(
            title = "Create an article",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_article(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ArticleCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = ArticleCreation {
            piece_weight: input.piece_weight,
            litre_weight: input.litre_weight,
            name: input.name,
            article_type: input.article_type,
            unit: input.unit,
            icon: input.icon,
            first_offer: None,
        };
        answer_of(create_article_inner(&self.purchasing().ports().await, creation).await)
    }

    /// `change_article_inner`.
    #[tool(
        name = "change_article",
        input_schema = input_schema_of::<ArticleChangeInput>(),
        title = "Change an article",
        description = "Changes the fields given of an article: its name, its type, its weights, what a piece and what a litre of it weigh, each a mass above zero whose value is a decimal text (null removes one), its icon. Its unit stays as it is: another unit is refused on `unit`, as it changes through `change_article_dose`, which says and writes what follows in its offers, its recipes and its packaging. An article that recipes use as an ingredient cannot become packaging. And its facts for the label, as the sheet of the application takes them: the keys of the allergens it contains (`[]` for none), of the cereals of its gluten and of the nuts of its fruits à coque, at least one each, and of its traces, none it contains, each list given replacing what was typed; its seven values per 100 g (`nutrition`), each a decimal text, given together with `valuesSource` (`{}` takes them away), six refused `incomplete_values`; its name on the label, its allergens between asterisks, empty for its name. A packaging takes none (`not_a_food`). Every recipe that holds it draws its allergens and its values from them. Answers the article, `read_article` reading its facts. Kept in the change journal with your name.",
        annotations(
            title = "Change an article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_article(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: ArticleChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = ArticleChange {
            piece_weight: input.piece_weight,
            litre_weight: input.litre_weight,
            name: input.name,
            article_type: input.article_type,
            unit: input.unit,
            icon: input.icon,
            allergens: input.allergens,
            cereals: input.cereals,
            nut_kinds: input.nut_kinds,
            traces: input.traces,
            nutrition: input.nutrition.map(TypedValues::from),
            values_source: input.values_source,
            label_name: input.label_name,
        };
        answer_of(change_article_inner(&self.purchasing().ports().await, input.id, change).await)
    }

    /// `create_supplier_inner`.
    #[tool(
        name = "create_supplier",
        input_schema = input_schema_of::<SupplierCreationInput>(),
        title = "Create a supplier",
        description = "Creates a supplier, its name unique whatever the case of its letters, with a note if any. Answers the supplier. Kept in the change journal with your name.",
        annotations(
            title = "Create a supplier",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_supplier(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SupplierCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = SupplierCreation {
            name: input.name,
            note: input.note,
        };
        answer_of(create_supplier_inner(&self.purchasing().ports().await, creation).await)
    }

    /// `change_supplier_inner`.
    #[tool(
        name = "change_supplier",
        input_schema = input_schema_of::<SupplierChangeInput>(),
        title = "Change a supplier",
        description = "Changes the fields given of a supplier: its name, its note (null or empty removes it). Answers the supplier. Kept in the change journal with your name.",
        annotations(
            title = "Change a supplier",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_supplier(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: SupplierChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = SupplierChange {
            name: input.name,
            note: input.note,
        };
        answer_of(change_supplier_inner(&self.purchasing().ports().await, input.id, change).await)
    }

    /// `add_offer_inner`.
    #[tool(
        name = "add_offer",
        input_schema = input_schema_of::<OfferAdditionInput>(),
        title = "Add an offer",
        description = "Adds an offer to an article: a supplier, which does not change afterwards, the quantity the pack is sold in, its value a decimal text above zero, the name of the pack if any, and its brand, range, label, link to the page of the product and note if any. An article with variants takes it in one of them (`variantId`, required then, refused for an article without variants). With `price`, its day and the amount of its pack, the offer and its first price are added together, or neither when the price is refused (on `date` or `amount`). The first offer of an article becomes its preferred one, the first of a variant the preferred one of its variant. Answers the offer, with its current price. Kept in the change journal with your name.",
        annotations(
            title = "Add an offer",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_offer(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: OfferAdditionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let addition = OfferAddition {
            supplier_id: input.supplier_id,
            pack_size: input.pack_size,
            pack_name: input.pack_name,
            brand: input.brand,
            range: input.range,
            label: input.label,
            link: input.link,
            note: input.note,
            variant_id: input.variant_id,
            price: input.price.map(|price| PurchasePriceAddition {
                date: price.date,
                amount: price.amount,
            }),
        };
        let added =
            add_offer_inner(&self.purchasing().ports().await, input.article_id, addition).await;
        aged_answer_of(added, &self.today().await)
    }

    /// `change_offer_inner`.
    #[tool(
        name = "change_offer",
        input_schema = input_schema_of::<OfferChangeInput>(),
        title = "Change an offer",
        description = "Changes the fields given of an offer: the size of its pack, its value a decimal text above zero, the name of its pack, its brand, range, label, link to the page of the product and note (null or empty removes a name or a detail). Answers the offer. Kept in the change journal with your name.",
        annotations(
            title = "Change an offer",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_offer(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: OfferChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = OfferChange {
            pack_size: input.pack_size,
            pack_name: input.pack_name,
            brand: input.brand,
            range: input.range,
            label: input.label,
            link: input.link,
            note: input.note,
        };
        answer_of(change_offer_inner(&self.purchasing().ports().await, input.id, change).await)
    }

    /// `choose_preferred_offer_inner`.
    #[tool(
        name = "choose_preferred_offer",
        input_schema = input_schema_of::<PreferredOfferInput>(),
        title = "Choose the preferred offer",
        description = "Makes one offer of an article its preferred one, which its unit price is read from. For an article with variants, the offer becomes the preferred one of its variant, and the preferred one of the article only when its variant is the variant for the article (`choose_variant_for_article` makes it so). Answers the offers of the article. Kept in the change journal with your name.",
        annotations(
            title = "Choose the preferred offer",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn choose_preferred_offer(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PreferredOfferInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let choice = PreferredOfferChoice {
            offer_id: input.offer_id,
        };
        let chosen = choose_preferred_offer_inner(
            &self.purchasing().ports().await,
            input.article_id,
            choice,
        )
        .await;
        aged_answer_of(chosen, &self.today().await)
    }

    /// `add_purchase_price_inner`.
    #[tool(
        name = "add_purchase_price",
        input_schema = input_schema_of::<PurchasePriceAdditionInput>(),
        title = "Add a purchase price",
        description = "Adds a dated purchase price to an offer: the day it applies from and the amount of the pack in euros, excluding tax, as a decimal text. Answers the purchase price. Kept in the change journal with your name.",
        annotations(
            title = "Add a purchase price",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_purchase_price(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PurchasePriceAdditionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let addition = PurchasePriceAddition {
            amount: input.amount,
            date: input.date,
        };
        answer_of(
            add_purchase_price_inner(&self.purchasing().ports().await, input.offer_id, addition)
                .await,
        )
    }

    /// `correct_purchase_price_inner`.
    #[tool(
        name = "correct_purchase_price",
        input_schema = input_schema_of::<PurchasePriceCorrectionInput>(),
        title = "Correct a purchase price",
        description = "Corrects the amount of a purchase price, in euros, excluding tax, as a decimal text; its date and its offer do not change. Answers the purchase price. Kept in the change journal with your name.",
        annotations(
            title = "Correct a purchase price",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn correct_purchase_price(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: PurchasePriceCorrectionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let correction = PurchasePriceCorrection {
            amount: input.amount,
        };
        answer_of(
            correct_purchase_price_inner(&self.purchasing().ports().await, input.id, correction)
                .await,
        )
    }

    /// `create_variants_inner`.
    #[tool(
        name = "create_variants",
        input_schema = input_schema_of::<VariantsCreationInput>(),
        title = "Create the variants of an article",
        description = "Gives an article without variants its first two, such as `64 %` and `70 %` of one chocolate: every current offer of the article goes into the first (`firstName`), which becomes the variant for the article, and the second (`name`) starts without offer, with its own weights if it weighs otherwise than its article. A line of a recipe that asks for the article stays costed at its preferred offer. Further variants are added by `add_variant`, an offer of one by `add_offer` with its `variantId`. Answers the article as `read_article` reads it. Kept in the change journal with your name.",
        annotations(
            title = "Create the variants of an article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn create_variants(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: VariantsCreationInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let creation = VariantsCreation {
            first_name: input.first_name,
            name: input.name,
            piece_weight: input.piece_weight,
            litre_weight: input.litre_weight,
        };
        let created =
            create_variants_inner(&self.purchasing().ports().await, input.article_id, creation)
                .await;
        self.article_after(created).await
    }

    /// `add_variant_inner`.
    #[tool(
        name = "add_variant",
        input_schema = input_schema_of::<VariantAdditionInput>(),
        title = "Add a variant to an article",
        description = "Adds a variant without offer to an article that has variants (`create_variants` gives an article its first two): its name, unique among the variants of the article whatever the case of its letters, and its own weights if it weighs otherwise than its article, each a mass above zero whose value is a decimal text. Answers the article as `read_article` reads it. Kept in the change journal with your name.",
        annotations(
            title = "Add a variant to an article",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn add_variant(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: VariantAdditionInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let addition = VariantAddition {
            name: input.name,
            piece_weight: input.piece_weight,
            litre_weight: input.litre_weight,
        };
        let added =
            add_variant_inner(&self.purchasing().ports().await, input.article_id, addition).await;
        self.article_after(added).await
    }

    /// `change_variant_inner`.
    #[tool(
        name = "change_variant",
        input_schema = input_schema_of::<VariantChangeInput>(),
        title = "Change a variant of an article",
        description = "Changes the fields given of a variant of an article: its name, unique among the variants of the article whatever the case of its letters, and its own weights, what a piece and what a litre of it weigh, each a mass above zero whose value is a decimal text (null removes one, so that the article's counts). Answers its article as `read_article` reads it. Kept in the change journal with your name.",
        annotations(
            title = "Change a variant of an article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn change_variant(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: VariantChangeInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let change = VariantChange {
            name: input.name,
            piece_weight: input.piece_weight,
            litre_weight: input.litre_weight,
        };
        let changed =
            change_variant_inner(&self.purchasing().ports().await, input.id, change).await;
        self.article_after(changed).await
    }

    /// `choose_variant_for_article_inner`.
    #[tool(
        name = "choose_variant_for_article",
        input_schema = input_schema_of::<IdInput>(),
        title = "Choose the variant for an article",
        description = "Makes a variant, one that has an offer, the variant for its article: its preferred offer becomes the preferred offer of the article, which its unit price and the lines of recipes that ask for the article without a variant are costed at; the offer that was stays the preferred one of its own variant. Answers its article as `read_article` reads it. Kept in the change journal with your name.",
        annotations(
            title = "Choose the variant for an article",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    pub async fn choose_variant_for_article(
        &self,
        Parameters(arguments): Parameters<JsonObject>,
    ) -> Result<CallToolResult, ErrorData> {
        let input: IdInput = match input_of(arguments) {
            Ok(input) => input,
            Err(refusal) => return refused(&refusal),
        };
        let chosen =
            choose_variant_for_article_inner(&self.purchasing().ports().await, input.id).await;
        self.article_after(chosen).await
    }
}
