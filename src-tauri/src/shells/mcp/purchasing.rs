//! The tools of Purchasing: its articles with their unit prices, an article with its offers, the
//! purchase prices of an offer and the suppliers, read in pages; the articles, the suppliers, the
//! offers and the purchase prices created and changed, never deleted (Q-209). Each tool converts
//! its input and calls the same `*_inner` operation as the command of the application, on the
//! Purchasing the assistant writes (`ComptoirMcp::purchasing`), so every write is journaled with
//! the name its client declared. An amount or a quantity is taken as the decimal text a person
//! types, which the operation reads as it reads what the window sends.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, JsonObject};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData, tool, tool_router};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::answers::{
    IdInput, PageInput, QuantityInput, answer_of, input_of, input_schema_of, page_of, refused,
};
use super::server::ComptoirMcp;
use crate::commands::{
    add_offer_inner, add_purchase_price_inner, change_article_inner, change_offer_inner,
    change_supplier_inner, choose_preferred_offer_inner, correct_purchase_price_inner,
    create_article_inner, create_supplier_inner, list_articles_inner, list_offers_of_article_inner,
    list_purchase_prices_of_offer_inner, list_suppliers_inner, read_article_inner,
    read_unit_price_of_article_inner,
};
use crate::contract::{
    Article, ArticleChange, ArticleCreation, ArticleType, ArticleUnitPrice, ListedArticle,
    ListedSupplier, OfferAddition, OfferChange, OfferWithItsUnitPrice, PreferredOfferChoice,
    PurchasePrice, PurchasePriceAddition, PurchasePriceCorrection, SupplierChange,
    SupplierCreation, Unit, given, present,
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
    prices: Vec<PurchasePrice>,
    current_price_id: Option<String>,
    today: String,
    next: Option<String>,
}

/// An article with its unit price today and its offers.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ArticleWithItsOffers {
    article: Article,
    unit_price: ArticleUnitPrice,
    offers: Vec<OfferWithItsUnitPrice>,
}

impl ComptoirMcp {
    /// The router of the tools of Purchasing.
    pub(super) fn purchasing_tools() -> ToolRouter<Self> {
        Self::purchasing_router()
    }
}

#[tool_router(router = purchasing_router)]
impl ComptoirMcp {
    /// `list_articles_inner`, by page.
    #[tool(
        name = "list_articles",
        input_schema = input_schema_of::<PageInput>(),
        title = "Articles and their unit prices",
        description = "The articles bought, sorted by name, fifty a page: each with its type, its unit, its weights, how many offers it has, its preferred offer and its unit price today (`unitPrice`: `outcome` `priced` with the amount for the quantity `per`, or `not_priced` with its `reason`: `no_offer`, `no_price`, `pack_does_not_convert`). An exact number is given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth: a quantity under 0,005 reads 0,00 beside its exact ratio. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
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
        let listed = list_articles_inner(&self.purchasing().ports()).await;
        answer_of(listed.and_then(|listed| {
            let (articles, next) = page_of(listed.articles, input.after.as_deref())?;
            Ok(ArticlesPage { articles, next })
        }))
    }

    /// `read_article_inner`, `read_unit_price_of_article_inner` and
    /// `list_offers_of_article_inner`.
    #[tool(
        name = "read_article",
        input_schema = input_schema_of::<IdInput>(),
        title = "An article and its offers",
        description = "One article, its unit price today (or why it has none) and its offers, the preferred one first, each with its supplier, its pack, its current price and the unit price it gives. An exact number is given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the hundredth: a quantity under 0,005 reads 0,00 beside its exact ratio. Read only.",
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
        let purchasing = self.purchasing();
        let ports = purchasing.ports();
        let read = async {
            let article = read_article_inner(&ports, input.id).await?;
            let unit_price = read_unit_price_of_article_inner(&ports, input.id).await?;
            let offers = list_offers_of_article_inner(&ports, input.id).await?;
            Ok(ArticleWithItsOffers {
                article,
                unit_price,
                offers: offers.offers,
            })
        };
        answer_of(read.await)
    }

    /// `list_purchase_prices_of_offer_inner`, by page.
    #[tool(
        name = "list_purchase_prices_of_offer",
        input_schema = input_schema_of::<OfferPricesInput>(),
        title = "Purchase prices of an offer",
        description = "The dated purchase prices of one offer, the latest first, fifty a page, a price dated after today included; `currentPriceId` names the current price, the latest dated today or before, and `today` is the day it is read for. An amount is in euros, excluding tax, given as `numerator` and `denominator` beside `rounded`, a decimal text rounded to the cent. `next` is the mark of the next page, null on the last: give it as `after`. Read only.",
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
            list_purchase_prices_of_offer_inner(&self.purchasing().ports(), input.offer_id).await;
        answer_of(listed.and_then(|listed| {
            let (prices, next) = page_of(listed.prices, input.after.as_deref())?;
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
        let listed = list_suppliers_inner(&self.purchasing().ports()).await;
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
        answer_of(create_article_inner(&self.purchasing().ports(), creation).await)
    }

    /// `change_article_inner`.
    #[tool(
        name = "change_article",
        input_schema = input_schema_of::<ArticleChangeInput>(),
        title = "Change an article",
        description = "Changes the fields given of an article: its name, its type, its unit, its weights (null removes one), its icon. An article that recipes use as an ingredient cannot become packaging. Answers the article. Kept in the change journal with your name.",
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
        };
        answer_of(change_article_inner(&self.purchasing().ports(), input.id, change).await)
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
        answer_of(create_supplier_inner(&self.purchasing().ports(), creation).await)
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
        answer_of(change_supplier_inner(&self.purchasing().ports(), input.id, change).await)
    }

    /// `add_offer_inner`.
    #[tool(
        name = "add_offer",
        input_schema = input_schema_of::<OfferAdditionInput>(),
        title = "Add an offer",
        description = "Adds an offer to an article: a supplier, which does not change afterwards, the quantity the pack is sold in, its value a decimal text above zero, the name of the pack if any, and its brand, range, label, link to the page of the product and note if any. The first offer of an article becomes its preferred one. Answers the offer. Kept in the change journal with your name.",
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
            // The assistant does not offer the variants yet: an article with variants refuses it.
            variant_id: None,
        };
        answer_of(add_offer_inner(&self.purchasing().ports(), input.article_id, addition).await)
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
        answer_of(change_offer_inner(&self.purchasing().ports(), input.id, change).await)
    }

    /// `choose_preferred_offer_inner`.
    #[tool(
        name = "choose_preferred_offer",
        input_schema = input_schema_of::<PreferredOfferInput>(),
        title = "Choose the preferred offer",
        description = "Makes one offer of an article its preferred one, which its unit price is read from. Answers the offers of the article. Kept in the change journal with your name.",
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
        answer_of(
            choose_preferred_offer_inner(&self.purchasing().ports(), input.article_id, choice)
                .await,
        )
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
            add_purchase_price_inner(&self.purchasing().ports(), input.offer_id, addition).await,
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
            correct_purchase_price_inner(&self.purchasing().ports(), input.id, correction).await,
        )
    }
}
