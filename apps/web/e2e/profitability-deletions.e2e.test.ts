import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";

// The journeys of the deletion of a channel and of an appliance on the example data (CPT-16.22):
// Événement sells nothing and is deleted, then brought back; an appliance the journey creates,
// which no step uses, is deleted, then brought back; Four ventilé, which steps of five recipes use,
// is kept. Every sentence the journeys read is the core's.

const CHANNELS_PATH = "/rentabilite/canaux";
const APPLIANCES_PATH = "/rentabilite/appareils";

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const channelsOf = (page: Page) => mainOf(page).getByRole("radiogroup", { name: "Canal" });
const field = (page: Page, name: string) => mainOf(page).getByRole("textbox", { name });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const sheetOf = (page: Page) => page.getByRole("alertdialog");
const appliancesOf = (page: Page) =>
  mainOf(page).locator(".ui-content").getByRole("table", { name: "Appareils" });
const applianceOf = (page: Page) => page.getByRole("region", { name: "Appareil" });
const rowOf = (page: Page, name: string): Locator =>
  appliancesOf(page)
    .locator("tbody tr")
    .filter({ has: page.locator(".ui-row-text > b", { hasText: new RegExp(`^${name}$`, "u") }) });

test.describe("on 1 December 2026", () => {
  test.use({ exampleDay: "2026-12-01" });

  test("CPT-16.22 AC2: Événement deleted from its menu … leaves the segmented control behind its banner, Marché shows, and Annuler brings it back with its settings", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(CHANNELS_PATH));
    await channelsOf(page).getByRole("radio", { name: "Événement" }).click();
    await expect(field(page, "Nom")).toHaveValue("Événement");

    await toolbarOf(page)
      .getByRole("button", { name: "Autres actions, le canal Événement" })
      .click();
    await page.getByRole("menuitem", { name: "Supprimer le canal" }).click();

    await expect(banner(page)).toContainText("Canal Événement supprimé");
    await expect(channelsOf(page).getByRole("radio")).toHaveText([
      "Salon de thé",
      "Commande",
      "Marché",
    ]);
    await expect(channelsOf(page).getByRole("radio", { name: "Marché" })).toHaveAttribute(
      "aria-checked",
      "true",
    );
    await expect(toolbarOf(page)).toContainText("3 canaux de vente");

    await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

    await expect(channelsOf(page).getByRole("radio")).toHaveText([
      "Salon de thé",
      "Commande",
      "Marché",
      "Événement",
    ]);
    await expect(channelsOf(page).getByRole("radio", { name: "Événement" })).toHaveAttribute(
      "aria-checked",
      "true",
    );
    await expect(field(page, "Nom")).toHaveValue("Événement");
    await expect(field(page, "TVA par défaut")).toHaveValue(/^10\s%$/u);
    await expect(toolbarOf(page)).toContainText("4 canaux de vente");

    // What came back is the core's: Canaux opened again holds Événement.
    await page.reload();
    await expect(channelsOf(page).getByRole("radio")).toHaveText([
      "Salon de thé",
      "Commande",
      "Marché",
      "Événement",
    ]);
  });

  test("CPT-16.22 AC4, CPT-39: an appliance no step uses, deleted from its inspector, leaves the table behind its banner and Annuler brings it back selected; Four ventilé, which steps use, opens the sheet that names its recipes, nothing written", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(APPLIANCES_PATH));
    await mainOf(page).getByRole("button", { name: "Nouvel appareil" }).click();
    const form = applianceOf(page).getByRole("form", { name: "Nouvel appareil" });
    await form.getByRole("textbox", { name: "Nom" }).fill("Étuve exemple");
    await form.getByRole("textbox", { name: "Puissance" }).fill("2 kW");
    await form.getByRole("button", { name: "Ajouter l'appareil" }).click();
    await expect(rowOf(page, "Étuve exemple")).toContainText("aucune recette");
    await expect(rowOf(page, "Étuve exemple")).toHaveAttribute("aria-current", "true");

    await applianceOf(page).getByRole("button", { name: "Supprimer l'appareil" }).click();

    await expect(banner(page)).toContainText("Appareil Étuve exemple supprimé");
    await expect(rowOf(page, "Étuve exemple")).toHaveCount(0);

    await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();
    await expect(rowOf(page, "Étuve exemple")).toContainText("aucune recette");
    await expect(rowOf(page, "Étuve exemple")).toHaveAttribute("aria-current", "true");

    await rowOf(page, "Four ventilé").click();
    await applianceOf(page).getByRole("button", { name: "Supprimer l'appareil" }).click();

    const sheet = sheetOf(page);
    await expect(sheet.getByRole("heading", { level: 2 })).toHaveText(
      "Four ventilé ne peut pas être supprimé",
    );
    await expect(sheet).toContainText(
      "Ces 5 recettes l'utilisent dans leurs étapes. Retire-le de leurs étapes d'abord.",
    );
    await expect(sheet.getByRole("link")).toHaveText([
      "Cookie chocolat noisette",
      "Financier noisette",
      "Flan vanille",
      "Paris-brest individuel",
      "Tartelette citron meringuée",
    ]);
    await sheet.getByRole("button", { name: "OK" }).click();
    await expect(sheetOf(page)).toHaveCount(0);
    await expect(banner(page)).toHaveCount(0);

    // Nothing was written by the refusal, and the appliance brought back is the core's.
    await page.reload();
    await expect(rowOf(page, "Four ventilé")).toContainText("5 recettes");
    await expect(rowOf(page, "Étuve exemple")).toContainText("aucune recette");
  });
});
