import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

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
      ["Financier noisette", "40"],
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
