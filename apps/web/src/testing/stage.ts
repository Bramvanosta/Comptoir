import { fileURLToPath } from "node:url";
import {
  brokenAccessibilityRules,
  checkAndKeepScreenIn,
  failOnPolicyViolations,
  nameOfScreen,
  type ScreenState,
  testOfABuiltPage,
  type WindowSize,
  waitForFonts,
} from "@comptoir/browser-testing";
import { expect, type Page } from "@playwright/test";
import type { Sidebar } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import {
  answerCommand,
  answerEveryCall,
  answerEveryCallUnlessAnswered,
  keepTheCommandsForTypedAnswers,
  standInForTheIpc,
} from "./command-answers.ts";
import {
  AreaFixturePath,
  BARE_FIXTURE_PATH,
  FixturePath,
  LABOUR_COST_FIXTURE_PATH,
} from "./stage/fixture-paths.ts";

const VITE_CONFIGURATION = fileURLToPath(new URL("../../vite.stage.config.ts", import.meta.url));

/**
 * Where the component tests of the screens keep their screenshots, `<screen>-<state>-light-<width>.png`:
 * ignored by git, emptied when a run starts. Compared with nothing: the evidence of a ticket.
 */
export const SCREENSHOTS_FOLDER = fileURLToPath(
  new URL("../../component-screenshots", import.meta.url),
);

/**
 * The window Réglages at the size `tauri.conf.json` gives it, which its screenshots take: 600
 * wide, as high as its tallest pane.
 */
const SETTINGS_WINDOW: WindowSize = { width: 600, height: 520 };

/** The window of the notes of an update at the size `tauri.conf.json` gives it: 540 by 262. */
const UPDATE_WINDOW: WindowSize = { width: 540, height: 262 };

/**
 * The screens the stage shows, each by its name in a file and the path the application has it at,
 * and the size of its window when it is not the main one.
 */
