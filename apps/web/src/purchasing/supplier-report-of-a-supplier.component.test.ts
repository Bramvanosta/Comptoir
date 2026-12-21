import type { Locator, Page } from "@playwright/test";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import {
  answerThePurchases,
  EMBALLAGES,
  EMBALLAGES_SINCE_SEPTEMBER,
  LAITERIE,
  LAITERIE_SINCE_OCTOBER,
  LAITERIE_SINCE_SEPTEMBER,
  SUPPLIERS_OF_THE_EXAMPLE,
} from "../testing/purchases-of-suppliers-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  answerTheSupplierReport,
  SINCE_OCTOBER,
  SINCE_SEPTEMBER,
} from "../testing/supplier-report-of-the-example.ts";

// Examples, on the fictional example data set: the report and the purchases of its suppliers as
// the core answers them on the set's today, 30 November 2026 (CPT-15.8); the core is the test's,
// in the stage.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const sincePopUp = (page: Page) => mainOf(page).getByRole("button", { name: /^Depuis /u });
const suppliersOf = (page: Page) =>
  mainOf(page)
    .getByRole("table", { name: "Ce qui s'achète chez chaque fournisseur" })
    .locator("tbody tr");
const rowOf = (page: Page, name: string) => suppliersOf(page).filter({ hasText: name });
const boughtOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Ce qui s'achète ici" }).locator("tbody tr");
const sectionOf = (page: Page, title: string): Locator =>
  mainOf(page)
    .locator(".ui-section")
    .filter({ has: page.locator(".ui-section-title", { hasText: title }) });
const metaOf = (page: Page, title: string) => sectionOf(page, title).locator(".ui-section-meta");
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

/** The text of each cell of a row, in the order of the columns, its spaces made plain. */
async function cellsOf(row: Locator): Promise<string[]> {
  return await row.evaluate((element) =>
    [...element.querySelectorAll("td")].map((cell) =>
      (cell.textContent ?? "").replaceAll(" ", " ").trim(),
    ),
  );
}

/** Opens the report since 1 September, then the page of the supplier named, read since that day. */
async function openTheSupplier(page: Page, state: string, name: string): Promise<void> {
  answerTheSupplierReport(page);
  answerThePurchases(page, [
    { supplierId: LAITERIE, since: "2026-09-01", answer: LAITERIE_SINCE_SEPTEMBER },
    { supplierId: EMBALLAGES, since: "2026-09-01", answer: EMBALLAGES_SINCE_SEPTEMBER },
  ]);
  await openScreen(page, { screen: Screen.SupplierReport, state });
  await expect(suppliersOf(page)).toHaveCount(6);
  await rowOf(page, name).click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText(name);
}

test("CPT-15.12 AC1: the row of Laiterie exemple opens its page with its subtitle and Modifier, Rapport current, and back returns to the report on the same day, its row selected", async ({
  page,
}) => {
  answerTheSupplierReport(page, [
    { since: null, search: "", answer: SINCE_SEPTEMBER },
    { since: "2026-10-01", search: "", answer: SINCE_OCTOBER },
  ]);
  answerThePurchases(page, [
    { supplierId: LAITERIE, since: "2026-10-01", answer: LAITERIE_SINCE_OCTOBER },
  ]);
  await openScreen(page, { screen: Screen.SupplierReport, state: "back" });
  await sincePopUp(page).click();
  await page.getByRole("menuitemradio", { name: "le 1er oct. 2026" }).click();
  await expect(sincePopUp(page)).toHaveText(/^Depuis\s*le 1er oct\. 2026$/u);

  await rowOf(page, "Laiterie exemple").click();

  await expect(page).toHaveURL(
    new RegExp(`/achats/rapport/fournisseurs/${LAITERIE}\\?depuis=2026-10-01$`, "u"),
  );
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Laiterie exemple");
  await expect(toolbarOf(page)).toContainText("Minimum de commande : 60 €, 2 offres retenues");
  await expect(toolbarOf(page).getByRole("button", { name: "Modifier" })).toBeVisible();
  await expect(subEntry(page, "Rapport")).toHaveAttribute("aria-current", "page");
  await expect(
    mainOf(page).getByRole("columnheader", { name: "Depuis le 1er oct." }),
  ).toBeVisible();
  await checkScreen(page);

  await toolbarOf(page).getByRole("button", { name: "Précédent" }).click();

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Rapport fournisseur");
  await expect(sincePopUp(page)).toHaveText(/^Depuis\s*le 1er oct\. 2026$/u);
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er oct.");
  await expect(rowOf(page, "Laiterie exemple")).toHaveAttribute("aria-current", "true");
  await expect(suppliersOf(page).and(page.locator("[aria-current]"))).toHaveCount(1);
  await checkScreen(page);
});

