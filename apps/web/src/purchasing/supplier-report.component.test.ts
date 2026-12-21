import type { Locator, Page } from "@playwright/test";
import {
  answerCommand,
  answerCommandOnceReleased,
  callsHandedBackTo,
} from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  answerTheSupplierReport,
  NOTHING_CHANGED,
  SINCE_OCTOBER,
  SINCE_OCTOBER_BEUR,
  SINCE_SEPTEMBER,
} from "../testing/supplier-report-of-the-example.ts";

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
const changedOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Prix changés" }).locator("tbody tr");
const cheaperOf = (page: Page) =>
  mainOf(page).getByRole("list", { name: "Moins cher ailleurs" }).getByRole("listitem");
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

test("CPT-15.3 AC2: the table of the suppliers has six rows, Grossiste exemple first and Minoterie exemple last with its muted aucune and aucun, and Moins cher ailleurs shows the butter", async ({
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

  await expect(metaOf(page, "Moins cher ailleurs")).toHaveText("1");
  await expect(cheaperOf(page)).toHaveCount(1);
  await expect(cheaperOf(page)).toHaveText(
    "Beurre doux 82 %Grossiste exemple, carton de 10 kg : 8,90 € / kg, 5,3 % de moins que l'offre retenueComparer les offres",
  );
});

test("CPT-15.3 AC3: Prix changés reads 4, dont 4 en hausse, the citron jaune first and the butter with its recipes under their target in the bad tone", async ({
  page,
}) => {
  await openTheReport(page, "changed");

  await expect(metaOf(page, "Prix changés")).toHaveText("4, dont 4 en hausse");
  const rows = changedOf(page);
  await expect(rows).toHaveCount(4);
  expect(await cellsOf(rows.first())).toEqual([
    "Citron jaunecagette de 5 kg",
    "Primeur exemple",
    "3,20 € / kg2,80 € avant le 17 nov.",
    "+14,3 %",
    "2",
  ]);
  await expect(rows.first().locator(".ui-cell-figure")).toHaveAttribute("data-tone", "plain");
  const butter = rows.filter({ hasText: "Beurre doux" });
  expect(await cellsOf(butter)).toEqual([
    "Beurre doux 82 %plaque de 1 kg",
    "Laiterie exemple",
    "9,40 € / kg8,95 € avant le 12 nov.",
    "+5,0 %",
    "6, dont 1 sous l'objectif",
  ]);
  await expect(butter.locator(".ui-rate")).toHaveAttribute("data-tone", "bad");
  await expect(rows.locator(".ui-cell-name .ui-row-text > b")).toHaveText([
    /^Citron jaune$/u,
    /^Chocolat noir 64\s%$/u,
    /^Beurre doux 82\s%$/u,
    /^Sucre semoule$/u,
  ]);
});

test("CPT-15.3 AC4: le 1er oct. 2026 chosen in Depuis reads the report again from that day, and beur typed keeps the butter's rows alone", async ({
  page,
}) => {
  await openTheReport(page, "since", [
    { since: null, search: "", answer: SINCE_SEPTEMBER },
    { since: "2026-10-01", search: "", answer: SINCE_OCTOBER },
    { since: "2026-10-01", search: "beur", answer: SINCE_OCTOBER_BEUR },
  ]);

  await sincePopUp(page).click();
  // The twelve days the core offers, from the latest, the one read checked.
  await expect(page.getByRole("menuitemradio")).toHaveCount(12);
  await expect(page.getByRole("menuitemradio").first()).toHaveText(/le 1er oct\. 2026$/u);
  await expect(page.getByRole("menuitemradio").last()).toHaveText(/le 1er nov\. 2025$/u);
  await expect(page.getByRole("menuitemradio", { name: "le 1er sept. 2026" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await page.getByRole("menuitemradio", { name: "le 1er oct. 2026" }).click();

  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er oct.");
  await expect(sincePopUp(page)).toHaveText(/^Depuis\s*le 1er oct\. 2026$/u);
  await expect(changedOf(page)).toHaveCount(4);
  expect(await callsHandedBackTo(page, "read_supplier_report")).toBe(2);

  await search(page).fill("beur");
  await expect(changedOf(page)).toHaveCount(1);
  await expect(metaOf(page, "Prix changés")).toHaveText("1, dont 1 en hausse");
  await expect(changedOf(page)).toContainText("Laiterie exemple");
  await expect(cheaperOf(page)).toHaveCount(1);
  await expect(suppliersOf(page)).toHaveCount(6);
  await checkScreen(page);
  await keepScreen(page);
});

test("CPT-15.3 AC4: a day chosen back while the core reads another is asked, and the earlier answer arriving after it is dropped", async ({
  page,
}) => {
  answerTheSupplierReport(page);
  const october = answerCommandOnceReleased(page, {
    command: "readSupplierReport",
    arguments: ["2026-10-01", ""],
    answer: SINCE_OCTOBER,
  });
  const september = answerCommand(page, {
    command: "readSupplierReport",
    arguments: ["2026-09-01", ""],
    answer: SINCE_SEPTEMBER,
  });
  await openScreen(page, { screen: Screen.SupplierReport, state: "since-back" });

  await sincePopUp(page).click();
  await page.getByRole("menuitemradio", { name: "le 1er oct. 2026" }).click();
  await expect.poll(() => october.received.length).toBe(1);
  // October is read, its answer held: the day asked is October, so September is asked again.
  await sincePopUp(page).click();
  await expect(page.getByRole("menuitemradio", { name: "le 1er oct. 2026" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await page.getByRole("menuitemradio", { name: "le 1er sept. 2026" }).click();
  await expect.poll(() => september.length).toBe(1);
  october.release();
  await october.handedBack();

  await expect(sincePopUp(page)).toHaveText(/^Depuis\s*le 1er sept\. 2026$/u);
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er sept.");
  await checkScreen(page);
});

test("CPT-15.3 AC5:a station without any price changed nor any cheaper offer shows Ce qui s'achète chez chaque fournisseur alone", async ({
  page,
}) => {
  await openTheReport(page, "nothing-changed", [
    { since: null, search: "", answer: NOTHING_CHANGED },
  ]);

  await expect(toolbarOf(page)).toContainText(
    "6 fournisseurs, aucun prix changé depuis le 1er déc. 2026",
  );
  await expect(mainOf(page).locator(".ui-section-title")).toHaveText([
    "Ce qui s'achète chez chaque fournisseur",
  ]);
  await expect(mainOf(page).getByRole("table")).toHaveCount(1);
  await expect(mainOf(page).getByRole("list", { name: "Moins cher ailleurs" })).toHaveCount(0);
  await keepScreen(page);
});

test("CPT-29: a station without a supplier shows the empty state of Rapport in place of its sections, whose Voir les fournisseurs opens Fournisseurs", async ({
  page,
}) => {
  // Example: what the core would answer of a station without a supplier.
  const none = {
    ...NOTHING_CHANGED,
    subtitle: "Aucun fournisseur, aucun prix changé depuis le 1er déc.",
    suppliersShown: "aucune offre retenue",
    suppliers: [],
  };
  answerTheSupplierReport(page, [{ since: null, search: "", answer: none }]);
  await openScreen(page, { screen: Screen.SupplierReport, state: "no-supplier" });

  const empty = mainOf(page).locator(".ui-empty");
  await expect(empty.getByRole("heading", { level: 2 })).toHaveText("Pas encore de fournisseur");
  await expect(mainOf(page).getByRole("table")).toHaveCount(0);
  await keepScreen(page);

  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: { suppliers: [], countShown: "Aucun fournisseur" },
  });
  answerCommand(page, { command: "readSpending", arguments: [null, "month"], answer: null });
  await empty.getByRole("button", { name: "Voir les fournisseurs" }).click();
  await expect(page).toHaveURL(/\/achats\/fournisseurs$/u);
  await expect(mainOf(page).getByRole("heading", { level: 2 })).toHaveText(
    "Pas encore de fournisseur",
  );
});
