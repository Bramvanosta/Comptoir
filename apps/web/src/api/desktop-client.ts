import { PRODUCT_NAME } from "../product-name.ts";
import {
  type About,
  type AidAddition,
  type AidChangeGiven,
  type Appearance,
  type AppearanceSetting,
  type ApplianceChange,
  type ApplianceCreation,
  type ApplianceEnergyCheck,
  type ApplianceRenaming,
  type AppliancesOnTheirPage,
  type Article,
  type ArticleChange,
  type ArticleCreation,
  type ArticleDoseTyped,
  type ArticleFilter,
  type ArticleOfAnInvoiceLine,
  type ArticleOnItsPage,
  type ArticleUses,
  type AssistantSettings,
  type CalendarMonthChange,
  type Categories,
  type Category,
  type CategoryChange,
  type CategoryCreation,
  type CategoryMove,
  type ChannelChange,
  type ChannelCreation,
  type CheckedChargeAmount,
  type ComponentAddition,
  type ComponentChange,
  type ComponentMenu,
  type ComponentOnItsPage,
  type ComponentProposals,
  type CountedParts,
  commands,
  type DatedChangeGiven,
  type DeletionToUndo,
  type DocumentSaved,
  type DraftCreation,
  type ErrorDto,
  type FirstOfferGiven,
  type FirstOfferPriced,
  type FixedChargeAmountAddition,
  type FixedChargeCreation,
  type FixedChargeRenaming,
  type ForecastChangeGiven,
  type ForecastChargeAddition,
  type ForecastChargeChange,
  type ForecastChargeWritten,
  type ForecastDossierChoice,
  type ForecastExportChoice,
  type ForecastExported,
  type ForecastSaleAddition,
  type ForecastSaleChange,
  type ForecastSaleWritten,
  type FoundIcons,
  type HoursCorrection,
  type HoursSetting,
  type InvalidInput,
  type InvestmentAddition,
  type InvestmentChangeGiven,
  type InvestmentWritten,
  type InvoiceChangeGiven,
  type InvoiceFileGiven,
  type InvoiceFilter,
  type InvoiceLineCorrectionGiven,
  type InvoiceLineLinkGiven,
  type InvoicePreview,
  type JournalActors,
  type JournalQuery,
  type KwhPriceCorrection,
  type KwhPriceSetting,
  type LabelNameShown,
  type LabelNameTyped,
  type LastExportShown,
  type LoanAddition,
  type LoanChangeGiven,
  type LoanWritten,
  type MarketForecastKey,
  type NameLinking,
  type Offer,
  type OfferAddition,
  type OfferChange,
  type OffersWithTheirUnitPrices,
  type OfferWithItsUnitPrice,
  type OldPriceSetting,
  type PackagingChoice,
  type PackagingChosen,
  type PackagingQuantityChange,
  type PhotoGiven,
  type PhotoReading,
  type PosterWritten,
  type PreferredOfferChoice,
  type PrintColour,
  type PrintedSheetWritten,
  type PrinterShown,
  type ProductLabelsOfARecipe,
  type ProductLabelsWritten,
  type ProductProposals,
  type ProductsSoldOnChannel,
  type ProductVatRateChange,
  type PurchasePrice,
  type PurchasePriceAddition,
  type PurchasePriceCorrection,
  type QuantityNudge,
  type RateCorrection,
  type RateSetting,
  type ReadingPhoto,
  type ReadingsOfTheMonth,
  type ReadyUpdate,
  type Recipe,
  type RecipeAllergensShown,
  type RecipeCardMenu,
  type RecipeChange,
  type RecipeCostOnItsPage,
  type RecipeCreatedFromDraft,
  type RecipeCreation,
  type RecipeLabelShown,
  type RecipeOnItsPage,
  type RecipeTiles,
  type RecipeTilesFilter,
  type RecipeUses,
  type RecipeValuesShown,
  type RequestDecisionWritten,
  type RequestQuery,
  type SaleCreation,
  type ScenarioChangeGiven,
  type ScreenAction,
  type SearchResults,
  type SellingPriceChange,
  type SettingsPane,
  type ShownAppliance,
  type ShownApplianceEnergy,
  type ShownArticleDose,
  type ShownArticleDosed,
  type ShownArticleMerge,
  type ShownArticles,
  type ShownBaseScenario,
  type ShownCalendar,
  type ShownChannel,
  type ShownChannels,
  type ShownChannelsOfARecipe,
  type ShownFinancing,
  type ShownFixedCharges,
  type ShownForecast,
  type ShownForecastCash,
  type ShownForecastCharge,
  type ShownForecastCharges,
  type ShownForecastExport,
  type ShownForecastSale,
  type ShownForecastSales,
  type ShownForecastSummary,
  type ShownForecastThreeYears,
  type ShownForecastYear,
  type ShownFullCost,
  type ShownInvestment,
  type ShownInvestments,
  type ShownInvoiceLineChange,
  type ShownInvoiceRead,
  type ShownInvoiceRecording,
  type ShownInvoices,
  type ShownJournalPage,
  type ShownKwhPrice,
  type ShownLoan,
  type ShownMargin,
  type ShownOfferComparison,
  type ShownOfferMove,
  type ShownOffers,
  type ShownPriceChange,
  type ShownPurchasePrices,
  type ShownPurchasesOfSupplier,
  type ShownRecipeSheet,
  type ShownRequests,
  type ShownRequestToDecide,
  type ShownSale,
  type ShownScenario,
  type ShownScenarioChoices,
  type ShownScenarios,
  type ShownSpending,
  type ShownSpendingOfSupplier,
  type ShownStaffMember,
  type ShownSupplierReport,
  type ShownSuppliers,
  type ShownTimeZone,
  type ShownVenue,
  type ShownWorkSettings,
  type ShownWriteToUndo,
  type Sidebar,
  type SoldProduct,
  type SpendingPeriodGiven,
  type StaffMemberAddition,
  type StaffMemberChangeGiven,
  type StaffMemberWritten,
  type StationPreferences,
  type StepCostsOnItsPage,
  type StepMove,
  type StepOnItsPage,
  type StepsLinked,
  type StepsOnItsPage,
  type Supplier,
  type SupplierChange,
  type SupplierCreation,
  type TypedChargeAmount,
  type TypedQuantity,
  type TypedStepAddition,
  type TypedStepChange,
  type UpdatesShown,
  type VariantAddition,
  type VariantChange,
  type VariantsCreation,
  type VatRateChoice,
  type VenueChange,
  type WindowLabelsOfARecipe,
  type WindowLabelsWritten,
  type WriteUndone,
} from "./bindings.ts";
import type { Answer } from "./sent.ts";

/**
 * The kind of a call the core did not answer itself: Tauri refused it (a command the window is
 * not allowed, an argument it could not read) or the page has no core to call, as in a browser.
 */
export const NOT_ANSWERED = "notAnswered";

/**
 * The message of a call not answered, the interface's own: what Tauri or the page said (a text in
 * English, the name of a command, an error of JavaScript) never reaches a screen.
 */
export const NOT_ANSWERED_MESSAGE = `${PRODUCT_NAME} n'a pas pu répondre à cette demande.`;

/** What kind of failure the core answered: a failure of its own, or a refusal of an operation. */
export type ErrorKind = ErrorDto["kind"];

/**
 * What a call of the core met: the error the core answered, its kind telling apart the data it
 * carries (the offers of a `supplier_in_use`, the article of an `article_name_already_used`), or
 * a call not answered, with the interface's own message.
 */
export type CoreError =
  | ErrorDto
  | { readonly kind: typeof NOT_ANSWERED; readonly message: typeof NOT_ANSWERED_MESSAGE };

/** The error of a call the core did not answer. */
const NOT_ANSWERED_ERROR = { kind: NOT_ANSWERED, message: NOT_ANSWERED_MESSAGE } as const;

/** A call of the core that failed, with the error it met, never a bare text. */
export class CoreFailure extends Error {
  readonly error: CoreError;

  constructor(error: CoreError) {
    super(error.message);
    this.name = "CoreFailure";
    this.error = error;
  }
}