export const Screen = {
  RecipesList: { name: "recipes-list", path: Path.Home },
  // The list of recipes in the window of the desktop application (CPT-18.1).
  DesktopRecipes: { name: "desktop-recipes", path: Path.Home },
  ArticlesList: { name: "articles-list", path: Path.Purchasing },
  // Articles once an invoice is recorded (CPT-29.8), reached from the screen of the invoice:
  // `articles-<state>`, as the evidence names them.
  Articles: { name: "articles", path: Path.Article },
  SuppliersList: { name: "suppliers-list", path: Path.Suppliers },
  // Fournisseurs once the station has an invoice recorded (CPT-29.9): `suppliers-<state>`, as the
  // evidence names them.
  Suppliers: { name: "suppliers", path: Path.Suppliers },
  // The supplier report (CPT-15.3).
  SupplierReport: { name: "supplier-report", path: Path.SupplierReport },
  // Factures, the invoices and their reading (CPT-29.6).
  Invoices: { name: "invoices", path: Path.Invoices },
  // The screen of one invoice (CPT-29.7): a test opens it at the path of its invoice.
  Invoice: { name: "invoice", path: Path.Invoice },
  // The page of an article: a test opens it at the path of its article.
  ArticleOffers: { name: "article-offers", path: Path.Article },
  // The prices of the preferred offer, on the page of its article (CPT-06.8).
  ArticlePrices: { name: "article-prices", path: Path.Article },
  // An article in Articles, and the comparison of its offers (CPT-15.1), at the paths the test
  // gives: `article-<state>`, as the evidence names them.
  Article: { name: "article", path: Path.Article },
  OfferComparison: { name: "article", path: Path.OfferComparison },
  // A new recipe from the photo of its sheet (CPT-24.8).
  RecipePhoto: { name: "recipe-photo", path: Path.RecipeFromAPhoto },
  // At the path of one recipe, which the test gives.
  RecipeEditing: { name: "recipe-editing", path: Path.Recipe },
  // The page of the cup of tea of CPT-14.13, at the path the test gives.
  CupEditing: { name: "cup-editing", path: Path.Recipe },
  // The channels on the page of one recipe (CPT-14.7), at the path the test gives.
  RecipeChannels: { name: "recipe-channels", path: Path.Recipe },
  // The technical sheet of one recipe (CPT-07.7), at the path the test gives.
  RecipeSheet: { name: "recipe-sheet", path: Path.RecipeSheet },
  // The tab Étiquette of one recipe (CPT-26.9), at the path the test gives: `recipe-<state>`, as
  // the evidence names them.
  RecipeLabel: { name: "recipe", path: Path.RecipeLabel },
  // The entries of Rentabilité (CPT-12.6), each until its screen.
  ProfitabilityChannels: { name: "profitability-channels", path: Path.Channels },
  ProfitabilityVenue: { name: "profitability-venue", path: Path.Venue },
  ProfitabilityAppliances: { name: "profitability-appliances", path: Path.Appliances },
  // The deletion of a channel and of an appliance (CPT-16.22), its screenshots named as the
  // evidence: `channel-<state>`, `appliance-<state>`.
  Channel: { name: "channel", path: Path.Channels },
  Appliance: { name: "appliance", path: Path.Appliances },
  // Prévisionnel (CPT-27.10), its screenshots named as the evidence: `forecast-<state>`.
  Forecast: { name: "forecast", path: Path.Forecast },
  // Ventes (CPT-27.11), its screenshots named as the evidence: `forecast-sales-<state>`.
  ForecastSales: { name: "forecast-sales", path: Path.ForecastSales },
  ActivityList: { name: "activity-list", path: Path.Activity },
  // Activité with the requests to validate (CPT-16.4), its screenshots named as the evidence.
  Activity: { name: "activity", path: Path.Activity },
  // The window Réglages (CPT-25.28), each pane under its own name.
  SettingsGeneral: { name: "settings-general", path: Path.Settings, window: SETTINGS_WINDOW },
  SettingsVenue: { name: "settings-venue", path: Path.Settings, window: SETTINGS_WINDOW },
  SettingsData: { name: "settings-data", path: Path.Settings, window: SETTINGS_WINDOW },
  SettingsAssistant: { name: "settings-assistant", path: Path.Settings, window: SETTINGS_WINDOW },
  SettingsUpdates: { name: "settings-updates", path: Path.Settings, window: SETTINGS_WINDOW },
  // The window of the notes of an update (CPT-25.29).
  UpdateNotes: { name: "update-notes", path: Path.UpdateNotes, window: UPDATE_WINDOW },
  // An example of a path the application has no screen for.
  NotFound: { name: "not-found", path: "/une-page-inconnue" },
  // The frame of the application, on the fixture screen of an area (Recipes unless the test asks
  // for the path of another): the stage alone shows them.
  Shell: { name: "shell", path: AreaFixturePath.Recipes },
  // A screen of Recipes in the frame that shows a cost with the labour the station prefers
  // (CPT-14.8): the stage alone shows it.
  LabourCost: { name: "labour-cost", path: LABOUR_COST_FIXTURE_PATH },
  // A bare screen, without the frame: the stage alone shows it.
  Bare: { name: "bare", path: BARE_FIXTURE_PATH },
  // The fixtures of the stage, which break a rule on purpose: the stage alone shows them.
  PlantedViolation: { name: "fixture", path: FixturePath.PlantedViolation },
  PlantedInlineStyle: { name: "fixture", path: FixturePath.PlantedInlineStyle },
  // A fixture that calls a command of the core, for the tests of the answers of the stage.
  CommandCalled: { name: "fixture", path: FixturePath.CommandCalled },
  // A fixture that calls a command of the core with arguments.
  CommandWithArguments: { name: "fixture", path: FixturePath.CommandWithArguments },
  // A fixture that calls `about` twice, then `listSuppliers`.
  CommandsInTurn: { name: "fixture", path: FixturePath.CommandsInTurn },
} as const;
export type Screen = { readonly name: string; readonly path: string; readonly window?: WindowSize };

