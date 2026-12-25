import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { pagesOfAPdf } from "./testing/printed-pages.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journeys of the allergens and the values of an article on the example data (CPT-26.4): the
// citron vert, not typed in the set, typed in the sheet "Modifier" of its inspector with no
// allergen and the seven values of a reference table, as an example. Every word and figure the
// journey reads is the core's.

const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
const articleRow = (page: Page, name: string) =>
  page
    .getByRole("main")
    .getByRole("table", { name: "Articles" })
    .locator("tbody tr")
    .filter({ has: page.getByText(name, { exact: true }) });
const dayLines = (page: Page) =>
  page.getByRole("list", { name: "Aujourd'hui", exact: true }).getByRole("listitem");

/** The seven values of the citron vert from a reference table, by their fields, as an example. */
const LIME_VALUES = [
  ["Énergie", "30"],
  ["Matières grasses", "0,2"],
  ["dont saturées", "0"],
  ["Glucides", "1,9"],
  ["dont sucres", "1,7"],
  ["Protéines", "0,7"],
  ["Sel", "0"],
] as const;

test("CPT-26.4 AC2: the citron vert typed with no chip on and seven values, Enregistrer closes the sheet, the inspector says aucun and its values, and Activité has one change, as the core writes the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats"));
  await articleRow(page, "Citron vert").click();
  const allergens = inspectorOf(page).getByRole("region", { name: "Allergènes" });
  await expect(allergens.locator(".ui-rate")).toHaveText("Pas saisis");

  await inspectorOf(page).getByRole("button", { name: "Modifier", exact: true }).click();
  const sheet = page.getByRole("dialog", { name: "Citron vert" });
  await expect(sheet.locator(".article-facts-on-the-label")).toContainText("citron vert");
  for (const [label, value] of LIME_VALUES) {
    await sheet.getByRole("textbox", { name: label, exact: true }).fill(value);
  }
  await sheet.getByRole("combobox", { name: "D'après" }).click();
  await page.getByRole("option", { name: "Table de référence" }).click();
  await checkAndKeepScreen(page, { screen: "articles-list", state: "allergens-typed-journey" });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toBeHidden();
  await expect(allergens.getByRole("heading")).toHaveText("Allergènes aucun sur 14");
  await expect(allergens.getByText("Ne contient aucun des 14, ni trace.")).toBeVisible();
  await expect(
    inspectorOf(page)
      .getByRole("region", { name: "Valeurs pour 100 g" })
      .locator(".ui-line")
      .first(),
  ).toHaveText(/^Énergie\s*30 kcal$/u);
  await expect(
    inspectorOf(page).getByRole("region", { name: "D'après" }).locator(".ui-line"),
  ).toHaveText([/^Table de référence/u]);
  await expect(articleRow(page, "Citron vert")).toContainText("aucun");
  await checkAndKeepScreen(page, { screen: "articles-list", state: "allergens-saved-journey" });

  await page.goto(exampleStation.address("/activite"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Activité");
  await expect(dayLines(page).filter({ hasText: "Citron vert" })).toHaveCount(1);
});

// The allergens and the values of a recipe on its technical sheet (CPT-26.7), on the example data:
// the tartelette, its citron vert not typed, and the cookie, whose chocolate may contain fruits à
// coque. Every word and figure the journey reads is the core's.

/** The tartelette and the cookie of the example data (`recipe_id::TARTELETTE`, `COOKIE`). */
const TART_ID = "60000000-0000-4000-8000-000000000005";
const COOKIE_ID = "60000000-0000-4000-8000-000000000007";
const sheetOf = (id: string) => `/recettes/${id}/fiche`;
const partOf = (page: Page, title: string) =>
  page
    .locator(".recipe-sheet-quantities > .ui-section")
    .filter({ has: page.getByRole("heading", { name: title, exact: true }) });

test("CPT-26.7 AC1, AC2: the tartelette's sheet says « 3 sur 14 », « Gluten (blé) », « Œufs », « Lait » and a piece of 100 g in four lines; its detail « Contient, 3 », « Ne contient pas, 11 » under the citron vert and « Saisir » on it; the cookie's detail « Peut contenir » « Fruits à coque » alone", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(sheetOf(TART_ID)));
  const allergens = partOf(page, "Allergènes");
  await expect(allergens.locator(".ui-section-meta")).toHaveText("3 sur 14");
  await expect(allergens.locator(".ui-tag")).toHaveText(["Gluten (blé)", "Œufs", "Lait"]);
  const values = partOf(page, "Valeurs");
  await expect(values.locator(".ui-section-meta")).toHaveText("une pièce de 100 g");
  await expect(values.locator(".ui-line")).toHaveText([
    /^Énergie\s*494 kcal$/u,
    /^Matières grasses\s*27 g$/u,
    /^Sucres\s*47 g$/u,
    /^Sel\s*0,13 g$/u,
  ]);
  await checkAndKeepScreen(page, { screen: "recipe-sheet", state: "allergens-journey" });

  await allergens.getByRole("button", { name: "Détail" }).click();
  const detail = page.getByRole("dialog", { name: "Allergènes" });
  await expect(detail.locator(".recipe-facts-label")).toHaveText([
    "Contient, 3",
    "Ne contient pas, 11 sous réserve de Citron vert",
    "Par composant, 1 à compléter",
  ]);
  await expect(
    detail.getByRole("list", { name: "Contient, 3" }).getByRole("listitem").first(),
  ).toHaveText("Gluten (blé)Crème citron, pâte sucrée, par farine T55");
  const components = detail.getByRole("list", { name: "Par composant, 1 à compléter" });
  await expect(
    components.getByRole("listitem").filter({ hasText: "Citron vert" }).getByRole("button"),
  ).toHaveText("Saisir");
  await expect(
    components.getByRole("listitem").filter({ hasText: "Crème citron" }).locator(".ui-tag").first(),
  ).toHaveText("Gluten (blé)");
  await checkAndKeepScreen(page, { screen: "recipe-sheet", state: "allergens-detail-journey" });
  await detail.getByRole("button", { name: "Fermer" }).click();
  await expect(detail).toBeHidden();

  await page.goto(exampleStation.address(sheetOf(COOKIE_ID)));
  await partOf(page, "Allergènes").getByRole("button", { name: "Détail" }).click();
  const traces = page
    .getByRole("dialog", { name: "Allergènes" })
    .getByRole("list", { name: "Peut contenir, 1" });
  await expect(traces.getByRole("listitem").locator("b")).toHaveText(["Fruits à coque"]);
});

