import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journey of a change of the unit an article is dosed in on the example data (CPT-6): Citron
// jaune, dosed in grams and weighing 125 g a piece, is dosed in pieces from "Se dose en" in its
// conversions; the sheet says that its offer and its lines convert as typed, the change is made,
// the banner says what followed, and Annuler gives the article back its grams. Every sentence the
// journey reads is the core's.

const mainOf = (page: Page) => page.getByRole("main");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
const articleRow = (page: Page, name: string) =>
  mainOf(page)
    .getByRole("table", { name: "Articles" })
    .locator("tbody tr")
    .filter({ has: page.getByText(name, { exact: true }) });
const chip = (page: Page, name: string) =>
  inspectorOf(page).getByRole("button", { name, exact: true }).and(page.locator("[aria-haspopup]"));
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

test("CPT-6: Citron jaune is dosed in pieces from its conversions, everything converting as typed, and Annuler gives it back its grams, as the core writes the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats"));
  await articleRow(page, "Citron jaune").click();
  await chip(page, "En grammes").click();

  await page.getByRole("radio", { name: "Pièces", exact: true }).click();

  const sheet = page.getByRole("dialog", { name: "Doser Citron jaune en pièces" });
  await expect(sheet).toContainText("Ce qui se convertit reste tel que tu l'as saisi.");
  await expect(sheet.getByRole("textbox", { name: "Poids d'une pièce", exact: true })).toHaveValue(
    "125",
  );
  await expect(sheet.getByRole("group", { name: "Offres" })).toContainText("se convertit");
  await expect(sheet).toContainText("Aucun coût ne change");
  await checkAndKeepScreen(page, { screen: "article-offers", state: "dose-journey" });
  await sheet.getByRole("button", { name: "Doser en pièces", exact: true }).click();

  await expect(sheet).toHaveCount(0);
  await expect(banner(page)).toContainText("Citron jaune se dose en pièces.");
  await expect(chip(page, "En pièces")).toBeVisible();

  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(chip(page, "En grammes")).toBeVisible();
});
