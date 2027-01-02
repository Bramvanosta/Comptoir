import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { pagesOfAPdf } from "./testing/printed-pages.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";
import { sheetsOfTheWorkbook } from "./testing/workbook.ts";

// The stations of the forecast (CPT-27.20 AC3): the journeys' station loads the example data with
// its forecast or without it (`exampleForecast`), its venue subject to VAT as the set gives it or
// made not subject to VAT (`exampleVat`). What the station holds of it is read from the database of
// its folder, read only; Prévisionnel shows it from CPT-27.10. Every object is an example of a
// fictional tea room.

const VENUE_SETTINGS_PATH = "/reglages?onglet=venue";
const FORECAST_PATH = "/previsionnel";
const NBSP = "\u00a0";
const NNBSP = "\u202f";

const subEntriesOf = (page: Page) =>
  page
    .getByRole("navigation", { name: "Navigation" })
    .locator(".ui-sidebar-sub-entries")
    .getByRole("link");

/** The rows of the forecast and of its sales the station's database holds. */
function forecastHeldIn(dataFolder: string): { forecasts: number; sales: number } {
  const database = new DatabaseSync(join(dataFolder, "comptoir.db"), { readOnly: true });
  try {
    const count = (table: string) =>
      Number(database.prepare(`SELECT count(*) AS count FROM ${table}`).get()?.count);
    return { forecasts: count("forecast"), sales: count("forecast_sale") };
  } finally {
    database.close();
  }
}

/** The choice of the VAT of the venue in Réglages, by its name. */
const vatChoice = (page: Page, name: string) =>
  page.getByRole("main").getByRole("radiogroup", { name: "TVA" }).getByRole("radio", { name });

async function theSetOnRecettes(page: Page, address: string): Promise<void> {
  await page.goto(address);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(page.getByText(/^15 recettes, /u)).toBeVisible();
}

test.describe("without its forecast, its venue not subject to VAT", () => {
  test.use({ exampleForecast: false, exampleVat: false });

  test("CPT-27.20 AC3: the station asked with exampleForecast and exampleVat false holds the same set without a forecast, its venue Sans TVA in Réglages", async ({
    page,
    exampleStation,
  }) => {
    await theSetOnRecettes(page, exampleStation.address());

    await page.goto(exampleStation.address(VENUE_SETTINGS_PATH));
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Établissement");
    await expect(vatChoice(page, "Sans TVA")).toHaveAttribute("aria-checked", "true");
    await expect(vatChoice(page, "Assujettie à la TVA")).toHaveAttribute("aria-checked", "false");
    await checkAndKeepScreen(page, { screen: "settings-venue", state: "without-vat" });
    expect(forecastHeldIn(exampleStation.dataFolder)).toEqual({ forecasts: 0, sales: 0 });
  });

  test("CPT-27.10 AC1: Prévisionnel says what the forecast needs, Commencer le prévisionnel 2027 starts it, Synthèse opens and the sidebar shows the nine entries", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(FORECAST_PATH));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 2 })).toHaveText("Pas encore de prévisionnel");
    const needs = main.getByRole("list", { name: "Ce qu'il faut avant de commencer" });
    await expect(needs.getByRole("listitem")).toHaveCount(5);
    await expect(needs).toContainText("14 sur 15");
    await expect(needs).toContainText("Sans TVA");
    await expect(main).not.toContainText("hors taxes");
    await expect(subEntriesOf(page)).toHaveCount(0);
    await checkAndKeepScreen(page, { screen: "forecast", state: "empty" });

    await main.getByRole("button", { name: /^Commencer le prévisionnel \d{4}$/u }).click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText(/^Synthèse \d{4}$/u);
    await expect(subEntriesOf(page)).toHaveCount(9);
    expect(forecastHeldIn(exampleStation.dataFolder).forecasts).toBe(1);
  });
});

