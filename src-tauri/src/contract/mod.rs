//! The wire types: what the operations answer to a shell, the interface's commands today and the
//! MCP server later, with the serde and specta attributes the wire needs. Their TypeScript is
//! generated (`apps/web/src/api/bindings.ts`), never written twice. A type that replaces the JSON
//! of a route keeps its shape: its field names, the tags of its unions, a ratio as two texts.

mod about;
mod appearance;
mod appliances;
mod article_facts;
mod articles;
mod assistant;
mod categories;
mod channels;
mod component_proposals;
mod costs;
mod deletions;
mod doses;
mod error;
mod exact;
mod exact_forecast;
mod exact_labelling;
mod exports;
mod forecast;
mod forecast_charges;
mod forecast_export;
mod forecast_figures;
mod forecast_investments;
mod forecast_scenarios;
mod full_costs;
mod icons;
mod invoices;
mod journal;
mod menus;
mod moves;
mod offer_comparison;
mod offers;
mod old_prices;
mod photo_reading;
mod printing;
mod product_labels;
mod products_to_sell;
mod purchase_prices;
mod quantity;
mod reading;
mod recipe_channels;
mod recipe_draft;
mod recipe_label;
mod recipe_list;
mod recipes;
mod requests;
mod search;
mod settings_window;
mod sheet;
mod sidebar;
mod spending;
mod station_preferences;
mod steps;
mod supplier_report;
mod suppliers;
mod undo;
mod updates;
mod variants;
mod venue;
mod window_labels;

