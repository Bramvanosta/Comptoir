import type { Page } from "@playwright/test";
import { failToReachCommand } from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART } from "../testing/counted-parts.ts";
import { answerTheReadingOff } from "../testing/recipes-answered.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// The stage adds a fixture screen of each area to the screens of the application.
const ENTRIES_OF_THE_DESKTOP = ["Recettes", "Achats", "Rentabilité", "Prévisionnel", "Activité"];

/**
 * Refuses the command of the list of recipes as Tauri refuses one: it calls the core since
 * CPT-07.24. Its "Nouvelle recette" asks whether the reading of a photo is on (CPT-24.8).
 */
function recipesNotReached(page: Page): void {
  answerTheReadingOff(page);
  failToReachCommand(page, {
    command: "listRecipes",
    arguments: [{ search: "", toLookAt: false, categoryId: null }, null, COUNTING_EVERY_PART],
  });
}

const navigationOf = (page: Page) => page.getByRole("navigation", { name: "Navigation" });

test("CPT-18.1 AC2: in the desktop runtime, the frame shows the entries of the areas and the name of the product, and the list of recipes its state of data not loaded", async ({
  page,
}) => {
  recipesNotReached(page);
  await openScreen(page, {
    screen: Screen.DesktopRecipes,
    state: "not-loaded",
  });

  const navigation = navigationOf(page);
  await expect(navigation.getByRole("link")).toHaveText(ENTRIES_OF_THE_DESKTOP);
  await expect(navigation.getByText("Comptoir", { exact: true })).toBeVisible();
  await expect(page.getByRole("alert").getByRole("heading")).toHaveText(
    "Les recettes n'ont pas pu être chargées",
  );
  await keepScreen(page);
});

test("CPT-18.1 AC2: in the desktop runtime, a screen of Purchasing whose command meets no answer shows its state of data not loaded and the application keeps working", async ({
  page,
}) => {
  // Purchasing calls the core since CPT-06.18: its command is refused as Tauri refuses one.
  failToReachCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
  });
  recipesNotReached(page);
  await openScreen(page, {
    screen: Screen.DesktopRecipes,
    state: "navigation",
  });

  await navigationOf(page).getByRole("link", { name: "Achats" }).click();
  await expect(page.getByRole("alert")).toHaveText("Les articles n'ont pas pu être chargés.");
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(page.getByRole("alert")).toHaveText("Les articles n'ont pas pu être chargés.");
  await navigationOf(page).getByRole("link", { name: "Recettes" }).click();
  await expect(page.getByRole("alert").getByRole("heading")).toHaveText(
    "Les recettes n'ont pas pu être chargées",
  );
});
