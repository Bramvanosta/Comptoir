//! Profitability: the material cost of recipes, computed by one pure function over inputs in its
//! own words, as Recipes and Purchasing read them: a line per component, priced or missing with its
//! reason, the total of the batch, its cost per unit of the yield, exact and never rounded, and
//! what the cost misses, one item per article and reason with every path of nested recipes that
//! leads to it. Its application: the use cases that read the cost of one recipe and of every
//! recipe, through the ports of the recipes and the articles to cost, which the app crate composes
//! from Recipes and Purchasing. The venue: its name, its time zone, which tells today there, and
//! whether it is subject to VAT, its logo, an icon of the catalogue, and its colour, one of a set
//! of eight, and how it shows without them, made by the core for a station that has none, read and
//! changed through its use cases, each write journaled as `venue`. The fixed charges: each a name and its
//! dated amounts, per month or per year, and their total per month on a day, exact; created,
//! renamed, deleted, their amounts added, corrected and removed through their use cases, each
//! write journaled as `fixed-charge` or `fixed-charge-amount`. The settings of the work, each
//! dated with its history: the target hourly rate, and the production hours per week with the
//! weeks worked per year, which give the hours of a month, exact; set from a day, corrected,
//! removed and read on a day through their use cases, each write journaled as
//! `target-hourly-rate` or `production-hours`. The hourly cost of the workshop on a day: the fixed
//! charges per month of that day divided by the production hours of the month of that day, exact,
//! with its two parts, read through its use case, or the production hours missing that day. The
//! appliances of the venue: each a name, a rated power in kW and a utilisation in percent, 100 %
//! until it is known; created, renamed, changed and deleted while no step uses it through their use
//! cases, the recipes whose steps use it read through a port the app crate composes from Recipes,
//! each write journaled as `appliance`. The price of the kWh excluding tax, dated with its
//! history as the settings of the work are; set from a day, corrected, removed and read on a day
//! through its use cases, each write journaled as `kwh-price`. The working time of the reference
//! batch of a recipe, its own steps and what each recipe it contains brings pro rata of what it
//! takes of its batch, through every level, exact; and its labour cost at the target hourly rate,
//! or what makes it incomplete: no working time at all, or the rate missing.
//! The energy of the reference batch of a recipe, each step using an appliance of the venue at its
//! power, for its time, at its utilisation, and what each recipe it contains brings pro rata,
//! exact; and its cost at the price of the kWh, or what makes it incomplete: a step whose appliance
//! is a name without an appliance, left out, or the price of the kWh missing. What the steps of one recipe
//! cost on a day, each step's labour and energy and their totals by appliance, and the energy of a
//! step for an appliance not yet created. The channels, each a
//! way of selling: a name, and its default VAT rate, its flat amount per piece excluding tax and
//! its target margin rate, each none until it is typed, the default rate not used at a venue not
//! subject to VAT; created by their name, changed through their use cases, read in the order they
//! were created, deleted while they sell nothing, each write journaled as `channel`. The sales: a
//! product, a recipe whose yield is a number of pieces or an article dosed in pieces that is not
//! packaging, sold on a channel at a price including tax, with its VAT rate of its own and its
//! packaging there; sold, its price changed and taken off a channel through their use cases, each
//! write journaled as `sale` or `sale-packaging`, and the products of a channel and the channels of
//! a product read through their ports; the sales of a recipe copied onto its copy in the unit that
//! duplicates it, each journaled; a recipe and an article read through a port of the products
//! to sell, which the app crate composes from Recipes and Purchasing. The VAT rate of a product on
//! a channel: its rate of its own, given and removed through their use cases, each journaled as a
//! change of the `sale`, else the default of the channel, else missing, naming the channel, none
//! applying at a venue not subject to VAT; and its price excluding tax, the price including tax
//! divided by one plus that rate, exact. The packaging of a product on a channel: articles of the
//! type packaging, each with the quantity of it a piece takes, added, changed and removed through
//! their use cases, each journaled as `sale-packaging`; and the costs of a channel for one piece,
//! its packaging at the unit prices of its articles plus the flat amount of the channel, each part
//! named, exact, incomplete when a packaging has no unit price. The full cost of a recipe before the costs of
//! a channel, on a day: its material, its labour, its energy and its share of the workshop, the
//! working time at the hourly cost of the workshop, each with its bases pro rata, and the total of
//! the batch and per unit of the yield of the parts counted, the material always and the labour,
//! the energy and the share of the workshop as the station chose them, exact; what it misses gathers the
//! causes of the four parts with their paths, their steps and their settings; read today at the
//! venue for one recipe and for every recipe through the ports of the costs and of the settings.
//! The full cost of a product on a channel, per piece: the full cost per piece of a recipe, or the
//! purchase price of one piece of an article resold as it is, plus the costs of the channel, of
//! the parts counted, exact; what it misses gathers the causes of the recipe, the purchase price
//! missing and each packaging left out; read today at the venue for one product on every channel
//! and for every product of one channel. The margin of a product on a channel: the price excluding
//! tax minus that full cost, its rate over the price excluding tax, its state against the target of
//! the channel, and the minimum price including tax that reaches the target, rounded up to the
//! cent, at most and without a minimum price when the cost is incomplete; read today at the venue
//! for one product on every channel and for every product of one channel, those to look at first.
//! The full cost one piece of a product not sold on a channel would have there, sold without
//! packaging, read for the products given that may be sold there; and the choices of VAT of a
//! product on a channel, its channel's rate then every other rate typed at the venue, each once.
//! The full costs and the margins at another price: another offer made preferred, or offers each
//! at another unit price, the recipes that reach their articles at any depth with their full cost
//! before and after, and the margins of their products on each channel, those the change lowered
//! under their target or raised to it told; read today at the venue, each port once whatever the
//! number of recipes, articles and offers changed.

