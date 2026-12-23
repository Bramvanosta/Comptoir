//! The operations a request asks, composed at the root of the application (CPT-16.11): each runs
//! through the use case of the context that keeps its object, with that context's rules and
//! ports, inside the write unit of the request, the asking's that keeps nothing or the
//! acceptance's that keeps it with the request accepted; never a write of its own. A refusal of an
//! operation is the typed error its command answers, written as that command writes it.

use comptoir_forecast::{
    CHARGE_OBJECT_KIND as FORECAST_CHARGE_OBJECT_KIND, ChargeChangeId, ChargeRepository as _,
    ChargeRequest, ChargeWritePorts, FINANCING_OBJECT_KIND, FinancingRequest,
    INVESTMENT_OBJECT_KIND, InvestmentRequest, InvestmentWritePorts, RemoveChargeChangeRequest,
    RemoveScenarioChangeRequest, SALE_OBJECT_KIND as FORECAST_SALE_OBJECT_KIND,
    SCENARIO_OBJECT_KIND, STAFF_MEMBER_OBJECT_KIND, SaleRequest, SaleWritePorts, ScenarioChangeId,
    ScenarioRepository as _, ScenarioRequest, ScenarioWritePorts, StaffMemberRequest,
    delete_charge, delete_financing, delete_investment, delete_sale, delete_scenario,
    delete_staff_member, remove_charge_change, remove_scenario_change,
};
use comptoir_journal::{Actor, Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::Refusal;
use comptoir_profitability::{
    APPLIANCE_OBJECT_KIND, CHANNEL_OBJECT_KIND, DeleteAppliancePorts, DeleteApplianceRequest,
    DeleteChannelPorts, DeleteChannelRequest, DeleteFixedChargeRequest,
    FIXED_CHARGE_AMOUNT_OBJECT_KIND, FIXED_CHARGE_OBJECT_KIND, FixedChargePorts,
    FixedChargeRepository, KWH_PRICE_OBJECT_KIND, PRODUCTION_HOURS_OBJECT_KIND,
    RemoveFixedChargeAmountRequest, RemoveKwhPriceRequest, RemovePackagingRequest,
    RemoveProductionHoursRequest, RemoveTargetHourlyRateRequest, SALE_OBJECT_KIND,
    SALE_PACKAGING_OBJECT_KIND, SalePorts, SaleRepository, StopSellingRequest,
    TARGET_HOURLY_RATE_OBJECT_KIND, WorkSettingPorts, delete_appliance, delete_channel,
    delete_fixed_charge, remove_fixed_charge_amount, remove_kwh_price, remove_packaging,
    remove_production_hours, remove_target_hourly_rate, stop_selling,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, AddPurchasePricesOutcome, AddPurchasePricesPorts,
    AddPurchasePricesRequest, ChangeArticleDosePorts, ChangeArticleDoseRequest, DeleteArticlePorts,
    DeleteArticleRequest, DeleteOfferPorts, DeleteOfferRequest, DeleteSupplierPorts,
    DeleteSupplierRequest, DeleteVariantPorts, DeleteVariantRequest, MergeArticlesPorts,
    MergeArticlesRequest, OFFER_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND, PriceOfTheList,
    PriceOfTheListOutcome, RemovePurchasePricePorts, RemovePurchasePriceRequest,
    SUPPLIER_OBJECT_KIND, VARIANT_OBJECT_KIND, add_purchase_prices, change_article_dose,
    delete_article, delete_offer, delete_supplier, delete_variant, merge_articles,
    remove_purchase_price,
};
use comptoir_recipes::{
    COMPONENT_OBJECT_KIND, DeleteRecipePorts, DeleteRecipeRequest, RECIPE_OBJECT_KIND,
    RecipeRepository, RemoveComponentPorts, RemoveComponentRequest, RemoveStepPorts,
    RemoveStepRequest, STEP_OBJECT_KIND, delete_recipe, remove_component, remove_step,
};
use comptoir_requests::{Asked, RequestedOperations};
use comptoir_sqlite::{SqliteStores, SqliteWriteUnit};
use serde_json::Value;
use tokio::sync::Mutex;
use uuid::Uuid;

use super::appliances::appliance_not_deleted;
use super::articles::article_not_deleted;
use super::channels::channel_not_deleted;
use super::components::component_not_removed;
use super::doses::{dose_asked, dose_of_a_request, dose_refused};
use super::moves::{ArticleMergeAsked, merge_refused};
use super::offers::offer_not_deleted;
use super::purchase_prices::price_not_removed;
use super::recipe_draft::{DraftCreationPorts, draft_created_in, draft_read, draft_refused};
use super::recipes::recipe_not_deleted;
use super::steps::step_not_removed;
use super::suppliers::supplier_not_deleted;
use super::variants::variant_not_deleted;
use crate::contract::{DraftCreation, ErrorDto, PriceOfTheListReason, PriceOfTheListRefused};
use crate::purchasing::PurchasingPorts;
use crate::purchasing::{WhatFollowsADoseInTheContexts, WhatUsesAnArticle, WhereAnArticleIsUsed};
use crate::recipes::{AppliancesOfProfitability, IngredientsOfPurchasing, RecipesAndPurchasing};
use crate::sales::SalesOfProfitability;

/// A failure of the stores of SQLite.
type StoreError = <SqliteWriteUnit as WriteUnit>::Error;

/// The ports of Purchasing on SQLite, as the application composes them: the unit every request
/// runs in, what gives an identifier, the time at the station, and what the refusals are read
/// with outside any unit.
pub type SqlitePurchasingPorts<'a> = PurchasingPorts<
    'a,
    SqliteWriteUnit,
    WhatUsesAnArticle,
    WhereAnArticleIsUsed,
    SalesOfProfitability,
>;

/// The kinds of objects a request deletes or removes, as the journal names them: every deletion
/// and removal of Purchasing, Recipes and Profitability (CPT-16.3).
pub const DELETABLE_KINDS: [&str; 25] = [
    ARTICLE_OBJECT_KIND,
    VARIANT_OBJECT_KIND,
    OFFER_OBJECT_KIND,
    PURCHASE_PRICE_OBJECT_KIND,
    SUPPLIER_OBJECT_KIND,
    RECIPE_OBJECT_KIND,
    COMPONENT_OBJECT_KIND,
    STEP_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND,
    FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    TARGET_HOURLY_RATE_OBJECT_KIND,
    PRODUCTION_HOURS_OBJECT_KIND,
    KWH_PRICE_OBJECT_KIND,
    SALE_OBJECT_KIND,
    SALE_PACKAGING_OBJECT_KIND,
    CHANNEL_OBJECT_KIND,
    APPLIANCE_OBJECT_KIND,
    FORECAST_SALE_OBJECT_KIND,
    FORECAST_CHARGE_OBJECT_KIND,
    FORECAST_CHARGE_CHANGE_KIND,
    STAFF_MEMBER_OBJECT_KIND,
    INVESTMENT_OBJECT_KIND,
    FINANCING_OBJECT_KIND,
    SCENARIO_OBJECT_KIND,
    FORECAST_SCENARIO_CHANGE_KIND,
];

/// The word a request keeps for the removal of a dated change of a charge of the forecast
/// (CPT-27.34): a change has no entry of its own in the journal, its charge's tells it, so the
/// request names it by its own identifier under a kind of its own and is named by its charge.
pub const FORECAST_CHARGE_CHANGE_KIND: &str = "forecast-charge-change";

/// The word a request keeps for the removal of a change of a scenario of the forecast
/// (CPT-27.34), named by its scenario as a dated change of a charge is by its charge.
pub const FORECAST_SCENARIO_CHANGE_KIND: &str = "forecast-scenario-change";

/// The kind of the object a change removed belongs to, which the removal changes and does not take
/// with it: a charge for a dated change, a scenario for a change of a scenario; none for any other
/// deletion.
pub fn owner_of_a_change(kind: &str) -> Option<&'static str> {
    match kind {
        FORECAST_CHARGE_CHANGE_KIND => Some(FORECAST_CHARGE_OBJECT_KIND),
        FORECAST_SCENARIO_CHANGE_KIND => Some(SCENARIO_OBJECT_KIND),
        _ => None,
    }
}

