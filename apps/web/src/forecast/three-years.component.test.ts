import type { Page } from "@playwright/test";
import type { ShownForecastThreeYears } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import {
  CHANGE_REFUSED,
  STARTED_AT_12,
  STARTED_IN_MARCH,
  THREE_YEARS,
  THREE_YEARS_AT_12,
  THREE_YEARS_IN_MARCH,
  THREE_YEARS_OF_PRUDENT,
  YEAR_IN_MARCH,
} from "../testing/cash-of-the-forecast.ts";
import { CHARGES, LOYER } from "../testing/charges-of-the-forecast.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { answerTheForecast, PRUDENT } from "../testing/forecast-of-the-example.ts";
import { CALENDAR } from "../testing/sales-of-the-forecast.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  nameTheScreen,
  openScreen,
  Screen,
  test,
} from "../testing/stage.ts";

// Examples: Sur 3 ans on the fictional example data of M4, its venue made not subject to VAT, as
// the core answers it on the set's today (src/testing/cash-of-the-forecast.ts).

const NBSP = " ";
const NNBSP = " ";

const mainOf = (page: Page) => page.getByRole("main");
const tableOf = (page: Page) => mainOf(page).getByRole("table", { name: "Année par année" });
const rowOf = (page: Page, label: string) =>
  tableOf(page)
    .getByRole("row")
    .filter({ has: page.locator(".forecast-year-label b", { hasText: label }) });
const cellsOf = (page: Page, label: string) =>
  rowOf(page, label).locator(".forecast-year-figure, .ui-cell-figure");
const firstMonthOf = (page: Page) => mainOf(page).getByRole("button", { name: /^Premier mois/u });
const changeOf = (page: Page, name: string) => mainOf(page).getByRole("textbox", { name });
const scenarioOf = (page: Page) => mainOf(page).getByRole("button", { name: /^Scénario/u });
const navigationOf = (page: Page) => page.getByRole("navigation", { name: "Navigation" });

const PAR_MOIS = `Par mois, objectif 1${NNBSP}800${NBSP}€`;

/** Sur 3 ans as the core answers it: the three years of the base and of "Prudent". */
function answerTheThreeYears(page: Page): void {
  answerTheForecast(page);
  answerCommand(page, {
    command: "readForecastThreeYears",
    arguments: [null],
    answer: THREE_YEARS,
  });
  answerCommand(page, {
    command: "readForecastThreeYears",
    arguments: [PRUDENT],
    answer: THREE_YEARS_OF_PRUDENT,
  });
}

/** Every row of the three years shown as the core writes it, each cell in its tone. */
async function showsEveryRow(page: Page, years: ShownForecastThreeYears): Promise<void> {
  await expect(tableOf(page).locator(".forecast-year-label b")).toHaveText(
    years.table.rows.map(({ label }) => label),
  );
  for (const row of years.table.rows) {
    await expect(cellsOf(page, row.label)).toHaveText(row.cells.map(({ text }) => text));
    for (const [at, cell] of row.cells.entries()) {
      await expect(cellsOf(page, row.label).nth(at)).toHaveAttribute("data-tone", cell.tone);
    }
  }
}

test("CPT-27.29 AC3 AC5: Sur 3 ans says Premier mois janvier 2027, + 8 % and + 5 %, the rent at 450 € from January 2029, and each year's lines, what is left a month in the warn tone then the good one", async ({
  page,
}) => {
  answerTheThreeYears(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "three-years",
    path: Path.ForecastThreeYears,
  });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Sur 3 ans");
  await expect(main).toContainText("2027 à 2029, la première mois par mois");
  await expect(scenarioOf(page)).toHaveAccessibleName(`Scénario${NNBSP}: Base`);
  await expect(main).toContainText("Ce que tu fais évoluer");
  await expect(firstMonthOf(page)).toHaveText("janvier 2027");
  await expect(changeOf(page, "Ventes 2028, sur 2027")).toHaveValue("8");
  await expect(changeOf(page, "Ventes 2029, sur 2028")).toHaveValue("5");
  const dated = main.getByRole("list", { name: "Charges datées" });
  await expect(dated.getByRole("link")).toHaveText([`Loyer à 450${NBSP}€ dès janv. 2029`]);
  await expect(main).toContainText("se changent dans Charges");

  await expect(main).toContainText("Année par annéeen euros");
  await expect(tableOf(page).getByRole("columnheader")).toHaveText([
    "Les chiffres",
    "2027",
    "2028",
    "2029",
  ]);
  const aMonth = rowOf(page, PAR_MOIS).locator(".ui-cell-figure");
  await expect(aMonth).toHaveText([
    `1${NNBSP}517${NBSP}€`,
    `1${NNBSP}795${NBSP}€`,
    `1${NNBSP}922${NBSP}€`,
  ]);
  await expect(aMonth.nth(0)).toHaveAttribute("data-tone", "warn");
  await expect(aMonth.nth(1)).toHaveAttribute("data-tone", "warn");
  await expect(aMonth.nth(2)).toHaveAttribute("data-tone", "good");
  await showsEveryRow(page, THREE_YEARS);
  await expect(main).not.toContainText("hors taxes");
  // As the mockup draws it, the change of 2028 focused.
  await changeOf(page, "Ventes 2028, sur 2027").focus();
  await keepScreen(page);
});