mod application;
mod domain;
#[cfg(feature = "test-support")]
pub mod testing;

pub use application::appliance_ports::{
    ApplianceAddition, ApplianceReading, ApplianceRenaming, ApplianceRepository,
    RecipeUsingAnAppliance, RecipesUsingAnAppliance,
};
pub use application::appliances::{
    APPLIANCE_OBJECT_KIND, ApplianceFieldsGiven, AppliancePorts, ApplianceWithIdsPorts,
    ChangeApplianceRequest, CreateApplianceRequest, DeleteApplianceOutcome, DeleteAppliancePorts,
    DeleteApplianceRequest, RenameApplianceRequest, change_appliance, create_appliance,
    create_appliance_in_a_unit, delete_appliance, read_appliances, rename_appliance,
    rename_appliance_in_a_unit,
};
pub use application::channel_full_costs::{
    ChannelFullCostPorts, FullCostsToSellPorts, read_full_costs_of_product,
    read_full_costs_on_channel, read_full_costs_to_sell_on,
};
pub use application::channel_ports::{
    ChannelAddition, ChannelReading, ChannelRemoval, ChannelReplacement, ChannelRepository,
};
pub use application::channels::{
    CHANNEL_OBJECT_KIND, ChangeChannelRequest, ChannelPorts, ChannelWithIdsPorts,
    CreateChannelRequest, DeleteChannelOutcome, DeleteChannelPorts, DeleteChannelRequest,
    change_channel, create_channel, delete_channel, read_channels,
};
pub use application::copy_sales::copy_sales_in_a_unit;
pub use application::costs_at_another_price::{
    CostsAtAnotherPriceRequest, read_costs_at_another_price,
};
pub use application::fixed_charge_ports::{
    FixedChargeAddition, FixedChargeAmountAddition, FixedChargeReading, FixedChargeRenaming,
    FixedChargeRepository,
};
pub use application::fixed_charges::{
    AddFixedChargeAmountRequest, CorrectFixedChargeAmountRequest, CreateFixedChargeRequest,
    DeleteFixedChargeRequest, FIXED_CHARGE_AMOUNT_OBJECT_KIND, FIXED_CHARGE_OBJECT_KIND,
    FixedChargePorts, FixedChargeWithIdsPorts, FixedChargesOnADay, ReadFixedChargesPorts,
    RemoveFixedChargeAmountRequest, RenameFixedChargeRequest, TypedFixedChargeAmount,
    add_fixed_charge_amount, correct_fixed_charge_amount, create_fixed_charge, delete_fixed_charge,
    read_fixed_charges, remove_fixed_charge_amount, rename_fixed_charge,
};
pub use application::full_costs::{FullCostPorts, list_full_costs, read_full_cost};
pub use application::kwh_price::{
    CorrectKwhPriceRequest, KWH_PRICE_OBJECT_KIND, RemoveKwhPriceRequest, SetKwhPriceRequest,
    correct_kwh_price, read_kwh_price, remove_kwh_price, set_kwh_price,
};
pub use application::kwh_price_ports::{KwhPriceReading, KwhPriceRepository};
pub use application::margins::{
    MarginPorts, read_margin_of_a_sale, read_margins_of_product, read_margins_on_channel,
};
pub use application::packaging::{
    AddPackagingPorts, AddPackagingRequest, ChangePackagingQuantityRequest, ChannelCostsPorts,
    ChoosePackagingRequest, RemovePackagingRequest, add_packaging, change_packaging_quantity,
    choose_packaging, packaging_of_article_for_change, read_channel_costs, remove_packaging,
    requantify_packaging,
};
pub use application::recipe_costs::{
    ArticlesToCost, CostReadFailure, ReadRecipeCostOutcome, RecipeCostPorts, RecipesToCost,
    list_recipe_costs, read_recipe_cost, unknown_recipe_to_cost_message,
};

