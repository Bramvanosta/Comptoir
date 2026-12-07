import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { ScreenAction, ShownRecipeSheet } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { answerTheAppliancesScreen } from "../testing/appliances-of-the-example.ts";
import { anArticle } from "../testing/article-builder.ts";
import { answerTheArticle } from "../testing/article-page-answered.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerTheChannelsScreen, MARCHE } from "../testing/channels-of-the-mockup.ts";
import { answerCommand } from "../testing/command-answers.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { thePricesOfAnOffer } from "../testing/offer-prices-builder.ts";
import { aRecipe, aStep } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { answerTheRecipes, type ListedRecipes } from "../testing/recipes-answered.ts";
import { aShownOffer } from "../testing/shown-offer-builder.ts";
import { aRecipeTile } from "../testing/recipe-tile-builder.ts";
import { checkScreen, expect, openScreen, Screen, test } from "../testing/stage.ts";
import { CHANNEL_MENU_ITEM, MenuItem } from "./menu-items.ts";

// Examples, on the fictional tart of the mockups: the core is the test's, in the stage, and the
// native menus are the desktop shell's, which tells the window the item chosen by its id
// (src-tauri/src/menu.rs, held by src-tauri/tests/menu.rs). The stage answers every call of
// `enable_menu_items`; a test that reads what a screen told answers the call it expects after it.

const TARTS = aCategory().build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const PATH_OF_THE_TART = generatePath(Path.Recipe, { id: TART_ID });
const SHEET_OF_THE_TART = generatePath(Path.RecipeSheet, { id: TART_ID });
const TART = aRecipe()
  .withId(TART_ID)
  .inCategory(TARTS)
  .withIngredient(
    { id: "00000000-0000-4000-8000-0000000006a2", name: "Beurre doux", unit: "gram" },
    ["20", "gram", "g"],
  )
  .withSteps([aStep("01", "1", "Abaisser la pâte sucrée à 2,5 mm.")], null)
  .build();

const TART_TILE = aRecipeTile()
  .withId(TART_ID)
  .named("Tartelette citron meringuée")
  .ofBatch("12 pièces")
  .costing("0,77 €", "/ pièce")
  .build();
const WITH_THE_TART: ListedRecipes = {
  lines: [{ category: TARTS, countShown: "1 recette", recipes: [TART_TILE] }],
  count: 1,
  countShown: "1 recette",
  toLookAtShown: null,
  keptShown: null,
  sidebar: {
    toLookAtShown: "0",
    categories: [{ category: TARTS, countShown: "1" }],
  },
};

const SHEET: ShownRecipeSheet = {
  id: TART_ID,
  name: "Tartelette citron meringuée",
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
  dayShown: "30 nov. 2026",
  venueName: null,
  printAvailable: true,
};

/** Answers the items a screen says apply, from now on; returns the arguments of each call. */
const answerTheItemsApplying = (page: Page, applying: readonly ScreenAction[]) =>
  answerCommand(page, { command: "enableMenuItems", arguments: [[...applying]], answer: null });

/** Counts the prints of the page instead of opening them: a test never opens a dialog of printing. */
async function countThePrints(page: Page): Promise<void> {
  await page.addInitScript(() => {
    let printed = 0;
    window.print = () => {
      printed += 1;
      document.body.dataset.printed = String(printed);
    };
  });
}

/** Answers the sheet of the tart, from now on. */
function answerTheSheet(page: Page): void {
  answerCommand(page, { command: "readRecipeSheet", arguments: [TART_ID], answer: SHEET });
}

async function openTheTart(page: Page, state: string): Promise<void> {
  answerTheRecipePage(page, {
    recipe: TART,
    cost: aRecipeCost().of(TART).build(),
    categories: [TARTS],
  });
  answerCommand(page, {
    command: "listComponentProposals",
    arguments: [TART_ID, ""],
    answer: {
      proposals: [],
      everyShown: "0",
      recipesShown: "0",
      ingredientsShown: "0",
      proposalsShown: "0 proposition",
    },
  });
  await openScreen(page, { screen: Screen.RecipeEditing, state, path: PATH_OF_THE_TART });
}

