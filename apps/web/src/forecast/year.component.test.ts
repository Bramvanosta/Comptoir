import type { Page } from "@playwright/test";
import { Path } from "../routes/paths.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  failCommand,
} from "../testing/command-answers.ts";
import { answerTheForecast } from "../testing/forecast-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  AUGUST_CLOSED,
  AUGUST_WITHOUT_DAYS,
  DAYS_REFUSED,
  MAY_AT_22_5,
  YEAR,
  YEAR_AUGUST_CLOSED,
  YEAR_AUGUST_WITHOUT_DAYS,
  YEAR_MAY_AT_22_5,
  YEAR_OF_PRUDENT,
} from "../testing/year-of-the-forecast.ts";

// Examples: L'année on the fictional example data of M4, its venue made not subject to VAT, as the
// core answers it on the set's today (src/testing/year-of-the-forecast.ts).

const NBSP = " ";
const NNBSP = " ";
const MINUS = "−";

const mainOf = (page: Page) => page.getByRole("main");
const tableOf = (page: Page) => mainOf(page).getByRole("table", { name: "Mois par mois" });
const rowOf = (page: Page, label: string) =>
  tableOf(page)
    .getByRole("row")
    .filter({ has: page.locator(".forecast-year-label b", { hasText: label }) });
const cellsOf = (page: Page, label: string) => rowOf(page, label).locator(".forecast-year-figure");
const daysOf = (page: Page, month: string) =>
  tableOf(page).getByRole("textbox", { name: `Jours ouverts en ${month}` });
const seasonOf = (page: Page, month: string) =>
  tableOf(page).getByRole("button", { name: new RegExp(`^Saison en ${month}`, "u") });
const scenarioOf = (page: Page) => mainOf(page).getByRole("button", { name: /^Scénario/u });

const MONTHS = [
  "janvier",
  "février",
  "mars",
  "avril",
  "mai",
  "juin",
  "juillet",
  "août",
  "septembre",
  "octobre",
  "novembre",
  "décembre",
];

/** The texts of a row of figures, month by month, as the core wrote them in `year`. */
function textsOf(year: typeof YEAR, label: string): string[] {
  const row = year.table.rows.find((shown) => shown.label === label);
  if (row === undefined) {
    throw new Error(`The year has no row ${label}.`);
  }
  return row.cells.map(({ text }) => text);
}