test("CPT-27.29 AC3 AC5: Prudent chosen in Scénario gives the three years of the scenario", async ({
  page,
}) => {
  answerTheThreeYears(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "three-years-prudent",
    path: Path.ForecastThreeYears,
  });

  await scenarioOf(page).click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "Prudent" }).click();
  await expect(scenarioOf(page)).toHaveAccessibleName(`Scénario${NNBSP}: Prudent`);
  await showsEveryRow(page, THREE_YEARS_OF_PRUDENT);
  await checkScreen(page);
});

test("CPT-27.29 AC4 AC5: − 150 % refused on its field, then + 12 % typed for 2028 – 2028's turnover and what is left follow; Premier mois set to March 2027, L'année says its new months", async ({
  page,
}) => {
  answerTheThreeYears(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "three-years-changes",
    path: Path.ForecastThreeYears,
  });
  const second = changeOf(page, "Ventes 2028, sur 2027");

  const refused = failCommand(page, {
    command: "changeForecast",
    arguments: [{ changeOfTheSecondYear: "-150" }],
    refusal: CHANGE_REFUSED,
  });
  await second.fill("-150");
  await second.blur();
  await expect(second).toHaveAccessibleDescription(
    "Écris une évolution de −100 % ou plus, comme 8 ou −5.",
  );
  await expect(second).toHaveValue("-150");
  expect(refused).toHaveLength(1);
  await checkScreen(page);

  const twelve = answerCommand(page, {
    command: "changeForecast",
    arguments: [{ changeOfTheSecondYear: "12" }],
    answer: STARTED_AT_12,
  });
  answerCommand(page, {
    command: "readForecastThreeYears",
    arguments: [null],
    answer: THREE_YEARS_AT_12,
  });
  await second.fill("12");
  await second.blur();
  const turnover = THREE_YEARS_AT_12.table.rows.find(({ label }) => label === "Chiffre d'affaires");
  const left = THREE_YEARS_AT_12.table.rows.find(({ label }) => label === "Ce qui te reste");
  await expect(cellsOf(page, "Chiffre d'affaires").nth(1)).toHaveText(
    turnover?.cells[1]?.text ?? "",
  );
  await expect(cellsOf(page, "Ce qui te reste").nth(1)).toHaveText(left?.cells[1]?.text ?? "");
  expect(turnover?.cells[1]?.text).not.toBe(
    THREE_YEARS.table.rows.find(({ label }) => label === "Chiffre d'affaires")?.cells[1]?.text,
  );
  await expect(second).toHaveValue("12");
  await expect(second).not.toHaveAccessibleDescription(/./u);
  expect(twelve).toHaveLength(1);

  const march = answerCommand(page, {
    command: "changeForecast",
    arguments: [{ firstMonth: "2027-03" }],
    answer: STARTED_IN_MARCH,
  });
  answerCommand(page, {
    command: "readForecastThreeYears",
    arguments: [null],
    answer: THREE_YEARS_IN_MARCH,
  });
  await firstMonthOf(page).click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitemradio")).toHaveCount(
    THREE_YEARS.whatChanges.firstMonth.choices.length,
  );
  await checkScreen(page);
  await menu.getByRole("menuitemradio", { name: "mars 2027" }).click();
  await expect(firstMonthOf(page)).toHaveText("mars 2027");
  await expect(mainOf(page)).toContainText(THREE_YEARS_IN_MARCH.toolbar.subtitle);
  expect(march).toHaveLength(1);
  await showsEveryRow(page, THREE_YEARS_IN_MARCH);

  answerCommand(page, { command: "readForecastYear", arguments: [null], answer: YEAR_IN_MARCH });
  await navigationOf(page).getByRole("link", { name: "L'année" }).click();
  nameTheScreen(page, { screen: Screen.Forecast, state: "three-years-year-in-march" });
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText(
    YEAR_IN_MARCH.toolbar.title,
  );
  await expect(mainOf(page)).toContainText(YEAR_IN_MARCH.toolbar.subtitle);
  await expect(
    mainOf(page).getByRole("table", { name: "Mois par mois" }).getByRole("columnheader"),
  ).toHaveText([YEAR_IN_MARCH.table.head, ...YEAR_IN_MARCH.table.columns]);
  expect(YEAR_IN_MARCH.table.columns[0]).toBe("mars");
  await checkScreen(page);
});

test("CPT-27.29 AC4 AC5: Loyer à 450 € dès janv. 2029 pressed opens Charges with the rent selected", async ({
  page,
}) => {
  answerTheThreeYears(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "three-years-dated",
    path: Path.ForecastThreeYears,
  });
  answerCommand(page, { command: "listForecastCharges", arguments: [null], answer: CHARGES });
  answerCommand(page, { command: "readCalendar", arguments: [null], answer: CALENDAR });
  answerCommand(page, {
    command: "readForecastCharge",
    arguments: [LOYER.id, null],
    answer: LOYER,
  });

  await mainOf(page)
    .getByRole("link", { name: `Loyer à 450${NBSP}€ dès janv. 2029` })
    .click();
  nameTheScreen(page, { screen: Screen.Forecast, state: "three-years-rent" });
  await expect(page).toHaveURL(new RegExp(`/previsionnel/charges\\?charge=${LOYER.id}$`, "u"));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Charges");
  const rent = mainOf(page)
    .getByRole("table", { name: "Chaque mois" })
    .getByRole("row")
    .filter({ has: page.locator(".ui-row-text b", { hasText: "Loyer" }) });
  await expect(rent).toHaveAttribute("data-selected", "");
  await expect(page.getByRole("region", { name: "Loyer" })).toBeVisible();
  await checkScreen(page);
});