/// The write unit a use case runs in when a request runs it: the unit of the request itself,
/// whose stores and entries it lends, so that the operation and the request are one write. What
/// the work gives is given back whether it keeps or undoes it: a refusal answers it, and the
/// request then undoes the whole unit.
struct WithinTheUnit<'s> {
    lent: Mutex<(&'s mut SqliteStores, &'s mut Entries)>,
}

impl<'s> WithinTheUnit<'s> {
    fn of(stores: &'s mut SqliteStores, entries: &'s mut Entries) -> Self {
        Self {
            lent: Mutex::new((stores, entries)),
        }
    }
}

impl WriteUnit for WithinTheUnit<'_> {
    type Stores = SqliteStores;
    type Error = StoreError;

    async fn run<R, W>(&self, _actor: &Actor, work: W) -> Result<R, WriteFailure<StoreError>>
    where
        W: AsyncFnOnce(&mut SqliteStores, &mut Entries) -> Result<Outcome<R>, StoreError>,
    {
        let mut lent = self.lent.lock().await;
        let (stores, entries) = &mut *lent;
        match work(stores, entries).await {
            Ok(Outcome::Commit(given) | Outcome::Undo(given)) => Ok(given),
            Err(failure) => Err(WriteFailure::Failed(failure)),
        }
    }
}

