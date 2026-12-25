import type { Page } from "@playwright/test";
import { CHARGES } from "../testing/charges-of-the-forecast.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { answerCommand } from "../testing/command-answers.ts";
import {
  answerTheForecast,
  answerTheForecastNotStarted,
  COUNTED,
  ENTREMETS,
  NOT_STARTED,
  PUREE_DE_FRAMBOISE,
  STARTED,
  SUMMARY,
  SUMMARY_INCOMPLETE,
  SUMMARY_OF_PRUDENT,
} from "../testing/forecast-of-the-example.ts";
import { CALENDAR } from "../testing/sales-of-the-forecast.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: Prévisionnel on the fictional example data of M4, its venue made not subject to VAT,
// as the core answers it on the set's today (src/testing/forecast-of-the-example.ts).

const mainOf = (page: Page) => page.getByRole("main");
const contentOf = (page: Page) => mainOf(page).locator(".ui-content");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Ce qui te reste" });
const scenarioOf = (page: Page) => mainOf(page).getByRole("button", { name: /^Scénario/u });
const navigationOf = (page: Page) => page.getByRole("navigation", { name: "Navigation" });
const subEntriesOf = (page: Page) =>
  navigationOf(page).locator(".ui-sidebar-sub-entries").getByRole("link");

/** The text of the screen once it shows: no "hors taxes" at a venue not subject to VAT. */
async function saysNoTaxes(page: Page): Promise<void> {
  await expect(mainOf(page)).not.toContainText("hors taxes");
}