test.describe("with its forecast, its venue not subject to VAT", () => {
  test.use({ exampleForecast: true, exampleVat: false });

  test("CPT-27.10 AC2: Synthèse shows the first year of the base scenario, 1 517 € a month left, 283 € under the aim in the warn tone", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(FORECAST_PATH));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Synthèse 2027");
    await expect(main).toContainText("La première année, scénario de base");
    await expect(main.getByRole("button", { name: `Scénario${NNBSP}: Base` })).toBeVisible();
    const inspector = page.getByRole("region", { name: "Ce qui te reste" });
    await expect(inspector).toContainText(`1${NNBSP}517${NBSP}€`);
    await expect(
      inspector.locator(".ui-rate").filter({ hasText: `283${NBSP}€ sous l'objectif` }),
    ).toHaveAttribute("data-tone", "warn");
    await expect(main).not.toContainText("hors taxes");
    await checkAndKeepScreen(page, { screen: "forecast", state: "summary" });
  });

  test("CPT-27.11 AC1 AC2: Ventes lists the four sales, the salon selected with its visitors and its basket; its winter visitors typed 14 are written, -1 is refused on the field", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(`${FORECAST_PATH}/ventes`));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Ventes");
    await expect(main).toContainText(`54${NNBSP}614${NBSP}€ prévus sur 2027`);
    const rows = main.getByRole("list", { name: "Ce que tu penses vendre" }).getByRole("listitem");
    await expect(rows).toHaveText([
      /^Salon de thé.*29\u202f908\u00a0€$/u,
      /^Marché du samedi.*15\u202f356\u00a0€$/u,
      /^Brunch du dimanche.*5\u202f350\u00a0€$/u,
      /^Goûters d'entreprise.*4\u202f000\u00a0€$/u,
      "Ajouter une vente",
    ]);
    const salon = page.getByRole("region", { name: "Salon de thé" });
    const winter = salon.getByRole("textbox", { name: "Hiver" });
    await expect(winter).toHaveValue("12");
    await expect(salon.getByRole("textbox", { name: "Été" })).toHaveValue("18");
    await expect(salon).toContainText("Thé vert sencha");
    await expect(salon).toContainText("Tartelette citron meringuée");
    await expect(salon).toContainText(`7,95${NBSP}€`);
    await expect(salon.getByRole("button", { name: `Source${NNBSP}: Sondage` })).toBeVisible();
    await expect(main).not.toContainText("hors taxes");
    await checkAndKeepScreen(page, { screen: "forecast-sales", state: "visitors" });

    await winter.fill("14");
    await winter.blur();
    await expect(rows.first()).toContainText(`31${NNBSP}911${NBSP}€`);
    await expect(main).toContainText(`56${NNBSP}617${NBSP}€ prévus sur 2027`);

    await winter.fill("-1");
    await winter.blur();
    await expect(winter).toHaveAccessibleDescription("Écris une valeur de 0 ou plus.");
    await expect(rows.first()).toContainText(`31${NNBSP}911${NBSP}€`);
    await page.reload();
    await expect(
      page.getByRole("region", { name: "Salon de thé" }).getByRole("textbox", { name: "Hiver" }),
    ).toHaveValue("14");
  });

  test("CPT-27.27 AC2: Montant par marché gives the market 349,00 € a market at 25 % of variable costs, those of the channel; Produit par produit gives its four products back as they were", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(`${FORECAST_PATH}/ventes`));
    const main = page.getByRole("main");
    const market = main
      .getByRole("list", { name: "Ce que tu penses vendre" })
      .getByRole("listitem")
      .filter({ hasText: "Marché du samedi" });
    await market.getByRole("button").click();
    const inspector = page.getByRole("region", { name: "Marché du samedi" });
    const how = inspector.getByRole("radiogroup", { name: "Comment" });
    await expect(how.getByRole("radio", { name: "Produit par produit" })).toBeChecked();
    const pieces = [
      ["Tartelette citron meringuée", "24"],
      ["Financier", "40"],
      ["Thé vert sencha", "30"],
      ["Limonade 33 cl", "20"],
    ] as const;
    for (const [name, count] of pieces) {
      await expect(inspector.getByRole("textbox", { name: `Pièces de ${name}` })).toHaveValue(
        count,
      );
    }
    await checkAndKeepScreen(page, { screen: "forecast-sales", state: "market" });

    await how.getByRole("radio", { name: "Montant par marché" }).click();
    await expect(inspector.getByRole("textbox", { name: "Montant par marché" })).toHaveValue(
      "349,00",
    );
    const rate = inspector.getByRole("textbox", { name: "Coûts variables" });
    await expect(rate).toHaveValue("25");
    await expect(rate).toHaveAccessibleDescription("ceux du canal");
    await expect(market).toContainText(`4 par mois, 349,00${NBSP}€ par marché`);
    await checkAndKeepScreen(page, { screen: "forecast-sales", state: "market-amount" });

    await how.getByRole("radio", { name: "Produit par produit" }).click();
    for (const [name, count] of pieces) {
      await expect(inspector.getByRole("textbox", { name: `Pièces de ${name}` })).toHaveValue(
        count,
      );
    }
    await expect(market).toContainText("4 par mois, 114 pièces par marché");
    await expect(main).toContainText(`54${NNBSP}614${NBSP}€ prévus sur 2027`);
  });

  test("CPT-27.12 AC3: on L'année, 0 days typed in August with its season – leave August without the salon and the brunch, the subtitle following; 22,5 in May is kept; 32 is refused on its field and nothing is written", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(`${FORECAST_PATH}/annee`));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("L'année 2027");
    await expect(main).toContainText(
      `54${NNBSP}614${NBSP}€ de chiffre d'affaires, 18${NNBSP}204${NBSP}€ pour toi`,
    );
    const table = main.getByRole("table", { name: "Mois par mois" });
    const augustOf = (label: string) =>
      table
        .getByRole("row")
        .filter({ has: page.locator(".forecast-year-label b", { hasText: label }) })
        .locator(".forecast-year-figure")
        .nth(7);
    await expect(augustOf("Salon de thé")).toHaveText(`3${NNBSP}721`);
    await expect(augustOf("Brunch du dimanche")).toHaveText("650");
    await checkAndKeepScreen(page, { screen: "forecast", state: "year" });

    const august = table.getByRole("textbox", { name: "Jours ouverts en août" });
    await august.fill("0");
    await august.blur();
    await expect(augustOf("Salon de thé")).toHaveText("–");
    await table.getByRole("button", { name: /^Saison en août/u }).click();
    await page.getByRole("menu").getByRole("menuitemradio", { name: "–" }).click();
    await expect(table.getByRole("button", { name: /^Saison en août/u })).toHaveText("–");
    await expect(augustOf("Brunch du dimanche")).toHaveText("–");
    await expect(main).toContainText(
      `50${NNBSP}243${NBSP}€ de chiffre d'affaires, 14${NNBSP}918${NBSP}€ pour toi`,
    );

    const may = table.getByRole("textbox", { name: "Jours ouverts en mai" });
    await may.fill("22,5");
    await may.blur();
    await expect(main).toContainText(
      `50${NNBSP}029${NBSP}€ de chiffre d'affaires, 14${NNBSP}753${NBSP}€ pour toi`,
    );
    await may.fill("32");
    await may.blur();
    await expect(may).toHaveAccessibleDescription(
      "Écris de 0 aux jours du mois, entiers ou demis, comme 22 ou 22,5.",
    );
    await page.reload();
    const read = page.getByRole("main").getByRole("table", { name: "Mois par mois" });
    await expect(read.getByRole("textbox", { name: "Jours ouverts en mai" })).toHaveValue("22,5");
    await expect(read.getByRole("textbox", { name: "Jours ouverts en août" })).toHaveValue("0");
  });

  test("CPT-27.28 AC2: on Charges, the rent gives 400, 400, 400 and Contrat with its change of janv. 2029 at 450 €; removed with its trash button, the row says contrat alone; Ajouter un changement with janv. 2029 and 450 brings it back", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(`${FORECAST_PATH}/charges`));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Charges");
    await expect(main).toContainText(`16${NNBSP}665${NBSP}€ par an, hors démarrage`);
    const subtitleOfTheRent = main
      .getByRole("table", { name: "Chaque mois" })
      .getByRole("row")
      .filter({ has: page.locator(".ui-row-text b", { hasText: "Loyer" }) })
      .locator(".ui-row-text small");
    await expect(subtitleOfTheRent).toHaveText(`contrat, 450${NBSP}€ dès janv. 2029`);
    const rent = page.getByRole("region", { name: "Loyer" });
    for (const name of ["Basse", "Haute", "Retenu"]) {
      await expect(rent.getByRole("textbox", { name })).toHaveValue("400,00");
    }
    await expect(rent.getByRole("button", { name: `Source${NNBSP}: Contrat` })).toBeVisible();
    await expect(rent.getByRole("textbox", { name: "À partir de" })).toHaveValue("janv. 2029");
    await expect(rent.getByRole("textbox", { name: "Montant" })).toHaveValue("450,00");
    await expect(rent).toContainText(`400${NBSP}€ jusque-là.`);
    await expect(main).not.toContainText("hors taxes");
    await checkAndKeepScreen(page, { screen: "forecast", state: "charges" });

    await rent.getByRole("button", { name: "Retirer le changement de janv. 2029" }).click();
    await expect(subtitleOfTheRent).toHaveText("contrat");
    await expect(rent.getByRole("textbox", { name: "À partir de" })).toHaveCount(0);

    await rent.getByRole("button", { name: "Ajouter un changement" }).click();
    await rent.getByRole("button", { name: /^À partir de/u }).click();
    await page.getByRole("menu").getByRole("menuitemradio", { name: "janv. 2029" }).click();
    await rent.getByRole("textbox", { name: "Montant" }).fill("450");
    await rent.getByRole("textbox", { name: "Montant" }).blur();
    await expect(subtitleOfTheRent).toHaveText(`contrat, 450${NBSP}€ dès janv. 2029`);
    await page.reload();
    await expect(
      page.getByRole("region", { name: "Loyer" }).getByRole("textbox", { name: "À partir de" }),
    ).toHaveValue("janv. 2029");
  });

  test("CPT-27.13 AC3: on Financement, 14 150 € of needs at the start, the four rows and 7 850 € left on the account; the honour loan selected gives 4 000, 0 %, 48 and 6 months, 83,33 € a month from August 2027 and no interest", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(`${FORECAST_PATH}/financement`));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Financement");
    await expect(main).toContainText(`14${NNBSP}150${NBSP}€ de besoins au départ`);
    const list = main.getByRole("list", { name: "Ce qui le paie" });
    await expect(list.locator(".ui-row-text b")).toHaveText([
      "Apport",
      "Emprunt bancaire",
      "Prêt d'honneur",
      "Aide à la création",
    ]);
    await expect(
      main.locator(".ui-line").filter({ hasText: "Reste sur le compte au départ" }),
    ).toContainText(`7${NNBSP}850${NBSP}€`);

    await list
      .getByRole("listitem")
      .filter({ has: page.locator(".ui-row-text b", { hasText: "Prêt d'honneur" }) })
      .getByRole("button")
      .click();
    const loan = page.getByRole("region", { name: "Prêt d'honneur" });
    await expect(loan.getByRole("textbox", { name: "Montant" })).toHaveValue(`4${NNBSP}000,00`);
    await expect(loan.getByRole("textbox", { name: "Taux" })).toHaveValue("0");
    await expect(loan.getByRole("textbox", { name: "Durée" })).toHaveValue("48");
    await expect(loan.getByRole("textbox", { name: "Différé" })).toHaveValue("6");
    const payment = loan.locator(".ui-line").filter({ hasText: "Par mois" });
    await expect(payment).toContainText("dès août 2027");
    await expect(payment).toContainText(`83,33${NBSP}€`);
    await expect(
      loan.locator(".ui-line").filter({ hasText: "Intérêts sur la durée" }),
    ).toContainText(`0${NBSP}€`);
    await checkAndKeepScreen(page, { screen: "forecast", state: "financing" });
  });

  test("CPT-27.29 AC1: on Trésorerie, the lowest point at the end of March first, then the account month by month, Démarrage 7 850 in January, Aides 1 500 in April, − 1 800 drawn from February, − 1 680 of charges in December, Fin du mois from 6 770 to 8 453", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(`${FORECAST_PATH}/tresorerie`));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Trésorerie 2027");
    const callout = main.locator(".ui-callout");
    await expect(callout.locator(".ui-callout-title")).toHaveText(
      `Au plus bas fin mars${NNBSP}: 5${NNBSP}754${NBSP}€`,
    );
    await expect(callout).toContainText(
      `Les mois d'hiver ne couvrent pas tes 1${NNBSP}800${NBSP}€ de prélèvement${NNBSP}; l'été les rattrape.`,
    );
    const table = main.getByRole("table", { name: "Mois par mois" });
    const cellsOf = (label: string) =>
      table
        .getByRole("row")
        .filter({ has: page.locator(".forecast-year-label b", { hasText: label }) })
        .locator(".forecast-year-figure");
    await expect(cellsOf("Démarrage").first()).toHaveText(`7${NNBSP}850`);
    await expect(cellsOf("Aides").nth(3)).toHaveText(`1${NNBSP}500`);
    await expect(cellsOf("Tes prélèvements").nth(1)).toHaveText(`\u2212${NBSP}1${NNBSP}800`);
    await expect(cellsOf("Charges payées").nth(11)).toHaveText(`\u2212${NBSP}1${NNBSP}680`);
    await expect(cellsOf("Fin du mois").first()).toHaveText(`6${NNBSP}770`);
    await expect(cellsOf("Fin du mois").nth(11)).toHaveText(`8${NNBSP}453`);
    await checkAndKeepScreen(page, { screen: "forecast", state: "cash" });
  });

  test("CPT-27.14 AC2: on Scénarios with Prudent chosen, the trash button of Goûters d'entreprise removes its change, the turnover of Prudent going from 42 891 € to 43 691 €; the banner's Annuler brings it back", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(`${FORECAST_PATH}/scenarios`));
    const main = page.getByRole("main");
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Scénarios");
    await main
      .getByRole("radiogroup", { name: "Scénario" })
      .getByRole("radio", { name: "Prudent" })
      .click();
    const changes = main.getByRole("list", { name: "Ce qui change" }).locator(".ui-row-text b");
    await expect(changes).toHaveText(["Toutes les ventes", "Goûters d'entreprise"]);
    const turnoverOfPrudent = main
      .getByRole("table", { name: "Comparé à la base" })
      .getByRole("row")
      .filter({ has: page.locator(".ui-row-text b", { hasText: "Chiffre d'affaires" }) })
      .locator(".forecast-year-figure")
      .nth(1);
    await expect(turnoverOfPrudent).toHaveText(`42${NNBSP}891${NBSP}€`);
    await expect(page.getByRole("region", { name: "Prudent" }).locator(".ui-rate")).toHaveText(
      `964${NBSP}€ sous l'objectif`,
    );
    await checkAndKeepScreen(page, { screen: "forecast", state: "scenario" });

    await main
      .getByRole("button", { name: `Retirer le changement${NNBSP}: Goûters d'entreprise` })
      .click();
    await expect(changes).toHaveText(["Toutes les ventes"]);
    await expect(turnoverOfPrudent).toHaveText(`43${NNBSP}691${NBSP}€`);

    await page
      .getByRole("status")
      .filter({ hasText: "Annuler" })
      .getByRole("button", { name: "Annuler" })
      .click();
    await expect(changes).toHaveText(["Toutes les ventes", "Goûters d'entreprise"]);
    await expect(turnoverOfPrudent).toHaveText(`42${NNBSP}891${NBSP}€`);
  });
});