test("CPT-15.12 AC1: a supplier whose purchases the core does not answer leaves the page untitled, says it, and asks again on Réessayer", async ({
  page,
}) => {
  answerTheSupplierReport(page);
  failCommand(page, {
    command: "readPurchasesOfSupplier",
    arguments: [LAITERIE, "2026-09-01"],
    refusal: { kind: "database", message: "An example of a message." },
  });
  await openScreen(page, { screen: Screen.SupplierReport, state: "supplier-failed" });
  await rowOf(page, "Laiterie exemple").click();

  await expect(mainOf(page).getByRole("alert")).toHaveText(
    "Les achats de ce fournisseur n'ont pas pu être chargés.",
  );
  // No title shown; the heading is read to assistive technology alone.
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Un fournisseur");
  await expect(mainOf(page).locator(".ui-toolbar h1 > span")).toHaveClass("visually-hidden");
  await expect(toolbarOf(page).getByRole("button", { name: "Précédent" })).toBeEnabled();
  await expect(subEntry(page, "Rapport")).toHaveAttribute("aria-current", "page");
  await checkScreen(page);

  answerThePurchases(page, [
    { supplierId: LAITERIE, since: "2026-09-01", answer: LAITERIE_SINCE_SEPTEMBER },
  ]);
  await mainOf(page).getByRole("button", { name: "Réessayer" }).click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Laiterie exemple");
  await expect(mainOf(page).getByRole("alert")).toHaveCount(0);
});

test("CPT-15.12 AC2: Ce qui s'achète ici reads 2 offres, the butter with its pack, its price and its change since the day, and the milk inchangé, muted", async ({
  page,
}) => {
  await openTheSupplier(page, "one-supplier", "Laiterie exemple");

  await expect(metaOf(page, "Ce qui s'achète ici")).toHaveText("2 offres");
  await expect(mainOf(page).getByRole("table", { name: "Ce qui s'achète ici" })).toContainText(
    "ArticleOffrePrixDepuis le 1er sept.Recettes",
  );
  const rows = boughtOf(page);
  await expect(rows).toHaveCount(2);
  expect(await cellsOf(rows.first())).toEqual([
    "Beurre doux 82 %Ingrédient, 2 offres",
    "Plaque de 1 kgretenue, plaque de 1 kg à 9,40 €",
    "9,40 € / kgdepuis le 12 nov.",
    "+5,0 %",
    "6",
  ]);
  await expect(rows.first().locator(".ui-cell-figure")).toHaveAttribute("data-tone", "plain");
  expect(await cellsOf(rows.last())).toEqual([
    "Lait entierIngrédient",
    "Brique de 1 lretenue, brique de 1 l à 1,00 €",
    "1,00 € / ldepuis le 17 nov.",
    "inchangé",
    "4",
  ]);
  await expect(rows.last().locator(".ui-cell-text").first()).toHaveAttribute("data-muted", "");
  await keepScreen(page);
});