test("CPT-27.10 AC1 AC5: on the example data without its forecast, Prévisionnel says what the forecast needs with their states as the core answers them, and the area alone in the sidebar", async ({
  page,
}) => {
  answerTheForecastNotStarted(page);
  await openScreen(page, { screen: Screen.Forecast, state: "empty" });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Prévisionnel");
  await expect(main).toContainText(NOT_STARTED.toolbarSubtitle);
  await expect(scenarioOf(page)).toHaveCount(0);
  await expect(main.getByRole("heading", { level: 2 })).toHaveText(NOT_STARTED.title);
  await expect(main).toContainText(NOT_STARTED.text);
  await expect(main.getByRole("button", { name: NOT_STARTED.startLabel })).toBeVisible();
  const needs = main.getByRole("list", { name: "Ce qu'il faut avant de commencer" });
  await expect(needs.getByRole("listitem")).toHaveCount(5);
  await expect(needs.locator(".ui-row-text")).toHaveText(
    NOT_STARTED.needs.map(({ title, said }) => `${title}${said}`),
  );
  await expect(needs.locator(".ui-rate")).toHaveText(["prêt", "prêt", "prêt"]);
  await expect(needs.getByRole("button")).toHaveText(["Voir la recette incomplète", "Les donner"]);
  await expect(navigationOf(page).getByRole("link", { name: "Prévisionnel" })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(subEntriesOf(page)).toHaveCount(0);
  await saysNoTaxes(page);
  await keepScreen(page);

  // "Voir la recette incomplète" opens the recipe the forecast misses the cost of, answered so
  // that the page it opens reads nothing left unanswered.
  const entremets = aRecipe().withId(ENTREMETS).named("Entremets framboise").build();
  answerTheRecipePage(page, { recipe: entremets, cost: aRecipeCost().of(entremets).build() });
  await needs.getByRole("button", { name: "Voir la recette incomplète" }).click();
  await expect(page).toHaveURL(new RegExp(`/recettes/${ENTREMETS}$`, "u"));
  await expect(page.getByRole("main")).toContainText("Coût de revient complet");
});

test("CPT-27.10 AC1: pressing Commencer le prévisionnel 2027 starts the forecast on the month proposed, Synthèse opens and the sidebar shows the nine entries", async ({
  page,
}) => {
  answerTheForecastNotStarted(page);
  await openScreen(page, { screen: Screen.Forecast, state: "starting" });

  const started = answerCommand(page, {
    command: "startForecast",
    arguments: [NOT_STARTED.firstMonth],
    answer: STARTED,
  });
  answerTheForecast(page);
  await mainOf(page).getByRole("button", { name: NOT_STARTED.startLabel }).click();

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText(SUMMARY.toolbar.title);
  expect(started).toEqual([[NOT_STARTED.firstMonth]]);
  await expect(subEntriesOf(page)).toHaveText([
    "Synthèse",
    `Ventes${COUNTED.salesShown}`,
    "L'année",
    "Charges",
    `Investissements${COUNTED.investmentsShown}`,
    "Financement",
    "Trésorerie",
    "Sur 3 ans",
    `Scénarios${COUNTED.scenariosShown}`,
  ]);
  await expect(subEntriesOf(page).first()).toHaveAttribute("aria-current", "page");
  await checkScreen(page);
});

test("CPT-27.10 AC1: pressing Les donner starts the forecast and opens Charges on Toi", async ({
  page,
}) => {
  answerTheForecastNotStarted(page);
  await openScreen(page, { screen: Screen.Forecast, state: "contributions" });

  const started = answerCommand(page, {
    command: "startForecast",
    arguments: [NOT_STARTED.firstMonth],
    answer: STARTED,
  });
  answerTheForecast(page);
  answerCommand(page, { command: "listForecastCharges", arguments: [null], answer: CHARGES });
  answerCommand(page, { command: "readCalendar", arguments: [null], answer: CALENDAR });
  await mainOf(page).getByRole("button", { name: "Les donner" }).click();

  await expect(page).toHaveURL(/\/previsionnel\/charges\?partie=toi$/u);
  expect(started).toEqual([[NOT_STARTED.firstMonth]]);
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Charges");
  await expect(mainOf(page).getByRole("table", { name: "Toi" })).toBeVisible();
  await expect(subEntriesOf(page).filter({ hasText: "Charges" })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await checkScreen(page);
});

test("CPT-27.10 AC2 AC5: on the example data with its forecast, Synthèse shows the toolbar, the statement, the break-even, the sales and the inspector as the core writes them", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, { screen: Screen.Forecast, state: "summary" });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Synthèse 2027");
  await expect(main).toContainText("La première année, scénario de base");
  await expect(scenarioOf(page)).toHaveAccessibleName("Scénario : Base");
  await expect(scenarioOf(page)).toContainText("Base");
  await expect(main.getByRole("button", { name: "Exporter" })).toHaveCount(1);
  await expect(contentOf(page).locator(".ui-callout")).toHaveCount(0);

  const content = contentOf(page);
  await expect(content.getByRole("heading", { level: 2 })).toHaveText([
    SUMMARY.statement.title,
    SUMMARY.breakEven.title,
    SUMMARY.sales.title,
  ]);
  const statement = content.locator(".ui-line");
  await expect(statement.locator(".ui-line-label")).toHaveText(
    SUMMARY.statement.lines.map(({ label, detail }) => `${label}${detail ?? ""}`),
  );
  await expect(statement.locator(".ui-line-value")).toHaveText(
    SUMMARY.statement.lines.map(({ value }) => value),
  );
  await expect(statement.locator(".ui-line-swatch")).toHaveCount(
    SUMMARY.statement.lines.filter(({ part }) => part !== null).length,
  );
  const ruler = content.getByRole("img", {
    name: [SUMMARY.breakEven.value, ...SUMMARY.breakEven.marks.map(({ label }) => label)].join(
      ", ",
    ),
  });
  await expect(ruler).toHaveAttribute("data-tone", SUMMARY.breakEven.tone);
  await expect(content).toContainText(SUMMARY.breakEven.said);
  const sales = content.getByRole("table", { name: SUMMARY.sales.title });
  await expect(sales.getByRole("row")).toHaveCount(SUMMARY.sales.rows.length + 1);
  for (const sale of SUMMARY.sales.rows) {
    await expect(sales).toContainText(sale.name);
    await expect(sales).toContainText(sale.marginRate);
  }

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText([
    SUMMARY.whatIsLeft.title,
    "Le temps de travail",
    SUMMARY.restsOn.title,
  ]);
  await expect(inspector).toContainText("1 517 €");
  const aim = inspector.locator(".ui-rate").filter({ hasText: "283 € sous l'objectif" });
  await expect(aim).toHaveAttribute("data-tone", "warn");
  await expect(inspector).toContainText("objectif 1 800 € net");
  await expect(inspector).toContainText("Soit 13,19 € de l'heure sur 115 h, pour 20,00 € visés.");
  await expect(inspector).toContainText("57 h");
  await expect(
    inspector.getByRole("img", { name: SUMMARY.busiestMonth?.barLabel ?? "" }),
  ).toBeVisible();
  await saysNoTaxes(page);
  await keepScreen(page);
});