/// The operations of the requests, run with the actor of the unit of the request: the assistant
/// at the asking, the person at the acceptance. The ports of Purchasing give the identifiers and
/// the time at the station, and read again what a refusal names, outside any unit.
pub struct OperationsOfTheRequests<'a> {
    pub purchasing: &'a SqlitePurchasingPorts<'a>,
}

/// What an operation gave: done, or refused as its command refuses it.
type Ran = Result<(), ErrorDto>;

/// A use case's answer as an operation's: a failure of the stores fails the unit, any other
/// failure is answered as the database's.
fn ran<T, O>(
    done: Result<Result<T, Refusal<O>>, WriteFailure<StoreError>>,
    refused: impl FnOnce(Refusal<O>) -> ErrorDto,
) -> Result<Ran, StoreError> {
    match done {
        Ok(Ok(_)) => Ok(Ok(())),
        Ok(Err(refusal)) => Ok(Err(refused(refusal))),
        Err(WriteFailure::Failed(failure)) => Err(failure),
        Err(failure) => Ok(Err(ErrorDto::database(failure))),
    }
}

/// An answer already written as its command writes it, as an operation's.
fn written<T>(done: Result<T, ErrorDto>) -> Ran {
    done.map(|_| ())
}

impl RequestedOperations<SqliteStores> for OperationsOfTheRequests<'_> {
    type Error = StoreError;
    type Outcome = ErrorDto;

    async fn run(
        &self,
        stores: &mut SqliteStores,
        entries: &mut Entries,
        actor: &Actor,
        asked: &Asked,
    ) -> Result<Result<(), Refusal<ErrorDto>>, StoreError> {
        let ran = match asked {
            Asked::Deletion { object } => {
                let Ok(id) = Uuid::parse_str(&object.id) else {
                    let refused = ErrorDto::invalid_input("objectId", "the identifier is not one");
                    return Ok(Err(refusal_of(refused)));
                };
                self.deleted(stores, entries, actor, &object.kind, id)
                    .await?
            }
            Asked::SupplierPrices {
                supplier_id,
                day,
                prices,
            } => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = AddPurchasePricesRequest {
                    supplier_id: (*supplier_id).into(),
                    date: *day,
                    prices: prices
                        .iter()
                        .map(|price| PriceOfTheList {
                            offer_id: price.offer_id.into(),
                            amount: price.amount.clone(),
                        })
                        .collect(),
                    actor: actor.clone(),
                };
                let ports = AddPurchasePricesPorts {
                    writes: &unit,
                    ids: self.purchasing.ids,
                    station_time: self.purchasing.station_time,
                };
                ran(add_purchase_prices(ports, request).await, prices_refused)?
            }
            Asked::WholeRecipe { recipe } => {
                self.recipe_written_whole(stores, entries, actor, recipe)
                    .await?
            }
            Asked::Merge {
                merged_article_id,
                kept_article_id,
                preferred_offer_id,
            } => {
                let unit = WithinTheUnit::of(stores, entries);
                let ports = MergeArticlesPorts {
                    writes: &unit,
                    uses: &WhatUsesAnArticle,
                    sales: &SalesOfProfitability,
                };
                let request = MergeArticlesRequest {
                    kept_article_id: (*kept_article_id).into(),
                    merged_article_id: (*merged_article_id).into(),
                    preferred_offer_id: preferred_offer_id.map(Into::into),
                    actor: actor.clone(),
                };
                let asked = ArticleMergeAsked {
                    kept_article_id: *kept_article_id,
                    merged_article_id: *merged_article_id,
                    preferred_offer_id: *preferred_offer_id,
                };
                ran(merge_articles(ports, request).await, |refusal| {
                    merge_refused(refusal, asked)
                })?
            }
            Asked::Dose { article_id, dose } => {
                // The dose as the tool sent it, read again as its command reads it.
                let asked = dose_of_a_request(dose)
                    .ok_or_else(|| ErrorDto::invalid_input("dose", "the dose asked is not one"))
                    .and_then(|typed| dose_asked(&typed));
                match asked {
                    Err(refused) => Err(refused),
                    Ok(asked) => {
                        let unit = WithinTheUnit::of(stores, entries);
                        let ports = ChangeArticleDosePorts {
                            writes: &unit,
                            follows: &WhatFollowsADoseInTheContexts,
                            sales: &SalesOfProfitability,
                        };
                        let request = ChangeArticleDoseRequest {
                            article_id: (*article_id).into(),
                            asked,
                            actor: actor.clone(),
                        };
                        ran(change_article_dose(ports, request).await, dose_refused)?
                    }
                }
            }
        };
        Ok(ran.map_err(refusal_of))
    }
}

