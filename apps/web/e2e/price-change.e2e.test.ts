import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";

// The journey of a price change (docs/decisions.md, Q-503), on the example data: the Paris-brest
// individuel holds 450 g of the butter, whose preferred offer, a plaque of 1 kg, costs 9,40 € since
// 12 November 2026. A price of 11,40 € saved on that offer on the set's today moves the butter's
// line from 4,23 € to 5,13 €, the batch from 9,80 € to 10,70 € and a piece from 0,98 € to 1,07 €:
// 0,45 kg × (11,40 € - 9,40 €) = 0,90 € more, computed by hand in evidence/08.3.md. Its tile in the
// list shows its full cost on Salon de thé since CPT-14.4, which moves as much: from 2,88 € to
// 2,97 € a piece. Every figure the journey reads is the one the core writes.

const RECIPE = "Paris-brest individuel";
const BUTTER = "Beurre doux 82 %";

/** The tile of a recipe in the list, by its name, in its category, the last section it shows in. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name} `, "u") }).last();
/** The line of the material in the full cost of the inspector, complete or not (CPT-14.3). */
const material = (page: Page) =>
  page
    .getByRole("region", { name: "Inspecteur de la recette" })
    .locator(".ui-line")
    .filter({ hasText: /^Matière/u });
/** The line of a component of the recipe, by its name. */
const componentLineOf = (page: Page, name: string) =>
  page.getByRole("list", { name: "Composants" }).locator("li.ui-row").filter({ hasText: name });
const prices = (page: Page) => page.getByRole("region", { name: "Prix de l'offre retenue" });
/** The section of what the butter's last price change did, in the inspector of Articles. */
const whatTheChangeDid = (page: Page) =>
  page
    .getByRole("region", { name: "Inspecteur de l'article" })
    .getByRole("region", { name: /^Ce que la (hausse|baisse) a changé/u });
/**
 * Opens the form of a new price of the plaque of the dairy, the preferred offer of the butter, from
 * "Changer le prix" of its menu "…", once its prices and what their last change did are read: both
 * show above the offers, and one that came with the menu open would push it out of the window,
 * where Playwright cannot scroll to it. Gives the form, in a popover beside its card.
 */
async function openThePriceForm(page: Page) {
  await expect(prices(page).locator(".article-prices-since").first()).toBeVisible();
  await expect(whatTheChangeDid(page)).toBeVisible();
  await page
    .getByRole("button", { name: "Autres actions, l'offre Laiterie exemple, plaque de 1 kg" })
    .click();
  await page.getByRole("menuitem", { name: "Changer le prix" }).click();
  const name = "Changer le prix de l'offre Laiterie exemple, plaque de 1 kg";
  return page.getByRole("dialog", { name }).getByRole("form", { name });
}
/** The cell of the price of an article in the table of Articles. */
const priceCellOf = (page: Page, name: string) =>
  page
    .getByRole("table", { name: "Articles" })
    .getByRole("row")
    .filter({ has: page.getByText(name, { exact: true }) })
    .getByRole("cell")
    .nth(2);

