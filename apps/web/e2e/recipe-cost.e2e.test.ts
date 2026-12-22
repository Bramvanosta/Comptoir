import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";
import { tokenColour } from "./testing/tokens.ts";

// The journey of a recipe and its cost (docs/decisions.md, Q-503), on the example data: a recipe
// created with 200 g of the butter of the set, at 9,40 € per kg on its preferred offer, and a
// yield of 10 pieces. 0,2 kg × 9,40 € = 1,88 € the batch, 0,188 € a piece, which the core rounds
// to 0,19 €. Extended to the full cost (CPT-14.10): a step of 30 minutes of work at the venue's
// 20,00 € an hour adds 10,00 € of labour and, at the workshop's 9,00 € an hour, 4,50 € of its
// share, no appliance no energy: 16,38 € the batch, 1,64 € a piece. Sold 3,50 € on Salon de thé,
// at its 10 % of VAT, 3,18 € before tax, it leaves 1,54 € of margin, 48,5 %, above the channel's
// 40 %. Every figure the journey reads is the one the core writes.

/** A figure or a sentence of the core, its spaces before a unit or a sign written as it writes them. */
const written = (text: string): RegExp =>
  new RegExp(`^${text.replaceAll(" ", "\\s").replaceAll("(", "\\(").replaceAll(")", "\\)")}$`, "u");

/** The tile of a recipe in its category, the last section it shows in. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name} `, "u") }).last();
const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur de la recette" });
/** The line of the material in the full cost of the inspector, complete or not (CPT-14.3). */
const material = (page: Page) =>
  inspector(page)
    .locator(".ui-line")
    .filter({ hasText: /^Matière/u });
/** The full cost in the inspector, complete or not (CPT-14.3). */
const costCard = (page: Page) =>
  page.getByRole("region", { name: /^Coût de revient( complet)?$/u });
const channelCard = (page: Page, name: string) =>
  page
    .getByRole("list", { name: "Canaux de la recette" })
    .getByRole("listitem")
    .filter({ hasText: name });
const marginOf = (card: Locator) => card.locator(".ui-channel-margin");

/**
 * Scrolls the content of the page back to its top, as the mockup draws it: the sheet of a sale
 * leaves it where its card stood, the components' row under the toolbar.
 */
async function scrollToTheTop(page: Page): Promise<void> {
  await page.getByRole("heading", { level: 2, name: /^Par canal/u }).evaluate((title) => {
    let scrolled = title.parentElement;
    while (scrolled !== null && scrolled.scrollHeight <= scrolled.clientHeight) {
      scrolled = scrolled.parentElement;
    }
    if (scrolled !== null) {
      scrolled.scrollTop = 0;
    }
  });
}

test("CPT-08.3 AC1 and AC3, CPT-25.17 AC1, CPT-14.10 AC1 and AC3: a recipe created with 200 g of butter at 9,40 € per kg and a yield of 10 pieces costs 0,19 € per piece on its page and in the list; a step of 30 min of work and 3,50 € on Salon de thé make it 1,64 € in four parts and 48,5 % on its card and in the list, every screen accessible and kept", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address());
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(
    page.getByText("15 recettes, 2 à regarder sur Salon de thé", { exact: true }),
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

  // The total weight of its ingredients at the end of the heading, as the core writes it
  // (Recette M2 4).
  await expect(page.getByRole("heading", { name: /^Composants/u })).toHaveText(
    "Composants 1 Poids total 200 g",
  );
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
    page.getByText("16 recettes, 3 à regarder sur Salon de thé", { exact: true }),
  ).toBeVisible();
  const tile = tileOf(page, "Sablé exemple");
  await expect(tile.getByText("10 pièces", { exact: true })).toBeVisible();
  await expect(tile.getByText("0,19 €", { exact: true })).toBeVisible();
  await expect(tile.getByText("/ pièce", { exact: true })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "journey" });

  // The full cost (CPT-14.10 AC1): a step of 30 minutes of work, then a price on Salon de thé.
  await tile.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName("Sablé exemple");
  const adder = page.getByRole("textbox", { name: "Ajouter une étape", exact: true });
  await adder.fill("Sabler le beurre et la farine.");
  await adder.press("Control+Enter");
  await expect(page.getByRole("textbox", { name: "Texte de l'étape 1", exact: true })).toHaveValue(
    "Sabler le beurre et la farine.",
  );
  await page.getByRole("button", { name: /^Temps de l'étape 1\s:/u }).click();
  await page.getByRole("textbox", { name: "Travail", exact: true }).fill("30");
  await page.getByRole("button", { name: "Enregistrer", exact: true }).click();
  await expect(page.getByRole("button", { name: /^Temps de l'étape 1\s:/u })).toContainText(
    "Travail 30 min",
  );

  await expect(costCard(page).getByRole("heading", { level: 2 })).toHaveText(
    "Coût de revient complet",
  );
  await expect(costCard(page).locator(".ui-figure")).toHaveText(written("1,64 € par pièce"));
  await expect(costCard(page).locator(".ui-line")).toHaveText([
    written("Matière1,88 € la fournée, au prix des offres retenues0,19 €"),
    written("Main d'oeuvre30 min de travail à 20,00 € de l'heure1,00 €"),
    written("Énergieaucun appareil0,00 €"),
    written("Part de l'atelier30 min à 9,00 € de l'heure, le coût de l'atelier0,45 €"),
    written("Par pièce1,64 €"),
  ]);

  // Sold nowhere yet, the recipe names every channel on the line under "Par canal" (CPT-43).
  await page.getByRole("button", { name: "Lui donner un prix en Salon de thé" }).click();
  const teaRoom = channelCard(page, "Salon de thé");
  const sale = page.getByRole("dialog", { name: "Vendre sur Salon de thé" });
  await sale.getByRole("textbox", { name: "Prix de vente TTC" }).fill("3,50 €");
  await sale.getByRole("button", { name: "Vendre sur Salon de thé" }).click();
  await expect(sale).toBeHidden();

  await expect(teaRoom.locator(".ui-channel-price")).toHaveText(written("Prix de vente TTC3,50 €"));
  await expect(teaRoom.locator(".ui-line")).toHaveText([
    written("TVA10 %"),
    written("Prix hors taxes3,18 €"),
    written("Coût de la recette1,64 €"),
    "Emballageaucun",
    "Forfait du canalaucun",
    written("Coût complet1,64 €"),
  ]);
  await expect(marginOf(teaRoom)).toHaveAttribute("data-tone", "good");
  await expect(marginOf(teaRoom).locator(".ui-channel-rate-value")).toHaveText(written("48,5 %"));
  await expect(marginOf(teaRoom).locator(".ui-channel-rate-value")).toHaveCSS(
    "color",
    await tokenColour("--good"),
  );
  await scrollToTheTop(page);
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "full-cost-journey" });

  await page.getByRole("navigation").getByRole("link", { name: "Recettes" }).click();
  // Its full cost complete and its rate at the channel's target, the sablé is no longer to look at.
  await expect(
    page.getByText("16 recettes, 2 à regarder sur Salon de thé", { exact: true }),
  ).toBeVisible();
  const priced = tileOf(page, "Sablé exemple");
  await expect(priced).toHaveText(
    written("Sablé exemple10 pièces48,5 %1,64 €/ pièceVendue 3,50 € TTC"),
  );
  await priced.scrollIntoViewIfNeeded();
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "margins-journey" });

  for (const file of [
    "recipes-list-journey-creation",
    "recipe-editing-journey-created",
    "recipe-editing-journey",
    "recipes-list-journey",
    "recipe-editing-full-cost-journey",
    "recipes-list-margins-journey",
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