/// A refusal of an operation as the request carries it.
fn refusal_of(refused: ErrorDto) -> Refusal<ErrorDto> {
    let message = match &refused {
        ErrorDto::InvalidInput { message, .. } => message.clone(),
        _ => "the operation the request asks refuses it".to_string(),
    };
    Refusal {
        outcome: refused,
        message,
    }
}

impl OperationsOfTheRequests<'_> {
    /// The deletion or the removal of the object of the kind, through the use case of its
    /// context; the owner of a component, a step, an amount, a sale or a packaging read first in
    /// the unit, as their undo reads it.
    async fn deleted(
        &self,
        stores: &mut SqliteStores,
        entries: &mut Entries,
        actor: &Actor,
        kind: &str,
        id: Uuid,
    ) -> Result<Ran, StoreError> {
        let actor = actor.clone();
        let purchasing = self.purchasing;
        Ok(match kind {
            ARTICLE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let ports = DeleteArticlePorts {
                    writes: &unit,
                    uses: &WhatUsesAnArticle,
                    sales: &SalesOfProfitability,
                };
                let request = DeleteArticleRequest {
                    id: id.into(),
                    actor,
                };
                match delete_article(ports, request).await {
                    Ok(Err(refusal)) => Err(article_not_deleted(purchasing, id, refusal).await),
                    done => ran(done, |_: Refusal<_>| unreachable_refusal())?,
                }
            }
            VARIANT_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let ports = DeleteVariantPorts {
                    writes: &unit,
                    uses: &WhatUsesAnArticle,
                };
                let request = DeleteVariantRequest {
                    id: id.into(),
                    actor,
                };
                ran(delete_variant(ports, request).await, variant_not_deleted)?
            }
            OFFER_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let ports = DeleteOfferPorts {
                    writes: &unit,
                    uses: &WhatUsesAnArticle,
                };
                let request = DeleteOfferRequest {
                    id: id.into(),
                    actor,
                };
                ran(delete_offer(ports, request).await, offer_not_deleted)?
            }
            PURCHASE_PRICE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = RemovePurchasePriceRequest {
                    id: id.into(),
                    actor,
                };
                let ports = RemovePurchasePricePorts { writes: &unit };
                ran(
                    remove_purchase_price(ports, request).await,
                    price_not_removed,
                )?
            }
            SUPPLIER_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = DeleteSupplierRequest {
                    id: id.into(),
                    actor,
                };
                let ports = DeleteSupplierPorts { writes: &unit };
                ran(delete_supplier(ports, request).await, supplier_not_deleted)?
            }
            RECIPE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let ports = DeleteRecipePorts {
                    writes: &unit,
                    sales: &SalesOfProfitability,
                };
                let request = DeleteRecipeRequest {
                    id: id.into(),
                    actor,
                };
                ran(delete_recipe(ports, request).await, recipe_not_deleted)?
            }
            COMPONENT_OBJECT_KIND => {
                let Some(recipe_id) = stores.recipe_of_component_for_change(id.into()).await?
                else {
                    return Ok(Err(ErrorDto::UnknownComponent {
                        message: unknown_message("component", id),
                    }));
                };
                let unit = WithinTheUnit::of(stores, entries);
                let request = RemoveComponentRequest {
                    recipe_id,
                    component_id: id.into(),
                    actor,
                };
                let ports = RemoveComponentPorts { writes: &unit };
                ran(
                    remove_component(ports, request).await,
                    component_not_removed,
                )?
            }
            STEP_OBJECT_KIND => {
                let Some(recipe_id) = stores.recipe_of_step_for_change(id.into()).await? else {
                    return Ok(Err(ErrorDto::UnknownStep {
                        message: unknown_message("step", id),
                    }));
                };
                let unit = WithinTheUnit::of(stores, entries);
                let request = RemoveStepRequest {
                    recipe_id,
                    step_id: id.into(),
                    actor,
                };
                let ports = RemoveStepPorts { writes: &unit };
                ran(remove_step(ports, request).await, step_not_removed)?
            }
            FIXED_CHARGE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = DeleteFixedChargeRequest {
                    id: id.into(),
                    actor,
                };
                let done = delete_fixed_charge(FixedChargePorts { writes: &unit }, request).await;
                let done = stored(done)?;
                written(super::fixed_charges::written(done, ""))
            }
            FIXED_CHARGE_AMOUNT_OBJECT_KIND => {
                let Some(charge_id) = stores.charge_of_amount_for_change(id.into()).await? else {
                    return Ok(Err(unknown_field("id", "fixed charge amount", id)));
                };
                let unit = WithinTheUnit::of(stores, entries);
                let request = RemoveFixedChargeAmountRequest {
                    charge_id,
                    amount_id: id.into(),
                    actor,
                };
                let done =
                    remove_fixed_charge_amount(FixedChargePorts { writes: &unit }, request).await;
                let done = stored(done)?;
                written(super::fixed_charges::written(done, ""))
            }
            TARGET_HOURLY_RATE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = RemoveTargetHourlyRateRequest {
                    id: id.into(),
                    actor,
                };
                let ports = WorkSettingPorts { writes: &unit };
                let done = remove_target_hourly_rate(ports, request).await;
                let done = stored(done)?;
                written(super::work_settings::written(done, None))
            }
            PRODUCTION_HOURS_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = RemoveProductionHoursRequest {
                    id: id.into(),
                    actor,
                };
                let ports = WorkSettingPorts { writes: &unit };
                let done = remove_production_hours(ports, request).await;
                let done = stored(done)?;
                written(super::work_settings::written(done, None))
            }
            KWH_PRICE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = RemoveKwhPriceRequest {
                    id: id.into(),
                    actor,
                };
                let ports = WorkSettingPorts { writes: &unit };
                let done = remove_kwh_price(ports, request).await;
                let done = stored(done)?;
                written(super::work_settings::written(done, None))
            }
            SALE_OBJECT_KIND => {
                let Some(sale) = stores.find_sale_by_id_for_change(id.into()).await? else {
                    return Ok(Err(unknown_field("id", "sale", id)));
                };
                let unit = WithinTheUnit::of(stores, entries);
                let product = sale.product();
                let request = StopSellingRequest {
                    channel_id: sale.channel_id(),
                    product,
                    actor,
                };
                let done = stop_selling(SalePorts { writes: &unit }, request).await;
                let done = stored(done)?;
                written(super::sales::written(done, product, None))
            }
            SALE_PACKAGING_OBJECT_KIND => {
                let sale = match stores.sale_of_packaging_for_change(id.into()).await? {
                    Some(sale) => stores.find_sale_by_id_for_change(sale).await?,
                    None => None,
                };
                let packaging = sale.as_ref().and_then(|sale| {
                    let mut packed = sale.packaging().iter();
                    packed
                        .find(|packaging| Uuid::from(packaging.id) == id)
                        .cloned()
                });
                let (Some(sale), Some(packaging)) = (sale, packaging) else {
                    return Ok(Err(unknown_field("id", "packaging", id)));
                };
                let unit = WithinTheUnit::of(stores, entries);
                let product = sale.product();
                let request = RemovePackagingRequest {
                    channel_id: sale.channel_id(),
                    product,
                    article_id: packaging.article_id,
                    actor,
                };
                let done = remove_packaging(SalePorts { writes: &unit }, request).await;
                let done = stored(done)?;
                written(super::sales::written(done, product, None))
            }
            CHANNEL_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let ports = DeleteChannelPorts {
                    writes: &unit,
                    products: &RecipesAndPurchasing,
                };
                let request = DeleteChannelRequest {
                    id: id.into(),
                    actor,
                };
                ran(delete_channel(ports, request).await, channel_not_deleted)?
            }
            APPLIANCE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let ports = DeleteAppliancePorts {
                    writes: &unit,
                    recipes: &RecipesAndPurchasing,
                };
                let request = DeleteApplianceRequest {
                    id: id.into(),
                    actor,
                };
                ran(
                    delete_appliance(ports, request).await,
                    appliance_not_deleted,
                )?
            }
            FORECAST_SALE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = SaleRequest {
                    id: id.into(),
                    actor,
                };
                let done = stored(delete_sale(SaleWritePorts { writes: &unit }, request).await)?;
                written(super::forecast::sale_written(done, "", "basket"))
            }
            FORECAST_CHARGE_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = ChargeRequest {
                    id: id.into(),
                    actor,
                };
                let done =
                    stored(delete_charge(ChargeWritePorts { writes: &unit }, request).await)?;
                written(super::forecast_charges::charge_written(done, ""))
            }
            FORECAST_CHARGE_CHANGE_KIND => {
                let change = ChargeChangeId::from(id);
                let charges = stores.find_charges_for_change().await?;
                let Some(charge) = charges
                    .iter()
                    .find(|charge| charge.changes().iter().any(|dated| dated.id == change))
                else {
                    return Ok(Err(unknown_field("id", "change of a charge", id)));
                };
                let request = RemoveChargeChangeRequest {
                    charge: charge.id(),
                    change,
                    actor,
                };
                let unit = WithinTheUnit::of(stores, entries);
                let done = stored(
                    remove_charge_change(ChargeWritePorts { writes: &unit }, request).await,
                )?;
                written(super::forecast_charges::charge_written(done, ""))
            }
            STAFF_MEMBER_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = StaffMemberRequest {
                    id: id.into(),
                    actor,
                };
                let done =
                    stored(delete_staff_member(ChargeWritePorts { writes: &unit }, request).await)?;
                written(super::forecast_charges::staff_written(done, ""))
            }
            INVESTMENT_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = InvestmentRequest {
                    id: id.into(),
                    actor,
                };
                let done = stored(
                    delete_investment(InvestmentWritePorts { writes: &unit }, request).await,
                )?;
                written(super::forecast_investments::investment_written(
                    done, "", "",
                ))
            }
            FINANCING_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = FinancingRequest {
                    id: id.into(),
                    actor,
                };
                let done = stored(
                    delete_financing(InvestmentWritePorts { writes: &unit }, request).await,
                )?;
                written(super::forecast_investments::financing_written(done, ""))
            }
            SCENARIO_OBJECT_KIND => {
                let unit = WithinTheUnit::of(stores, entries);
                let request = ScenarioRequest {
                    id: id.into(),
                    actor,
                };
                let done =
                    stored(delete_scenario(ScenarioWritePorts { writes: &unit }, request).await)?;
                written(super::forecast_scenarios::scenario_done(done, "", ""))
            }
            FORECAST_SCENARIO_CHANGE_KIND => {
                let change = ScenarioChangeId::from(id);
                let scenarios = stores.find_scenarios_for_change().await?;
                let Some(scenario) = scenarios.iter().find(|scenario| {
                    scenario
                        .changes()
                        .iter()
                        .any(|changed| changed.id == change)
                }) else {
                    return Ok(Err(unknown_field("id", "change of a scenario", id)));
                };
                let request = RemoveScenarioChangeRequest {
                    scenario: scenario.id(),
                    change,
                    actor,
                };
                let unit = WithinTheUnit::of(stores, entries);
                let done = stored(
                    remove_scenario_change(ScenarioWritePorts { writes: &unit }, request).await,
                )?;
                written(super::forecast_scenarios::scenario_done(done, "", ""))
            }
            other => Err(ErrorDto::invalid_input(
                "objectKind",
                &format!("no deletion asked of an object of the kind {other}"),
            )),
        })
    }

    /// A recipe written whole, read as a draft kept is read, its articles outside the unit, then
    /// created in the unit of the request through the rules of a recipe typed by hand.
    async fn recipe_written_whole(
        &self,
        stores: &mut SqliteStores,
        entries: &mut Entries,
        actor: &Actor,
        recipe: &Value,
    ) -> Result<Ran, StoreError> {
        let draft: DraftCreation = match whole_recipe_read(recipe) {
            Ok(draft) => draft,
            Err(refused) => return Ok(Err(refused)),
        };
        let purchasing = self.purchasing;
        let ports = DraftCreationPorts {
            unit: purchasing.unit,
            ingredients: &IngredientsOfPurchasing,
            ids: purchasing.ids,
            actor,
        };
        let read = match draft_read(&ports, &draft).await {
            Ok(read) => read,
            Err(refused) => return Ok(Err(refused)),
        };
        let appliances = AppliancesOfProfitability::new(purchasing.unit);
        let created = draft_created_in(
            stores,
            entries,
            (&IngredientsOfPurchasing, &appliances),
            purchasing.ids,
            &read,
        )
        .await?;
        let (Outcome::Commit(created) | Outcome::Undo(created)) = created;
        Ok(created.map(|_| ()).map_err(|refusal| match refusal {
            Ok(refusal) => draft_refused(&draft, &read.to_create, &refusal),
            Err(refused) => refused,
        }))
    }
}

