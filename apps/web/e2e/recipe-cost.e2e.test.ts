import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";

// The journey of a recipe and its cost (docs/decisions.md, Q-503), on the example data: a recipe
// created with 200 g of the butter of the set, at 9,40 € per kg on its preferred offer, and a
// yield of 10 pieces. 0,2 kg × 9,40 € = 1,88 € the batch, 0,188 € a piece, which the core rounds
// to 0,19 €. Every figure the journey reads is the one the core writes.

/** The tile of a recipe in the list, by its name. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name} `, "u") });
const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur de la recette" });
/** The line of the material in the full cost of the inspector, complete or not (CPT-14.3). */
const material = (page: Page) =>
  inspector(page)
    .locator(".ui-line")
    .filter({ hasText: /^Matière/u });

test("CPT-08.3 AC1 and AC3, CPT-25.17 AC1: a recipe created with 200 g of butter at 9,40 € per kg and a yield of 10 pieces costs 0,19 € per piece on its page and in the list, every screen accessible and kept", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address());
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(page.getByText("10 recettes, 1 à compléter", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Nouvelle recette" }).click();
  await page.getByRole("textbox", { name: "Nom", exact: true }).fill("Sablé exemple");
  await page.getByRole("textbox", { name: "Rendement", exact: true }).fill("10");
  await expect(page.getByRole("combobox", { name: "Unité", exact: true })).toHaveText("Pièce");
  await expect(page.getByRole("textbox", { name: "Nom d'une pièce", exact: true })).toHaveValue(
    "pièces",
  );
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "journey-creation" });
  await page.getByRole("button", { name: "Créer la recette" }).click();

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName("Sablé exemple");
  await expect(page.getByRole("button", { name: /par fournée$/u })).toHaveText(
    "10 pièces par fournée",
  );
  await expect(material(page)).toContainText(/^Matière0,00\s€ la fournée/u);
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-created" });

  await page.getByRole("button", { name: /^Ajouter un article ou une recette/u }).click();
  await page.getByRole("combobox", { name: "Ajouter un article ou une recette" }).fill("Beurre");
  await page
    .getByRole("listbox", { name: "Propositions" })
    .getByRole("option", { name: /^Beurre doux 82 %/u })
    .click();
  await page
    .getByRole("textbox", { name: "Quantité de Beurre doux 82 % à ajouter", exact: true })
    .fill("200");
  await page.getByRole("button", { name: "Ajouter", exact: true }).click();

  await expect(page.getByRole("heading", { name: /^Composants/u })).toHaveText("Composants 1");
  await expect(
    page.getByRole("textbox", { name: "Quantité de Beurre doux 82 %", exact: true }),
  ).toHaveValue("200");
  await expect(material(page)).toContainText(/^Matière1,88\s€ la fournée/u);
  await expect(material(page).locator(".ui-line-value")).toHaveText(/^0,19\s€$/u);
  // The lines, without the row that adds one, last.
  const lines = page
    .getByRole("list", { name: "Composants" })
    .locator("li.ui-row:not([data-add], [data-sunken])");
  await expect(lines).toHaveCount(1);
  await expect(lines).toContainText("1,88 €");
  await expect(inspector(page).getByRole("heading", { name: "Les temps" })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey" });

  await page.getByRole("navigation").getByRole("link", { name: "Recettes" }).click();
  await expect(page.getByText("11 recettes, 1 à compléter", { exact: true })).toBeVisible();
  const tile = tileOf(page, "Sablé exemple");
  await expect(tile.getByText("10 pièces", { exact: true })).toBeVisible();
  await expect(tile.getByText("0,19 €", { exact: true })).toBeVisible();
  await expect(tile.getByText("/ pièce", { exact: true })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "journey" });

  for (const file of [
    "recipes-list-journey-creation",
    "recipe-editing-journey-created",
    "recipe-editing-journey",
    "recipes-list-journey",
  ]) {
    for (const width of [1280]) {
      const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}-light-${width}.png`);
      expect(widthOfPng(screenshot), `${file}-light-${width}.png`).toBe(width);
    }
  }
});