test("CPT-27.10 AC3: choosing Prudent in Scénario reads its summary, and another entry of the area still says Prudent", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, { screen: Screen.Forecast, state: "prudent" });

  await scenarioOf(page).click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitemradio")).toHaveText([/Base$/u, "Prudent", "Ambitieux"]);
  await expect(menu.getByRole("menuitemradio", { name: "Base" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await menu.getByRole("menuitemradio", { name: "Prudent" }).click();

  await expect(mainOf(page)).toContainText(SUMMARY_OF_PRUDENT.toolbar.subtitle);
  await expect(scenarioOf(page)).toHaveAccessibleName("Scénario : Prudent");
  await expect(inspectorOf(page)).toContainText(SUMMARY_OF_PRUDENT.whatIsLeft.value);
  await checkScreen(page);

  await subEntriesOf(page).filter({ hasText: "Ventes" }).click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Ventes");
  await expect(scenarioOf(page)).toHaveAccessibleName("Scénario : Prudent");

  await subEntriesOf(page).filter({ hasText: "Synthèse" }).click();
  await expect(mainOf(page)).toContainText(SUMMARY_OF_PRUDENT.toolbar.subtitle);
  await checkScreen(page);
});

test("CPT-27.10 AC4 AC5: with Commandes de fêtes added, the callout comes first with Donner un prix, the costs read au moins and what is left au plus in the warn tone, and Donner un prix opens the purée de framboise", async ({
  page,
}) => {
  answerTheForecast(page, SUMMARY_INCOMPLETE);
  await openScreen(page, { screen: Screen.Forecast, state: "summary-incomplete" });

  const main = mainOf(page);
  await expect(main).toContainText(SUMMARY_INCOMPLETE.toolbar.subtitle);
  const content = contentOf(page);
  const callout = content.locator(".ui-callout");
  await expect(callout).toContainText("Au plus 1 699 € par mois pour toi");
  await expect(callout).toContainText(
    "Le coût de « Commandes de fêtes » est compté sans ce qui manque.",
  );
  await expect(content.locator(".forecast-incomplete + .ui-section")).toHaveCount(1);
  await expect(callout.getByRole("button")).toHaveText(["Donner un prix", "Voir la recette"]);

  const material = content.locator(".ui-line").filter({ hasText: "Matière" });
  await expect(material.locator(".ui-line-value")).toHaveText(/^au moins /u);
  await expect(material.locator(".ui-line-value")).toHaveAttribute("data-tone", "warn");
  const left = content.locator(".ui-line").filter({ hasText: "Ce qui te reste" });
  await expect(left.locator(".ui-line-value")).toHaveText(/^au plus /u);
  await expect(left.locator(".ui-line-value")).toHaveAttribute("data-tone", "warn");

  const inspector = inspectorOf(page);
  await expect(inspector).toContainText(SUMMARY_INCOMPLETE.whatIsLeft.value);
  await expect(inspector).toContainText("au plus");
  await expect(inspector).not.toContainText("sous l'objectif");
  await expect(inspector).toContainText(SUMMARY_INCOMPLETE.whatIsLeft.text);
  await expect(inspector.getByRole("button")).toHaveText(["Donner un prix", "Voir la recette"]);
  await expect(inspector).toContainText("2 manquent");
  await saysNoTaxes(page);
  await keepScreen(page);

  // "Donner un prix" opens the purée de framboise on Articles, the test ending once Articles
  // shows, so that what it reads is answered whenever it asks.
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: {
      articles: [],
      count: 0,
      countShown: "0 article",
      withoutPriceShown: null,
      toCompleteShown: null,
      keptShown: "0 article",
      daysOldOfEveryPrice: [],
    },
  });
  await callout.getByRole("button", { name: "Donner un prix : Purée de framboise" }).click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${PUREE_DE_FRAMBOISE}$`, "u"));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Articles");
});