/// The recipe of a request read as a draft kept: refused on `recipe` when it is not one.
pub fn whole_recipe_read(recipe: &Value) -> Result<DraftCreation, ErrorDto> {
    serde_path_to_error::deserialize(recipe).map_err(|error| {
        let path = error.path().to_string();
        let field = if path == "." {
            "recipe".to_string()
        } else {
            format!("recipe.{path}")
        };
        ErrorDto::invalid_input(field, &error.into_inner().to_string())
    })
}

/// A failure of the stores in a use case whose answer a command writes fails the unit; any other
/// answer is given back for the command's writing.
fn stored<T>(
    done: Result<T, WriteFailure<StoreError>>,
) -> Result<Result<T, WriteFailure<StoreError>>, StoreError> {
    match done {
        Err(WriteFailure::Failed(failure)) => Err(failure),
        other => Ok(other),
    }
}

fn unknown_message(object: &str, id: Uuid) -> String {
    crate::contract::sentence_of(&format!("no {object} has the identifier {id}"))
}

/// An object of a dated value or of a sale none has, refused on its identifier.
fn unknown_field(field: &str, object: &str, id: Uuid) -> ErrorDto {
    let message = format!("no {object} has the identifier {id}");
    ErrorDto::invalid_input(field, &message)
}

/// A refusal a use case does not give, answered as the database's should one ever come.
fn unreachable_refusal() -> ErrorDto {
    ErrorDto::database("a refusal answered twice")
}