test("CPT-27.20 AC3: the station as the journeys ask it by default holds the set with its forecast of four sales, its venue Assujettie à la TVA in Réglages", async ({
  page,
  exampleStation,
}) => {
  await theSetOnRecettes(page, exampleStation.address());

  await page.goto(exampleStation.address(VENUE_SETTINGS_PATH));
  await expect(vatChoice(page, "Assujettie à la TVA")).toHaveAttribute("aria-checked", "true");
  expect(forecastHeldIn(exampleStation.dataFolder)).toEqual({ forecasts: 1, sales: 4 });
});

// The journeys of the forecast (CPT-27.31), through the interface, the journeys' shell and SQLite,
// on the example data of a fictional tea room loaded at its today, 30 November 2026, its venue made
// not subject to VAT. The first starts a forecast on the set without its forecast and gives it what
// the set holds of the salon: Synthèse then says the salon's turnover of 2027 as the set's forecast
// does. The second, on the set with its forecast, follows a price of the butter from Articles to
// the salon's basket and Synthèse, undoes it, chooses "Prudent" and exports the workbook and the
// dossier into the folder the shell gives (`exports` in its data folder). Every figure and sentence
// the journeys read is the core's.

/** How long an export may take to be written by the debug build of the shell. */
const EXPORTED_WITHIN = 60_000;

