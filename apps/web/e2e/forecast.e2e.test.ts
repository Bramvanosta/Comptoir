import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The stations of the forecast (CPT-27.20 AC3): the journeys' station loads the example data with
// its forecast or without it (`exampleForecast`), its venue subject to VAT as the set gives it or
// made not subject to VAT (`exampleVat`). No screen shows the forecast yet (CPT-27.21 on): what
// the station holds of it is read from the database of its folder, read only. Every object is an
// example of a fictional tea room.

const VENUE_SETTINGS_PATH = "/reglages?onglet=venue";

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