test("CPT-08.3 AC2 and AC3, CPT-25.20 AC3: a newer price saved on the preferred offer of the butter, its day typed in French, shows on its curve and in the table of Articles, and changes the cost of a recipe that uses it, on its page and in the list, by the quantity bought times the difference, every screen accessible and kept", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address());
  await expect(tileOf(page, RECIPE).getByText("2,88 €", { exact: true })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "journey-before-price" });

  await tileOf(page, RECIPE).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(RECIPE);
  await expect(material(page)).toContainText(/^Matière9,80\s€ la fournée/u);
  await expect(material(page).locator(".ui-line-value")).toHaveText(/^0,98\s€$/u);
  await expect(componentLineOf(page, BUTTER).getByText("4,23 €", { exact: true })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-before-price" });

  // The line of the butter opens Articles, its row selected and the butter in the inspector.
  await page.getByRole("link", { name: BUTTER, exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Articles");
  await expect(page.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(BUTTER);
  await expect(page.getByText("Plaque de 1 kg à 9,40 €", { exact: true })).toBeVisible();
  // Its offer, its pack and its price, then its change from the price before (recette rc.5,
  // entry 32).
  await expect(prices(page)).toContainText(/plaque de 1 kg à 9,40\s€ HT/u);
  await expect(prices(page)).toContainText(/depuis le 12 nov\., avant 9,10\s€ \/ kg/u);
  await expect(priceCellOf(page, BUTTER)).toHaveText(
    /^9,40\s€\s\/ kg\s*depuis le 12 nov\., facture EX-2026$/u,
  );
  // The form of a new price in a popover beside the card of the plaque, from its menu (CPT-8 of the
  // acceptances of 0.3.0-rc.1 and 0.3.0-rc.2).
  const form = await openThePriceForm(page);
  const day = form.getByLabel("À partir du", { exact: true });
  await expect(day).toHaveValue("30 nov. 2026");
  // The day typed as a person writes it in French.
  await day.fill("30 novembre 2026");
  await form.getByRole("textbox", { name: "Nouveau prix" }).fill("11,40");
  await form.getByRole("button", { name: "Enregistrer" }).click();

  await expect(page.getByRole("status").filter({ hasText: "11,40" })).toHaveText(
    "Le prix de 11,40 € du 30 nov. 2026 est enregistré.",
  );
  await expect(prices(page)).toContainText(/plaque de 1 kg à 11,40\s€ HT/u);
  await expect(prices(page)).toContainText(/depuis le 30 nov\., avant 9,40\s€ \/ kg/u);
  await expect(
    prices(page).getByRole("img", { name: "Les prix de l'offre retenue dans le temps" }),
  ).toContainText("11,40 €");
  await expect(page.getByText("Plaque de 1 kg à 11,40 €", { exact: true })).toBeVisible();
  await expect(priceCellOf(page, BUTTER)).toHaveText(/^11,40\s€\s\/ kg\s*depuis le 30 nov\.$/u);
  await checkAndKeepScreen(page, { screen: "articles-list", state: "journey" });

  await page.getByRole("navigation").getByRole("link", { name: "Recettes" }).click();
  await expect(tileOf(page, RECIPE).getByText("2,97 €", { exact: true })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "journey-price-changed" });

  await tileOf(page, RECIPE).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(RECIPE);
  await expect(material(page)).toContainText(/^Matière10,70\s€ la fournée/u);
  await expect(material(page).locator(".ui-line-value")).toHaveText(/^1,07\s€$/u);
  await expect(componentLineOf(page, BUTTER).getByText("5,13 €", { exact: true })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-price-changed" });

  for (const file of [
    "recipes-list-journey-before-price",
    "recipe-editing-journey-before-price",
    "articles-list-journey",
    "recipes-list-journey-price-changed",
    "recipe-editing-journey-price-changed",
  ]) {
    for (const width of [1280]) {
      const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}-light-${width}.png`);
      expect(widthOfPng(screenshot), `${file}-light-${width}.png`).toBe(width);
    }
  }
});

/** A sub-entry of the sidebar, by its name. */
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

// What follows the price (CPT-15.15): 11,00 € added to the butter's plaque from Articles on the
// set's today reads what the rise did to each recipe and margin in the inspector, the tart on
// Salon de thé going from 40,3 % to 39,6 %, under its target; and the report, since 1 September,
// shows the butter at 11,00 € / kg, 22,9 % above the price it had then. Every figure and
// sentence the journey reads is the core's.

test("CPT-15.2 AC2, CPT-15.15 AC1 and AC3: a price of 11,00 € added to the butter's plaque on the set's today from Articles reads what the change did again, five sentences, the tart on Salon de thé going under its target, and the report shows the butter among the prices changed at 11,00 € / kg and +22,9 %, every screen accessible and kept", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Articles");
  await page
    .getByRole("table", { name: "Articles" })
    .getByRole("row")
    .filter({ has: page.getByText(BUTTER, { exact: true }) })
    .click();
  await expect(page.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(BUTTER);
  await expect(prices(page)).toContainText("Laiterie exemple");
  await expect(prices(page)).toContainText(/plaque de 1 kg à 9,40\s€ HT/u);
  await expect(whatTheChangeDid(page)).toHaveAccessibleName("Ce que la hausse a changé 7 recettes");
  await expect(whatTheChangeDid(page).locator(".ui-callout p")).toHaveCount(4);
  await checkAndKeepScreen(page, { screen: "articles", state: "butter-selected-journey" });

  const form = await openThePriceForm(page);
  await expect(form.getByLabel("À partir du", { exact: true })).toHaveValue("30 nov. 2026");
  await form.getByRole("textbox", { name: "Nouveau prix" }).fill("11,00");
  await form.getByRole("button", { name: "Enregistrer" }).click();

  await expect(page.getByRole("status").filter({ hasText: "11,00" })).toHaveText(
    "Le prix de 11,00 € du 30 nov. 2026 est enregistré.",
  );
  await expect(whatTheChangeDid(page).locator(".ui-callout p")).toHaveCount(5);
  await expect(whatTheChangeDid(page).locator(".ui-callout")).toContainText(
    "Tartelette citron meringuée passe de 40,3 % à 39,6 % sur Salon de thé, sous l'objectif de 40 %.",
  );
  // The section shows on the screen kept, as in `Article-hausse`, under the prices of the offer.
  await whatTheChangeDid(page).scrollIntoViewIfNeeded();
  await checkAndKeepScreen(page, { screen: "articles", state: "price-rise-journey" });

  await subEntry(page, "Rapport").click();
  await expect(page).toHaveURL(/\/achats\/rapport$/u);
  await expect(page.getByRole("main").getByRole("heading", { level: 1 })).toHaveText(
    "Rapport fournisseur",
  );
  const butter = page
    .getByRole("main")
    .getByRole("table", { name: "Prix changés" })
    .locator("tbody tr")
    .filter({ hasText: BUTTER });
  await expect(butter).toContainText("Laiterie exemple");
  await expect(butter.locator(".ui-cell-price")).toContainText(/^11,00\s€\s*\/\s*kg/u);
  await expect(butter.locator(".ui-cell-figure")).toHaveText(/^\+22,9\s%$/u);
  await checkAndKeepScreen(page, { screen: "supplier-report", state: "price-rise-journey" });

  for (const file of [
    "articles-butter-selected-journey",
    "articles-price-rise-journey",
    "supplier-report-price-rise-journey",
  ]) {
    const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}-light-1280.png`);
    expect(widthOfPng(screenshot), `${file}-light-1280.png`).toBe(1280);
  }
});
