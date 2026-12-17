import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";

// The journeys of Rapport on the example data, on the set's today, 30 November 2026: six
// suppliers, and four prices changed since 1 September. The butter's carton at Grossiste exemple,
// 8,90 € / kg, is 5,3 % cheaper than its preferred plaque at Laiterie exemple, 9,40 € / kg: the
// report says so under "Moins cher ailleurs", and the carton retained brings the tart to 3,73 € a
// piece. Every figure and sentence the journeys read is the core's.

const TART = "Tartelette citron meringuée";

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });
const entry = (page: Page, name: string) =>
  page.getByRole("navigation").getByRole("link", { name, exact: true });
const cheaperElsewhere = (page: Page) =>
  mainOf(page).getByRole("list", { name: "Moins cher ailleurs" });
/** The tile of a recipe in the list, by its name, in its category, the last section it shows in. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name} `, "u") }).last();

/** A figure or a sentence of the core, its spaces before a unit or a sign written as it writes them. */
const written = (text: string): RegExp => new RegExp(`^${text.replaceAll(" ", "\\s")}$`, "u");

test("CPT-15.3 AC1, CPT-15.1 AC1 and AC4, CPT-15.15 AC2 and AC3: Rapport chosen under Achats opens the report since 1 September; Comparer les offres on the butter under Moins cher ailleurs opens its comparison, the carton selected at -5,3 %; Retenir cette offre makes it Retenue, the tart's page then shows 3,73 € par pièce and the report no longer shows Moins cher ailleurs, every screen accessible and kept, as the core reads the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/fournisseurs"));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Fournisseurs");
  await expect(mainOf(page).getByText("Laiterie exemple").first()).toBeVisible();
  await checkAndKeepScreen(page, { screen: "suppliers", state: "journey" });
  await subEntry(page, "Rapport").click();

  await expect(page).toHaveURL(/\/achats\/rapport$/u);
  await expect(subEntry(page, "Rapport")).toHaveAttribute("aria-current", "page");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Rapport fournisseur");
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er sept.");
  await expect(mainOf(page).getByRole("button", { name: /^Depuis /u })).toHaveText(
    /^Depuis\s*le 1er sept\. 2026$/u,
  );
  const suppliers = mainOf(page)
    .getByRole("table", { name: "Ce qui s'achète chez chaque fournisseur" })
    .locator("tbody tr");
  await expect(suppliers).toHaveCount(6);
  await expect(suppliers.first()).toContainText("Grossiste exemple");
  await expect(
    mainOf(page).getByRole("table", { name: "Prix changés" }).locator("tbody tr").first(),
  ).toContainText("Citron jaune");
  await expect(cheaperElsewhere(page).getByRole("listitem")).toHaveCount(1);
  await expect(cheaperElsewhere(page)).toContainText("Beurre doux 82 %");
  await checkAndKeepScreen(page, { screen: "supplier-report", state: "journey" });

  await cheaperElsewhere(page)
    .getByRole("button", { name: "Comparer les offres de Beurre doux 82 %" })
    .click();

  await expect(page).toHaveURL(/\/achats\/articles\/[^/?]+\/comparer\?offre=[^/?]+$/u);
  await expect(subEntry(page, "Articles")).toHaveAttribute("aria-current", "page");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Beurre doux 82 %");
  await expect(toolbarOf(page)).toContainText("Comparer les offres, 2 offres");
  const offers = mainOf(page).getByRole("table", { name: "Offres" }).locator("tbody tr");
  const carton = offers.filter({ hasText: "Grossiste exemple" });
  await expect(offers.first()).toContainText("Laiterie exemple");
  await expect(offers.first().locator(".ui-rate")).toHaveText("Retenue");
  await expect(carton).toHaveAttribute("aria-current", "true");
  await expect(carton.locator(".ui-cell-price > b")).toHaveText(written("8,90 €"));
  await expect(carton.locator(".ui-cell-figure")).toHaveText(written("-5,3 %"));
  await checkAndKeepScreen(page, { screen: "article", state: "offers-compared-journey" });

  const inspector = page.getByRole("region", { name: "Offre choisie" });
  await inspector.getByRole("button", { name: "Retenir cette offre" }).click();

  await expect(carton.locator(".ui-rate")).toHaveText("Retenue");
  await expect(offers.first()).toContainText("Grossiste exemple");
  await expect(inspector.getByRole("button", { name: "Retenir cette offre" })).toHaveCount(0);
  await checkAndKeepScreen(page, { screen: "article", state: "carton-retained-journey" });

  await entry(page, "Recettes").click();
  await expect(tileOf(page, TART)).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipes", state: "carton-retained-journey" });
  await tileOf(page, TART).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART);
  await expect(
    page.getByRole("region", { name: /^Coût de revient( complet)?$/u }).locator(".ui-figure"),
  ).toHaveText(written("3,73 € par pièce"));
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "carton-retained-journey" });

  await entry(page, "Achats").click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Articles");
  await expect(
    mainOf(page).getByRole("table", { name: "Articles" }).locator("tbody tr").first(),
  ).toBeVisible();
  await checkAndKeepScreen(page, { screen: "articles", state: "carton-retained-journey" });
  await subEntry(page, "Rapport").click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Rapport fournisseur");
  await expect(
    mainOf(page).getByRole("table", { name: "Prix changés" }).locator("tbody tr").first(),
  ).toBeVisible();
  await expect(cheaperElsewhere(page)).toHaveCount(0);
  await expect(mainOf(page).getByText("Moins cher ailleurs", { exact: true })).toHaveCount(0);
  await checkAndKeepScreen(page, { screen: "supplier-report", state: "carton-retained-journey" });

  for (const file of [
    "suppliers-journey",
    "supplier-report-journey",
    "article-offers-compared-journey",
    "article-carton-retained-journey",
    "recipes-carton-retained-journey",
    "recipe-editing-carton-retained-journey",
    "articles-carton-retained-journey",
    "supplier-report-carton-retained-journey",
  ]) {
    const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}-light-1280.png`);
    expect(widthOfPng(screenshot), `${file}-light-1280.png`).toBe(1280);
  }
});

test("CPT-15.12 AC1: the row of Laiterie exemple opens its page with its subtitle and Modifier, and back returns to the report on the same day, as the core reads the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/rapport"));
  await mainOf(page)
    .getByRole("button", { name: /^Depuis /u })
    .click();
  await page.getByRole("menuitemradio", { name: "le 1er oct. 2026" }).click();
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er oct.");
  const laiterie = mainOf(page)
    .getByRole("table", { name: "Ce qui s'achète chez chaque fournisseur" })
    .locator("tbody tr")
    .filter({ hasText: "Laiterie exemple" });
  await laiterie.click();

  await expect(page).toHaveURL(/\/achats\/rapport\/fournisseurs\/[^/?]+\?depuis=2026-10-01$/u);
  await expect(subEntry(page, "Rapport")).toHaveAttribute("aria-current", "page");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Laiterie exemple");
  await expect(toolbarOf(page)).toContainText("Minimum de commande : 60 €, 2 offres retenues");
  await expect(toolbarOf(page).getByRole("button", { name: "Modifier" })).toBeVisible();
  await expect(
    mainOf(page).getByRole("table", { name: "Ce qui s'achète ici" }).locator("tbody tr"),
  ).toHaveCount(2);
  await checkAndKeepScreen(page, { screen: "supplier-report", state: "one-supplier-journey" });

  await toolbarOf(page).getByRole("button", { name: "Précédent" }).click();

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Rapport fournisseur");
  await expect(mainOf(page).getByRole("button", { name: /^Depuis /u })).toHaveText(
    /^Depuis\s*le 1er oct\. 2026$/u,
  );
  await expect(laiterie).toHaveAttribute("aria-current", "true");
});

// CPT-15.13: "Beurre doux" made beside "Beurre doux 82 %", as CPT-15.4 does, on the example data.

const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
const articleRow = (page: Page, name: string) =>
  mainOf(page)
    .getByRole("table", { name: "Articles" })
    .locator("tbody tr")
    .filter({ has: page.getByText(name, { exact: true }) });
const usesOf = (page: Page) =>
  inspectorOf(page)
    .locator(".article-inspector-section")
    .filter({ has: page.getByRole("heading", { name: /^Sert dans/u }) });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const nameOfTheArticle = (page: Page) =>
  inspectorOf(page).getByRole("textbox", { name: "Nom de l'article" });

/** Creates "Beurre doux", an ingredient in grams, from Articles. */
async function createBeurreDoux(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Nouvel article" }).click();
  await page.getByRole("textbox", { name: "Nom", exact: true }).fill("Beurre doux");
  await page.getByRole("button", { name: "Créer l'article" }).click();
  await expect(nameOfTheArticle(page)).toHaveValue("Beurre doux");
}

/** Chooses the article in the pop-up of a sheet, by what its search finds. */
async function chooseInTheSheet(page: Page, field: string, name: string): Promise<void> {
  await page
    .getByRole("dialog")
    .getByRole("button", { name: new RegExp(`^${field}`, "u") })
    .click();
  await page.getByRole("combobox", { name: "Chercher un article" }).fill(name);
  await page
    .getByRole("option", { name: new RegExp(`^${name}`, "u") })
    .first()
    .click();
}

test("CPT-15.13 AC3: the carton moved to Beurre doux is its preferred offer, the butter shows Laiterie exemple alone, and Activité says the offer went from Beurre doux 82 % to Beurre doux, as the core writes the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats"));
  await createBeurreDoux(page);
  await articleRow(page, "Beurre doux 82 %").click();
  // The butter read whole: what its last price change did, above its offers, and its recipes,
  // which the core answers after the article, each moving the offers and a menu opened on them.
  await expect(
    inspectorOf(page).getByRole("region", { name: /^Ce que la hausse a changé/u }),
  ).toBeVisible();
  await expect(usesOf(page)).toContainText("Tartelette citron meringuée");
  await inspectorOf(page)
    .getByRole("button", { name: "Autres actions, l'offre Grossiste exemple, carton de 10 kg" })
    .click();
  // The menu fits in the window, under the card at the foot of the inspector, wholly visible;
  // Playwright would first scroll the content it is drawn over, which carries the card and the
  // menu away: a press where the menu shows, as a person's.
  const move = await page
    .getByRole("menuitem", { name: "Déplacer vers un autre article…" })
    .boundingBox();
  expect(move).not.toBeNull();
  await page.mouse.click((move?.x ?? 0) + 20, (move?.y ?? 0) + 10);
  await expect(page.getByRole("dialog").getByRole("heading")).toHaveText(
    "Déplacer l'offre de Grossiste exemple",
  );
  await chooseInTheSheet(page, "Vers l'article", "Beurre doux");
  await expect(page.getByRole("dialog")).toContainText("sans offre jusqu'ici");
  await checkAndKeepScreen(page, { screen: "article", state: "offer-move-journey" });

  await page.getByRole("dialog").getByRole("button", { name: "Déplacer", exact: true }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(inspectorOf(page).locator(".offer-card-name")).toHaveText(["Laiterie exemple"]);
  await expect(articleRow(page, "Beurre doux")).toContainText("Grossiste exemple");
  await articleRow(page, "Beurre doux").click();
  await expect(nameOfTheArticle(page)).toHaveValue("Beurre doux");
  const carton = inspectorOf(page).locator(".offer-card");
  await expect(carton).toHaveCount(1);
  await expect(carton).toContainText("Grossiste exemple");
  await expect(carton.locator(".ui-rate")).toHaveText("Retenue");

  await entry(page, "Activité").click();
  const moved = mainOf(page)
    .getByRole("listitem")
    .filter({ hasText: "Beurre doux 82 % devient Beurre doux" });
  await expect(moved).toHaveCount(1);
  await expect(moved).toContainText("Grossiste exemple");
  await checkAndKeepScreen(page, { screen: "activity-list", state: "offer-moved-journey" });
});

test("CPT-15.13 AC5: Beurre doux merged into Beurre doux 82 % leaves Articles behind its banner, the butter opens with the recipe among its uses, and Annuler brings Beurre doux back with its recipe, as the core writes the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats"));
  await createBeurreDoux(page);
  await entry(page, "Recettes").click();
  // The list read, so that the sheet of the creation is not opened again under what is typed.
  await expect(
    page.getByText("14 recettes, 2 à regarder sur Salon de thé", { exact: true }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Nouvelle recette" }).click();
  await page.getByRole("textbox", { name: "Nom", exact: true }).fill("Recette exemple");
  await page.getByRole("textbox", { name: "Rendement", exact: true }).fill("10");
  await page.getByRole("button", { name: "Créer la recette" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName("Recette exemple");
  await page.getByRole("button", { name: /^Ajouter un article ou une recette/u }).click();
  await page
    .getByRole("combobox", { name: "Ajouter un article ou une recette" })
    .fill("Beurre doux");
  await page
    .getByRole("listbox", { name: "Propositions" })
    .getByRole("option", { name: /^Beurre doux(?!\s82)/u })
    .click();
  await page
    .getByRole("textbox", { name: "Quantité de Beurre doux à ajouter", exact: true })
    .fill("100");
  await page.getByRole("button", { name: "Ajouter", exact: true }).click();
  await expect(
    page.getByRole("textbox", { name: "Quantité de Beurre doux", exact: true }),
  ).toHaveValue("100");

  await page.goto(exampleStation.address("/achats"));
  await articleRow(page, "Beurre doux").click();
  await expect(usesOf(page)).toContainText("Recette exemple");
  await inspectorOf(page).getByRole("button", { name: "Autres actions", exact: true }).click();
  await page.getByRole("menuitem", { name: "Fusionner avec un autre article…" }).click();
  await chooseInTheSheet(page, "Garder", "Beurre doux 82 %");
  await expect(page.getByRole("dialog")).toContainText("Beurre doux devient Beurre doux 82 %");
  await checkAndKeepScreen(page, { screen: "article", state: "merge-journey" });

  await page.getByRole("dialog").getByRole("button", { name: "Fusionner", exact: true }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(banner(page)).toContainText("Article fusionné dans Beurre doux 82 % : Beurre doux.");
  await expect(articleRow(page, "Beurre doux")).toHaveCount(0);
  await expect(nameOfTheArticle(page)).toHaveValue("Beurre doux 82 %");
  await expect(usesOf(page)).toContainText("Recette exemple");

  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(articleRow(page, "Beurre doux")).toHaveCount(1);
  await expect(nameOfTheArticle(page)).toHaveValue("Beurre doux");
  await expect(usesOf(page)).toContainText("Recette exemple");
});