// Every kind the core answers, each once: a kind the core adds fails the type check here until it
// is listed, so a failure of that kind is never taken for a call not answered.
const KINDS_OF_THE_CORE = {
  database: "database",
  invalid_input: "invalid_input",
  unknown_article: "unknown_article",
  article_name_already_used: "article_name_already_used",
  article_in_use: "article_in_use",
  article_used_as_an_ingredient: "article_used_as_an_ingredient",
  unknown_supplier: "unknown_supplier",
  supplier_name_already_used: "supplier_name_already_used",
  supplier_in_use: "supplier_in_use",
  unknown_offer: "unknown_offer",
  offer_in_use: "offer_in_use",
  offer_is_preferred: "offer_is_preferred",
  same_article: "same_article",
  preferred_offer_with_others: "preferred_offer_with_others",
  pack_does_not_convert: "pack_does_not_convert",
  offer_pinned: "offer_pinned",
  articles_of_different_types: "articles_of_different_types",
  article_with_variants: "article_with_variants",
  article_on_a_channel: "article_on_a_channel",
  quantity_does_not_convert: "quantity_does_not_convert",
  unknown_variant: "unknown_variant",
  variant_name_already_used: "variant_name_already_used",
  article_has_variants: "article_has_variants",
  article_without_variants: "article_without_variants",
  variant_without_offer: "variant_without_offer",
  variant_has_offers: "variant_has_offers",
  variant_in_use: "variant_in_use",
  unknown_purchase_price: "unknown_purchase_price",
  date_already_priced: "date_already_priced",
  unknown_recipe: "unknown_recipe",
  recipe_name_already_used: "recipe_name_already_used",
  unknown_component: "unknown_component",
  unknown_category: "unknown_category",
  category_name_already_used: "category_name_already_used",
  unknown_step: "unknown_step",
  article_is_packaging: "article_is_packaging",
  recipe_would_contain_itself: "recipe_would_contain_itself",
  recipe_used_as_a_component: "recipe_used_as_a_component",
  recipe_in_use: "recipe_in_use",
  recipe_sold: "recipe_sold",
  article_sold: "article_sold",
  article_used_as_packaging: "article_used_as_packaging",
  key_refused: "key_refused",
  provider_unreachable: "provider_unreachable",
  file_unreadable: "file_unreadable",
  unknown_invoice: "unknown_invoice",
  invoice_read_already: "invoice_read_already",
  unknown_invoice_line: "unknown_invoice_line",
  invoice_recorded: "invoice_recorded",
  supplier_missing: "supplier_missing",
  offer_of_another_supplier: "offer_of_another_supplier",
  pack_size_missing: "pack_size_missing",
  invoice_to_read: "invoice_to_read",
  invalid_date: "invalid_date",
  invoice_already_recorded: "invoice_already_recorded",
  lines_to_link: "lines_to_link",
  line_price_missing: "line_price_missing",
  vat_rate_missing: "vat_rate_missing",
  offer_given_twice: "offer_given_twice",
  date_priced_by_an_invoice: "date_priced_by_an_invoice",
  keychain: "keychain",
  preference_not_kept: "preference_not_kept",
  system_refused: "system_refused",
  no_venue: "no_venue",
  report_day_after_today: "report_day_after_today",
  fixed_charge_name_already_used: "fixed_charge_name_already_used",
  unknown_fixed_charge: "unknown_fixed_charge",
  unknown_fixed_charge_amount: "unknown_fixed_charge_amount",
  date_already_has_an_amount: "date_already_has_an_amount",
  charge_without_amount: "charge_without_amount",
  date_already_has_a_value: "date_already_has_a_value",
  unknown_dated_value: "unknown_dated_value",
  appliance_name_already_used: "appliance_name_already_used",
  appliance_in_use: "appliance_in_use",
  unknown_appliance: "unknown_appliance",
  channel_name_already_used: "channel_name_already_used",
  channel_sells: "channel_sells",
  unknown_channel: "unknown_channel",
  product_not_counted_in_pieces: "product_not_counted_in_pieces",
  product_already_sold: "product_already_sold",
  product_not_sold: "product_not_sold",
  article_not_packaging: "article_not_packaging",
  article_already_packing: "article_already_packing",
  article_not_packing: "article_not_packing",
  deletion_not_undone: "deletion_not_undone",
  write_not_undone: "write_not_undone",
  price_of_the_list_refused: "price_of_the_list_refused",
  not_an_assistant: "not_an_assistant",
  not_a_person: "not_a_person",
  unknown_request: "unknown_request",
  no_longer_waiting: "no_longer_waiting",
  changed_since: "changed_since",
  operation_refused: "operation_refused",
  forecast_already_started: "forecast_already_started",
  no_forecast: "no_forecast",
  invalid_rate: "invalid_rate",
  invalid_amount: "invalid_amount",
  invalid_change: "invalid_change",
  invalid_days: "invalid_days",
  invalid_vat_rate: "invalid_vat_rate",
  month_not_in_the_year: "month_not_in_the_year",
  invalid_helper: "invalid_helper",
  shares_not_whole: "shares_not_whole",
  product_listed_twice: "product_listed_twice",
  name_taken: "name_taken",
  product_not_on_the_channel: "product_not_on_the_channel",
  unknown_formula: "unknown_formula",
  unknown_sale: "unknown_sale",
  not_a_market: "not_a_market",
  no_last_year_spread: "no_last_year_spread",
  invalid_range: "invalid_range",
  invalid_month: "invalid_month",
  month_already_changed: "month_already_changed",
  sale_listed_twice: "sale_listed_twice",
  invalid_description: "invalid_description",
  unknown_charge: "unknown_charge",
  unknown_change: "unknown_change",
  not_a_charge_of_each_month: "not_a_charge_of_each_month",
  unknown_staff_member: "unknown_staff_member",
  invalid_depreciation: "invalid_depreciation",
  unknown_investment: "unknown_investment",
  invalid_loan: "invalid_loan",
  unknown_financing: "unknown_financing",
  unknown_scenario: "unknown_scenario",
  nothing_to_change: "nothing_to_change",
  already_changed: "already_changed",
  unknown_document: "unknown_document",
  unknown_printer: "unknown_printer",
  print_failed: "print_failed",
  invalid_allergen: "invalid_allergen",
  invalid_traces: "invalid_traces",
  kinds_missing: "kinds_missing",
  kinds_without_allergen: "kinds_without_allergen",
  incomplete_values: "incomplete_values",
  invalid_values: "invalid_values",
  invalid_label_name: "invalid_label_name",
  not_a_food: "not_a_food",
} as const satisfies {
  readonly [Kind in ErrorKind]: Kind;
};
const ERROR_KINDS: readonly ErrorKind[] = Object.values(KINDS_OF_THE_CORE);

/** What a generated command gives back: its answer, or the error it met. */
type Outcome<Data> =
  | { readonly status: "ok"; readonly data: Data }
  | { readonly status: "error"; readonly error: ErrorDto };

/** Whether what a command rejected with is an error the core answers: a kind it has, and a message. */
function isAnErrorOfTheCore(error: unknown): error is ErrorDto {
  return (
    typeof error === "object" &&
    error !== null &&
    "kind" in error &&
    ERROR_KINDS.some((kind) => kind === error.kind) &&
    "message" in error &&
    typeof error.message === "string"
  );
}

/**
 * The failure an error of a command stands for. The bindings type it as the error the core
 * answers, but Tauri rejects with a bare text a call it refuses before the command runs: that is a
 * call not answered, said with the interface's own message, as is an error of a kind the core does
 * not answer.
 */
function failureOf(error: unknown): CoreFailure {
  return new CoreFailure(isAnErrorOfTheCore(error) ? error : NOT_ANSWERED_ERROR);
}

/**
 * What a generated command answered, or the failure it met, thrown as one `CoreFailure`. A command
 * that throws met no answer of the core: the page has no core, or an error of JavaScript.
 */
async function answered<Data>(call: () => Promise<Outcome<Data>>): Promise<Data> {
  let answer: Outcome<Data>;
  try {
    answer = await call();
  } catch {
    throw new CoreFailure(NOT_ANSWERED_ERROR);
  }
  if (answer.status === "error") {
    throw failureOf(answer.error);
  }
  return answer.data;
}

/**
 * What the core answered a call, or the error it answered, read from the `CoreFailure` the call
 * rejected with; rejects as the call did when the core did not answer it. For a screen that says
 * why a change was refused, and something else when the core was not reached.
 */
export async function answerOrError<Data>(call: Promise<Data>): Promise<Answer<Data, ErrorDto>> {
  try {
    return { data: await call };
  } catch (failure) {
    if (failure instanceof CoreFailure && failure.error.kind !== NOT_ANSWERED) {
      return { error: failure.error };
    }
    throw failure;
  }
}

/**
 * The argument an `invalid_input` is about, as the screen names it: the first step of the path of
 * its field, `amount` for `amount.numerator`, `pieceWeight` for `pieceWeight.value.denominator`.
 */
export function refusedArgument({ field }: InvalidInput): string {
  return field.split(".", 1)[0] ?? field;
}

/**
 * The calls of the desktop runtime, through the commands generated from the core
 * (`./bindings.ts`, written by `pnpm bindings`): each answers what the command answered, or
 * rejects with a `CoreFailure`. The browser runtime keeps its HTTP client (`./client.ts`).
 */