test("CPT-27.12 AC1 AC2 AC5: L'année says 2027 and its subtitle, the days open and the seasons of each month in their fields, the four sales and each line of the core, what is left under zero in January in the bad tone", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, { screen: Screen.Forecast, state: "year", path: Path.ForecastYear });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("L'année 2027");
  await expect(main).toContainText(
    `54${NNBSP}614${NBSP}€ de chiffre d'affaires, 18${NNBSP}204${NBSP}€ pour toi`,
  );
  await expect(scenarioOf(page)).toHaveAccessibleName(`Scénario${NNBSP}: Base`);
  await expect(main).toContainText("Mois par mois");
  await expect(main).toContainText("en euros, selon les jours ouverts et la saison");
  await expect(tableOf(page).getByRole("columnheader")).toHaveText([
    "Calendrier et ventes",
    ...YEAR.table.columns,
  ]);

  await expect(rowOf(page, "Jours ouverts")).toContainText("janvier fermé");
  const days = ["0", "20", "22", "21", "24", "25", "26", "26", "24", "22", "20", "21"];
  for (const [at, month] of MONTHS.entries()) {
    await expect(daysOf(page, month)).toHaveValue(days[at] ?? "");
  }
  await expect(rowOf(page, "Saison")).toContainText("hiver ou été");
  const seasons = ["–", "Hiver", "Hiver", "Hiver", "Été", "Été", "Été", "Été", "Été", "Hiver"];
  for (const [at, month] of MONTHS.entries()) {
    await expect(seasonOf(page, month)).toHaveText(seasons[at] ?? "Hiver");
  }

  const labels = tableOf(page).locator(".forecast-year-label b");
  await expect(labels).toHaveText([
    "Jours ouverts",
    "Saison",
    "Salon de thé",
    "Marché du samedi",
    "Brunch du dimanche",
    "Goûters d'entreprise",
    "Chiffre d'affaires",
    "Coûts variables",
    "Personnel",
    "Charges",
    "Cotisations",
    "Ce qui te reste",
  ]);
  await expect(cellsOf(page, "Chiffre d'affaires").nth(1)).toHaveText(`3${NNBSP}814`);
  await expect(cellsOf(page, "Chiffre d'affaires").nth(6)).toHaveText(`6${NNBSP}327`);
  await expect(cellsOf(page, "Chiffre d'affaires").first()).toHaveAttribute("data-total", "");
  const left = cellsOf(page, "Ce qui te reste");
  await expect(left.first()).toHaveText(`${MINUS}${NBSP}1${NNBSP}598`);
  await expect(left.first()).toHaveAttribute("data-tone", "bad");
  await expect(left.nth(1)).toHaveText(`1${NNBSP}132`);
  await expect(left.nth(1)).toHaveAttribute("data-tone", "plain");
  for (const row of YEAR.table.rows) {
    await expect(cellsOf(page, row.label)).toHaveText(row.cells.map(({ text }) => text));
    if (row.detail !== null) {
      await expect(rowOf(page, row.label).locator(".ui-row-text small")).toHaveText(row.detail);
    }
  }
  await expect(rowOf(page, "Ce qui te reste")).toContainText(`objectif 1${NNBSP}800${NBSP}€`);

  // AC5: the twelve columns of the months share one width.
  const widths = await tableOf(page)
    .getByRole("columnheader")
    .evaluateAll((heads) => heads.slice(1).map((head) => head.getBoundingClientRect().width));
  expect(widths).toHaveLength(12);
  expect(new Set(widths.map((width) => Math.round(width))).size).toBe(1);
  await expect(main).not.toContainText("hors taxes");
  // As the mockup draws it, the days of August focused.
  await daysOf(page, "août").focus();
  await keepScreen(page);
});