test("CPT-15.12 AC3: Évolution des prix holds the butter's curve alone, its three prices, the current and the lowest labelled", async ({
  page,
}) => {
  await openTheSupplier(page, "curve", "Laiterie exemple");

  await expect(metaOf(page, "Évolution des prix")).toHaveText("depuis le 1er sept.");
  const curves = sectionOf(page, "Évolution des prix").getByRole("figure");
  await expect(curves).toHaveCount(1);
  const butter = curves.first();
  await expect(butter.locator(".ui-label")).toHaveText("Beurre doux 82 %");
  await expect(
    butter.getByRole("img", { name: "Beurre doux 82 %, plaque de 1 kg, depuis le 1er sept." }),
  ).toBeVisible();
  // Every price in the text alternative, from the earliest.
  await expect(butter.locator("figcaption li")).toHaveText([
    "8,95 € le 4 sept. 2026",
    "9,10 € le 2 oct. 2026",
    "9,40 € le 12 nov. 2026, prix actuel",
  ]);
  // Three points, and only the current price, the highest, and the lowest carry an amount.
  await expect(butter.locator(".ui-price-chart-point")).toHaveCount(3);
  await expect(butter.locator(".ui-price-chart-current")).toHaveText("9,40 € max");
  await expect(butter.locator(".ui-price-chart-extreme")).toHaveText(["min 8,95 €"]);
  expect(await butter.locator("svg").textContent()).not.toContain("9,10");
  // The axis marks four days at most.
  expect(await butter.locator(".ui-price-chart-day").count()).toBeLessThanOrEqual(4);
});

test("CPT-15.12 AC4: Emballages exemple, one price for each of its offers, shows Aucun prix n'a changé since the earliest day its prices count from", async ({
  page,
}) => {
  await openTheSupplier(page, "prices-unchanged", "Emballages exemple");

  await expect(toolbarOf(page)).toContainText("Sans note, 3 offres retenues");
  await expect(boughtOf(page)).toHaveCount(3);
  await expect(boughtOf(page).locator(".ui-cell-text[data-muted]")).toHaveText([
    "inchangé",
    "inchangé",
    "inchangé",
  ]);
  const evolution = sectionOf(page, "Évolution des prix");
  await expect(evolution.getByRole("figure")).toHaveCount(0);
  await expect(evolution.getByRole("heading", { name: "Aucun prix n'a changé" })).toBeVisible();
  await expect(evolution.locator(".ui-empty-text")).toHaveText(
    "Un seul prix par offre, depuis le 8 sept. 2026.",
  );
  // The badges of its three articles.
  await expect(evolution.locator(".ui-empty-marks > *")).toHaveCount(3);
  await keepScreen(page);
});

test("CPT-15.12 AC5: Modifier opens Fournisseurs with Laiterie exemple selected in its inspector", async ({
  page,
}) => {
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: SUPPLIERS_OF_THE_EXAMPLE,
  });
  // A station without an invoice recorded: Fournisseurs shows as it did before CPT-29.9.
  answerCommand(page, { command: "readSpending", arguments: [null, "month"], answer: null });
  await openTheSupplier(page, "change", "Laiterie exemple");

  await toolbarOf(page).getByRole("button", { name: "Modifier" }).click();

  await expect(page).toHaveURL(new RegExp(`/achats/fournisseurs/${LAITERIE}$`, "u"));
  await expect(subEntry(page, "Fournisseurs")).toHaveAttribute("aria-current", "page");
  const inspector = page.getByRole("region", { name: "Fournisseur choisi" });
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText("Laiterie exemple");
  await checkScreen(page);
});

test("CPT-29: a supplier without an offer says so under Ce qui s'achète ici, in place of its table", async ({
  page,
}) => {
  answerTheSupplierReport(page);
  answerThePurchases(page, [
    {
      supplierId: LAITERIE,
      since: "2026-09-01",
      // Example: the dairy whose offers all went.
      answer: { ...LAITERIE_SINCE_SEPTEMBER, offersShown: "aucune offre", offers: [] },
    },
  ]);
  await openScreen(page, { screen: Screen.SupplierReport, state: "supplier-without-offer" });
  await rowOf(page, "Laiterie exemple").click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Laiterie exemple");

  const bought = sectionOf(page, "Ce qui s'achète ici");
  await expect(bought).toContainText("Aucune offre chez ce fournisseur pour l'instant.");
  await expect(bought.getByRole("table")).toHaveCount(0);
  await keepScreen(page);
});