pub use about::About;
pub use appearance::{Appearance, AppearanceSetting};
pub use appliances::{
    ApplianceChange, ApplianceCreation, ApplianceEnergyCheck, ApplianceOnItsPage,
    ApplianceRenaming, AppliancesOnTheirPage, KwhPriceCorrection, KwhPriceOnTheAppliances,
    KwhPriceSetting, RecipesUsingTheAppliance, ShownAppliance, ShownApplianceEnergy, ShownKwhPrice,
    ShownKwhPriceValue, ShownNameWithoutAnAppliance, ShownStepHoldingAName, ShownUseOfAnAppliance,
};
pub use article_facts::{
    AllergenChoice, AllergenTag, ArticleAllergensShown, ArticleFacts, ArticleFactsForm,
    ArticleValuesShown, FactChoice, FactsTone, LabelNameShown, LabelNameTyped, LabelRun,
    ShownAllergens, SourceChoice, TypedValues, ValuesInTheirFields, ValuesLine, ValuesSourceShown,
};
pub use articles::{
    Article, ArticleChange, ArticleCreation, ArticleFilter, ArticleNameAlreadyUsed,
    ArticleOnItsPage, ArticleType, ArticleUnitPrice, ArticleUse, ArticleUseKind, ArticleUses,
    Articles, Conversion, FirstOfferCreation, ListedArticle, MissingConversion, Named,
    NoUnitPriceKind, NoUnitPriceReason, NotPriced, PackDoesNotConvert, PreferredOffer, Priced,
    ShownArticle, ShownArticles, ShownPreferredOffer, ShownUnitPrice, ShownWeight,
    UsesAsAnIngredient, UsesOfAnArticle,
};
pub use assistant::{AssistantSettings, ReadingsOfAMonth, ReadingsOfTheMonth};
pub use categories::{
    Categories, Category, CategoryChange, CategoryColour, CategoryCreation, CategoryMove,
    CategoryNameAlreadyUsed, CategoryWithRecipes, RecipesByCategory,
};
pub use channels::{
    ChannelChange, ChannelCreation, ChannelsNamed, NamedProduct, PackagingChosen,
    PackagingQuantityChange, ProductKind, ProductVatRateChange, ProductsSold, SaleCreation,
    SellingPriceChange, ShownChannel, ShownChannels, ShownPackaging, ShownSale, SoldProduct,
    TypedPackaging,
};
pub use component_proposals::{
    ComponentProposal, ComponentProposals, IngredientProposal, RecipeProposal,
};
pub use costs::{
    ConversionMissing, ConversionMissingReason, CostLine, CostLineOnItsPage, CostPart,
    CostUnitPrice, DatedPrice, DatedPriceOnItsPage, Missing, MissingIngredientLine, MissingItem,
    MissingLineOnItsPage, MissingOfALine, MissingOnItsPage, MissingPrice, NestedRecipeLine,
    PricedIngredientLine, PricedLineOnItsPage, RecipeCost, RecipeCostOnItsPage, RecipeCosts,
    ShareOfALine,
};
pub use deletions::{DeletedKind, DeletionNotUndone, DeletionToUndo, UndoReason, WriteNotUndone};
pub use doses::{
    ArticleDoseTyped, DoseRowFate, DoseRowKind, DoseValueTyped, ShownArticleDose,
    ShownArticleDosed, ShownDoseBlock, ShownDoseChange, ShownDoseInvoice, ShownDoseNotice,
    ShownDoseRow, ShownDoseWeight,
};
pub use error::{DATABASE_MESSAGE, ErrorDto, KEYCHAIN_MESSAGE, PREFERENCE_MESSAGE, sentence_of};
pub use exact::{
    ExactAppliance, ExactAppliances, ExactArticleBought, ExactChangedPrice, ExactChannel,
    ExactChannelOfAProduct, ExactCheaperElsewhere, ExactComparedOffer, ExactCurvePrice,
    ExactDatedAmount, ExactFixedCharge, ExactFixedChargeAmount, ExactFixedCharges, ExactFullCost,
    ExactFullCostPart, ExactIfChosen, ExactInvoice, ExactInvoiceLine, ExactInvoices, ExactKwhPrice,
    ExactLinePrice, ExactListedInvoice, ExactMargin, ExactMonthSpent, ExactOfferBought,
    ExactOfferComparison, ExactPriceChange, ExactPriceCurve, ExactProductionHours,
    ExactPurchasePriceOfALine, ExactPurchasesOfSupplier, ExactRecipeCostChanged, ExactSpending,
    ExactSpendingOfSupplier, ExactSupplierReport, ExactSupplierSpending, ExactWorkSettings,
    ExactWorkshopHourlyCost, ProductsSoldOnChannelWithExact, WithExact,
};
pub use exact_forecast::{
    ExactBreakEven, ExactFigureLine, ExactFigureRow, ExactFigureTable, ExactFinancing,
    ExactFinancingRow, ExactForecastCash, ExactForecastCharges, ExactForecastSale,
    ExactForecastSales, ExactForecastSummary, ExactInvestment, ExactInvestments, ExactListedCharge,
    ExactListedInvestment, ExactListedSale, ExactListedStaffMember, ExactLoan, ExactLowestCash,
    ExactSaleLine, ExactSaleOfTheYear, ExactSaleUnit, ExactScenario, ExactStaffMember,
    ExactWhatIsLeft,
};
pub use exact_labelling::{
    ArticleFactsRead, ExactArticleFacts, ExactArticleValues, ExactRecipeLabel, ExactRecipeValues,
};
pub use exports::LastExportShown;
pub use forecast::{
    AmountOverTheYearGiven, AmountOverTheYearShown, AssumptionSourceKey, ByMarketGiven,
    ByMarketShown, CalendarMonth, CalendarMonthChange, ContributionBaseKey, ForecastChangeGiven,
    ForecastInTheSidebar, ForecastLine, ForecastMissing, ForecastNeed, ForecastNeedKey,
    ForecastNotStarted, ForecastProductLine, ForecastSaleAddition, ForecastSaleChange,
    ForecastSaleWayShown, ForecastSaleWritten, ForecastStarted, GatheringGiven, GatheringShown,
    HelperGiven, HelperShown, ListedForecastSale, MarketAmountGiven, MarketForecastKey,
    ProductLineGiven, SaleTagTone, SaleWayGiven, SaleWayKey, SeasonKey, ShownCalendar,
    ShownForecast, ShownForecastSale, ShownForecastSales, VatPeriodKey, VisitorsAndBasketGiven,
    VisitorsAndBasketShown,
};
pub use forecast_charges::{
    ChangeMonthShown, ChargeKindGiven, ChargeRow, ChargeRowOf, ChargeValueTone, ChargesSection,
    DatedChangeGiven, DatedChangeShown, EachMonthGiven, EachMonthShown, EachYearGiven,
    EachYearShown, ForecastChargeAddition, ForecastChargeChange, ForecastChargeKindShown,
    ForecastChargeWritten, ShareOfSalesGiven, ShareOfSalesShown, SharedSaleShown, SharedSalesGiven,
    ShownForecastCharge, ShownForecastCharges, ShownStaffMember, StaffMemberAddition,
    StaffMemberChangeGiven, StaffMemberWritten, StartGiven, StartShown,
};
pub use forecast_export::{
    ForecastDossierChoice, ForecastExportChoice, ForecastExported, ForecastPageKey,
    ForecastPageShown, ForecastPartKey, ForecastPartShown, ForecastProjectShown,
    ForecastScenarioShown, ShownForecastExport,
};
pub use forecast_figures::{
    AgainstTheAim, BreakEvenMark, BreakEvenShown, BusiestMonthShown, CashCallout, CashCalloutTone,
    ChangeOfAYearShown, DatedChangeSaid, DatedChangesSaid, FigureCell, FigureLine, FigureLines,
    FigureRow, FigureTable, FigureTone, FirstMonthShown, ForecastToolbar, IncompleteCallout,
    MissingOpens, MissingShown, SaleOfTheYearRow, SalesOfTheYearShown, ShownForecastCash,
    ShownForecastSummary, ShownForecastThreeYears, ShownForecastYear, StatementPart,
    WhatChangesShown, WhatIsLeftShown,
};
pub use forecast_investments::{
    AidAddition, AidChangeGiven, FinancingRow, FinancingRowOf, InvestmentAddition,
    InvestmentChangeGiven, InvestmentRow, InvestmentWritten, LoanAddition, LoanChangeGiven,
    LoanWritten, ShownAid, ShownFinancing, ShownInvestment, ShownInvestments, ShownLoan,
    TheStartShown, WhatPaysTheStart,
};
pub use forecast_scenarios::{
    AmountGiven, AmountOfGiven, LineNumberGiven, MonthsGiven, NumberGiven, PercentageGiven,
    SaleChangeGiven, SaleValueGiven, ScenarioCashShown, ScenarioChangeGiven, ScenarioChangeOf,
    ScenarioChangeRow, ScenarioChangesShown, ScenarioInspector, ScenarioLeftShown,
    ScenarioSaleValue, ScenarioSubject, ScenarioTab, ScenarioValueChoice, ScenarioValueTyped,
    ShownBaseScenario, ShownScenario, ShownScenarioChoices, ShownScenarios, ShownSensitivity,
};
pub use full_costs::{
    CauseAction, CountedParts, DrawnShare, FullCostPartKind, MarginStateShown, ShownCause,
    ShownChannelOfAProduct, ShownFullCost, ShownFullCostPart, ShownMargin, ShownMissing,
    ShownRateOfATile, ShownRecipeTile, TileOnAChannel, VenueSettingShown,
};
pub use icons::{FoundIcon, FoundIcons};
pub use invoices::{
    ArticleOfAnInvoiceLine, FirstOfferGiven, FirstOfferPriced, InvoiceChangeGiven,
    InvoiceFileGiven, InvoiceFilter, InvoiceLineCorrectionGiven, InvoiceLineLinkGiven,
    InvoicePreview, InvoiceRecordedAlready, LinePricedByAnInvoice, LinesRefused,
    ProposalInterpreted, ProposedArticle, ProposedCreation, ProposedKind, ProposedOfferShown,
    ProposedVariantShown, RefusedFile, ShownCheaperOffer, ShownInvoice, ShownInvoiceFields,
    ShownInvoiceFile, ShownInvoiceLine, ShownInvoiceLineChange, ShownInvoiceLinePrice,
    ShownInvoiceLineProposal, ShownInvoiceLineState, ShownInvoiceRead, ShownInvoiceRecording,
    ShownInvoiceState, ShownInvoiceTotal, ShownInvoices, VariantChoice, VariantOfALinkGiven,
};
pub use journal::{
    ActorHue, CountedActor, JournalAction, JournalActor, JournalActors, JournalChange,
    JournalEntry, JournalField, JournalNamesShown, JournalObject, JournalObjectName, JournalPage,
    JournalQuery, JournalSaid, JournalSource, ShownJournalChange, ShownJournalDay,
    ShownJournalPage,
};
pub use menus::{CategoryOffered, ComponentMenu, RecipeCardMenu, ScreenAction};
pub use moves::{
    ChannelsOfAField, OfferMovedShown, PackNotConverting, QuantitiesNotConverting,
    ShownArticleMerge, ShownChange, ShownOfferMove,
};
pub use offer_comparison::{
    CalloutTone, FigureShown, IfChosen, RecipeChanged, RecipeIfChosen, ShownComparedOffer,
    ShownOfferComparison, ShownPriceChange,
};
pub use offers::{
    CurrentPrice, DifferenceWay, Offer, OfferAddition, OfferChange, OfferDetails, OfferDifference,
    OfferWithItsUnitPrice, OffersAndVariantsOfArticle, OffersWithTheirUnitPrices,
    PreferredOfferChoice, ShownOffer, ShownOffers,
};
pub use old_prices::OldPriceSetting;
pub use photo_reading::{FailureShown, PhotoGiven, PhotoReading, ReadingFailureKind, ReadingPhoto};
pub use printing::{
    DocumentSaved, PagePicture, PosterWritten, PrintColour, PrintedSheetWritten, PrinterShown,
};
pub use product_labels::{
    ProductLabelsOfARecipe, ProductLabelsOfARecipeShown, ProductLabelsWritten,
};
pub use products_to_sell::{
    PackagingChoice, ProductProposal, ProductProposals, ProductSoldOnChannel,
    ProductsSoldOnChannel, VatRateChoice,
};
pub use purchase_prices::{
    DateAlreadyPriced, MarkOfTheAxis, OfferPurchasePrices, PriceChange, PriceStanding,
    PurchasePrice, PurchasePriceAddition, PurchasePriceCorrection, ShownPriceSource,
    ShownPurchasePrice, ShownPurchasePrices,
};
pub use quantity::{Dimension, Quantity, Ratio, TypedQuantity, Unit};
pub use reading::{InvalidInput, TypedRefusal};
pub(crate) use reading::{given, present};
pub use recipe_channels::{ShownChannelOfARecipe, ShownChannelsOfARecipe};
pub use recipe_draft::{
    ArticleCreatedFromDraft, DraftAppliance, DraftCategory, DraftContent, DraftCreation, DraftLine,
    DraftLineCreation, DraftLineKept, DraftStep, DraftStepCreation, DraftYield,
    RecipeCreatedFromDraft, RecipeDraft, ReviewReason,
};
pub use recipe_label::{
    AllergenBrought, ComponentAllergensShown, ComponentValuesShown, LabelValues, ProductLabel,
    RecipeAllergensShown, RecipeLabelShown, RecipeValuesShown, SheetAllergens, SheetValues, ToType,
    ToTypeIn, ValuesRow, ValuesTable,
};
pub use recipe_list::{
    CategoryChip, ChannelOfTheList, LineOfRecipes, LineOfTiles, RecipeChips, RecipeFilter,
    RecipeTiles, RecipeTilesFilter, ShownCostPerUnit, ShownCup, ShownRecipe, ShownRecipes,
    TileOfARecipe,
};
pub use recipes::{
    ApplianceTime, Component, ComponentAddition, ComponentChange, ComponentOnItsPage,
    ExpandedComponent, ExpandedRecipe, ExpandedRecipeComponent, Ingredient, IngredientComponent,
    IngredientKind, IngredientOnItsPage, ListedRecipe, NestedRecipe, NestedRecipeOnItsPage,
    QuantityNudge, QuantityOfALine, Recipe, RecipeAmongExpanded, RecipeById, RecipeChange,
    RecipeComponent, RecipeCreation, RecipeKind, RecipeNameAlreadyUsed, RecipeOnItsPage, RecipeUse,
    RecipeUses, RecipeWouldContainItself, Recipes, Step, StepAddition, StepChange, StepMove,
    StepTotals, Steps, UsesAsAComponent,
};
pub use requests::{
    AskedPriceTyped, OperationNotAccepted, PageOfRequests, PriceOfTheListReason,
    PriceOfTheListRefused, RequestAsked, RequestAsks, RequestDecided, RequestDecisionWritten,
    RequestFigure, RequestLine, RequestNotAccepted, RequestNotDecided, RequestObjectOpened,
    RequestOpens, RequestPageAsked, RequestQuery, RequestSection, RequestStateShown,
    RequestWithItsDecision, ShownRequest, ShownRequestToDecide, ShownRequests,
};
pub use search::{Found, GroupOfResults, PaletteAction, ResultGroup, SearchResult, SearchResults};
pub use settings_window::SettingsPane;
pub use sheet::{BaseOnASheet, FactKind, FactOfASheet, IngredientOnASheet, ShownRecipeSheet};
pub use sidebar::{
    ActivityInTheSidebar, ProfitabilityInTheSidebar, PurchasingInTheSidebar, RecipesInTheSidebar,
    Sidebar,
};
pub use spending::{
    ShownSpending, ShownSpendingLine, ShownSpendingOfSupplier, ShownSupplierSpending,
    SpendingMonthChoice, SpendingPeriodChoice, SpendingPeriodGiven,
};
pub use station_preferences::StationPreferences;
pub use steps::{
    ApplianceOfAStep, LinkedStep, NameLinking, ShownCostOfAStep, ShownTimeOfTheSteps,
    StepCostOnItsPage, StepCostsOnItsPage, StepOnItsPage, StepsLinked, StepsOnItsPage, TimeOfAStep,
    TypedStepAddition, TypedStepChange, UnknownApplianceOfAStep,
};
pub use supplier_report::{
    ChangedPriceShown, CheaperElsewhereShown, OfferBoughtShown, PriceCurve, ReportDayChoice,
    ShownPurchasesOfSupplier, ShownSupplierReport, SupplierInTheReport, Tone, Toned,
    UnchangedPrices,
};
pub use suppliers::{
    ListedSupplier, OfferOfSupplier, ShownSupplier, ShownSuppliers, Supplier, SupplierChange,
    SupplierCreation, SupplierInUse, SupplierNameAlreadyUsed, Suppliers,
};
pub use undo::{
    RecipeOfAnUndo, ShownObjectOfAWrite, ShownValueOfAWrite, ShownWriteToUndo, WholeObjectChange,
    WriteNotUndoneShown, WriteUndone,
};
pub use updates::{ReadyUpdate, UpdateStatusShown, UpdatesShown};
pub use variants::{ShownVariant, Variant, VariantAddition, VariantChange, VariantsCreation};
pub use venue::{
    ChargePeriod, CheckedChargeAmount, DateTaken, FixedChargeAmountAddition, FixedChargeCreation,
    FixedChargeRenaming, HeldStanding, HoursCorrection, HoursSetting, RateCorrection, RateSetting,
    RefusedField, ShownFixedCharge, ShownFixedChargeAmount, ShownFixedCharges, ShownHours,
    ShownProductionHours, ShownRate, ShownTargetHourlyRate, ShownTimeZone, ShownVenue,
    ShownVenueColour, ShownVenueMark, ShownWorkSettings, ShownWorkshopHourlyCost,
    TypedChargeAmount, VenueChange,
};
pub use window_labels::{WindowLabelsOfARecipe, WindowLabelsWritten};