export const desktopApi = {
  /** The version of the application and the identifier of the station. */
  about: (): Promise<About> => answered(() => commands.about()),
  /**
   * Enables the items of the menu bar that apply to the screen shown, by the action each does, and
   * greys the others that wait for a screen.
   */
  enableMenuItems: (applying: readonly ScreenAction[]): Promise<null> =>
    answered(() => commands.enableMenuItems([...applying])),
  /**
   * Shows the native menu of a right click on a recipe card, with the categories it offers; the
   * item chosen comes back as the event of the menus.
   */
  openRecipeCardMenu: (menu: RecipeCardMenu): Promise<null> =>
    answered(() => commands.openRecipeCardMenu(menu)),
  /**
   * Shows the native menu of a right click on a component of a recipe, its item "Sur demande, hors
   * coût" checked while the component is; the item chosen comes back as the event of the menus.
   */
  openComponentMenu: (menu: ComponentMenu): Promise<null> =>
    answered(() => commands.openComponentMenu(menu)),
  /**
   * The preferences of the station the costs and the margins read: the parts of a cost the figures
   * count beside the material, and the channel last chosen, `null` for none. Présentation says the
   * channel too.
   */
  readStationPreferences: (): Promise<StationPreferences> =>
    answered(() => commands.readStationPreferences()),
  /** Keeps the parts the figures count; answers the preferences as they are kept. */
  chooseCountedParts: (countedParts: CountedParts): Promise<StationPreferences> =>
    answered(() => commands.chooseCountedParts(countedParts)),
  /** Keeps the channel chosen; answers the preferences as they are kept. */
  chooseChannel: (channelId: string): Promise<StationPreferences> =>
    answered(() => commands.chooseChannel(channelId)),
  /**
   * A page of the change journal as the Activité page shows it, the latest change first, of one
   * actor when the query names it, after the page whose mark it gives: its changes grouped by day
   * and every text of them written by the core.
   */
  listChanges: (query: JournalQuery): Promise<ShownJournalPage> =>
    answered(() => commands.listChanges(query)),
  /** Every actor of the change journal once, the latest to act first. */
  listActors: (): Promise<JournalActors> => answered(() => commands.listActors()),
  /**
   * The requests of the states the query asks, the waiting ones when it asks none, the waiting ones
   * the earliest asked first, then the decided ones the latest decided first, each as its line
   * says it, and the count of those waiting, written by the core.
   */
  listRequests: (query: RequestQuery): Promise<ShownRequests> =>
    answered(() => commands.listRequests(query)),
  /**
   * Accepts a waiting request: its operation and the request accepted, in one write, which it
   * answers.
   */
  acceptRequest: (id: string): Promise<RequestDecisionWritten> =>
    answered(() => commands.acceptRequest(id)),
  /** Refuses a waiting request: nothing changes but its state; answers the write of the refusal. */
  refuseRequest: (id: string): Promise<RequestDecisionWritten> =>
    answered(() => commands.refuseRequest(id)),
  /**
   * A request as its inspector shows it, every word and figure written by the core: what it would
   * change, and whether it can still be accepted; once decided, who decided it. Nothing is kept.
   */
  readRequest: (id: string): Promise<ShownRequestToDecide> =>
    answered(() => commands.readRequest(id)),
  /** The settings of the assistant: whether a photo may be read, and the ending of the key kept. */
  readAssistantSettings: (): Promise<AssistantSettings> =>
    answered(() => commands.readAssistantSettings()),
  /** Keeps the key typed in the Keychain once the provider accepts it. */
  saveAssistantKey: (key: string): Promise<AssistantSettings> =>
    answered(() => commands.saveAssistantKey(key)),
  /** Removes the key kept, which turns the reading of a photo off. */
  removeAssistantKey: (): Promise<AssistantSettings> =>
    answered(() => commands.removeAssistantKey()),
  /** The readings by AI of the month at the station, as the pane Assistant says them. */
  readReadingsOfTheMonth: (): Promise<ReadingsOfTheMonth> =>
    answered(() => commands.readReadingsOfTheMonth()),
  /** Opens the open panel of macOS on the images alone: the path of the file chosen, or none. */
  chooseRecipePhoto: (): Promise<string | null> => answered(() => commands.chooseRecipePhoto()),
  /** Starts the reading of a photo, by its path or its bytes, in the place of the one held. */
  startPhotoReading: (photo: PhotoGiven): Promise<PhotoReading> =>
    answered(() => commands.startPhotoReading(photo)),
  /** Where the reading of a photo stands: none, reading, failed with why, or its draft. */
  readPhotoReading: (): Promise<PhotoReading> => answered(() => commands.readPhotoReading()),
  /** The photo of the reading held, made ready as a JPEG, with the name of its file; none before. */
  readReadingPhoto: (): Promise<ReadingPhoto | null> => answered(() => commands.readReadingPhoto()),
  /** Cancels the reading of a photo. */
  cancelPhotoReading: (): Promise<PhotoReading> => answered(() => commands.cancelPhotoReading()),
  /** Creates the recipe of a draft as the person kept it, all at once. */
  createRecipeFromDraft: (draft: DraftCreation): Promise<RecipeCreatedFromDraft> =>
    answered(() => commands.createRecipeFromDraft(draft)),
  /**
   * The articles the filter keeps, in the order of the list, each with what its line shows
   * written, and how many articles there are and how many have no unit price.
   */
  listArticles: (filter: ArticleFilter): Promise<ShownArticles> =>
    answered(() => commands.listArticles(filter)),
  /** Creates an article. */
  createArticle: (creation: ArticleCreation): Promise<Article> =>
    answered(() => commands.createArticle(creation)),
  /** One article, as its page shows it, its conversions written. */
  readArticle: (id: string): Promise<ArticleOnItsPage> => answered(() => commands.readArticle(id)),
  /** What uses an article, and how many recipes do, written, as its inspector says it. */
  readArticleUses: (id: string): Promise<ArticleUses> =>
    answered(() => commands.readArticleUses(id)),
  /** Changes the fields given of an article, and answers it as its page shows it. */
  changeArticle: (id: string, change: ArticleChange): Promise<ArticleOnItsPage> =>
    answered(() => commands.changeArticle(id, change)),
  /**
   * The name on the label of an article as the label writes it, from what the sheet "Modifier"
   * holds as a person types: its runs, bold where it marks a word or adds an allergen.
   */
  previewLabelName: (typed: LabelNameTyped): Promise<LabelNameShown> =>
    answered(() => commands.previewLabelName(typed)),
  /** Deletes an article that nothing uses. */
  deleteArticle: (id: string): Promise<null> => answered(() => commands.deleteArticle(id)),
  /** Every supplier, in the order of French, each with the number of its offers. */
  listSuppliers: (): Promise<ShownSuppliers> => answered(() => commands.listSuppliers()),
  /**
   * The supplier report since a day (`null` for the day the core reads it since when none is
   * asked), its articles kept by the search: every figure, day and sentence written by the core.
   */
  readSupplierReport: (since: string | null, search: string): Promise<ShownSupplierReport> =>
    answered(() => commands.readSupplierReport(since, search)),
  /**
   * The invoices of the filter, each with the words of the core, the subtitle of the toolbar and
   * the heading of the amounts (CPT-29.13).
   */
  listInvoices: (filter: InvoiceFilter): Promise<ShownInvoices> =>
    answered(() => commands.listInvoices(filter)),
  /** Opens the open panel of the system on PDF and images: the paths chosen, none when cancelled. */
  chooseInvoiceFiles: (): Promise<string[] | null> => answered(() => commands.chooseInvoiceFiles()),
  /** Adds the files given, by their paths or their bytes, and reads them: their invoices. */
  readInvoiceFiles: (files: InvoiceFileGiven[]): Promise<string[]> =>
    answered(() => commands.readInvoiceFiles(files)),
  /** Reads again an invoice to read, as "Réessayer" asks it. */
  retryInvoiceReading: (invoiceId: string): Promise<null> =>
    answered(() => commands.retryInvoiceReading(invoiceId)),
  /** An invoice as its screen shows it, every word written by the core (CPT-29.14). */
  readInvoice: (invoiceId: string): Promise<ShownInvoiceRead> =>
    answered(() => commands.readInvoice(invoiceId)),
  /** The picture of a page of the file of an invoice, counted from 1, with its pages counted. */
  readInvoicePreview: (invoiceId: string, page: number): Promise<InvoicePreview> =>
    answered(() => commands.readInvoicePreview(invoiceId, page)),
  /** The file of an invoice opened in Aperçu. */
  openInvoiceFile: (invoiceId: string): Promise<null> =>
    answered(() => commands.openInvoiceFile(invoiceId)),
  /** The supplier, the number, the date or the amount of an invoice changed, as typed. */
  changeInvoice: (invoiceId: string, change: InvoiceChangeGiven): Promise<null> =>
    answered(() => commands.changeInvoice(invoiceId, change)),
  /** The quantity, the unit price or the rate of VAT of a line corrected, as typed. */
  correctInvoiceLine: (
    invoiceId: string,
    lineId: string,
    correction: InvoiceLineCorrectionGiven,
  ): Promise<null> => answered(() => commands.correctInvoiceLine(invoiceId, lineId, correction)),
  /** A line linked to an offer of the invoice's supplier or to an article of the station. */
  linkInvoiceLine: (invoiceId: string, lineId: string, link: InvoiceLineLinkGiven): Promise<null> =>
    answered(() => commands.linkInvoiceLine(invoiceId, lineId, link)),
  /** A line marked to create its article, with its first offer, at the recording. */
  createArticleForInvoiceLine: (
    invoiceId: string,
    lineId: string,
    article: ArticleOfAnInvoiceLine,
  ): Promise<null> =>
    answered(() => commands.createArticleForInvoiceLine(invoiceId, lineId, article)),
  /** The first offer of the article a line would create, as its form shows it before it is sent. */
  readInvoiceLineFirstOffer: (
    invoiceId: string,
    lineId: string,
    offer: FirstOfferGiven,
  ): Promise<FirstOfferPriced> =>
    answered(() => commands.readInvoiceLineFirstOffer(invoiceId, lineId, offer)),
  /** A line left: no article, counted in the totals alone. */
  leaveInvoiceLine: (invoiceId: string, lineId: string): Promise<null> =>
    answered(() => commands.leaveInvoiceLine(invoiceId, lineId)),
  unlinkInvoiceLine: (invoiceId: string, lineId: string): Promise<null> =>
    answered(() => commands.unlinkInvoiceLine(invoiceId, lineId)),
  /** An invoice not recorded discarded with its file. */
  discardInvoice: (invoiceId: string): Promise<null> =>
    answered(() => commands.discardInvoice(invoiceId)),
  /** What the price a line gives changes, `null` for a line that writes no price (CPT-29.17). */
  readInvoiceLineChange: (
    invoiceId: string,
    lineId: string,
  ): Promise<ShownInvoiceLineChange | null> =>
    answered(() => commands.readInvoiceLineChange(invoiceId, lineId)),
  /** An invoice reviewed recorded: the write, the sentence of its banner, the article to open. */
  recordInvoice: (invoiceId: string): Promise<ShownInvoiceRecording> =>
    answered(() => commands.recordInvoice(invoiceId)),
  /**
   * The purchases of one supplier since a day (`null` for the day the core reads it since when
   * none is asked): every figure, day, curve and sentence written by the core.
   */
  readPurchasesOfSupplier: (
    supplierId: string,
    since: string | null,
  ): Promise<ShownPurchasesOfSupplier> =>
    answered(() => commands.readPurchasesOfSupplier(supplierId, since)),
  /**
   * The spending of a period that ends with a month (`null` for the last month that has invoices):
   * every supplier with its share and its amount, every figure and word written by the core; `null`
   * when the station has no invoice recorded.
   */
  readSpending: (
    month: string | null,
    period: SpendingPeriodGiven,
  ): Promise<ShownSpending | null> => answered(() => commands.readSpending(month, period)),
  /**
   * The spending of one supplier over the same period, as its inspector shows it; `null` when the
   * station has no invoice recorded.
   */
  readSpendingOfSupplier: (
    supplierId: string,
    month: string | null,
    period: SpendingPeriodGiven,
  ): Promise<ShownSpendingOfSupplier | null> =>
    answered(() => commands.readSpendingOfSupplier(supplierId, month, period)),
  /**
   * The offers of an article compared with its preferred one, the offer given selected, or else
   * the cheapest that is not the preferred one (`null`): every figure, day and sentence written by
   * the core, with what making the offer selected preferred would change (CPT-15.1).
   */
  compareOffersOfArticle: (
    articleId: string,
    offerId: string | null,
  ): Promise<ShownOfferComparison> =>
    answered(() => commands.compareOffersOfArticle(articleId, offerId)),
  /**
   * What the last change of the price of an article's preferred offer did, on the parts the
   * station counts, every word and figure written by the core; `null` without a change (CPT-15.2).
   */
  readLastPriceChangeOfArticle: (articleId: string): Promise<ShownPriceChange | null> =>
    answered(() => commands.readLastPriceChangeOfArticle(articleId)),
  /**
   * What moving an offer to an article, and to its variant when one is given, would change, every
   * name, price and sentence written by the core, nothing written (CPT-15.11).
   */
  previewOfferMove: (
    offerId: string,
    articleId: string,
    variantId: string | null,
  ): Promise<ShownOfferMove> =>
    answered(() => commands.previewOfferMove(offerId, articleId, variantId)),
  /** Moves an offer to an article, and to its variant when one is given, its prices with it. */
  moveOffer: (
    offerId: string,
    articleId: string,
    variantId: string | null,
  ): Promise<OfferWithItsUnitPrice> =>
    answered(() => commands.moveOffer(offerId, articleId, variantId)),
  /**
   * What merging an article into the one kept would change, the preferred offer chosen or the
   * core's (`null`), every name, cost and sentence written by the core, nothing written.
   */
  previewArticleMerge: (
    keptArticleId: string,
    mergedArticleId: string,
    preferredOfferId: string | null,
  ): Promise<ShownArticleMerge> =>
    answered(() => commands.previewArticleMerge(keptArticleId, mergedArticleId, preferredOfferId)),
  /** Merges an article into the one kept, which the change journal undoes as one write. */
  mergeArticles: (
    keptArticleId: string,
    mergedArticleId: string,
    preferredOfferId: string | null,
  ): Promise<ShownArticleMerge> =>
    answered(() => commands.mergeArticles(keptArticleId, mergedArticleId, preferredOfferId)),
  /**
   * What dosing an article in another unit would change (CPT-6), the weights and the values typed
   * with it, every name, cost and sentence written by the core, nothing written.
   */
  previewArticleDose: (articleId: string, dose: ArticleDoseTyped): Promise<ShownArticleDose> =>
    answered(() => commands.previewArticleDose(articleId, dose)),
  /**
   * Doses an article in another unit, its offers, the lines of its recipes and its packaging with
   * it, which the change journal undoes as one write.
   */
  changeArticleDose: (articleId: string, dose: ArticleDoseTyped): Promise<ShownArticleDosed> =>
    answered(() => commands.changeArticleDose(articleId, dose)),
  /** Creates a supplier. */
  createSupplier: (creation: SupplierCreation): Promise<Supplier> =>
    answered(() => commands.createSupplier(creation)),
  /** Changes the fields given of a supplier. */
  changeSupplier: (id: string, change: SupplierChange): Promise<Supplier> =>
    answered(() => commands.changeSupplier(id, change)),
  /** Deletes a supplier that has no offer. */
  deleteSupplier: (id: string): Promise<null> => answered(() => commands.deleteSupplier(id)),
  /** Brings back what a deletion removed, from the change journal: what "Annuler" asks. */
  undoDeletion: (deletion: DeletionToUndo): Promise<null> =>
    answered(() => commands.undoDeletion(deletion)),
  /**
   * A write of the journal as the inspector shows it before it is undone: whether it undoes and
   * else why, what its undo brings back and the recipes it changes. Nothing is kept.
   */
  readWriteToUndo: (write: string): Promise<ShownWriteToUndo> =>
    answered(() => commands.readWriteToUndo(write)),
  /** Undoes a write of the journal, journaled as its undo: what "Annuler le changement" asks. */
  undoWrite: (write: string): Promise<WriteUndone> => answered(() => commands.undoWrite(write)),
  /**
   * The offers of an article as its page shows them, the preferred one first, each with its pack,
   * its price, its unit price and its difference to the preferred one written.
   */
  listOffersOfArticle: (articleId: string): Promise<ShownOffers> =>
    answered(() => commands.listOffersOfArticle(articleId)),
  /** Adds an offer to an article. */
  addOffer: (articleId: string, addition: OfferAddition): Promise<Offer> =>
    answered(() => commands.addOffer(articleId, addition)),
  /** Makes one of the offers of an article its preferred one, and answers its offers. */
  choosePreferredOffer: (
    articleId: string,
    choice: PreferredOfferChoice,
  ): Promise<OffersWithTheirUnitPrices> =>
    answered(() => commands.choosePreferredOffer(articleId, choice)),
  /** Changes the fields given of an offer, its pack and its details, and answers it. */
  changeOffer: (id: string, change: OfferChange): Promise<Offer> =>
    answered(() => commands.changeOffer(id, change)),
  /** Opens the page of the product of an offer in the default browser. */
  openProductPage: (id: string): Promise<null> => answered(() => commands.openProductPage(id)),
  /** Deletes an offer with its prices. */
  deleteOffer: (id: string): Promise<null> => answered(() => commands.deleteOffer(id)),
  /**
   * Makes the first two variants of an article: the one its current offers go into, and a new one
   * without offer. Answers the article as its page shows it.
   */
  createVariants: (articleId: string, creation: VariantsCreation): Promise<ArticleOnItsPage> =>
    answered(() => commands.createVariants(articleId, creation)),
  /** Adds a variant to an article that has variants, and answers the article. */
  addVariant: (articleId: string, addition: VariantAddition): Promise<ArticleOnItsPage> =>
    answered(() => commands.addVariant(articleId, addition)),
  /** Changes the fields given of a variant, and answers its article. */
  changeVariant: (id: string, change: VariantChange): Promise<ArticleOnItsPage> =>
    answered(() => commands.changeVariant(id, change)),
  /** Makes a variant the variant for its article, and answers its article. */
  chooseVariantForArticle: (id: string): Promise<ArticleOnItsPage> =>
    answered(() => commands.chooseVariantForArticle(id)),
  /** Deletes a variant that holds no offer and that no recipe asks for, and answers its article. */
  deleteVariant: (id: string): Promise<ArticleOnItsPage> =>
    answered(() => commands.deleteVariant(id)),
  /**
   * The purchase prices of an offer as the panel of the prices shows them, from the earliest, each
   * with where it stands, its values written and what its point is drawn with, and today.
   */
  listPurchasePricesOfOffer: (offerId: string): Promise<ShownPurchasePrices> =>
    answered(() => commands.listPurchasePricesOfOffer(offerId)),
  /** Adds a dated purchase price to an offer. */
  addPurchasePrice: (offerId: string, addition: PurchasePriceAddition): Promise<PurchasePrice> =>
    answered(() => commands.addPurchasePrice(offerId, addition)),
  /** Corrects the amount of a purchase price. */
  correctPurchasePrice: (id: string, correction: PurchasePriceCorrection): Promise<PurchasePrice> =>
    answered(() => commands.correctPurchasePrice(id, correction)),
  /** Removes a purchase price. */
  removePurchasePrice: (id: string): Promise<null> =>
    answered(() => commands.removePurchasePrice(id)),
  /**
   * The recipes the filter keeps under their categories, each with its batch and its material
   * cost per unit written, and the counts and the chips of the list, as the core writes them.
   */
  listRecipes: (
    filter: RecipeTilesFilter,
    channelId: string | null,
    countedParts: CountedParts,
  ): Promise<RecipeTiles> => answered(() => commands.listRecipes(filter, channelId, countedParts)),
  /**
   * The sub-entries of Recettes and of Achats with their counts written: "À compléter", then each
   * category with its hue and its icon.
   */
  readSidebar: (): Promise<Sidebar> => answered(() => commands.readSidebar()),
  /**
   * The forecast of the station (CPT-27.21): what it needs before it starts, or its settings once
   * started, of the base scenario or of the scenario given.
   */
  readForecast: (scenario: string | null = null): Promise<ShownForecast> =>
    answered(() => commands.readForecast(scenario)),
  /** Starts the forecast on the first month given, January after today for none. */
  startForecast: (firstMonth: string | null): Promise<ShownForecast> =>
    answered(() => commands.startForecast(firstMonth)),
  /**
   * The summary of the first year (CPT-27.23), of the base scenario or of the scenario given: every
   * figure, tone and sentence written by the core.
   */
  readForecastSummary: (scenario: string | null): Promise<ShownForecastSummary> =>
    answered(() => commands.readForecastSummary(scenario)),
  /**
   * The sales of the forecast in the order they were added, with the toolbar's subtitle, of the
   * base scenario or of the scenario given (CPT-27.21).
   */
  listForecastSales: (scenario: string | null): Promise<ShownForecastSales> =>
    answered(() => commands.listForecastSales(scenario)),
  /** One sale's inspector, of the base scenario or of the scenario given. */
  readForecastSale: (id: string, scenario: string | null): Promise<ShownForecastSale> =>
    answered(() => commands.readForecastSale(id, scenario)),
  /** Adds a sale as typed; answers the sales listed again with its inspector. */
  addForecastSale: (addition: ForecastSaleAddition): Promise<ForecastSaleWritten> =>
    answered(() => commands.addForecastSale(addition)),
  /** Changes the fields given of a sale, as typed; answers the sales and its inspector. */
  changeForecastSale: (id: string, change: ForecastSaleChange): Promise<ForecastSaleWritten> =>
    answered(() => commands.changeForecastSale(id, change)),
  /**
   * Switches a sale by market between its pieces and one amount a market, its pieces kept; answers
   * the sales and its inspector.
   */
  switchForecastMarket: (id: string, to: MarketForecastKey): Promise<ForecastSaleWritten> =>
    answered(() => commands.switchForecastMarket(id, to)),
  /** Gives an amount over the year last year's spread ("Reprendre 2026"). */
  takeLastYearSpread: (id: string): Promise<ForecastSaleWritten> =>
    answered(() => commands.takeLastYearSpread(id)),
  /** Deletes a sale at once, undone from its banner; answers the sales left. */
  deleteForecastSale: (id: string): Promise<ShownForecastSales> =>
    answered(() => commands.deleteForecastSale(id)),
  /** The calendar of the first year, its months labelled, of the base or of the scenario given. */
  readCalendar: (scenario: string | null): Promise<ShownCalendar> =>
    answered(() => commands.readCalendar(scenario)),
  /**
   * Changes the days open and the season of a month of the first year, given as the wire writes it
   * (`2027-08`), as typed; answers the calendar (CPT-27.12).
   */
  changeCalendarMonth: (month: string, change: CalendarMonthChange): Promise<ShownCalendar> =>
    answered(() => commands.changeCalendarMonth(month, change)),
  /**
   * The first year month by month (CPT-27.23), of the base scenario or of the scenario given: its
   * toolbar, its calendar and each line, every figure written by the core.
   */
  readForecastYear: (scenario: string | null): Promise<ShownForecastYear> =>
    answered(() => commands.readForecastYear(scenario)),
  /**
   * The cash plan of the first year (CPT-27.23), of the base scenario or of the scenario given: its
   * toolbar, its lowest point said first, and the account month by month.
   */
  readForecastCash: (scenario: string | null): Promise<ShownForecastCash> =>
    answered(() => commands.readForecastCash(scenario)),
  /**
   * The three years (CPT-27.23), of the base scenario or of the scenario given: the first month and
   * what changes over them, and the figures year by year.
   */
  readForecastThreeYears: (scenario: string | null): Promise<ShownForecastThreeYears> =>
    answered(() => commands.readForecastThreeYears(scenario)),
  /** Changes the settings given of the forecast, as typed ("Toi"); answers its settings. */
  changeForecast: (change: ForecastChangeGiven): Promise<ShownForecast> =>
    answered(() => commands.changeForecast(change)),
  /**
   * The charges by kind, "Toi", the staff and the helpers (CPT-27.22), of the base scenario or of
   * the scenario given, with the toolbar's subtitle.
   */
  listForecastCharges: (scenario: string | null): Promise<ShownForecastCharges> =>
    answered(() => commands.listForecastCharges(scenario)),
  /** One charge's inspector, of the base scenario or of the scenario given. */
  readForecastCharge: (id: string, scenario: string | null): Promise<ShownForecastCharge> =>
    answered(() => commands.readForecastCharge(id, scenario)),
  /** Adds a charge as typed; answers the charges listed again with its inspector. */
  addForecastCharge: (addition: ForecastChargeAddition): Promise<ForecastChargeWritten> =>
    answered(() => commands.addForecastCharge(addition)),
  /** Changes the fields given of a charge, as typed; answers the charges and its inspector. */
  changeForecastCharge: (
    id: string,
    change: ForecastChargeChange,
  ): Promise<ForecastChargeWritten> => answered(() => commands.changeForecastCharge(id, change)),
  /** Gives a charge of each month another amount from a month on; answers it again. */
  addChargeChange: (chargeId: string, change: DatedChangeGiven): Promise<ForecastChargeWritten> =>
    answered(() => commands.addChargeChange(chargeId, change)),
  /** Takes a dated change from a charge; answers it again. */
  removeChargeChange: (chargeId: string, changeId: string): Promise<ForecastChargeWritten> =>
    answered(() => commands.removeChargeChange(chargeId, changeId)),
  /** Deletes a charge at once, undone from its banner; answers the charges left. */
  deleteForecastCharge: (id: string): Promise<ShownForecastCharges> =>
    answered(() => commands.deleteForecastCharge(id)),
  /** One person's inspector, of the base scenario or of the scenario given. */
  readStaffMember: (id: string, scenario: string | null): Promise<ShownStaffMember> =>
    answered(() => commands.readStaffMember(id, scenario)),
  /** Adds a person of the staff paid by the hour; answers the charges and their inspector. */
  addStaffMember: (addition: StaffMemberAddition): Promise<StaffMemberWritten> =>
    answered(() => commands.addStaffMember(addition)),
  /** Changes the fields given of a person of the staff; answers the charges and their inspector. */
  changeStaffMember: (id: string, change: StaffMemberChangeGiven): Promise<StaffMemberWritten> =>
    answered(() => commands.changeStaffMember(id, change)),
  /** Deletes a person of the staff at once, undone from its banner; answers the charges left. */
  deleteStaffMember: (id: string): Promise<ShownForecastCharges> =>
    answered(() => commands.deleteStaffMember(id)),
  /** The investments by category (CPT-27.32), of the base scenario or of the scenario given. */
  listInvestments: (scenario: string | null): Promise<ShownInvestments> =>
    answered(() => commands.listInvestments(scenario)),
  /** One investment's inspector, of the base scenario or of the scenario given. */
  readInvestment: (id: string, scenario: string | null): Promise<ShownInvestment> =>
    answered(() => commands.readInvestment(id, scenario)),
  /** Adds an investment as typed; answers the investments listed again with its inspector. */
  addInvestment: (addition: InvestmentAddition): Promise<InvestmentWritten> =>
    answered(() => commands.addInvestment(addition)),
  /** Changes the fields given of an investment, as typed; answers the investments and its inspector. */
  changeInvestment: (id: string, change: InvestmentChangeGiven): Promise<InvestmentWritten> =>
    answered(() => commands.changeInvestment(id, change)),
  /** Deletes an investment at once, undone from its banner; answers the investments left. */
  deleteInvestment: (id: string): Promise<ShownInvestments> =>
    answered(() => commands.deleteInvestment(id)),
  /**
   * The own contribution, the loans and the aids, and the start (CPT-27.32), of the base scenario
   * or of the scenario given.
   */
  readFinancing: (scenario: string | null): Promise<ShownFinancing> =>
    answered(() => commands.readFinancing(scenario)),
  /** One loan's inspector, of the base scenario or of the scenario given. */
  readLoan: (id: string, scenario: string | null): Promise<ShownLoan> =>
    answered(() => commands.readLoan(id, scenario)),
  /** Changes the own contribution, as typed; answers the financing again. */
  changeOwnContribution: (amount: string): Promise<ShownFinancing> =>
    answered(() => commands.changeOwnContribution(amount)),
  /** Adds a loan as typed; answers the financing again with its inspector. */
  addLoan: (addition: LoanAddition): Promise<LoanWritten> =>
    answered(() => commands.addLoan(addition)),
  /** Changes the fields given of a loan, as typed; answers the financing and its inspector. */
  changeLoan: (id: string, change: LoanChangeGiven): Promise<LoanWritten> =>
    answered(() => commands.changeLoan(id, change)),
  /** Deletes a loan at once, undone from its banner; answers the financing left. */
  deleteLoan: (id: string): Promise<ShownFinancing> => answered(() => commands.deleteLoan(id)),
  /** Adds an aid as typed; answers the financing again, the aid's inspector in it. */
  addAid: (addition: AidAddition): Promise<ShownFinancing> =>
    answered(() => commands.addAid(addition)),
  /** Changes the fields given of an aid, as typed; answers the financing again. */
  changeAid: (id: string, change: AidChangeGiven): Promise<ShownFinancing> =>
    answered(() => commands.changeAid(id, change)),
  /** Deletes an aid at once, undone from its banner; answers the financing left. */
  deleteAid: (id: string): Promise<ShownFinancing> => answered(() => commands.deleteAid(id)),
  /** The scenarios of the forecast beside the base, in the order they were created (CPT-27.24). */
  listScenarios: (): Promise<ShownScenarios> => answered(() => commands.listScenarios()),
  /** One scenario: what it changes, its comparison with the base and its inspector. */
  readScenario: (id: string): Promise<ShownScenario> => answered(() => commands.readScenario(id)),
  /** The base chosen on Scénarios: it changes nothing, and its inspector (CPT-27.14). */
  readBaseScenario: (): Promise<ShownBaseScenario> => answered(() => commands.readBaseScenario()),
  /** What a change of a scenario can set, each value beside its value in the base (CPT-27.14). */
  listScenarioChoices: (): Promise<ShownScenarioChoices> =>
    answered(() => commands.listScenarioChoices()),
  /** The sheet "Exporter le prévisionnel": what a cost missing leaves out, the parts and the scenarios. */
  readForecastExport: (): Promise<ShownForecastExport> =>
    answered(() => commands.readForecastExport()),
  /**
   * Writes the workbook of the forecast where the save dialog of the system says, then says it is
   * done in a dialog of the system; answers how it ended, the dialog cancelled among it.
   */
  exportForecastWorkbook: (choice: ForecastExportChoice): Promise<ForecastExported> =>
    answered(() => commands.exportForecastWorkbook(choice)),
  /**
   * Writes the PDF dossier of the forecast, its pages as chosen, where the save dialog of the system
   * says, then says it is done in a dialog of the system; answers how it ended (CPT-27.16).
   */
  exportForecastDossier: (choice: ForecastDossierChoice): Promise<ForecastExported> =>
    answered(() => commands.exportForecastDossier(choice)),
  /** Creates a scenario of the name typed, without a change; answers it. */
  createScenario: (name: string): Promise<ShownScenario> =>
    answered(() => commands.createScenario(name)),
  /** Renames a scenario as typed; answers it. */
  renameScenario: (id: string, name: string): Promise<ShownScenario> =>
    answered(() => commands.renameScenario(id, name)),
  /** Deletes a scenario at once, undone from its banner; answers the scenarios left. */
  deleteScenario: (id: string): Promise<ShownScenarios> =>
    answered(() => commands.deleteScenario(id)),
  /** Adds a change as typed to a scenario; answers the scenario. */
  addScenarioChange: (scenarioId: string, change: ScenarioChangeGiven): Promise<ShownScenario> =>
    answered(() => commands.addScenarioChange(scenarioId, change)),
  /** Removes a change of a scenario at once, undone from its banner; answers the scenario. */
  removeScenarioChange: (scenarioId: string, changeId: string): Promise<ShownScenario> =>
    answered(() => commands.removeScenarioChange(scenarioId, changeId)),
  /**
   * Starts the import of data from a file, as the item of the menu does, and answers once it is
   * started: the dialogs that follow are the shell's, which reloads the window once it is done.
   */
  startImport: (): Promise<null> => answered(() => commands.startImport()),
  /**
   * The icons of the catalogue the core's search finds for a text, eight at most, in the order the
   * grid shows them: the first of the catalogue for an empty text.
   */
  searchIcons: (text: string): Promise<FoundIcons> => answered(() => commands.searchIcons(text)),
  /**
   * Starts the export of the data into a file, as the item of the menu does, and answers once it
   * is started: the dialogs that follow are the shell's.
   */
  startExport: (): Promise<null> => answered(() => commands.startExport()),
  /** The last export written from this station, its day and its file written; none before the first. */
  readLastExport: (): Promise<LastExportShown | null> => answered(() => commands.readLastExport()),
  /** The appearance chosen, and whether this Mac lets it be chosen. */
  readAppearance: (): Promise<AppearanceSetting> => answered(() => commands.readAppearance()),
  /** Applies the appearance chosen at once, then keeps it for the next start. */
  chooseAppearance: (appearance: Appearance): Promise<null> =>
    answered(() => commands.chooseAppearance(appearance)),
  /** The venue as Établissement shows it: its name, its time zone written and its VAT. */
  readVenue: (): Promise<ShownVenue> => answered(() => commands.readVenue()),
  /** Changes the fields given of the venue, and answers it as it is then. */
  changeVenue: (change: VenueChange): Promise<ShownVenue> =>
    answered(() => commands.changeVenue(change)),
  /** The time zones a venue chooses among, each written, in the order of their names. */
  listTimeZones: (): Promise<ShownTimeZone[]> => answered(() => commands.listTimeZones()),
  /**
   * The target hourly rate and the production hours with their histories, and the hourly cost of
   * the workshop, today at the venue, every text written by the core.
   */
  readWorkSettings: (): Promise<ShownWorkSettings> => answered(() => commands.readWorkSettings()),
  /** Sets the target hourly rate from a day, as typed; answers the settings read again. */
  setTargetHourlyRate: (setting: RateSetting): Promise<ShownWorkSettings> =>
    answered(() => commands.setTargetHourlyRate(setting)),
  /** Corrects the amount of a dated rate, as typed; answers the settings read again. */
  correctTargetHourlyRate: (id: string, correction: RateCorrection): Promise<ShownWorkSettings> =>
    answered(() => commands.correctTargetHourlyRate(id, correction)),
  /** Removes a dated rate; answers the settings read again. */
  removeTargetHourlyRate: (id: string): Promise<ShownWorkSettings> =>
    answered(() => commands.removeTargetHourlyRate(id)),
  /** Sets the production hours from a day, as typed; answers the settings read again. */
  setProductionHours: (setting: HoursSetting): Promise<ShownWorkSettings> =>
    answered(() => commands.setProductionHours(setting)),
  /** Corrects dated production hours, as typed; answers the settings read again. */
  correctProductionHours: (id: string, correction: HoursCorrection): Promise<ShownWorkSettings> =>
    answered(() => commands.correctProductionHours(id, correction)),
  /** Removes dated production hours; answers the settings read again. */
  removeProductionHours: (id: string): Promise<ShownWorkSettings> =>
    answered(() => commands.removeProductionHours(id)),
  /**
   * The fixed charges with their total per month, each with its amounts, and the hourly cost of the
   * workshop, today at the venue, every text written by the core.
   */
  listFixedCharges: (): Promise<ShownFixedCharges> => answered(() => commands.listFixedCharges()),
  /** Creates a fixed charge with its first amount, as typed; answers the charges read again. */
  createFixedCharge: (creation: FixedChargeCreation): Promise<ShownFixedCharges> =>
    answered(() => commands.createFixedCharge(creation)),
  /** Renames a fixed charge, as typed; answers the charges read again. */
  renameFixedCharge: (id: string, renaming: FixedChargeRenaming): Promise<ShownFixedCharges> =>
    answered(() => commands.renameFixedCharge(id, renaming)),
  /** Deletes a fixed charge with its amounts; answers the charges read again. */
  deleteFixedCharge: (id: string): Promise<ShownFixedCharges> =>
    answered(() => commands.deleteFixedCharge(id)),
  /** Adds an amount to a fixed charge from a day, as typed; answers the charges read again. */
  addFixedChargeAmount: (
    chargeId: string,
    addition: FixedChargeAmountAddition,
  ): Promise<ShownFixedCharges> =>
    answered(() => commands.addFixedChargeAmount(chargeId, addition)),
  /** Corrects an amount of a fixed charge and its period, as typed; answers the charges read again. */
  correctFixedChargeAmount: (
    chargeId: string,
    id: string,
    correction: TypedChargeAmount,
  ): Promise<ShownFixedCharges> =>
    answered(() => commands.correctFixedChargeAmount(chargeId, id, correction)),
  /** Removes an amount of a fixed charge; answers the charges read again. */
  removeFixedChargeAmount: (chargeId: string, id: string): Promise<ShownFixedCharges> =>
    answered(() => commands.removeFixedChargeAmount(chargeId, id)),
  /** An amount being typed, read into its amount per month and what its field says; writes nothing. */
  checkFixedChargeAmount: (amount: TypedChargeAmount): Promise<CheckedChargeAmount> =>
    answered(() => commands.checkFixedChargeAmount(amount)),
  /**
   * The screen Appareils as the core writes it, today at the venue: its subtitle, the names
   * without an appliance, the appliances, the price of the kWh and the computation of a step.
   */
  readAppliancesPage: (): Promise<AppliancesOnTheirPage> =>
    answered(() => commands.readAppliancesPage()),
  /** The appliances of the venue, in the order of their names, their power written. */
  listAppliances: (): Promise<ShownAppliance[]> => answered(() => commands.listAppliances()),
  /** The energy of a step for an appliance not yet created, as typed; writes nothing. */
  checkApplianceEnergy: (check: ApplianceEnergyCheck): Promise<ShownApplianceEnergy> =>
    answered(() => commands.checkApplianceEnergy(check)),
  /** Creates an appliance, as typed, linking the steps of its name; answers it. */
  createAppliance: (creation: ApplianceCreation): Promise<ShownAppliance> =>
    answered(() => commands.createAppliance(creation)),
  /** Renames an appliance, as typed; answers it. */
  renameAppliance: (id: string, renaming: ApplianceRenaming): Promise<ShownAppliance> =>
    answered(() => commands.renameAppliance(id, renaming)),
  /** Changes the power or the utilisation of an appliance, as typed; answers it. */
  changeAppliance: (id: string, change: ApplianceChange): Promise<ShownAppliance> =>
    answered(() => commands.changeAppliance(id, change)),
  /** Deletes an appliance no step uses; one a step uses is refused, naming the recipes. */
  deleteAppliance: (id: string): Promise<null> => answered(() => commands.deleteAppliance(id)),
  /** Links every step of a name without an appliance to an appliance; answers the steps linked. */
  linkNameToAppliance: (linking: NameLinking): Promise<StepsLinked> =>
    answered(() => commands.linkNameToAppliance(linking)),
  /** The price of the kWh today at the venue, with its history. */
  readKwhPrice: (): Promise<ShownKwhPrice> => answered(() => commands.readKwhPrice()),
  /** Sets the price of the kWh from a day, as typed; answers the price read again. */
  setKwhPrice: (setting: KwhPriceSetting): Promise<ShownKwhPrice> =>
    answered(() => commands.setKwhPrice(setting)),
  /** Corrects the amount of a dated price of the kWh, as typed; answers the price read again. */
  correctKwhPrice: (id: string, correction: KwhPriceCorrection): Promise<ShownKwhPrice> =>
    answered(() => commands.correctKwhPrice(id, correction)),
  /** Removes a dated price of the kWh; answers the price read again. */
  removeKwhPrice: (id: string): Promise<ShownKwhPrice> =>
    answered(() => commands.removeKwhPrice(id)),
  /** The number of days after which a purchase price is old, 90 before any is set. */
  readOldPriceSetting: (): Promise<OldPriceSetting> =>
    answered(() => commands.readOldPriceSetting()),
  /** Keeps the number of days typed after which a price is old; another text is refused. */
  setOldPriceAfter: (days: string): Promise<OldPriceSetting> =>
    answered(() => commands.setOldPriceAfter(days)),
  nameAssistant: (declared: string, name: string): Promise<null> =>
    answered(() => commands.nameAssistant(declared, name)),
  /** The folder of the data of this station, written from the home folder (`~/Library/…`). */
  readDataFolder: (): Promise<string> => answered(() => commands.readDataFolder()),
  /** Shows the folder of the data in the Finder. */
  showDataFolder: (): Promise<null> => answered(() => commands.showDataFolder()),
  /** The entry to paste into an assistant's configuration to start the local MCP server. */
  readAssistantEntry: (): Promise<string> => answered(() => commands.readAssistantEntry()),
  /** Puts that entry on the pasteboard of the Mac. */
  copyAssistantEntry: (): Promise<null> => answered(() => commands.copyAssistantEntry()),
  /** Opens the Desktop Extension of the local MCP server in Claude, which shows its install. */
  installInClaude: (): Promise<null> => answered(() => commands.installInClaude()),
  /** Opens the window Réglages, or brings it to the front, on the pane given when there is one. */
  openSettings: (pane: SettingsPane | null = null): Promise<null> =>
    answered(() => commands.openSettings(pane)),
  /** Where the updates of the application stand: the version, the last check, its outcome. */
  readUpdates: (): Promise<UpdatesShown> => answered(() => commands.readUpdates()),
  /** The update downloaded, which installs when the application quits; none before it is. */
  readUpdateReady: (): Promise<ReadyUpdate | null> => answered(() => commands.readUpdateReady()),
  /** Reads the feed now and downloads an update it offers: where the updates stand after it. */
  checkForUpdates: (): Promise<UpdatesShown> => answered(() => commands.checkForUpdates()),
  /** Keeps "Rechercher automatiquement", read at the next start. */
  chooseAutomaticUpdateCheck: (automatic: boolean): Promise<null> =>
    answered(() => commands.chooseAutomaticUpdateCheck(automatic)),
  /** Installs the update now and starts the application again. */
  restartToUpdate: (): Promise<null> => answered(() => commands.restartToUpdate()),
  /** Opens the window of the notes of the update, or brings it to the front. */
  openUpdateNotes: (): Promise<null> => answered(() => commands.openUpdateNotes()),
  /** Closes the window of the notes of the update. */
  closeUpdateNotes: (): Promise<null> => answered(() => commands.closeUpdateNotes()),
  /**
   * The results of "Aller à" for a text, grouped, ordered and written by the core: the recipes,
   * the categories, the articles and the commands whose names hold it.
   */
  searchEverything: (text: string): Promise<SearchResults> =>
    answered(() => commands.searchEverything(text)),
  /** Creates a recipe by its name and its yield, without a component. */
  createRecipe: (creation: RecipeCreation): Promise<Recipe> =>
    answered(() => commands.createRecipe(creation)),
  /** One recipe as its page shows it, its yield, its batch and its components written. */
  readRecipe: (id: string): Promise<RecipeOnItsPage> => answered(() => commands.readRecipe(id)),
  /** The technical sheet of a recipe, every value written, without a cost (CPT-07.7). */
  readRecipeSheet: (id: string): Promise<ShownRecipeSheet> =>
    answered(() => commands.readRecipeSheet(id)),
  /**
   * The technical sheet of a recipe written as a PDF, in colour or in black and white, held for
   * "Imprimer" and "Enregistrer en PDF", its first page drawn (CPT-26.13).
   */
  writePrintedSheet: (recipeId: string, colour: PrintColour): Promise<PrintedSheetWritten> =>
    answered(() => commands.writePrintedSheet(recipeId, colour)),
  /** The detail of a recipe's allergens, drawn from its components (CPT-26.19). */
  readRecipeAllergens: (id: string): Promise<RecipeAllergensShown> =>
    answered(() => commands.readRecipeAllergens(id)),
  /** The detail of a recipe's values, drawn from its components (CPT-26.19). */
  readRecipeValues: (id: string): Promise<RecipeValuesShown> =>
    answered(() => commands.readRecipeValues(id)),
  /** The tab Étiquette of a recipe, its product label as it prints (CPT-26.19). */
  readRecipeLabel: (id: string): Promise<RecipeLabelShown> =>
    answered(() => commands.readRecipeLabel(id)),
  /**
   * The poster of the allergens of a recipe written, in colour or in black and white, held for
   * "Imprimer" and "Enregistrer en PDF", its page drawn (CPT-26.10).
   */
  writeAllergenPoster: (recipeId: string, colour: PrintColour): Promise<PosterWritten> =>
    answered(() => commands.writeAllergenPoster(recipeId, colour)),
  /**
   * The window labels of the recipes given written, each with its number of labels, held for
   * "Imprimer" and "Enregistrer en PDF", the sheet asked drawn with its cuts (CPT-26.11).
   */
  writeWindowLabels: (
    labels: WindowLabelsOfARecipe[],
    sheet: number,
  ): Promise<WindowLabelsWritten> => answered(() => commands.writeWindowLabels(labels, sheet)),
  /**
   * The product labels of the recipes given, made on the day typed, today without one, held for
   * "Imprimer" and "Enregistrer en PDF", the sheet asked drawn (CPT-26.12).
   */
  writeProductLabels: (
    labels: ProductLabelsOfARecipe[],
    made: string | null,
    sheet: number,
  ): Promise<ProductLabelsWritten> =>
    answered(() => commands.writeProductLabels(labels, made, sheet)),
  /** The printers of the system, the default one first (CPT-26.20). */
  listPrinters: (): Promise<PrinterShown[]> => answered(() => commands.listPrinters()),
  /** A document the core wrote sent to a printer with its copies (CPT-26.20). */
  printDocument: (document: string, printer: string, copies: number): Promise<null> =>
    answered(() => commands.printDocument(document, printer, copies)),
  /** A document the core wrote saved where the save dialog of the system says (CPT-26.20). */
  saveDocument: (document: string): Promise<DocumentSaved> =>
    answered(() => commands.saveDocument(document)),
  /** Changes the fields given of a recipe, and answers it as its page shows it. */
  changeRecipe: (id: string, change: RecipeChange): Promise<RecipeOnItsPage> =>
    answered(() => commands.changeRecipe(id, change)),
  /**
   * The recipes that hold a recipe as a component, each by its name, and their names joined as
   * French writes a list, which keep it from a deletion.
   */
  readRecipeUses: (id: string): Promise<RecipeUses> => answered(() => commands.readRecipeUses(id)),
  /** Makes a copy of a recipe, named by the core, and answers it. */
  duplicateRecipe: (id: string): Promise<Recipe> => answered(() => commands.duplicateRecipe(id)),
  /** Deletes a recipe that no other recipe holds, with its components and its steps. */
  deleteRecipe: (id: string): Promise<null> => answered(() => commands.deleteRecipe(id)),
  /**
   * What the recipe may take as a component for the search: the articles with their unit price,
   * then the recipes with their cost, each marked when the recipe already has it.
   */
  listComponentProposals: (recipeId: string, search: string): Promise<ComponentProposals> =>
    answered(() => commands.listComponentProposals(recipeId, search)),
  listDraftProposals: (search: string): Promise<ComponentProposals> =>
    answered(() => commands.listDraftProposals(search)),
  /**
   * Judges a quantity typed for a component as an addition reads it, before anything is written
   * for it: answers nothing when a component takes it, rejects with the refusal otherwise.
   */
  checkComponentQuantity: (quantity: TypedQuantity): Promise<null> =>
    answered(() => commands.checkComponentQuantity(quantity)),
  /**
   * Adds an ingredient or a nested recipe to a recipe, after the components it has, and answers it
   * as the page of the recipe shows it.
   */
  addComponent: (recipeId: string, addition: ComponentAddition): Promise<ComponentOnItsPage> =>
    answered(() => commands.addComponent(recipeId, addition)),
  /** Changes the fields given of a component of a recipe, and answers it as its line shows it. */
  changeComponent: (
    recipeId: string,
    id: string,
    change: ComponentChange,
  ): Promise<ComponentOnItsPage> => answered(() => commands.changeComponent(recipeId, id, change)),
  /**
   * Moves the quantity of a component one nudge of its unit down or up, from the quantity it has
   * then, and answers it as its line shows it.
   */
  nudgeComponentQuantity: (
    recipeId: string,
    id: string,
    nudge: QuantityNudge,
  ): Promise<ComponentOnItsPage> =>
    answered(() => commands.nudgeComponentQuantity(recipeId, id, nudge)),
  /** Removes a component of a recipe. */
  removeComponent: (recipeId: string, id: string): Promise<null> =>
    answered(() => commands.removeComponent(recipeId, id)),
  /** The material cost of one recipe as its page shows it, every value written, with what it misses. */
  /** The full cost of one recipe as its panel shows it, of the parts counted. */
  readFullCost: (id: string, countedParts: CountedParts): Promise<ShownFullCost> =>
    answered(() => commands.readFullCost(id, countedParts)),
  /** What the steps of one recipe cost, and the totals of their times, of the parts counted. */
  readStepCosts: (id: string, countedParts: CountedParts): Promise<StepCostsOnItsPage> =>
    answered(() => commands.readStepCosts(id, countedParts)),
  readRecipeCost: (id: string): Promise<RecipeCostOnItsPage> =>
    answered(() => commands.readRecipeCost(id)),
  /** Every category, in its order. */
  listCategories: (): Promise<Categories> => answered(() => commands.listCategories()),
  /** Creates a category, last of the order. */
  createCategory: (creation: CategoryCreation): Promise<Category> =>
    answered(() => commands.createCategory(creation)),
  /** Changes the fields given of a category. */
  changeCategory: (id: string, change: CategoryChange): Promise<Category> =>
    answered(() => commands.changeCategory(id, change)),
  /** Moves a category to a place of the order, and answers every category in the new order. */
  moveCategory: (id: string, movement: CategoryMove): Promise<Categories> =>
    answered(() => commands.moveCategory(id, movement)),
  /**
   * Adds a step to a recipe, after those it has, its text as typed, and answers it as the page of
   * its recipe shows it.
   */
  addStep: (recipeId: string, addition: TypedStepAddition): Promise<StepOnItsPage> =>
    answered(() => commands.addStep(recipeId, addition)),
  /** Changes the fields given of a step, each as typed, and answers it as its page shows it. */
  changeStep: (recipeId: string, id: string, change: TypedStepChange): Promise<StepOnItsPage> =>
    answered(() => commands.changeStep(recipeId, id, change)),
  /** Moves a step to a place of the order, and answers every step in the new order. */
  moveStep: (recipeId: string, id: string, movement: StepMove): Promise<StepsOnItsPage> =>
    answered(() => commands.moveStep(recipeId, id, movement)),
  /** Removes a step of a recipe, and answers the steps it keeps, numbered in their order. */
  removeStep: (recipeId: string, id: string): Promise<StepsOnItsPage> =>
    answered(() => commands.removeStep(recipeId, id)),
  /** Every channel, in the order they were created, and their count written. */
  listChannels: (): Promise<ShownChannels> => answered(() => commands.listChannels()),
  /** Creates a channel by its name, as typed; answers it, its settings not yet typed. */
  createChannel: (creation: ChannelCreation): Promise<ShownChannel> =>
    answered(() => commands.createChannel(creation)),
  /** Changes the name or a setting of a channel, as typed; answers the channel as it is then. */
  changeChannel: (id: string, change: ChannelChange): Promise<ShownChannel> =>
    answered(() => commands.changeChannel(id, change)),
  /** Deletes a channel that sells nothing; one that sells is refused, naming the products. */
  deleteChannel: (id: string): Promise<null> => answered(() => commands.deleteChannel(id)),
  /**
   * The products sold on a channel as its table shows them, of the parts counted, those to
   * look at first, and whether the venue is subject to VAT.
   */
  readProductsSoldOnChannel: (
    channelId: string,
    countedParts: CountedParts,
  ): Promise<ProductsSoldOnChannel> =>
    answered(() => commands.readProductsSoldOnChannel(channelId, countedParts)),
  /**
   * The products a channel may still sell whose name holds the search, the recipes then the
   * articles resold as they are, each with the full cost it would have there.
   */
  listProductsToSell: (
    channelId: string,
    search: string,
    countedParts: CountedParts,
  ): Promise<ProductProposals> =>
    answered(() => commands.listProductsToSell(channelId, search, countedParts)),
  /** The choices of VAT of a product on a channel, the channel's first, the one it has chosen. */
  listVatRateChoices: (channelId: string, product: SoldProduct): Promise<VatRateChoice[]> =>
    answered(() => commands.listVatRateChoices(channelId, product)),
  /** The choices of packaging of a product on a channel, then none, those that pack it chosen. */
  listPackagingChoices: (channelId: string, product: SoldProduct): Promise<PackagingChoice[]> =>
    answered(() => commands.listPackagingChoices(channelId, product)),
  /** Sells a product on a channel at its price as typed, with its rate of its own and its packaging. */
  sellProduct: (channelId: string, sale: SaleCreation): Promise<ShownSale> =>
    answered(() => commands.sellProduct(channelId, sale)),
  /** Changes the price of a product on a channel, as typed. */
  changeSellingPrice: (
    channelId: string,
    product: SoldProduct,
    change: SellingPriceChange,
  ): Promise<ShownSale> => answered(() => commands.changeSellingPrice(channelId, product, change)),
  /** Gives a product a rate of its own on a channel, or the channel's again when it is empty. */
  changeProductVatRate: (
    channelId: string,
    product: SoldProduct,
    change: ProductVatRateChange,
  ): Promise<ShownSale> =>
    answered(() => commands.changeProductVatRate(channelId, product, change)),
  /** Packs a product on a channel in the article chosen alone, or in none. */
  choosePackaging: (
    channelId: string,
    product: SoldProduct,
    chosen: PackagingChosen,
  ): Promise<ShownSale> => answered(() => commands.choosePackaging(channelId, product, chosen)),
  /** Takes a product off a channel, with its rate of its own and its packaging there. */
  stopSelling: (channelId: string, product: SoldProduct): Promise<ShownSale> =>
    answered(() => commands.stopSelling(channelId, product)),
  /** Changes how much of the article packing a product on a channel each piece takes, as typed. */
  changePackagingQuantity: (
    channelId: string,
    product: SoldProduct,
    articleId: string,
    change: PackagingQuantityChange,
  ): Promise<ShownSale> =>
    answered(() => commands.changePackagingQuantity(channelId, product, articleId, change)),
  /**
   * Every channel as the page of a recipe shows it, with the margin of the recipe where it is sold;
   * those whose sale waits for its banner read as not sold.
   */
  readChannelsOfRecipe: (
    recipeId: string,
    stoppingOn: readonly string[],
    countedParts: CountedParts,
  ): Promise<ShownChannelsOfARecipe> =>
    answered(() => commands.readChannelsOfRecipe(recipeId, [...stoppingOn], countedParts)),
  /** The margin a product would have on a channel sold as typed, kept nowhere. */
  readMarginOfASale: (
    channelId: string,
    sale: SaleCreation,
    countedParts: CountedParts,
  ): Promise<ShownMargin> =>
    answered(() => commands.readMarginOfASale(channelId, sale, countedParts)),
};
