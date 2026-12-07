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
/** The tile of a recipe in its category, the last section it shows in. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name} `, "u") }).last();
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
  await expect(
    page.getByText("10 recettes, 2 à regarder sur Salon de thé", { exact: true }),
  ).toBeVisible();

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
  // The sablé, without a step, has no working time: its full cost is incomplete, so it is to look
  // at too (CPT-14.4).
  await expect(
    page.getByText("11 recettes, 3 à regarder sur Salon de thé", { exact: true }),
  ).toBeVisible();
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

test("CPT-11.7 AC1: the tart of the example data shows in editing the labour and the energy of its steps, the heading what they cost, and step 2 opened the line of the computation of its energy, as the core writes them", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address());
  await tileOf(page, "Tartelette citron meringuée").click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron meringuée",
  );

  await expect(page.getByRole("heading", { name: /^Étapes/u })).toHaveText(
    /^Étapes 6, avec 40 min de travail à 13,33\s€, 25 min de Four ventilé à 0,38\s€ et 2 h de repos$/u,
  );
  const steps = page.getByRole("list", { name: "Étapes de la recette" }).locator("li.ui-step");
  await expect(steps.nth(0).locator(".ui-tag")).toHaveText([
    "Travail 15 min",
    /^Main d'oeuvre 5,00\s€$/u,
  ]);
  await expect(steps.nth(1).locator(".ui-tag")).toHaveText([
    "Four ventilé 25 min",
    /^Énergie 0,38\s€$/u,
  ]);

  await page.getByRole("button", { name: /^Temps de l'étape 2\s:/u }).click();
  await expect(steps.nth(1).locator(".recipe-step-energy")).toHaveText(
    /^Énergie 0,38\s€ : 6\skW × 25 min × 60\s% × 0,25\s€ le kWh$/u,
  );
  await expect(steps.nth(1).getByRole("button", { name: /^Appareil de l'étape 2\s:/u })).toHaveText(
    "Four ventilé",
  );
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-steps" });
});