pub use application::sale_ports::{
    PackagingAddition, ProductToSellReading, ProductsToSell, SaleAddition, SaleReading,
    SaleRepository,
};
pub use application::sales::{
    ChangeSellingPriceRequest, ChannelOfAProduct, ChannelsOfProductPorts, PackagingToAdd,
    ProductOnAChannel, ProductsOfChannelPorts, SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND,
    SalePorts, SellProductPorts, SellProductRequest, SellProductWithItsPackagingRequest,
    StopSellingRequest, change_selling_price, read_channels_of_product, read_products_of_channel,
    read_sale_on_channel, sell_product, sell_product_with_its_packaging, stop_selling,
};
pub use application::undo_deletion::{
    DeletedProfitabilityObject, UndoProfitabilityDeletionPorts, UndoProfitabilityDeletionRequest,
    undo_profitability_deletion,
};
pub use application::undo_write::{
    PROFITABILITY_KINDS, PROFITABILITY_OWNED, UndoProfitabilityWriteOutcome,
    UndoProfitabilityWritePorts, UndoProfitabilityWriteRequest, undo_profitability_entries,
    undo_profitability_write,
};
pub use application::vat_rates::{
    RemoveProductVatRateRequest, SetProductVatRateRequest, VatRateOfAProduct, VatRatePorts,
    read_product_vat_rate, read_vat_rate_choices, remove_product_vat_rate, set_product_vat_rate,
};
pub use application::venue::{
    ChangeVenueOutcome, ChangeVenuePorts, ChangeVenueRequest, JOURNALED_VENUE, MakeVenuePorts,
    MakeVenueRequest, NO_VENUE_MESSAGE, VENUE_OBJECT_KIND, VenueMaking, change_the_venue,
    make_the_venue, read_the_venue,
};
pub use application::venue_ports::{VenueAddition, VenueReading, VenueRepository};
pub use application::work_setting_ports::{
    DatedValueAddition, WorkSettingReading, WorkSettingRepository,
};
pub use application::work_settings::{
    CorrectProductionHoursRequest, CorrectTargetHourlyRateRequest, PRODUCTION_HOURS_OBJECT_KIND,
    ReadWorkSettingPorts, RemoveProductionHoursRequest, RemoveTargetHourlyRateRequest,
    SetProductionHoursRequest, SetTargetHourlyRateRequest, TARGET_HOURLY_RATE_OBJECT_KIND,
    WorkSettingOnADay, WorkSettingPorts, WorkSettingWithIdsPorts, correct_production_hours,
    correct_target_hourly_rate, read_production_hours, read_target_hourly_rate,
    remove_production_hours, remove_target_hourly_rate, set_production_hours,
    set_target_hourly_rate,
};
pub use application::workshop_hourly_cost::{
    ReadWorkshopHourlyCostPorts, WorkshopHourlyCostOnADay, read_workshop_hourly_cost,
};
pub use domain::appliance::{
    APPLIANCE_NAME_ALREADY_USED_MESSAGE, Appliance, ApplianceChange, ApplianceDescription,
    ApplianceField, ApplianceId, ApplianceOutcome, FULL_UTILISATION_PERCENT, ICON_OF_AN_APPLIANCE,
    POWER_NOT_ABOVE_ZERO_MESSAGE, UTILISATION_MESSAGE, unknown_appliance_message,
};
pub use domain::channel::{
    CHANNEL_NAME_ALREADY_USED_MESSAGE, Channel, ChannelChange, ChannelChanging, ChannelDescription,
    ChannelField, ChannelId, ChannelOutcome, FLAT_AMOUNT_MESSAGE, TARGET_MARGIN_RATE_MESSAGE,
    VAT_RATE_MESSAGE, unknown_channel_message,
};
pub use domain::channel_costs::{
    ChannelCostPart, ChannelCosts, MissingPackaging, PackagingPart, channel_costs_of,
};
pub use domain::channel_full_cost::{
    ChannelFullCost, ChannelFullCostCause, ChannelFullCostTotal, CostBeforeTheChannel,
    FullCostToSell, PurchasePricePart, channel_full_costs_of, full_costs_to_sell_on,
};
pub use domain::costs_at_another_price::{
    ArticlesAtAnotherPrice, ComponentAtAnotherQuantity, CostsAtAnotherPrice,
    CostsAtAnotherPriceOutcome, CostsToCompare, MarginAtAnotherPrice, MarginChange,
    OfferAtAnotherPrice, OfferAtAnotherUnitPrice, PricesToChange, RecipeAtAnotherPrice,
    SalesToCost, SideOfThePricesGiven, articles_at_another_price, costs_at_another_price,
    recipes_reaching, unknown_article_to_cost_message, unknown_offer_to_cost_message,
};
pub use domain::counted_parts::CountedParts;
pub use domain::energy_cost::{
    Energy, EnergyCause, EnergyCost, EnergyFromABase, StepEnergy, StepWithoutAnAppliance,
    energies_of, energy_cost_of, kwh_of,
};
pub use domain::fixed_charge::{
    ChargePeriod, FixedCharge, FixedChargeAmount, FixedChargeAmountCorrection,
    FixedChargeAmountDescription, FixedChargeAmountId, FixedChargeAmountRemoval,
    FixedChargeDescription, FixedChargeField, FixedChargeId, FixedChargeOutcome,
    NAME_ALREADY_USED_MESSAGE, NEGATIVE_AMOUNT_MESSAGE, WITHOUT_AMOUNT_MESSAGE,
    date_already_has_an_amount_message, total_per_month_on, unknown_fixed_charge_amount_message,
    unknown_fixed_charge_message,
};
pub use domain::full_cost::{
    CausesOfTheParts, FullCost, FullCostCause, FullCostTotal, SettingsToCost, WorkshopShare,
    full_costs_of,
};
pub use domain::incomplete_cost::{MissingItem, MissingItemReason, NamedToCost, PathToCost};
pub use domain::ingredients_weight::{IngredientsWeight, quantity_converts_to};
pub use domain::kwh_price::{KWH_PRICE_NOT_ABOVE_ZERO_MESSAGE, KwhPrice, KwhPriceId};
pub use domain::labour_cost::{
    ApplianceOfAStepToCost, LabourCause, LabourCost, NO_WORKING_TIME_MESSAGE, StepApplianceToCost,
    StepToCost, TimeFromABase, WorkingTime, labour_cost_of, working_times_of,
};
pub use domain::margin::{Margin, MarginFigures, MarginState, MarginTotal, margins_of};
pub use domain::material_cost::{
    ArticlePrice, ArticleToCost, ComponentToCost, CostFault, CostLine, DatedPrice, IngredientLine,
    IngredientToCost, LineCost, MaterialCost, MissingCost, NestedRecipeLine, NestedRecipeToCost,
    NoUnitPriceReason, OfferToCost, PricedCost, RecipeToCost, VariantToCost, material_costs_of,
};
pub use domain::sale::{
    ALREADY_PACKING_MESSAGE, ALREADY_SOLD_MESSAGE, ArticleToSell, ArticleTypeToSell,
    DOSED_IN_PIECES_MESSAGE, NOT_PACKAGING_MESSAGE, PACKAGING_MESSAGE, PACKAGING_QUANTITY_MESSAGE,
    PRICE_MESSAGE, PRODUCT_VAT_RATE_MESSAGE, Packaging, PackagingId, Product, ProductToSell,
    RecipeToSell, Sale, SaleDescription, SaleField, SaleId, SaleOutcome, YIELD_IN_PIECES_MESSAGE,
    not_packing_message, not_sold_message, unknown_product_message,
};
pub use domain::step_costs::{
    ApplianceUse, CostOfAStep, CostsOfTheSteps, EnergyOfAStep, EnergyOfAnApplianceToCreate, Valued,
    costs_of_the_steps, energy_of_an_appliance_to_create,
};
pub use domain::vat_rate::{MissingVatRate, VatRateChoices, VatRateOnAChannel};
pub use domain::venue::{
    ICON_OF_A_VENUE_WITHOUT_A_NAME, SAID_OF_AN_UNKNOWN_COLOUR, SAID_OF_AN_UNKNOWN_TIME_ZONE, Venue,
    VenueChange, VenueChanging, VenueDefinitionOutcome, VenueDescription, VenueField, VenueId,
    VenueMark, said_of_an_unknown_icon,
};
pub use domain::venue_colour::VenueColour;
pub use domain::work_settings::{
    Dated, DatedCorrection, HOURS_PER_WEEK_MESSAGE, HeldValue, History, MissingWorkSetting,
    ProductionHours, ProductionHoursId, RATE_NOT_ABOVE_ZERO_MESSAGE, TargetHourlyRate,
    TargetHourlyRateId, WEEKS_PER_YEAR_MESSAGE, WorkSetting, WorkSettingField, WorkSettingOutcome,
    WorkSettingValue, date_already_has_a_value_message, unknown_dated_value_message,
};
pub use domain::workshop_hourly_cost::{WorkshopHourlyCost, workshop_hourly_cost_on};
pub use domain::{ArticleId, ComponentId, OfferId, RecipeId, VariantId};