/// The refusal of the prices of a supplier as the typed error: the day on `day`, an empty list on
/// `prices`, an amount on its path (`prices.2.amount`), a supplier none has, and any other price
/// at its place with why and its sentence.
fn prices_refused(refusal: Refusal<AddPurchasePricesOutcome>) -> ErrorDto {
    match refusal.outcome {
        AddPurchasePricesOutcome::InvalidDate => ErrorDto::invalid_input("day", &refusal.message),
        AddPurchasePricesOutcome::NoPrice => ErrorDto::invalid_input("prices", &refusal.message),
        AddPurchasePricesOutcome::UnknownSupplier => ErrorDto::UnknownSupplier {
            message: crate::contract::sentence_of(&refusal.message),
        },
        AddPurchasePricesOutcome::PriceRefused {
            place,
            offer_id,
            refused,
        } => {
            let reason = match refused {
                PriceOfTheListOutcome::InvalidAmount => {
                    let field = format!("prices.{place}.amount");
                    return ErrorDto::invalid_input(field, &refusal.message);
                }
                PriceOfTheListOutcome::UnknownOffer => PriceOfTheListReason::UnknownOffer,
                PriceOfTheListOutcome::OfferOfAnotherSupplier => {
                    PriceOfTheListReason::OfferOfAnotherSupplier
                }
                PriceOfTheListOutcome::DateAlreadyPriced => PriceOfTheListReason::DateAlreadyPriced,
                PriceOfTheListOutcome::OfferGivenTwice => PriceOfTheListReason::OfferGivenTwice,
            };
            let why = match reason {
                PriceOfTheListReason::UnknownOffer => "son offre n'existe pas",
                PriceOfTheListReason::OfferOfAnotherSupplier => {
                    "son offre est achet\u{E9}e chez un autre fournisseur"
                }
                PriceOfTheListReason::DateAlreadyPriced => {
                    "son offre a d\u{E9}j\u{E0} un prix ce jour-l\u{E0}"
                }
                PriceOfTheListReason::OfferGivenTwice => {
                    "son offre a d\u{E9}j\u{E0} un prix plus haut dans la liste"
                }
            };
            ErrorDto::PriceOfTheListRefused {
                message: crate::contract::sentence_of(&refusal.message),
                data: PriceOfTheListRefused {
                    place: u32::try_from(place).unwrap_or(u32::MAX),
                    field: format!("prices.{place}.offerId"),
                    offer_id: Uuid::from(offer_id).to_string(),
                    reason,
                    said: format!(
                        "Le prix {} de la liste est refus\u{E9}\u{A0}: {why}.",
                        place + 1
                    ),
                },
            }
        }
    }
}
