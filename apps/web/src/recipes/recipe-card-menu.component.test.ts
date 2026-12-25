import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { ShownRecipeSheet } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, callsHandedBackTo, failCommand } from "../testing/command-answers.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { TART_PRINTED_SHEET_IN_BLACK_AND_WHITE } from "../testing/printed-sheets-answered-by-the-core.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { answerTheRecipes, type ListedRecipes } from "../testing/recipes-answered.ts";
import { aRecipeTile } from "../testing/recipe-tile-builder.ts";
import { checkScreen, expect, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional tea room of the mockup (Prune A's right click on a recipe card): the
// core is the test's, in the stage. The menu is the native one of the desktop shell, which the
// stage does not draw: what it offers is held by src-tauri/tests/menu.rs, and the window is told
// the item chosen by its id, as the shell tells it (src-tauri/src/desktop.rs).
const MESSAGE = "An example of a message.";
const CHANGE_FAILED =
  "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.";

const TARTS = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c1")
  .named("Tartes et flans")
  .coloured("gold")
  .build();
const BISCUITS = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c2")
  .named("Biscuits")
  .coloured("amber")
  .build();
const TART_ID = "00000000-0000-4000-8000-000000000701";
const TART_NAME = "Tartelette citron meringuée";
const TART_TILE = aRecipeTile()
  .withId(TART_ID)
  .named(TART_NAME)
  .withIcon("tartelette")
  .ofBatch("12 pièces")
  .costing("3,74 €", "/ pièce")
  .build();
const RECIPES: ListedRecipes = {
  lines: [{ category: TARTS, countShown: "1 recette", recipes: [TART_TILE] }],
  count: 1,
  countShown: "1 recette",
  toLookAtShown: null,
  keptShown: null,
  sidebar: {
    toLookAtShown: "0",
    categories: [
      { category: TARTS, countShown: "1" },
      { category: BISCUITS, countShown: "0" },
    ],
  },
};
const TART = aRecipe().withId(TART_ID).named(TART_NAME).inCategory(TARTS).build();
const SHEET: ShownRecipeSheet = {
  id: TART_ID,
  name: TART_NAME,
  categoryId: TARTS.id,
  icon: "tartelette",
  batchShown: "12 pièces",
  facts: [{ kind: "batch", value: "12", said: "pièces" }],
  bases: [],
  basesShown: "0 recette",
  ingredients: [],
  ingredientsShown: "0 ingrédient",
  steps: [],
  stepTotals: null,
  allergens: {
    countShown: "aucun sur 14",
    contained: [],
    traces: [],
    noneShown: "Ne contient aucun des 14, ni trace.",
    toType: [],
  },
  values: { state: "none", shown: "aucune" },
  dayShown: "30 nov. 2026",
  venueName: null,
  printAvailable: true,
};

const card = (page: Page) => page.getByRole("link", { name: new RegExp(TART_NAME, "u") });

/** Opens the list, then right-clicks the tart, the shell answering that its menu is shown. */
async function rightClickTheTart(page: Page, state: string) {
  answerTheRecipes(page, RECIPES);
  const shown = answerCommand(page, {
    command: "openRecipeCardMenu",
    arguments: [
      {
        categories: [
          { id: TARTS.id, name: TARTS.name },
          { id: BISCUITS.id, name: BISCUITS.name },
        ],
        categoryId: TARTS.id,
      },
    ],
    answer: null,
  });
  await openScreen(page, { screen: Screen.RecipesList, state });
  await card(page).click({ button: "right" });
  await expect.poll(() => shown.length).toBe(1);
}

test("CPT-25.27 AC3: a right click on a recipe card asks the shell for its native menu with the categories, the recipe's own given, and Ouvrir opens its page", async ({
  page,
}) => {
  await rightClickTheTart(page, "right-click");

  answerTheRecipePage(page, {
    recipe: TART,
    cost: aRecipeCost().of(TART).build(),
    categories: [TARTS, BISCUITS],
  });
  await chooseInTheMenu(page, "recipe-card:open");

  await expect(page).toHaveURL(new RegExp(`${generatePath(Path.Recipe, { id: TART_ID })}$`, "u"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART_NAME);
});

test("CPT-25.27 AC3, CPT-26.13: Fiche technique opens the sheet, and Imprimer la fiche opens it with its sheet « Imprimer » on « Fiche technique », once", async ({
  page,
}) => {
  await rightClickTheTart(page, "right-click-print");
  answerCommand(page, { command: "readRecipeSheet", arguments: [TART_ID], answer: SHEET });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [TARTS, BISCUITS] },
  });
  answerCommand(page, {
    command: "listPrinters",
    arguments: [],
    answer: [{ name: "Imprimante du bureau", isDefault: true }],
  });
  const written = answerCommand(page, {
    command: "writePrintedSheet",
    arguments: [TART_ID, "black_and_white"],
    answer: TART_PRINTED_SHEET_IN_BLACK_AND_WHITE,
  });
  const printSheet = page.getByRole("dialog", { name: "Imprimer" });

  await chooseInTheMenu(page, "recipe-card:print");

  const sheet = generatePath(Path.RecipeSheet, { id: TART_ID });
  await expect(page).toHaveURL(new RegExp(`${sheet}$`, "u"));
  await expect(printSheet.getByRole("radio", { name: "Fiche technique" })).toBeChecked();
  await expect(printSheet.locator(".print-sheet-paper img")).toBeVisible();
  await printSheet.getByRole("button", { name: "Annuler" }).click();
  await expect(printSheet).toBeHidden();

  await page.goBack();
  await card(page).click({ button: "right" });
  await chooseInTheMenu(page, "recipe-card:sheet");
  await expect(page).toHaveURL(new RegExp(`${sheet}$`, "u"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(TART_NAME);
  await expect(printSheet).toBeHidden();
  expect(written).toHaveLength(1);
});

test("CPT-25.27 AC3: Changer de catégorie moves the recipe and reads the list again; a change refused is said above the cards", async ({
  page,
}) => {
  await rightClickTheTart(page, "right-click-category");
  const read = await callsHandedBackTo(page, "list_recipes");
  const moved = answerCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { categoryId: BISCUITS.id }],
    answer: aRecipe().withId(TART_ID).named(TART_NAME).inCategory(BISCUITS).build(),
  });

  await chooseInTheMenu(page, `recipe-card:category:${BISCUITS.id}`);

  await expect.poll(() => moved.length).toBe(1);
  await expect.poll(() => callsHandedBackTo(page, "list_recipes")).toBeGreaterThan(read);
  // The category the recipe is in already sends nothing.
  await card(page).click({ button: "right" });
  await chooseInTheMenu(page, `recipe-card:category:${TARTS.id}`);
  expect(moved).toHaveLength(1);

  failCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { categoryId: BISCUITS.id }],
    refusal: { kind: "database", message: MESSAGE },
  });
  await card(page).click({ button: "right" });
  await chooseInTheMenu(page, `recipe-card:category:${BISCUITS.id}`);
  await expect(page.getByRole("alert")).toHaveText(
    `La recette «\u202f${TART_NAME}\u202f» n'a pas changé de catégorie. ${CHANGE_FAILED}`,
  );
  await checkScreen(page);
});