/** A screen in the state a test brings it to, which names its screenshots. */
export type ShownScreen = {
  readonly screen: Screen;
  readonly state: string;
  /** The path asked, for a screen that shows at more than one: the path of the screen otherwise. */
  readonly path?: string;
  /**
   * For a test that holds back the call the application starts with: the page shows nothing
   * yet, so nothing is awaited or checked when it opens, and the test checks the screen with
   * `checkScreen` once it has released the call.
   */
  readonly showsNothingYet?: boolean;
  /**
   * The screens of no area alone, without the screens of the areas, the fixtures the stage adds
   * and those of the application: the navigation with no entry.
   */
  readonly withoutScreensOfAreas?: boolean;
};

/** The sidebar of a venue without a name, where nothing is counted. */
const NO_NAME_AND_NOTHING_COUNTED: Sidebar = {
  venueName: null,
  recipes: { toLookAtShown: "0", categories: [] },
  purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
  profitability: { channelsShown: "0", appliancesShown: "0" },
  activity: { requestsShown: "0" },
  forecast: null,
};

// Where the stage is served for the tests of this process is known here alone, so that a test
// opens a screen through `openScreen` and is checked.
const { test: testOfTheStage, addressOfThePage } = testOfABuiltPage(VITE_CONFIGURATION);

/**
 * The calls of the commands of the core each page made that its test answered nothing to, by
 * their name and their arguments, not reported yet.
 */
const unansweredCalls = new WeakMap<Page, string[]>();
/** The screen each page was opened on, and its state. */
const shownScreens = new WeakMap<Page, ScreenState>();
/** The size of the window of the screen each page was opened on, when it is not the main one. */
const windowsOfShownScreens = new WeakMap<Page, WindowSize>();

/**
 * The `test` of every component test of a screen: it serves the built stage under the policy of
 * the page of the product, and its page records what the browser refuses under that policy (see
 * `testOfABuiltPage`). The page has the global Tauri defines in its webview, whose `invoke` hands
 * each command to the test, which answers it with the typed answers of command-answers.ts; a
 * command it answered nothing to fails, and fails the test, with its name and its arguments; but
 * `enable_menu_items`, which the stage answers to every screen, having no menu bar,
 * `read_update_ready`, answered with no update, `read_old_price_setting`, answered with 90 days,
 * `read_station_preferences`, answered as a station that never touched them, and `read_sidebar`,
 * answered as a venue without a name and nothing to count unless the test answers it.
 */
export const test = testOfTheStage.extend({
  page: async ({ page }, use) => {
    const unanswered: string[] = [];
    unansweredCalls.set(page, unanswered);
    await keepTheCommandsForTypedAnswers(page, (call) => unanswered.push(call));
    // The stage shows no menu bar: the items a screen says apply are answered for every screen.
    answerEveryCall(page, "enable_menu_items");
    // No update is downloaded on the stage: the frame of every screen reads none, a test answering
    // an update ready of its own after it.
    answerEveryCall(page, "read_update_ready");
    // A price grows old after 90 days on the stage, the default of the station; a test answering
    // a setting of its own after it.
    answerEveryCall(page, "read_old_price_setting", { days: 90 });
    // The frame reads the preferences of the station once it shows: a station that never touched
    // them, every part counted and no channel chosen, a test answering others after it.
    answerCommand(page, {
      command: "readStationPreferences",
      arguments: [],
      answer: { countedParts: { labour: true, energy: true, workshop: true }, channelId: null },
    });
    // The frame reads the name of the venue from the sidebar once it shows: a venue without a name,
    // nothing counted, unless the test answers the sidebar itself, before or after.
    answerEveryCallUnlessAnswered(page, "read_sidebar", NO_NAME_AND_NOTHING_COUNTED);
    // Runs in the page before its own scripts, as Tauri's own script does in its webview.
    await standInForTheIpc(page);
    await use(page);
    failOnUnansweredCalls(page, "The test");
  },
});

