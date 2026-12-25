import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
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
