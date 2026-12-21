import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journeys of Appareils on the example data, read on 1 December 2026, the day of the mockups
// `Appareils` and `Rentabilite-appareil-relier`: four appliances, the third step of the entremets
// naming "Four à sole", which matches none, and the price of the kWh, 0,25 € since 1 August 2026.
// Every figure and sentence the journeys read is the core's.

const APPLIANCES_PATH = "/rentabilite/appareils";
const SUBTITLE = "5 appareils dont l'énergie se compte à l'étape";

const mainOf = (page: Page) => page.getByRole("main");
const contentOf = (page: Page) => mainOf(page).locator(".ui-content");
const namesWithoutOf = (page: Page): Locator =>
  contentOf(page)
    .locator(".ui-section")
    .filter({
      has: page.getByRole("heading", {
        level: 2,
        name: "Nommés dans des étapes, sans appareil",
        exact: true,
      }),
    });
const appliancesOf = (page: Page) => contentOf(page).getByRole("list", { name: "Appareils" });
const rowOf = (page: Page, name: string): Locator =>
  appliancesOf(page)
    .getByRole("listitem")
    .filter({ has: page.locator(".ui-row-text > b", { hasText: new RegExp(`^${name}$`, "u") }) });
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Énergie d'une étape" });
/** The price of the kWh summed up in the head of the content, given in Réglages (CPT-35). */
const kwhSummaryOf = (page: Page) => contentOf(page).locator(".kwh-summary");
const appliancesEntry = (page: Page) =>
  page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .filter({ has: page.getByText("Appareils", { exact: true }) });

test.describe("on 1 December 2026", () => {
  test.use({ exampleDay: "2026-12-01" });

  test("CPT-11.6 AC1: Appareils shows the name without an appliance with its step, the appliances, the price of the kWh and the computation of the step of highest energy, each as the core reads the example data", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(APPLIANCES_PATH));

    await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Appareils");
    await expect(mainOf(page).locator(".ui-toolbar")).toContainText(SUBTITLE);
    await expect(namesWithoutOf(page).locator(".appliance-name .ui-row-text")).toHaveText(
      /^«\s?Four à sole\s?»Étape 3 de Entremets framboise pistache, 35 min$/u,
    );
    await expect(appliancesOf(page).locator(".ui-row:not([data-sunken]) .ui-row-text")).toHaveText([
      "Batteur mélangeurSert dans 1 recette",
      "BouilloireSert dans 1 recette",
      "Cellule de refroidissementNe sert dans aucune recette",
      "Four ventiléSert dans 5 recettes",
      "Plaque à inductionSert dans 5 recettes",
    ]);
    await expect(rowOf(page, "Four ventilé").locator(".ui-rate")).toHaveText(/^6\skW$/u);
    await expect(rowOf(page, "Four ventilé").locator(".appliance-utilisation")).toHaveText(
      /^60\s%$/u,
    );
    await expect(kwhSummaryOf(page)).toHaveText(
      /^Prix du kWh\s?:\s0,25\s€, hors taxes\s*depuis le 1er août 2026, dans Réglages, Établissement\s*Modifier dans les Réglages$/u,
    );
    const inspector = inspectorOf(page);
    await expect(inspector.getByRole("note")).toHaveText(
      /^Étape 2 de Flan vanille : 6\skW × 50 min × 60\s% × 0,25\s€ = 0,75\s€ pour la fournée$/u,
    );
    await expect(appliancesEntry(page)).toHaveText("Appareils5");
    await checkAndKeepScreen(page, { screen: "profitability-appliances", state: "journey" });
  });

  test("CPT-11.6 AC2: « Four à sole » linked to Four ventilé from its menu: the section on top is gone and the oven counts the entremets among its recipes, which the screen opened again holds", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(APPLIANCES_PATH));
    await expect(rowOf(page, "Four ventilé")).toContainText("Sert dans 5 recettes");

    await namesWithoutOf(page).getByRole("button", { name: "Relier à un appareil" }).click();
    const menu = page.getByRole("menu", { name: "Relier à un appareil" });
    await expect(menu.getByRole("menuitem")).toHaveText([
      /^Batteur mélangeur0,8\skW$/u,
      /^Bouilloire2\skW$/u,
      /^Cellule de refroidissement1,2\skW$/u,
      /^Four ventilé6\skW$/u,
      /^Plaque à induction3,5\skW$/u,
    ]);
    await checkAndKeepScreen(page, { screen: "profitability-appliances", state: "journey-link" });
    await menu.getByRole("menuitem", { name: /^Four ventilé/u }).click();

    await expect(namesWithoutOf(page)).toHaveCount(0);
    await expect(rowOf(page, "Four ventilé")).toContainText("Sert dans 6 recettes");
    await checkAndKeepScreen(page, { screen: "profitability-appliances", state: "journey-linked" });

    await page.reload();
    await expect(rowOf(page, "Four ventilé")).toContainText("Sert dans 6 recettes");
    await expect(namesWithoutOf(page)).toHaveCount(0);
  });

  test("CPT-11.6 AC2: « Four à sole » created with 9 kW from Créer cet appareil: the section on top is gone, the new appliance counts the entremets, the subtitle and the sidebar count six", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(APPLIANCES_PATH));
    await expect(appliancesEntry(page)).toHaveText("Appareils5");
    const form = contentOf(page).getByRole("form", { name: "Nouvel appareil" });

    await namesWithoutOf(page).getByRole("button", { name: "Créer cet appareil" }).click();
    await expect(form.getByRole("textbox", { name: "Nouvel appareil" })).toHaveValue("Four à sole");
    await form.getByRole("textbox", { name: "Puissance" }).fill("9 kW");
    await form.getByRole("button", { name: "Ajouter" }).click();

    await expect(namesWithoutOf(page)).toHaveCount(0);
    await expect(rowOf(page, "Four à sole")).toContainText("Sert dans 1 recette");
    await expect(rowOf(page, "Four à sole").locator(".ui-rate")).toHaveText(/^9\skW$/u);
    await expect(mainOf(page).locator(".ui-toolbar")).toContainText(
      "6 appareils dont l'énergie se compte à l'étape",
    );
    await expect(appliancesEntry(page)).toHaveText("Appareils6");
    await checkAndKeepScreen(page, {
      screen: "profitability-appliances",
      state: "journey-created",
    });

    await page.reload();
    await expect(rowOf(page, "Four à sole")).toContainText("Sert dans 1 recette");
    await expect(namesWithoutOf(page)).toHaveCount(0);
  });
});
