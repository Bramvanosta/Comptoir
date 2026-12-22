import type { Page } from "@playwright/test";
import type { ShownForecastCash } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import {
  CASH,
  CASH_AT_3000,
  CASH_OF_PRUDENT,
  CASH_WITH_VAT,
} from "../testing/cash-of-the-forecast.ts";
import { answerCommand } from "../testing/command-answers.ts";
import { answerTheForecast, PRUDENT } from "../testing/forecast-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: Trésorerie on the fictional example data of M4, its venue made not subject to VAT but
// where said, as the core answers it on the set's today (src/testing/cash-of-the-forecast.ts).

const NBSP = " ";
const NNBSP = " ";
const MINUS = "−";

const mainOf = (page: Page) => page.getByRole("main");
const calloutOf = (page: Page) => mainOf(page).locator(".ui-callout");
const tableOf = (page: Page) => mainOf(page).getByRole("table", { name: "Mois par mois" });
const rowOf = (page: Page, label: string) =>
  tableOf(page)
    .getByRole("row")
    .filter({ has: page.locator(".forecast-year-label b", { hasText: label }) });
const cellsOf = (page: Page, label: string) => rowOf(page, label).locator(".forecast-year-figure");
const scenarioOf = (page: Page) => mainOf(page).getByRole("button", { name: /^Scénario/u });

/** Trésorerie as the core answers it: the base's cash plan, or the one given, and Prudent's. */
function answerTheCash(page: Page, base: ShownForecastCash = CASH): void {
  answerTheForecast(page);
  answerCommand(page, { command: "readForecastCash", arguments: [null], answer: base });
  answerCommand(page, {
    command: "readForecastCash",
    arguments: [PRUDENT],
    answer: CASH_OF_PRUDENT,
  });
}

/** Every row of the cash plan shown as the core writes it, its label, its detail and its cells. */
async function showsEveryRow(page: Page, cash: ShownForecastCash): Promise<void> {
  await expect(tableOf(page).locator(".forecast-year-label b")).toHaveText(
    cash.table.rows.map(({ label }) => label),
  );
  for (const row of cash.table.rows) {
    await expect(cellsOf(page, row.label)).toHaveText(row.cells.map(({ text }) => text));
    for (const [at, cell] of row.cells.entries()) {
      await expect(cellsOf(page, row.label).nth(at)).toHaveAttribute("data-tone", cell.tone);
    }
    if (row.detail !== null) {
      await expect(rowOf(page, row.label).locator(".ui-row-text small")).toHaveText(row.detail);
    }
  }
}

test("CPT-27.29 AC1 AC5: Trésorerie says its lowest point at the end of March first, in the info tone, then the account month by month from Démarrage 7 850 in January to Fin du mois 8 453 in December, the months sharing one width", async ({
  page,
}) => {
  answerTheCash(page);
  await openScreen(page, { screen: Screen.Forecast, state: "cash", path: Path.ForecastCash });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Trésorerie 2027");
  await expect(main).toContainText("Ce qui reste sur le compte à chaque fin de mois");
  await expect(scenarioOf(page)).toHaveAccessibleName(`Scénario${NNBSP}: Base`);
  await expect(calloutOf(page)).toHaveAttribute("data-tone", "info");
  await expect(calloutOf(page).locator(".ui-callout-title")).toHaveText(
    `Au plus bas fin mars${NNBSP}: 5${NNBSP}754${NBSP}€`,
  );
  await expect(calloutOf(page)).toContainText(
    `Les mois d'hiver ne couvrent pas tes 1${NNBSP}800${NBSP}€ de prélèvement${NNBSP}; l'été les rattrape.`,
  );
  await expect(main).toContainText("Mois par moisen euros");
  await expect(tableOf(page).getByRole("columnheader")).toHaveText([
    "Le compte",
    ...CASH.table.columns,
  ]);

  await expect(cellsOf(page, "Démarrage").first()).toHaveText(`7${NNBSP}850`);
  await expect(rowOf(page, "Démarrage").locator(".ui-row-text small")).toHaveText(
    "apport, prêts, achats",
  );
  await expect(cellsOf(page, "Aides").nth(3)).toHaveText(`1${NNBSP}500`);
  for (let month = 1; month < 12; month += 1) {
    await expect(cellsOf(page, "Tes prélèvements").nth(month)).toHaveText(
      `${MINUS}${NBSP}1${NNBSP}800`,
    );
  }
  await expect(cellsOf(page, "Charges payées").nth(11)).toHaveText(`${MINUS}${NBSP}1${NNBSP}680`);
  await expect(cellsOf(page, "Fin du mois").first()).toHaveText(`6${NNBSP}770`);
  await expect(cellsOf(page, "Fin du mois").nth(11)).toHaveText(`8${NNBSP}453`);
  await expect(cellsOf(page, "Fin du mois").first()).toHaveAttribute("data-total", "");
  await expect(main).not.toContainText("TVA reversée");
  await showsEveryRow(page, CASH);

  // The twelve columns of the months share one width.
  const widths = await tableOf(page)
    .getByRole("columnheader")
    .evaluateAll((heads) => heads.slice(1).map((head) => head.getBoundingClientRect().width));
  expect(widths).toHaveLength(12);
  expect(new Set(widths.map((width) => Math.round(width))).size).toBe(1);
  await keepScreen(page);
});

