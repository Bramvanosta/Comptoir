import type { Locator, Page } from "@playwright/test";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { answerTheSupplierReport } from "../testing/supplier-report-of-the-example.ts";

// Examples, on the fictional example data set: the supplier report as the core answers it on the
// set's today (CPT-15.8); the core is the test's, in the stage.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const sincePopUp = (page: Page) => mainOf(page).getByRole("button", { name: /^Depuis /u });
const search = (page: Page) => mainOf(page).getByRole("searchbox", { name: "Chercher un article" });
const sectionOf = (page: Page, title: string): Locator =>
  mainOf(page)
    .locator(".ui-section")
    .filter({ has: page.locator(".ui-section-title", { hasText: title }) });
const metaOf = (page: Page, title: string) => sectionOf(page, title).locator(".ui-section-meta");
const suppliersOf = (page: Page) =>
  mainOf(page)
    .getByRole("table", { name: "Ce qui s'achète chez chaque fournisseur" })
    .locator("tbody tr");
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

/** The text of each cell of a row, in the order of the columns, its spaces made plain. */
async function cellsOf(row: Locator): Promise<string[]> {
  return await row.evaluate((element) =>
    [...element.querySelectorAll("td")].map((cell) =>
      (cell.textContent ?? "").replaceAll("\u00a0", " ").trim(),
    ),
  );
}

/** Opens Rapport, read without a day and without a search unless the test answers others. */
async function openTheReport(
  page: Page,
  state: string,
  reports?: Parameters<typeof answerTheSupplierReport>[1],
): Promise<void> {
  answerTheSupplierReport(page, reports);
  await openScreen(page, { screen: Screen.SupplierReport, state });
  await expect(suppliersOf(page)).toHaveCount(reports?.[0]?.answer.suppliers.length ?? 6);
}

test("CPT-15.3 AC1: Rapport under Achats opens at its path, current in the sidebar, with Rapport fournisseur, its subtitle and Depuis le 1er sept. 2026", async ({
  page,
}) => {
  await openTheReport(page, "default");

  await expect(page).toHaveURL(/\/achats\/rapport$/u);
  await expect(subEntry(page, "Rapport")).toHaveAttribute("aria-current", "page");
  // Without a count, after Articles and Fournisseurs and their counts.
  await expect(subEntry(page, "Rapport")).toHaveText("Rapport");
  await expect(subEntry(page, "Articles")).toHaveText("Articles15");
  await expect(subEntry(page, "Fournisseurs")).toHaveText("Fournisseurs6");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Rapport fournisseur");
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er sept.");
  await expect(sincePopUp(page)).toHaveText(/^Depuis\s*le 1er sept\. 2026$/u);
  await expect(search(page)).toHaveValue("");
  await keepScreen(page);
});

test("CPT-15.3 AC2: the table of the suppliers has six rows, Grossiste exemple first and Minoterie exemple last with its muted aucune and aucun", async ({
  page,
}) => {
  await openTheReport(page, "suppliers");

  await expect(metaOf(page, "Ce qui s'achète chez chaque fournisseur")).toHaveText(
    "16 offres retenues",
  );
  await expect(
    mainOf(page).getByRole("table", { name: "Ce qui s'achète chez chaque fournisseur" }),
  ).toContainText("FournisseurOffres retenuesAutres offresPrix changésDernier prix");
  const rows = suppliersOf(page);
  await expect(rows).toHaveCount(6);
  expect(await cellsOf(rows.first())).toEqual([
    "Grossiste exempleLivraison le mardi et le vendredi",
    "6",
    "1",
    "1",
    "le 3 nov.",
  ]);
  expect(await cellsOf(rows.last())).toEqual([
    "Minoterie exempleSans note",
    "1",
    "aucune",
    "aucun",
    "le 3 nov.",
  ]);
  const minoterie = rows.last().locator(".ui-cell-text");
  await expect(minoterie.nth(0)).not.toHaveAttribute("data-muted");
  await expect(minoterie.nth(1)).toHaveAttribute("data-muted", "");
  await expect(minoterie.nth(2)).toHaveAttribute("data-muted", "");
  await expect(minoterie.nth(3)).toHaveAttribute("data-muted", "");
  // In the core's order, the most preferred offers first.
  await expect(rows.locator(".ui-row-text > b")).toHaveText([
    "Grossiste exemple",
    "Emballages exemple",
    "Laiterie exemple",
    "Primeur exemple",
    "Chocolatier exemple",
    "Minoterie exemple",
  ]);
});