test("CPT-27.12 AC3 AC5: 0 days typed in August then its season – leave August without the salon then without the brunch, the subtitle following; 22,5 in May is kept; 32 is refused on its field and nothing is written", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "year-calendar",
    path: Path.ForecastYear,
  });

  const withoutDays = answerCommand(page, {
    command: "changeCalendarMonth",
    arguments: ["2027-08", { days: "0", season: "summer" }],
    answer: AUGUST_WITHOUT_DAYS,
  });
  answerCommand(page, {
    command: "readForecastYear",
    arguments: [null],
    answer: YEAR_AUGUST_WITHOUT_DAYS,
  });
  await daysOf(page, "août").fill("0");
  await daysOf(page, "août").blur();
  await expect(mainOf(page)).toContainText(YEAR_AUGUST_WITHOUT_DAYS.toolbar.subtitle);
  await expect(rowOf(page, "Jours ouverts")).toContainText("janvier, août fermé");
  await expect(daysOf(page, "août")).toHaveValue("0");
  await expect(cellsOf(page, "Salon de thé").nth(7)).toHaveText("–");
  await expect(cellsOf(page, "Brunch du dimanche").nth(7)).toHaveText("650");
  expect(withoutDays).toHaveLength(1);

  const closed = answerCommand(page, {
    command: "changeCalendarMonth",
    arguments: ["2027-08", { days: "0", season: null }],
    answer: AUGUST_CLOSED,
  });
  answerCommand(page, {
    command: "readForecastYear",
    arguments: [null],
    answer: YEAR_AUGUST_CLOSED,
  });
  await seasonOf(page, "août").click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitemradio")).toHaveText([/Hiver$/u, /Été$/u, /–$/u]);
  await checkScreen(page);
  await menu.getByRole("menuitemradio", { name: "–" }).click();
  await expect(mainOf(page)).toContainText(YEAR_AUGUST_CLOSED.toolbar.subtitle);
  await expect(seasonOf(page, "août")).toHaveText("–");
  await expect(cellsOf(page, "Salon de thé").nth(7)).toHaveText("–");
  await expect(cellsOf(page, "Brunch du dimanche").nth(7)).toHaveText("–");
  expect(closed).toHaveLength(1);

  const half = answerCommand(page, {
    command: "changeCalendarMonth",
    arguments: ["2027-05", { days: "22,5", season: "summer" }],
    answer: MAY_AT_22_5,
  });
  answerCommand(page, {
    command: "readForecastYear",
    arguments: [null],
    answer: YEAR_MAY_AT_22_5,
  });
  await daysOf(page, "mai").fill("22,5");
  await daysOf(page, "mai").blur();
  await expect(mainOf(page)).toContainText(YEAR_MAY_AT_22_5.toolbar.subtitle);
  await expect(daysOf(page, "mai")).toHaveValue("22,5");
  await expect(cellsOf(page, "Salon de thé").nth(4)).toHaveText(
    textsOf(YEAR_MAY_AT_22_5, "Salon de thé")[4] ?? "",
  );
  expect(half).toHaveLength(1);

  const refused = failCommand(page, {
    command: "changeCalendarMonth",
    arguments: ["2027-05", { days: "32", season: "summer" }],
    refusal: DAYS_REFUSED,
  });
  await daysOf(page, "mai").fill("32");
  await daysOf(page, "mai").blur();
  await expect(daysOf(page, "mai")).toHaveAccessibleDescription(
    "Écris de 0 aux jours du mois, entiers ou demis, comme 22 ou 22,5.",
  );
  await expect(daysOf(page, "mai")).toHaveValue("32");
  await expect(mainOf(page)).toContainText(YEAR_MAY_AT_22_5.toolbar.subtitle);
  expect(refused).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-27.12 AC3: 0 days typed in August then its season – chosen before the days are answered write the 0 days with the season, never the 26 days held before", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "year-days-then-season",
    path: Path.ForecastYear,
  });

  const withoutDays = answerCommandOnceReleased(page, {
    command: "changeCalendarMonth",
    arguments: ["2027-08", { days: "0", season: "summer" }],
    answer: AUGUST_WITHOUT_DAYS,
  });
  const daysUndone = answerCommand(page, {
    command: "changeCalendarMonth",
    arguments: ["2027-08", { days: "26", season: null }],
    answer: AUGUST_CLOSED,
  });
  const closed = answerCommand(page, {
    command: "changeCalendarMonth",
    arguments: ["2027-08", { days: "0", season: null }],
    answer: AUGUST_CLOSED,
  });
  await daysOf(page, "août").fill("0");
  await daysOf(page, "août").blur();
  await seasonOf(page, "août").click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "–" }).click();
  await expect(page.getByRole("menu")).toBeHidden();

  answerCommand(page, {
    command: "readForecastYear",
    arguments: [null],
    answer: YEAR_AUGUST_CLOSED,
  });
  withoutDays.release();
  await withoutDays.handedBack();
  await expect(mainOf(page)).toContainText(YEAR_AUGUST_CLOSED.toolbar.subtitle);
  await expect(seasonOf(page, "août")).toHaveText("–");
  await expect(daysOf(page, "août")).toHaveValue("0");
  await expect(rowOf(page, "Jours ouverts")).toContainText("janvier, août fermé");
  expect(withoutDays.received).toHaveLength(1);
  expect(closed).toHaveLength(1);
  expect(daysUndone).toHaveLength(0);
});

test("CPT-27.12 AC4 AC5: Prudent chosen in Scénario gives the lines of the scenario and the days open of the base", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "year-prudent",
    path: Path.ForecastYear,
  });

  await scenarioOf(page).click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "Prudent" }).click();

  await expect(mainOf(page)).toContainText(YEAR_OF_PRUDENT.toolbar.subtitle);
  await expect(scenarioOf(page)).toHaveAccessibleName(`Scénario${NNBSP}: Prudent`);
  for (const row of YEAR_OF_PRUDENT.table.rows) {
    await expect(cellsOf(page, row.label)).toHaveText(row.cells.map(({ text }) => text));
  }
  for (const [at, month] of YEAR.calendar.months.entries()) {
    await expect(daysOf(page, MONTHS[at] ?? "")).toHaveValue(month.daysOpen);
  }
  await checkScreen(page);
});