test("CPT-27.29 AC2 AC5: Prudent chosen in Scénario says its lowest point at the end of December and the account over zero all year", async ({
  page,
}) => {
  answerTheCash(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "cash-prudent",
    path: Path.ForecastCash,
  });

  await scenarioOf(page).click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "Prudent" }).click();

  await expect(scenarioOf(page)).toHaveAccessibleName(`Scénario${NNBSP}: Prudent`);
  await expect(calloutOf(page).locator(".ui-callout-title")).toHaveText(
    `Au plus bas fin décembre${NNBSP}: 281${NBSP}€`,
  );
  await expect(calloutOf(page)).toContainText("Le compte reste au-dessus de zéro toute l'année.");
  await expect(calloutOf(page)).toHaveAttribute("data-tone", "info");
  await showsEveryRow(page, CASH_OF_PRUDENT);
  await checkScreen(page);
});

test("CPT-27.29 AC2 AC5: with a pay of 3 000 € a month, the callout says Sous zéro fin its month in the bad tone and a month under zero shows its minus sign in the bad tone", async ({
  page,
}) => {
  answerTheCash(page, CASH_AT_3000);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "cash-under-zero",
    path: Path.ForecastCash,
  });

  await expect(calloutOf(page)).toHaveAttribute("data-tone", "bad");
  await expect(calloutOf(page).locator(".ui-callout-title")).toHaveText(CASH_AT_3000.callout.title);
  expect(CASH_AT_3000.callout.title).toMatch(/^Sous zéro fin /u);
  await expect(calloutOf(page)).toContainText(CASH_AT_3000.callout.text);
  const end = CASH_AT_3000.table.rows.find(({ label }) => label === "Fin du mois");
  const under = end?.cells.findIndex(({ tone }) => tone === "bad") ?? -1;
  expect(under).toBeGreaterThanOrEqual(0);
  const cell = cellsOf(page, "Fin du mois").nth(under);
  await expect(cell).toHaveText(new RegExp(`^${MINUS}${NBSP}`, "u"));
  await expect(cell).toHaveAttribute("data-tone", "bad");
  await showsEveryRow(page, CASH_AT_3000);
  await keepScreen(page);
});

test("CPT-27.29 AC4 AC5: at a venue subject to VAT, Trésorerie shows TVA reversée", async ({
  page,
}) => {
  answerTheCash(page, CASH_WITH_VAT);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "cash-with-vat",
    path: Path.ForecastCash,
  });

  await expect(mainOf(page)).toContainText("en euros, TVA comprise");
  await expect(rowOf(page, "TVA reversée")).toHaveCount(1);
  await showsEveryRow(page, CASH_WITH_VAT);
  await checkScreen(page);
});