// The tab Étiquette of a recipe (CPT-26.9), on the example data: the tartelette, its citron vert
// not typed. Every word and figure the journey reads is the core's.

const labelOf = (id: string) => `/recettes/${id}/etiquette`;
const labelPartOf = (page: Page, title: string) =>
  page
    .locator(".recipe-label > .ui-section")
    .filter({ has: page.getByRole("heading", { name: title, exact: true }) });

test("CPT-26.9 AC1: the tartelette's tab says « 3 sur 14, tirés des composants » with what brings « Gluten (blé) », « Œufs » and « Lait », the seven values for 100 g and a piece, and in its inspector the label, « Incomplet » « Citron vert » with « Saisir » and « Ne contient pas » « 11, sous réserve de Citron vert »", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(sheetOf(TART_ID)));
  await page.getByRole("radio", { name: "Étiquette" }).click();
  await expect(page).toHaveURL(new RegExp(`${labelOf(TART_ID)}$`, "u"));

  const allergens = labelPartOf(page, "Allergènes");
  await expect(allergens.locator(".ui-section-meta")).toHaveText("3 sur 14, tirés des composants");
  await expect(allergens.getByRole("listitem")).toHaveText([
    "Gluten (blé)Crème citron, pâte sucrée, par farine T55",
    "ŒufsCrème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides",
    "LaitCrème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %",
  ]);
  const values = page.getByRole("table", { name: "Valeurs nutritionnelles" });
  await expect(values.locator("thead th")).toHaveText(["Pour 100 g", "Une pièce"]);
  await expect(values.locator("tbody tr")).toHaveCount(7);
  await expect(values.locator("tbody tr").first()).toHaveText("Énergie494 kcal494 kcal");

  const inspector = page.getByRole("region", { name: "Inspecteur de l'étiquette" });
  await expect(inspector.getByRole("heading")).toHaveText([
    "Étiquette produit",
    "Incomplet",
    "Ne contient pas",
  ]);
  await expect(inspector.locator(".ui-section-meta")).toHaveText([
    "70 × 42,3 mm",
    "11, sous réserve de Citron vert",
  ]);
  await expect(inspector.locator(".recipe-label-paper b").first()).toHaveText("Ingrédients : ");
  await expect(inspector.locator(".ui-line")).toHaveText([
    /^Citron vertallergènes et valeurs pas saisis\s*Saisir$/u,
  ]);
  await checkAndKeepScreen(page, { screen: "recipe", state: "label-journey" });
});

// The poster of the allergens of the tartelette printed and saved from its tab (CPT-26.10), on the
// example data: the journeys' shell reaches no printer, it writes each print into the folder
// `prints` of its data folder, named with its printer and its copies, and each PDF saved into
// `exports`, under the name the core offers.

test("CPT-26.10 AC5: « Imprimer » on the tartelette's tab with 2 copies prints its poster, one A4 page, and the sheet closes; « Enregistrer en PDF » saves it as « Allergènes, Tartelette citron meringuée.pdf »", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(labelOf(TART_ID)));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Tartelette citron meringuée");
  const printSheet = page.getByRole("dialog", { name: "Imprimer" });

  await page.getByRole("button", { name: "Imprimer", exact: true }).click();
  await expect(printSheet.getByRole("radio", { name: "Noir et blanc" })).toBeChecked();
  await expect(printSheet.locator(".ui-callout")).toHaveText(
    "Citron vert, allergènes pas saisis. L'affiche imprime les trois allergènes connus.",
  );
  await expect(printSheet.getByRole("combobox", { name: "Imprimante" })).toHaveText(
    "Imprimante du bureau",
  );
  await printSheet.getByRole("button", { name: "Une copie de plus" }).click();
  await checkAndKeepScreen(page, { screen: "recipe", state: "label-print-poster-journey" });
  await printSheet.getByRole("button", { name: "Imprimer", exact: true }).click();
  await expect(printSheet).toBeHidden();

  const prints = join(exampleStation.dataFolder, "prints");
  await expect
    .poll(() => readdir(prints))
    .toEqual(["Allergènes, Tartelette citron meringuée (Imprimante du bureau, 2 copies).pdf"]);
  const pages = await pagesOfAPdf(
    page,
    await readFile(join(prints, (await readdir(prints))[0] ?? "")),
    { screen: "recipe-poster", state: "journey" },
  );
  expect(pages).toHaveLength(1);
  for (const said of ["Tartelette citron meringuée", "Gluten (blé)", "Œufs", "Lait"]) {
    expect(pages[0]).toContain(said);
  }
  expect(pages[0]).not.toContain("Ne contient pas");

  await page.getByRole("button", { name: "Imprimer", exact: true }).click();
  await printSheet.getByRole("button", { name: "Enregistrer en PDF" }).click();
  await expect(printSheet).toBeHidden();
  await expect
    .poll(() => readdir(join(exampleStation.dataFolder, "exports")))
    .toEqual(["Allergènes, Tartelette citron meringuée.pdf"]);
});
