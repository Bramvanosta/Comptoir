import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journeys of Canaux on the example data, on the set's today: four channels, Marché at 5,5 %
// of VAT, 0,15 € a piece and a target of 35 %, and five products sold on it, the tart under the
// target. Every figure and sentence the journeys read is the core's.

const CHANNELS_PATH = "/rentabilite/canaux";

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const channelsOf = (page: Page) => mainOf(page).getByRole("radiogroup", { name: "Canal" });
const field = (page: Page, name: string) => mainOf(page).getByRole("textbox", { name });
const rowsOf = (page: Page, channel: string) =>
  mainOf(page)
    .getByRole("table", { name: `Produits vendus sur ${channel}` })
    .locator("tbody tr");
const productsMetaOf = (page: Page) =>
  mainOf(page)
    .locator(".ui-section")
    .filter({ has: page.locator(".ui-section-title", { hasText: "Produits vendus sur ce canal" }) })
    .locator(".ui-section-meta");

test("CPT-13.5 AC1: Canaux on Marché shows the four channels, its settings and its five products, the tart first, marked, at 11,9 %, as the core reads the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(CHANNELS_PATH));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Canaux");
  await expect(toolbarOf(page)).toContainText("4 canaux de vente");
  await expect(channelsOf(page).getByRole("radio")).toHaveText([
    "Salon de thé",
    "Commande",
    "Marché",
    "Événement",
  ]);

  await channelsOf(page).getByRole("radio", { name: "Marché" }).click();
  await expect(channelsOf(page).getByRole("radio", { name: "Marché" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await expect(field(page, "Nom")).toHaveValue("Marché");
  await expect(field(page, "TVA par défaut")).toHaveValue(/^5,5\s%$/u);
  await expect(field(page, "Forfait par pièce")).toHaveValue(/^0,15\s€$/u);
  await expect(field(page, "Objectif de taux de marque")).toHaveValue(/^35\s%$/u);
  await expect(productsMetaOf(page)).toHaveText("5, dont 1 sous l'objectif");
  const rows = rowsOf(page, "Marché");
  await expect(rows).toHaveCount(5);
  await expect(rows.first()).toContainText("Tartelette citron meringuée");
  await expect(rows.first()).toHaveAttribute("data-flagged", "");
  await expect(rows.first().locator(".ui-cell-figure")).toHaveText(/^11,9\s%$/u);
  await expect(rows.first().locator(".ui-cell-figure")).toHaveAttribute("data-tone", "bad");
  await checkAndKeepScreen(page, { screen: "profitability-channels", state: "journey-marche" });

  // The station keeps the channel chosen: Canaux opened again is on Marché.
  await page.reload();
  await expect(channelsOf(page).getByRole("radio", { name: "Marché" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await expect(rowsOf(page, "Marché")).toHaveCount(5);
});

test("CPT-13.5 AC4: « Traiteur » created from Nouveau canal joins the channels, chosen, its settings empty and its products « aucun », which the screen opened again holds", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(CHANNELS_PATH));
  await expect(channelsOf(page).getByRole("radio")).toHaveCount(4);

  await toolbarOf(page).getByRole("button", { name: "Nouveau canal" }).click();
  const sheet = page.getByRole("dialog", { name: "Nouveau canal" });
  await expect(sheet.getByRole("textbox", { name: "Nom" })).toBeFocused();
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Traiteur");
  await checkAndKeepScreen(page, { screen: "profitability-channels", state: "journey-sheet" });
  await sheet.getByRole("button", { name: "Créer le canal" }).click();

  await expect(sheet).toBeHidden();
  const traiteur = channelsOf(page).getByRole("radio", { name: "Traiteur" });
  await expect(traiteur).toHaveAttribute("aria-checked", "true");
  await expect(channelsOf(page).getByRole("radio")).toHaveCount(5);
  await expect(toolbarOf(page)).toContainText("5 canaux de vente");
  await expect(field(page, "Nom")).toHaveValue("Traiteur");
  await expect(field(page, "TVA par défaut")).toHaveValue("");
  await expect(field(page, "Forfait par pièce")).toHaveValue("");
  await expect(field(page, "Objectif de taux de marque")).toHaveValue("");
  await expect(productsMetaOf(page)).toHaveText("aucun");
  await checkAndKeepScreen(page, { screen: "profitability-channels", state: "journey-created" });

  await page.reload();
  await expect(channelsOf(page).getByRole("radio", { name: "Traiteur" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await expect(productsMetaOf(page)).toHaveText("aucun");
});