export { expect };

function failOnUnansweredCalls(page: Page, subject: string): void {
  const commands = unansweredCalls.get(page)?.splice(0) ?? [];
  if (commands.length > 0) {
    throw new Error(
      [`${subject} calls a command of the core where the test gave no answer.`, ...commands].join(
        "\n",
      ),
    );
  }
}

function shownOn(page: Page): ScreenState {
  const shown = shownScreens.get(page);
  if (shown === undefined) {
    throw new Error(
      "A component test of a screen takes `test` from src/testing/stage.ts and opens its screen with `openScreen`.",
    );
  }
  return shown;
}

/**
 * Fails when the screen, as it is, was refused something by the policy of the page, called a
 * command where the test gave no answer, or breaks an accessibility rule: with the directive and
 * the blocked source, the command, or each rule, what it asks and each element that breaks it. For a screen an interaction has changed since it was opened.
 */
export async function checkScreen(page: Page): Promise<void> {
  const subject = `The screen ${nameOfScreen(shownOn(page))}`;
  // Read first: what the page was refused and the calls it made reach this process a moment
  // after the page shows, and reading the rules gives them that moment.
  const broken = await brokenAccessibilityRules(page);
  failOnPolicyViolations(page, subject);
  failOnUnansweredCalls(page, subject);
  if (broken.length > 0) {
    throw new Error([`${subject} breaks accessibility rules.`, ...broken].join("\n"));
  }
}

/**
 * Opens a screen on the stage, at its path in the application, once the test has said what the
 * commands answer, and gives the page back once the screen shows, its fonts are loaded and it is
 * checked (see `checkScreen`). The only way a component test opens a screen: the address of the
 * stage is known here alone, so that nothing is rendered unchecked. Throws for a page that is not
 * the one of the `test` of this file.
 */
export async function openScreen(page: Page, shown: ShownScreen): Promise<void> {
  if (!unansweredCalls.has(page)) {
    throw new Error(
      "A component test of a screen takes `test` from src/testing/stage.ts, whose page records what its policy refuses and the calls nothing answers.",
    );
  }
  shownScreens.set(page, { screen: shown.screen.name, state: shown.state });
  if (shown.screen.window !== undefined) {
    windowsOfShownScreens.set(page, shown.screen.window);
    await page.setViewportSize(shown.screen.window);
  }
  if (shown.withoutScreensOfAreas === true) {
    // Runs in the page before its own scripts: the stage reads it when it builds its screens.
    await page.addInitScript(() => {
      window.comptoirStageWithoutScreensOfAreas = true;
    });
  }
  await page.goto(new URL(shown.path ?? shown.screen.path, addressOfThePage()).href);
  if (shown.showsNothingYet === true) {
    return;
  }
  await page.getByRole("main").waitFor();
  await waitForFonts(page);
  await checkScreen(page);
}

/**
 * Names the screen the test reached inside the application from the one it opened, a recording
 * that opens Articles: its checks and its screenshots then take that name and that state.
 */
export function nameTheScreen(page: Page, shown: Pick<ShownScreen, "screen" | "state">): void {
  shownOn(page);
  shownScreens.set(page, { screen: shown.screen.name, state: shown.state });
}

/**
 * Checks the screen as it is (see `checkScreen`), at the width of the window, and
 * keeps it as the screenshots of its state, `<screen>-<state>-light-<width>.png`. The only way a
 * component test takes a screenshot of a screen.
 */
export async function keepScreen(page: Page): Promise<void> {
  const shown = shownOn(page);
  await checkScreen(page);
  await checkAndKeepScreenIn(SCREENSHOTS_FOLDER, page, shown, windowsOfShownScreens.get(page));
  failOnPolicyViolations(page, `The screen ${nameOfScreen(shown)}`);
}