/** A sub-entry of Prévisionnel in the sidebar, by its name, which keeps the scenario chosen. */
const forecastEntry = (page: Page, name: string) =>
  subEntriesOf(page).filter({ has: page.getByText(name, { exact: true }) });

/** Leaves a field, or makes a choice, and waits for the core to answer the command it leads to. */
async function leaveAndWaitFor(page: Page, command: string, field: () => Promise<void>) {
  const answered = page.waitForResponse((response) =>
    response.url().endsWith(`/invoke/${command}`),
  );
  await field();
  await answered;
}

/** A figure in euros as the core writes it, "1 517 €" or "− 6 198 €", as a number. */
function eurosOf(text: string): number {
  const figure = text
    .replace(/[\s  €]/gu, "")
    .replace("−", "-")
    .replace(",", ".");
  const euros = Number(figure);
  if (figure === "" || Number.isNaN(euros)) {
    throw new Error(`"${text}" is not a figure in euros.`);
  }
  return euros;
}

/** What is left a month, the first figure of the inspector of Synthèse, "Ce qui te reste". */
const whatIsLeft = (page: Page) =>
  page.getByRole("region", { name: "Ce qui te reste" }).locator(".ui-figure b").first();

/** The first line of Synthèse with this label, the statement's, its value. */
const statementLine = (page: Page, label: string) =>
  page
    .getByRole("main")
    .locator(".ui-line")
    .filter({ has: page.locator(".ui-line-label", { hasText: label }) })
    .locator(".ui-line-value")
    .first();