test("CPT-25.27 AC3: Supprimer hides the card behind the banner of its deletion, sent at once", async ({
  page,
}) => {
  await rightClickTheTart(page, "right-click-delete");
  answerCommand(page, {
    command: "readRecipeUses",
    arguments: [TART_ID],
    answer: { uses: [], usesShown: "" },
  });
  const deleted = answerCommand(page, {
    command: "deleteRecipe",
    arguments: [TART_ID],
    answer: null,
  });

  await chooseInTheMenu(page, "recipe-card:delete");
  await expect.poll(() => deleted.length).toBe(1);

  await expect(page.getByRole("status").filter({ hasText: "Annuler" })).toContainText(
    `Recette supprimée : ${TART_NAME}.`,
  );
  await expect(card(page)).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-25.27 AC3: on the content elsewhere WebKit's menu does not show, but in a field", async ({
  page,
}) => {
  answerTheRecipes(page, RECIPES);
  await openScreen(page, { screen: Screen.RecipesList, state: "right-click-elsewhere" });

  /** Whether a right click on the element is left to the browser's menu. */
  const isLeftToTheBrowser = (selector: string) =>
    page
      .locator(selector)
      .first()
      .evaluate((element) =>
        element.dispatchEvent(
          new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2 }),
        ),
      );

  expect(await isLeftToTheBrowser("h1")).toBe(false);
  expect(await isLeftToTheBrowser("nav")).toBe(false);
  expect(await isLeftToTheBrowser('input[type="search"]')).toBe(true);
});