test("CPT-25.27 AC2: a recipe in editing tells the shell that the items of a recipe apply, and each does what its button does", async ({
  page,
}) => {
  const told = answerTheItemsApplying(page, [
    "print_sheet",
    "add_component",
    "add_step",
    "duplicate",
    "delete",
    "sheet_or_editing",
  ]);
  await openTheTart(page, "menu-items");
  await expect.poll(() => told.length).toBeGreaterThan(0);

  // Ajouter une étape (⇧⌘E): the field of a new step.
  await chooseInTheMenu(page, MenuItem.AddStep);
  await expect(page.getByRole("textbox", { name: "Ajouter une étape" })).toBeFocused();

  // Ajouter un composant (⇧⌘A): the search of the adder, as its row at rest opens it.
  await chooseInTheMenu(page, MenuItem.AddComponent);
  await expect(
    page.getByRole("combobox", { name: "Ajouter un article ou une recette" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");

  // Fiche technique ou édition (⌘E): the other mode, whose items apply in their turn.
  const onTheSheet = answerTheItemsApplying(page, ["print_sheet", "sheet_or_editing"]);
  answerTheSheet(page);
  await chooseInTheMenu(page, MenuItem.SheetOrEditing);
  await expect(page).toHaveURL(new RegExp(`${SHEET_OF_THE_TART}$`, "u"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Tartelette citron meringuée");
  await expect.poll(() => onTheSheet.length).toBeGreaterThan(0);
  await checkScreen(page);
});

test("CPT-25.27 AC2: Imprimer la fiche technique… prints the sheet, from the sheet as from the editing, once", async ({
  page,
}) => {
  await countThePrints(page);
  await openTheTart(page, "menu-print");
  answerTheSheet(page);

  await chooseInTheMenu(page, MenuItem.PrintSheet);

  await expect(page).toHaveURL(new RegExp(`${SHEET_OF_THE_TART}$`, "u"));
  await expect(page.locator("body")).toHaveAttribute("data-printed", "1");
  await chooseInTheMenu(page, MenuItem.PrintSheet);
  await expect(page.locator("body")).toHaveAttribute("data-printed", "2");
  // Back to the editing and forward again, the sheet does not print a third time.
  await page.goBack();
  await expect(page).toHaveURL(new RegExp(`${PATH_OF_THE_TART}$`, "u"));
  await page.goForward();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Tartelette citron meringuée");
  await expect(page.locator("body")).toHaveAttribute("data-printed", "2");
});

test("CPT-25.27 AC2: Supprimer (⌘⌫) does what « Supprimer la recette » of the menu « … » does", async ({
  page,
}) => {
  await openTheTart(page, "menu-delete");
  answerCommand(page, {
    command: "readRecipeUses",
    arguments: [TART_ID],
    answer: { uses: [], usesShown: "" },
  });
  answerTheRecipes(page, WITH_THE_TART);

  await chooseInTheMenu(page, MenuItem.Delete);

  await expect(page).toHaveURL(/\/$/u);
  await expect(page.getByRole("status").filter({ hasText: "Annuler" })).toContainText(
    "Recette supprimée",
  );
});

test("CPT-25.27 AC2: the list of recipes says Rechercher applies and brings the focus to its field; a screen with none says no item applies", async ({
  page,
}) => {
  answerTheRecipes(page, WITH_THE_TART);
  const told = answerTheItemsApplying(page, ["search"]);
  await openScreen(page, { screen: Screen.RecipesList, state: "menu-search" });
  await expect.poll(() => told.length).toBeGreaterThan(0);

  await chooseInTheMenu(page, MenuItem.Search);
  await expect(page.getByRole("searchbox", { name: "Chercher une recette" })).toBeFocused();

  // An item no screen does here is left alone.
  await chooseInTheMenu(page, MenuItem.AddStep);
  await expect(page).toHaveURL(/\/$/u);

  // Activité opens the journal, where no item that waits for a screen applies.
  answerCommand(page, {
    command: "listActors",
    arguments: [],
    answer: { actors: [], countShown: "0" },
  });
  answerCommand(page, {
    command: "listChanges",
    arguments: [{}],
    answer: { days: [], next: null, addedShown: null },
  });
  const none = answerTheItemsApplying(page, []);
  await chooseInTheMenu(page, MenuItem.Activity);
  await expect(page).toHaveURL(/\/activite$/u);
  await expect.poll(() => none.length).toBeGreaterThan(0);
  await checkScreen(page);
});

test("CPT-25.27 AC2: an article says Saisir un nouveau prix… and Supprimer apply, and Saisir un nouveau prix… brings the focus to the amount", async ({
  page,
}) => {
  const butter = anArticle().build();
  answerTheArticle(page, {
    article: butter,
    offers: [aShownOffer().build()],
    prices: thePricesOfAnOffer().build(),
  });
  const told = answerTheItemsApplying(page, ["enter_new_price", "delete", "search"]);
  await openScreen(page, {
    screen: Screen.ArticlePrices,
    state: "menu-price",
    path: generatePath(Path.Article, { id: butter.id }),
  });
  await expect.poll(() => told.length).toBeGreaterThan(0);

  await chooseInTheMenu(page, MenuItem.EnterNewPrice);

  await expect(page.getByRole("textbox", { name: "Nouveau prix HT" })).toBeFocused();
});

test("CPT-14.8 AC4: Avec la main d'oeuvre and a channel of Marge sur le canal, chosen in Présentation, change the preferences as the button does", async ({
  page,
}) => {
  const MARKET_ID = "00000000-0000-4000-8000-000000009703";
  answerTheRecipes(page, WITH_THE_TART);
  await openScreen(page, { screen: Screen.RecipesList, state: "menu-labour" });
  const labourButton = page.getByRole("button", { name: "Main d'oeuvre" });
  await expect(labourButton).toHaveAttribute("aria-pressed", "true");

  // Avec la main d'oeuvre (⇧⌘L), checked while labour counts: chosen, labour is left out.
  const leftOut = answerCommand(page, {
    command: "chooseLabour",
    arguments: ["left_out"],
    answer: { labour: "left_out", channelId: null },
  });
  // The list is read again on each choice, as the core writes it then.
  answerTheRecipes(page, WITH_THE_TART, undefined, { channelId: null, labour: "left_out" });
  answerTheRecipes(page, WITH_THE_TART, undefined, { channelId: MARKET_ID, labour: "included" });
  await chooseInTheMenu(page, MenuItem.Labour);
  await expect(labourButton).toHaveAttribute("aria-pressed", "false");
  expect(leftOut).toHaveLength(1);

  // Chosen again, labour counts again.
  const included = answerCommand(page, {
    command: "chooseLabour",
    arguments: ["included"],
    answer: { labour: "included", channelId: null },
  });
  await chooseInTheMenu(page, MenuItem.Labour);
  await expect(labourButton).toHaveAttribute("aria-pressed", "true");
  expect(included).toHaveLength(1);

  // Marché under Marge sur le canal: the channel chosen, as the pop-up chooses it.
  const market = answerCommand(page, {
    command: "chooseChannel",
    arguments: [MARKET_ID],
    answer: { labour: "included", channelId: MARKET_ID },
  });
  await chooseInTheMenu(page, `${CHANNEL_MENU_ITEM}${MARKET_ID}`);
  await expect.poll(() => market.length).toBe(1);
  await checkScreen(page);
});

test("CPT-12.6 AC3: Rentabilité (⌘3), chosen in Présentation from any screen, opens Canaux, its first entry", async ({
  page,
}) => {
  // Canaux first, so that the sidebar of the screens that come before it is theirs.
  answerTheChannelsScreen(page);
  // The list is read on Marché, the channel the station keeps.
  answerTheRecipes(page, WITH_THE_TART, undefined, { channelId: MARCHE.id, labour: "included" });
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.RecipesList, state: "menu-profitability" });

  await chooseInTheMenu(page, MenuItem.Profitability);

  await expect(page).toHaveURL(/\/rentabilite\/canaux$/u);
  await expect(page.getByRole("main").getByRole("heading", { level: 1 })).toHaveText("Canaux");
  await expect(
    page.getByRole("navigation", { name: "Navigation" }).getByRole("link", { name: "Canaux" }),
  ).toHaveAttribute("aria-current", "page");

  // From an entry of Rentabilité, the item opens Canaux again.
  await page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link", { name: "Appareils" })
    .click();
  await expect(page).toHaveURL(/\/rentabilite\/appareils$/u);
  await chooseInTheMenu(page, MenuItem.Profitability);
  await expect(page).toHaveURL(/\/rentabilite\/canaux$/u);
  await checkScreen(page);
});