/** The line of the average basket in the salon's inspector on Ventes. */
const averageBasket = (page: Page) =>
  page
    .getByRole("region", { name: "Salon de thé" })
    .locator(".ui-line")
    .filter({ hasText: "Panier moyen" });

/** The cost of the salon's average basket, "coût 0,60 €, 4 min de travail", in euros. */
async function costOfTheBasket(page: Page): Promise<number> {
  const said = await averageBasket(page).locator(".ui-line-label").textContent();
  const cost = /coût ([\d,]+)\s€/u.exec(said ?? "")?.[1];
  if (cost === undefined) {
    throw new Error(`"${said}" says no cost.`);
  }
  return eurosOf(cost);
}

/** Checks that each screenshot of the journey is written, at the width of the window. */
async function theScreenshotsAreWritten(files: readonly string[]): Promise<void> {
  for (const file of files) {
    const screenshot = await readFile(join(SCREENSHOTS_FOLDER, `${file}-light-1280.png`));
    expect(widthOfPng(screenshot), `${file}-light-1280.png`).toBe(1280);
  }
}

/**
 * The days open and the season of each month of the set, January closed (`calendar()` of
 * `src-tauri/crates/example-data/src/forecast.rs`).
 */
const CALENDAR_OF_THE_SET = [
  ["janvier", "0", "–"],
  ["février", "20", "Hiver"],
  ["mars", "22", "Hiver"],
  ["avril", "21", "Hiver"],
  ["mai", "24", "Été"],
  ["juin", "25", "Été"],
  ["juillet", "26", "Été"],
  ["août", "26", "Été"],
  ["septembre", "24", "Été"],
  ["octobre", "22", "Hiver"],
  ["novembre", "20", "Hiver"],
  ["décembre", "21", "Hiver"],
] as const;

