import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journeys of the deletion of an article on the example data (acceptance of 0.3.0-rc.1): an
// article the journey creates with its first offer, which no recipe uses, is deleted with it once
// the sheet asked it, then brought back with its offer by the banner (CPT-10); the butter, which
// recipes use, is kept, and the sheet names them as tags that open them (CPT-9). Every count the
// journeys read is the core's.

const mainOf = (page: Page) => page.getByRole("main");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
const articleRow = (page: Page, name: string) =>
  mainOf(page)
    .getByRole("table", { name: "Articles" })
    .locator("tbody tr")
    .filter({ has: page.getByText(name, { exact: true }) });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const nameOfTheArticle = (page: Page) =>
  inspectorOf(page).getByRole("textbox", { name: "Nom de l'article" });
const deleteTheArticle = async (page: Page): Promise<void> => {
  await page.getByRole("button", { name: "Autres actions", exact: true }).click();
  await page.getByRole("menuitem", { name: "Supprimer l'article" }).click();
};

/** Creates "Crème fraîche exemple" with its first offer, a pot of 1 kg at Laiterie exemple. */
async function createTheCream(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Nouvel article" }).click();
  const sheet = page.getByRole("dialog", { name: "Nouvel article" });
  await sheet.getByRole("textbox", { name: "Nom", exact: true }).fill("Crème fraîche exemple");
  await sheet.getByRole("combobox", { name: "Fournisseur" }).click();
  await page.getByRole("option", { name: "Laiterie exemple" }).click();
  await sheet.getByRole("textbox", { name: "Format", exact: true }).fill("1");
  await sheet.getByRole("combobox", { name: "Unité du format" }).click();
  await page.getByRole("option", { name: "kg", exact: true }).click();
  await sheet.getByRole("textbox", { name: "Contenant", exact: true }).fill("pot");
  await sheet.getByRole("textbox", { name: "Prix HT", exact: true }).fill("4,80");
  await sheet.getByRole("button", { name: "Créer l'article" }).click();
  await expect(nameOfTheArticle(page)).toHaveValue("Crème fraîche exemple");
}

test("CPT-10: an article with its offer and no recipe is deleted with it once the sheet asked it, and Annuler brings both back, as the core writes the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats"));
  await createTheCream(page);
  await expect(inspectorOf(page).locator(".offer-card-name")).toHaveText(["Laiterie exemple"]);

  await deleteTheArticle(page);

  const sheet = page.getByRole("alertdialog", { name: "Supprimer Crème fraîche exemple ?" });
  await expect(sheet).toHaveAccessibleDescription("Son offre sera supprimée aussi.");
  await checkAndKeepScreen(page, { screen: "articles-list", state: "deletion-asked-journey" });
  await sheet.getByRole("button", { name: "Supprimer" }).click();

  await expect(banner(page)).toContainText("Article supprimé : Crème fraîche exemple.");
  await expect(articleRow(page, "Crème fraîche exemple")).toHaveCount(0);

  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(articleRow(page, "Crème fraîche exemple")).toHaveCount(1);
  await articleRow(page, "Crème fraîche exemple").click();
  await expect(nameOfTheArticle(page)).toHaveValue("Crème fraîche exemple");
  const offer = inspectorOf(page).locator(".offer-card");
  await expect(offer).toHaveCount(1);
  await expect(offer).toContainText("Laiterie exemple");
  await expect(offer.locator(".ui-rate")).toHaveText("Retenue");
});

test("CPT-9: Beurre doux 82 %, which six recipes use, is kept: the sheet says what to do and names them as tags, the one pressed opening its recipe, as the core writes the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats"));
  await articleRow(page, "Beurre doux 82 %").click();
  await expect(nameOfTheArticle(page)).toHaveValue("Beurre doux 82 %");

  await deleteTheArticle(page);

  const sheet = page.getByRole("alertdialog", {
    name: "Beurre doux 82 % ne peut pas être supprimé",
  });
  await expect(sheet).toHaveAccessibleDescription(
    "Ces 6 recettes l'utilisent. Retire-le de ces recettes, ou remplace-le, puis supprime-le.",
  );
  await expect(sheet.getByRole("link")).toHaveCount(6);
  await checkAndKeepScreen(page, { screen: "articles-list", state: "deletion-refused-journey" });

  await sheet.getByRole("link", { name: "Tartelette citron meringuée" }).click();

  await expect(sheet).toHaveCount(0);
  await expect(page).toHaveURL(/\/recettes\/[0-9a-f-]+$/u);
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron meringuée",
  );
});