test.describe("the journey of a forecast started, its venue not subject to VAT", () => {
  test.use({ exampleForecast: false, exampleVat: false });

  test("CPT-27.31 AC1 AC4: the forecast started, 13 % and 1 800 € given on Charges, Salon de thé added on Ventes with 12 and 18 visitors and a basket of a tea and half a tart, the days and the seasons of the set typed on L'année, Synthèse says 29 908 € of turnover for 2027; every screen accessible and kept", async ({
    page,
    exampleStation,
  }) => {
    test.slow();
    const main = page.getByRole("main");
    await page.goto(exampleStation.address(FORECAST_PATH));
    await expect(main.getByRole("heading", { level: 2 })).toHaveText("Pas encore de prévisionnel");
    await main.getByRole("button", { name: "Commencer le prévisionnel 2027" }).click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Synthèse 2027");
    await checkAndKeepScreen(page, { screen: "forecast-summary", state: "journey-new" });

    // Charges: the contribution rate and the pay, in the inspector of "Toi".
    await forecastEntry(page, "Charges").click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Charges");
    const youRow = (title: string) =>
      main
        .getByRole("table", { name: "Toi" })
        .getByRole("row")
        .filter({ has: page.locator(".ui-row-text b", { hasText: title }) });
    await youRow("Cotisations").click();
    const you = page.getByRole("region", { name: "Toi" });
    const rate = you.getByRole("textbox", { name: "Taux" });
    await rate.fill("13");
    await leaveAndWaitFor(page, "change_forecast", () => rate.blur());
    await expect(youRow("Cotisations")).toContainText(`13${NBSP}%`);
    const pay = you.getByRole("textbox", { name: "Net par mois" });
    await pay.fill("1800");
    await leaveAndWaitFor(page, "change_forecast", () => pay.blur());
    await expect(youRow("Rémunération visée")).toContainText(`1${NNBSP}800${NBSP}€`);
    await checkAndKeepScreen(page, { screen: "forecast-charges", state: "journey" });

    // Ventes: the salon by its visitors, then its basket.
    await forecastEntry(page, "Ventes").click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Ventes");
    const rows = main.getByRole("list", { name: "Ce que tu penses vendre" }).getByRole("listitem");
    await rows.last().getByRole("button", { name: "Ajouter une vente" }).click();
    const creation = page.getByRole("dialog", { name: "Ajouter une vente" });
    await creation.getByRole("textbox", { name: "Nom" }).fill("Salon de thé");
    await creation.getByRole("button", { name: /^Canal/u }).click();
    await page.getByRole("menu").getByRole("menuitemradio", { name: "Salon de thé" }).click();
    await expect(
      creation.getByRole("button", { name: `Canal${NNBSP}: Salon de thé` }),
    ).toBeVisible();
    await creation
      .getByRole("radiogroup", { name: "Comment elle se prévoit" })
      .getByRole("radio", { name: /^Fréquentation × panier/u })
      .click();
    await creation.getByRole("textbox", { name: "Clients par jour l'hiver" }).fill("12");
    await creation.getByRole("textbox", { name: "Clients par jour l'été" }).fill("18");
    await checkAndKeepScreen(page, { screen: "forecast-sales", state: "journey-new" });
    await creation.getByRole("button", { name: "Ajouter", exact: true }).click();
    await expect(creation).toBeHidden();
    const salon = page.getByRole("region", { name: "Salon de thé" });
    await expect(salon.getByRole("textbox", { name: "Hiver" })).toHaveValue("12");
    await expect(salon.getByRole("textbox", { name: "Été" })).toHaveValue("18");

    await salon.getByRole("button", { name: "Changer le panier" }).click();
    const basket = page.getByRole("dialog", { name: "Le panier type de Salon de thé" });
    await basket.getByRole("textbox", { name: "Quantité de Thé vert sencha" }).fill("1");
    await basket
      .getByRole("textbox", { name: "Quantité de Tartelette citron meringuée" })
      .fill("0,5");
    await checkAndKeepScreen(page, { screen: "forecast-sales", state: "journey-basket" });
    await basket.getByRole("button", { name: "Enregistrer" }).click();
    await expect(basket).toBeHidden();
    await expect(salon.locator(".ui-line-label")).toHaveText([
      `0,5 Tartelette citron meringuéecoût 0,42${NBSP}€`,
      `1 Thé vert senchacoût 0,18${NBSP}€`,
      `Panier moyencoût 0,60${NBSP}€, 4 min de travail`,
    ]);
    await expect(averageBasket(page).locator(".ui-line-value")).toHaveText(`7,95${NBSP}€`);
    await checkAndKeepScreen(page, { screen: "forecast-sales", state: "journey" });

    // L'année: the days open and the seasons of the set, each written once left. January's season
    // is chosen as soon as its 0 days are written, before the year is read again.
    await forecastEntry(page, "L'année").click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("L'année 2027");
    const table = main.getByRole("table", { name: "Mois par mois" });
    const rowOfTheYear = (label: string) =>
      table
        .getByRole("row")
        .filter({ has: page.locator(".forecast-year-label b", { hasText: label }) });
    for (const [month, days, season] of CALENDAR_OF_THE_SET) {
      const field = table.getByRole("textbox", { name: `Jours ouverts en ${month}` });
      if ((await field.inputValue()) !== days) {
        await field.fill(days);
        await leaveAndWaitFor(page, "change_calendar_month", () => field.blur());
      }
      const seasonOf = table.getByRole("button", { name: new RegExp(`^Saison en ${month}`, "u") });
      // The forecast proposes winter from October to April and summer from May to September: the
      // set closes January.
      if (month === "janvier") {
        await seasonOf.click();
        await leaveAndWaitFor(page, "change_calendar_month", () =>
          page.getByRole("menu").getByRole("menuitemradio", { name: season }).click(),
        );
      }
      await expect(field).toHaveValue(days);
      await expect(seasonOf).toHaveText(season);
    }
    await expect(rowOfTheYear("Jours ouverts")).toContainText("janvier fermé");
    await checkAndKeepScreen(page, { screen: "forecast-year", state: "journey" });

    // Synthèse: the salon's turnover of 2027, as the set's forecast says it.
    await forecastEntry(page, "Synthèse").click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Synthèse 2027");
    await expect(statementLine(page, "Chiffre d'affaires")).toHaveText(`29${NNBSP}908${NBSP}€`);
    await checkAndKeepScreen(page, { screen: "forecast-summary", state: "journey-started" });

    await theScreenshotsAreWritten([
      "forecast-summary-journey-new",
      "forecast-charges-journey",
      "forecast-sales-journey-new",
      "forecast-sales-journey-basket",
      "forecast-sales-journey",
      "forecast-year-journey",
      "forecast-summary-journey-started",
    ]);
  });
});

test.describe("the journey of a price to the forecast and its exports, its venue not subject to VAT", () => {
  test.use({ exampleForecast: true, exampleVat: false });

  const BUTTER = "Beurre doux 82 %";

  test("CPT-27.31 AC2 AC3 AC4: the butter's price raised on Articles raises the cost of the salon's basket and lowers what is left on Synthèse, 1 517 € again once undone on Activité; Prudent chosen on Scénarios, Synthèse says 836 €; the workbook of ten sheets and the dossier of thirteen pages written in the folder the shell gives; every screen accessible and kept", async ({
    page,
    exampleStation,
  }) => {
    test.slow();
    const main = page.getByRole("main");
    await page.goto(exampleStation.address(FORECAST_PATH));
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Synthèse 2027");
    await expect(whatIsLeft(page)).toHaveText(`1${NNBSP}517${NBSP}€`);
    await checkAndKeepScreen(page, { screen: "forecast-summary", state: "journey" });

    await forecastEntry(page, "Ventes").click();
    await expect(averageBasket(page)).toContainText(`coût 0,60${NBSP}€`);
    const basketBefore = await costOfTheBasket(page);

    // Articles: a price of 11,40 € on the butter's plaque, from its menu, on the set's today.
    await page.goto(exampleStation.address("/achats"));
    await main
      .getByRole("table", { name: "Articles" })
      .locator("tbody tr")
      .filter({ has: page.getByText(BUTTER, { exact: true }) })
      .click();
    await expect(page.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(BUTTER);
    const prices = page.getByRole("region", { name: "Prix de l'offre retenue" });
    await expect(prices.locator(".article-prices-since").first()).toBeVisible();
    // What the last change of the price did is read apart and shows above the offers: coming with
    // the menu open, it would push it out of the window, where Playwright cannot scroll to it.
    await expect(page.getByRole("region", { name: /^Ce que la hausse a changé/u })).toBeVisible();
    await page
      .getByRole("button", { name: "Autres actions, l'offre Laiterie exemple, plaque de 1 kg" })
      .click();
    await page.getByRole("menuitem", { name: "Changer le prix" }).click();
    const formName = "Changer le prix de l'offre Laiterie exemple, plaque de 1 kg";
    const form = page.getByRole("dialog", { name: formName }).getByRole("form", { name: formName });
    await form.getByRole("textbox", { name: "Nouveau prix" }).fill("11,40");
    await form.getByRole("button", { name: "Enregistrer" }).click();
    await expect(page.getByRole("status").filter({ hasText: "11,40" })).toHaveText(
      "Le prix de 11,40 € du 30 nov. 2026 est enregistré.",
    );
    await checkAndKeepScreen(page, { screen: "articles-list", state: "forecast-journey" });

    // The salon's basket and Synthèse follow it: the half tart holds butter, its cost going from
    // 0,42 € to 0,45 €.
    await page.goto(exampleStation.address(`${FORECAST_PATH}/ventes`));
    await expect(averageBasket(page)).toContainText(`coût 0,63${NBSP}€, 4 min de travail`);
    expect(await costOfTheBasket(page)).toBeGreaterThan(basketBefore);
    await checkAndKeepScreen(page, { screen: "forecast-sales", state: "journey-price-changed" });
    await forecastEntry(page, "Synthèse").click();
    await expect(whatIsLeft(page)).toHaveText(`1${NNBSP}495${NBSP}€`);
    expect(eurosOf((await whatIsLeft(page).textContent()) ?? "")).toBeLessThan(1517);
    await checkAndKeepScreen(page, { screen: "forecast-summary", state: "journey-price-changed" });

    // Activité: the price undone, and Synthèse says 1 517 € again.
    await page.goto(exampleStation.address("/activite"));
    await page
      .getByRole("list", { name: "Aujourd'hui", exact: true })
      .getByRole("listitem")
      .filter({ hasText: `a ajouté un prix à ${BUTTER}` })
      .first()
      .getByRole("button")
      .click();
    const change = page.getByRole("region", { name: "Inspecteur du changement" });
    await change.getByRole("button", { name: "Annuler ce changement" }).click();
    const sheet = page.getByRole("alertdialog", { name: "Annuler ce changement ?" });
    await expect(sheet).toContainText("9,40");
    await sheet.getByRole("button", { name: "Annuler le changement" }).click();
    await expect(sheet).toBeHidden();
    await checkAndKeepScreen(page, { screen: "activity", state: "forecast-journey" });
    await page.goto(exampleStation.address(FORECAST_PATH));
    await expect(whatIsLeft(page)).toHaveText(`1${NNBSP}517${NBSP}€`);

    // Scénarios: Prudent chosen and compared with the base, then Synthèse in Prudent.
    await forecastEntry(page, "Scénarios").click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Scénarios");
    await main
      .getByRole("radiogroup", { name: "Scénario" })
      .getByRole("radio", { name: "Prudent" })
      .click();
    const turnoverRow = main
      .getByRole("table", { name: "Comparé à la base" })
      .getByRole("row")
      .filter({ has: page.locator(".ui-row-text b", { hasText: "Chiffre d'affaires" }) })
      .locator(".forecast-year-figure");
    await expect(turnoverRow.nth(1)).toHaveText(`42${NNBSP}891${NBSP}€`);
    await checkAndKeepScreen(page, { screen: "forecast-scenario", state: "journey" });
    await forecastEntry(page, "Synthèse").click();
    await expect(main).toContainText("La première année, scénario Prudent");
    await expect(whatIsLeft(page)).toHaveText(`836${NBSP}€`);
    await checkAndKeepScreen(page, { screen: "forecast-summary", state: "journey-prudent" });

    // Sur 3 ans: the workbook, then the dossier, exported with what the sheet checks.
    await forecastEntry(page, "Sur 3 ans").click();
    await expect(main.getByRole("heading", { level: 1 })).toHaveText("Sur 3 ans");
    const exportSheet = page.getByRole("dialog", { name: "Exporter le prévisionnel" });
    await main.getByRole("button", { name: "Exporter", exact: true }).click();
    await expect(exportSheet.getByRole("radio", { name: "Classeur Excel" })).toBeChecked();
    await expect(exportSheet.getByRole("button", { name: "Exporter" })).toBeEnabled();
    await checkAndKeepScreen(page, { screen: "forecast-export", state: "journey" });
    await exportSheet.getByRole("button", { name: "Exporter" }).click();
    await expect(exportSheet).toBeHidden({ timeout: EXPORTED_WITHIN });

    await main.getByRole("button", { name: "Exporter", exact: true }).click();
    await exportSheet.getByRole("radio", { name: "Dossier PDF" }).click();
    await expect(exportSheet).toContainText("Les pages");
    await checkAndKeepScreen(page, { screen: "forecast-export-pdf", state: "journey" });
    await exportSheet.getByRole("button", { name: "Exporter" }).click();
    await expect(exportSheet).toBeHidden({ timeout: EXPORTED_WITHIN });

    const exports = join(exampleStation.dataFolder, "exports");
    const written = (await readdir(exports)).sort();
    expect(written).toHaveLength(2);
    const workbook = written.find((file) => file.endsWith(".xlsx"));
    const dossier = written.find((file) => file.endsWith(".pdf"));
    expect(workbook).toBeDefined();
    expect(dossier).toBeDefined();
    expect(sheetsOfTheWorkbook(await readFile(join(exports, workbook ?? "")))).toHaveLength(10);
    const pages = await pagesOfAPdf(page, await readFile(join(exports, dossier ?? "")), {
      screen: "forecast-dossier",
      state: "journey",
    });
    expect(pages).toHaveLength(13);
    expect(pages[0]).toContain("Pâtisserie exemple");

    await theScreenshotsAreWritten([
      "forecast-summary-journey",
      "articles-list-forecast-journey",
      "forecast-sales-journey-price-changed",
      "forecast-summary-journey-price-changed",
      "activity-forecast-journey",
      "forecast-scenario-journey",
      "forecast-summary-journey-prudent",
      "forecast-export-journey",
      "forecast-export-pdf-journey",
    ]);
  });
});
