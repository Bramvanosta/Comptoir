import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type {
  Category,
  CategoryChange,
  CategoryCreation,
  FoundIcon,
  RecipeChange,
  RecipeOnItsPage,
  TileOfARecipe,
} from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { boxOf, roomAcross } from "../testing/geometry.ts";
import { isWiderThanTheWindow, ONE_LONG_WORD, textBoxOf } from "../testing/long-word.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage, type RecipePageHeld } from "../testing/recipe-page-answered.ts";
import { answerTheRecipes } from "../testing/recipes-answered.ts";
import { aRecipeTile } from "../testing/recipe-tile-builder.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { withoutPointerEvents } from "../testing/without-pointer-events.ts";

// Examples, on the fictional tart and categories of the mockup (m1.html, view 3, the popover of
// the chip of the category): the core is the test's, in the stage.
const MESSAGE = "An example of a message.";

const TARTS = aCategory().build();
const BISCUITS = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c2")
  .named("Biscuits")
  .coloured("amber")
  .withIcon("cookie")
  .build();
const CHOUX = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c3")
  .named("Choux")
  .coloured("copper")
  .withIcon("croissant")
  .build();
const CATEGORIES = [TARTS, BISCUITS, CHOUX];

const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const TART = aRecipe().withId(TART_ID).inCategory(TARTS).build();
const COST = aRecipeCost().of(TART).build();
const THE_TART: RecipePageHeld = {
  recipe: TART,
  cost: COST,
  categories: CATEGORIES,
};

const PATH_OF_THE_TART = generatePath(Path.Recipe, { id: TART_ID });

/** The arguments of the choice of a category for the tart. */
const choiceOf = (category: Category): [string, RecipeChange] => [
  TART_ID,
  { categoryId: category.id },
];

/** Answers the choice of a category for the tart with the recipe given, from now on. */
const answerTheChoice = (page: Page, category: Category, recipe: RecipeOnItsPage) =>
  answerCommand(page, { command: "changeRecipe", arguments: choiceOf(category), answer: recipe });

/** Answers the cost of the tart read again, from now on. */
const answerTheCost = (page: Page) =>
  answerCommand(page, { command: "readRecipeCost", arguments: [TART_ID], answer: COST });

/**
 * What the core's search of the icons proposes for each name a test types for a new category: the
 * entremets for "Entremets", the croissant for "Viennoiseries", nothing for "biscuits", whose grid
 * keeps the first of its group.
 */
const PROPOSED_FOR_A_NAME: readonly (readonly [string, readonly FoundIcon[]])[] = [
  ["Entremets", [{ key: "entremets", name: "Entremets" }]],
  ["biscuits", []],
  ["Viennoiseries", [{ key: "croissant", name: "Croissant" }]],
];

async function openTheTart(page: Page, state: string, held = THE_TART): Promise<void> {
  answerTheRecipePage(page, held);
  for (const [name, icons] of PROPOSED_FOR_A_NAME) {
    answerCommand(page, {
      command: "searchIcons",
      arguments: [name],
      answer: { icons: [...icons] },
    });
  }
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: PATH_OF_THE_TART,
  });
}

/** The category in the subtitle, by the category it shows: its name says what it changes. */
const categoryChip = (page: Page, shown: string) =>
  page
    .locator(".ui-toolbar")
    .getByRole("button", { name: `Catégorie\u202f: ${shown}`, exact: true });
const popover = (page: Page) => page.getByRole("dialog", { name: "Catégorie de la recette" });
const choices = (page: Page) => popover(page).getByRole("list", { name: "Catégories" });
/** The choices of the list, without the handles and the buttons that rename. */
const choiceButtons = (page: Page) => choices(page).locator(".category-picker-choice");
const choice = (page: Page, name: string) =>
  choices(page).getByRole("button", { name, exact: true });

async function openThePopover(page: Page, chip: string): Promise<void> {
  await categoryChip(page, chip).click();
  await expect(popover(page)).toBeVisible();
}

test("CPT-07.13 AC1: the chip of the category opens the categories in their order, the recipe's marked", async ({
  page,
}) => {
  await openTheTart(page, "category");

  await openThePopover(page, "Tartes et flans");

  await expect(choiceButtons(page)).toHaveText(["Tartes et flans", "Biscuits", "Choux"]);
  await expect(choice(page, "Tartes et flans")).toHaveAttribute("aria-current", "true");
  await expect(choice(page, "Biscuits")).not.toHaveAttribute("aria-current");
  await expect(choice(page, "Choux")).not.toHaveAttribute("aria-current");
  await keepScreen(page);
});

test("CPT-23.17 AC3: in the window, a category named by one long word breaks it inside its choice, which keeps the width of the others", async ({
  page,
}) => {
  const long = aCategory()
    .withId("00000000-0000-4000-8000-0000000005c4")
    .named(ONE_LONG_WORD)
    .coloured("rose")
    .withIcon("cookie")
    .build();
  await openTheTart(page, "category-long-word", { ...THE_TART, categories: [...CATEGORIES, long] });

  await openThePopover(page, "Tartes et flans");

  const nameOf = (category: string) => choice(page, category).locator(".category-picker-name");
  const shortName = await textBoxOf(nameOf("Biscuits"));
  const longName = await textBoxOf(nameOf(ONE_LONG_WORD));
  expect(longName.overflows).toBe(false);
  expect(longName.height).toBeGreaterThan(shortName.height);
  const longChoice = await textBoxOf(choice(page, ONE_LONG_WORD));
  expect(longChoice.overflows).toBe(false);
  expect(longChoice.width).toBe((await textBoxOf(choice(page, "Biscuits"))).width);
  expect(await isWiderThanTheWindow(page)).toBe(false);
});

test("CPT-07.13 AC1: another category chosen is the recipe's: the header, its badge and the list of recipes show it under that category", async ({
  page,
}) => {
  await openTheTart(page, "category-chosen");
  const moved = { ...TART, categoryId: CHOUX.id };
  const sent = answerTheChoice(page, CHOUX, moved);
  const costs = answerTheCost(page);

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Choux").click();

  await expect(popover(page)).toBeHidden();
  await expect(categoryChip(page, "Choux")).toBeFocused();
  expect(sent).toHaveLength(1);
  await expect.poll(() => costs.length).toBe(1);
  // The badge of the toolbar is drawn in the colour of the category, with the recipe's own icon
  // (CPT-25.17).
  await expect(page.locator(".ui-toolbar > .ui-badge")).toHaveAttribute("data-colour", "copper");
  await expect(page.locator(".ui-toolbar > .ui-badge svg")).toHaveAttribute("data-icon", "tarte");

  answerTheRecipes(page, {
    lines: [
      {
        category: CHOUX,
        countShown: "1 recette",
        recipes: [aRecipeTile().withId(TART_ID).build()],
      },
    ],
    count: 1,
    countShown: "1 recette",
    toLookAtShown: null,
    keptShown: null,
    sidebar: {
      toLookAtShown: "0",
      categories: [{ category: CHOUX, countShown: "1" }],
    },
  });
  await page.getByRole("link", { name: "Recettes" }).click();
  await expect(
    page.getByRole("list", { name: "Choux" }).getByRole("link", { name: /^Tartelette/u }),
  ).toBeVisible();
  await expect(page.getByRole("list", { name: "Tartes et flans" })).toHaveCount(0);
});

test("CPT-07.13 AC1: a recipe in no category is put in one from its chip", async ({ page }) => {
  const loose = aRecipe().withId(TART_ID).build();
  await openTheTart(page, "category-first", { ...THE_TART, recipe: loose });
  const sent = answerTheChoice(page, BISCUITS, { ...loose, categoryId: BISCUITS.id });
  answerTheCost(page);

  await openThePopover(page, "Sans catégorie");
  await expect(choices(page).locator("[aria-current]")).toHaveCount(0);
  await choice(page, "Biscuits").click();

  await expect(categoryChip(page, "Biscuits")).toBeFocused();
  expect(sent).toHaveLength(1);
});

test("CPT-07.13 AC1: the category the recipe has, chosen again, sends nothing and closes the popover", async ({
  page,
}) => {
  await openTheTart(page, "category-kept");
  const sent = answerTheChoice(page, TARTS, TART);

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Tartes et flans").click();

  await expect(popover(page)).toBeHidden();
  await expect(categoryChip(page, "Tartes et flans")).toBeFocused();
  expect(sent).toHaveLength(0);
});

test("CPT-07.13 AC1: a second choice made while the first is under way is not sent", async ({
  page,
}) => {
  await openTheTart(page, "category-twice");
  const held = answerCommandOnceReleased(page, {
    command: "changeRecipe",
    arguments: choiceOf(BISCUITS),
    answer: { ...TART, categoryId: BISCUITS.id },
  });
  const second = answerTheChoice(page, CHOUX, { ...TART, categoryId: CHOUX.id });
  answerTheCost(page);

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Biscuits").click();
  await expect.poll(() => held.received.length).toBe(1);
  await choice(page, "Choux").click();
  held.release();

  await expect(categoryChip(page, "Biscuits")).toBeFocused();
  expect(held.received).toHaveLength(1);
  expect(second).toHaveLength(0);
});

test("CPT-07.13 AC1: a category gone meanwhile is said in the popover, which stays open, and the recipe keeps its own", async ({
  page,
}) => {
  await openTheTart(page, "category-gone");
  failCommand(page, {
    command: "changeRecipe",
    arguments: choiceOf(CHOUX),
    refusal: { kind: "unknown_category", message: MESSAGE },
  });

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Choux").click();

  await expect(popover(page).locator(".category-picker-refusal")).toHaveText(
    "Cette catégorie n'existe plus : recharge la page pour voir les autres.",
  );
  await expect(choice(page, "Tartes et flans")).toHaveAttribute("aria-current", "true");
  await keepScreen(page);
});

test("CPT-07.13 AC1: a choice that does not reach the core is said in the popover", async ({
  page,
}) => {
  await openTheTart(page, "category-unreachable");
  failToReachCommand(page, { command: "changeRecipe", arguments: choiceOf(BISCUITS) });

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Biscuits").click();

  await expect(popover(page).locator(".category-picker-refusal")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
});

const ENTREMETS = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c4")
  .named("Entremets")
  .coloured("rose")
  .withIcon("entremets")
  .build();
const MACARONS = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c5")
  .named("Macarons")
  .coloured("lavender")
  .withIcon("candy")
  .build();
/** What the form creates of Entremets, rose with the entremets of the catalogue. */
const ENTREMETS_CREATED: CategoryCreation = {
  name: "Entremets",
  colour: "rose",
  icon: "entremets",
};
/**
 * What the form creates of a name typed alone: the first hue and the first icon of the grid, the
 * one the core proposes first for the name, the first of the group for a name it proposes nothing.
 */
const createdNamed = (name: string, icon = "tartelette"): CategoryCreation => ({
  name,
  colour: "gold",
  icon,
});

/** Answers the creation given with the category given, from now on. */
const answerTheCreation = (page: Page, creation: CategoryCreation, category: Category) =>
  answerCommand(page, { command: "createCategory", arguments: [creation], answer: category });

/** Answers the categories read again after a creation, from now on. */
const answerTheCategories = (page: Page, categories: readonly Category[]) =>
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [...categories] },
  });

/** Answers the change of a category with the category given, from now on. */
const answerTheRename = (
  page: Page,
  category: Category,
  change: CategoryChange,
  answer: Category,
) => answerCommand(page, { command: "changeCategory", arguments: [category.id, change], answer });

/** Answers the move of a category to a position with the order given, from now on. */
const answerTheMove = (
  page: Page,
  category: Category,
  position: number,
  order: readonly Category[],
) =>
  answerCommand(page, {
    command: "moveCategory",
    arguments: [category.id, { position }],
    answer: { categories: [...order] },
  });

/** Opens the list of recipes from the navigation, the core holding the categories given. */
// The recipe of each category of the list, by the id of its category.
const RECIPE_OF = new Map([
  [TARTS.id, aRecipeTile().withId(TART_ID).build()],
  [
    BISCUITS.id,
    aRecipeTile().withId("00000000-0000-4000-8000-0000000007a2").named("Sablé breton").build(),
  ],
  [
    CHOUX.id,
    aRecipeTile().withId("00000000-0000-4000-8000-0000000007a3").named("Paris-brest").build(),
  ],
]);

/** The recipe of the list in a category, each its own. */
function recipeIn(category: Category): TileOfARecipe {
  const shown = RECIPE_OF.get(category.id);
  if (shown === undefined) {
    throw new Error(`The list holds no recipe in the category ${category.name}.`);
  }
  return shown;
}

async function openTheList(
  page: Page,
  categories: readonly [Category, Category, Category],
): Promise<void> {
  // As the core lists them and writes them: the categories in the order given, each with its recipe.
  answerTheRecipes(page, {
    lines: categories.map((category) => ({
      category,
      countShown: "1 recette",
      recipes: [recipeIn(category)],
    })),
    count: 3,
    countShown: "3 recettes",
    toLookAtShown: null,
    keptShown: null,
    sidebar: {
      toLookAtShown: "0",
      categories: categories.map((category) => ({ category, countShown: "1" })),
    },
  });
  await page.getByRole("link", { name: "Recettes" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
}

const lineHeadings = (page: Page) => page.getByRole("heading", { level: 2 });

const newName = (page: Page) => popover(page).getByRole("textbox", { name: "Nom", exact: true });
const create = (page: Page) => popover(page).getByRole("button", { name: "Créer", exact: true });
const handle = (page: Page, name: string) =>
  choices(page).getByRole("button", { name: `Déplacer ${name}`, exact: true });
const renameButton = (page: Page, name: string) =>
  choices(page).getByRole("button", { name: `Renommer ${name}`, exact: true });
const nameInPlace = (page: Page, name: string) =>
  choices(page).getByRole("textbox", { name: `Nouveau nom de ${name}`, exact: true });

test("CPT-07.13 AC2: a name, a colour and an icon chosen, Créer makes a category, last of the order, then the recipe's", async ({
  page,
}) => {
  await openTheTart(page, "category-created");
  const creation = answerCommandOnceReleased(page, {
    command: "createCategory",
    arguments: [ENTREMETS_CREATED],
    answer: ENTREMETS,
  });
  const recipeChange = answerTheChoice(page, ENTREMETS, { ...TART, categoryId: ENTREMETS.id });
  answerTheCost(page);
  // Another category was created meanwhile, elsewhere: the order is the one the core reads.
  const reread = answerTheCategories(page, [...CATEGORIES, MACARONS, ENTREMETS]);

  await openThePopover(page, "Tartes et flans");
  // The first hue and the first icon of the grid, in the order of the mockup, to begin with.
  await expect(popover(page).getByRole("radio", { name: "Or" })).toBeChecked();
  await expect(popover(page).getByRole("radio", { name: "Tartelette" })).toBeChecked();
  await newName(page).fill("Entremets");
  // The icon the core proposes first for the name is chosen until one is by hand (CPT-25.24).
  await expect(popover(page).getByRole("radio", { name: "Entremets" })).toBeChecked();
  await popover(page).getByRole("radio", { name: "Rose" }).check();
  await popover(page).getByRole("radio", { name: "Tartelette" }).check();
  await popover(page).getByRole("radio", { name: "Entremets" }).check();
  await keepScreen(page);
  await create(page).click();

  await expect.poll(() => creation.received.length).toBe(1);
  // The recipe is changed once the category exists, never before.
  expect(recipeChange).toHaveLength(0);
  creation.release();

  await expect(categoryChip(page, "Entremets")).toBeFocused();
  expect(reread).toHaveLength(1);
  expect(creation.received).toHaveLength(1);
  expect(recipeChange).toHaveLength(1);
  // The category was created, read again, then given to the recipe, in that order: after the
  // categories the page read when it opened.
  expect(
    commandsCalledBy(page).filter((command) =>
      ["create_category", "list_categories", "change_recipe"].includes(command),
    ),
  ).toEqual(["list_categories", "create_category", "list_categories", "change_recipe"]);
  await openThePopover(page, "Entremets");
  await expect(choiceButtons(page)).toHaveText([
    "Tartes et flans",
    "Biscuits",
    "Choux",
    "Macarons",
    "Entremets",
  ]);
  await expect(choice(page, "Entremets")).toHaveAttribute("aria-current", "true");
});

test("CPT-07.13 AC4: a name another category has is said beside the field, and nothing else is sent", async ({
  page,
}) => {
  await openTheTart(page, "category-name-used");
  const creation = failCommand(page, {
    command: "createCategory",
    arguments: [createdNamed("biscuits")],
    refusal: {
      kind: "category_name_already_used",
      message: MESSAGE,
      data: { category: { id: BISCUITS.id, name: "Biscuits" } },
    },
  });

  await openThePopover(page, "Tartes et flans");
  await newName(page).fill("biscuits");
  await create(page).click();

  await expect(newName(page)).toHaveAccessibleDescription(
    "Ce nom est déjà celui de la catégorie « Biscuits ».",
  );
  await expect(newName(page)).toHaveValue("biscuits");
  expect(creation).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("change_recipe");
  await keepScreen(page);
});

test("CPT-07.25: a name another category has, the core naming none, is said beside the field without a name", async ({
  page,
}) => {
  await openTheTart(page, "category-name-used-by-another");
  failCommand(page, {
    command: "createCategory",
    arguments: [createdNamed("biscuits")],
    refusal: { kind: "category_name_already_used", message: MESSAGE, data: {} },
  });

  await openThePopover(page, "Tartes et flans");
  await newName(page).fill("biscuits");
  await create(page).click();

  await expect(newName(page)).toHaveAccessibleDescription(
    "Ce nom est déjà celui d'une autre catégorie.",
  );
  expect(commandsCalledBy(page)).not.toContain("change_recipe");
});

test("CPT-07.13 AC4, CPT-23.9: an empty name, sent as typed, is refused by the core as empty and said beside the field", async ({
  page,
}) => {
  await openTheTart(page, "category-name-missing");
  const refused = failCommand(page, {
    command: "createCategory",
    arguments: [createdNamed("")],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "name", reason: "empty" },
    },
  });

  await openThePopover(page, "Tartes et flans");
  await create(page).click();

  await expect(newName(page)).toHaveAccessibleDescription("Écris le nom de la catégorie.");
  expect(refused).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("change_recipe");
});

test("CPT-07.13 AC3: a category renamed in place keeps its new name, and the list of recipes follows it", async ({
  page,
}) => {
  await openTheTart(page, "category-renamed");
  const renamed = { ...BISCUITS, name: "Sablés" };
  const sent = answerTheRename(page, BISCUITS, { name: "Sablés" }, renamed);

  await openThePopover(page, "Tartes et flans");
  await renameButton(page, "Biscuits").click();
  await expect(nameInPlace(page, "Biscuits")).toBeFocused();
  await nameInPlace(page, "Biscuits").fill("Sablés");
  await nameInPlace(page, "Biscuits").press("Enter");

  await expect(renameButton(page, "Sablés")).toBeFocused();
  await expect(choice(page, "Sablés")).toBeVisible();
  // Answered only for the name of the biscuits.
  expect(sent).toHaveLength(1);

  await page.keyboard.press("Escape");
  await openTheList(page, [TARTS, renamed, CHOUX]);
  await expect(lineHeadings(page)).toHaveText([/^Tartes et flans/u, /^Sablés/u, /^Choux/u]);
});

test("CPT-07.13 AC3: the chip follows the new name of the recipe's category", async ({ page }) => {
  await openTheTart(page, "category-chip-renamed");
  answerTheRename(page, TARTS, { name: "Tartes" }, { ...TARTS, name: "Tartes" });

  await openThePopover(page, "Tartes et flans");
  await renameButton(page, "Tartes et flans").click();
  await nameInPlace(page, "Tartes et flans").fill("Tartes");
  await nameInPlace(page, "Tartes et flans").press("Enter");
  await expect(renameButton(page, "Tartes")).toBeFocused();
  await page.keyboard.press("Escape");

  await expect(categoryChip(page, "Tartes")).toBeFocused();
});

test("CPT-07.13 AC4: a new name another category has is said beside the field in place", async ({
  page,
}) => {
  await openTheTart(page, "category-rename-used");
  failCommand(page, {
    command: "changeCategory",
    arguments: [BISCUITS.id, { name: "choux" }],
    refusal: {
      kind: "category_name_already_used",
      message: MESSAGE,
      data: { category: { id: CHOUX.id, name: "Choux" } },
    },
  });

  await openThePopover(page, "Tartes et flans");
  await renameButton(page, "Biscuits").click();
  await nameInPlace(page, "Biscuits").fill("choux");
  await nameInPlace(page, "Biscuits").press("Enter");

  await expect(nameInPlace(page, "Biscuits")).toHaveAccessibleDescription(
    "Ce nom est déjà celui de la catégorie « Choux ».",
  );
  await expect(nameInPlace(page, "Biscuits")).toBeFocused();
});

test("CPT-07.13 AC3: Escape in the name typed in place puts it back, sends nothing, and gives the focus back to the button that renames", async ({
  page,
}) => {
  await openTheTart(page, "category-rename-cancelled");
  const sent = answerTheRename(page, BISCUITS, { name: "Sablés" }, { ...BISCUITS, name: "Sablés" });

  await openThePopover(page, "Tartes et flans");
  await renameButton(page, "Biscuits").click();
  await nameInPlace(page, "Biscuits").fill("Sablés");
  await nameInPlace(page, "Biscuits").press("Escape");

  await expect(renameButton(page, "Biscuits")).toBeFocused();
  await expect(choice(page, "Biscuits")).toBeVisible();
  expect(sent).toHaveLength(0);
});

test("CPT-07.13 AC3: a category moved from the keyboard, up twice, is sent one move after the other, and the list of recipes follows the new order", async ({
  page,
}) => {
  await openTheTart(page, "category-moved");
  const first = answerCommandOnceReleased(page, {
    command: "moveCategory",
    arguments: [CHOUX.id, { position: 2 }],
    answer: { categories: [TARTS, CHOUX, BISCUITS] },
  });

  await openThePopover(page, "Tartes et flans");
  await handle(page, "Choux").focus();
  await expect(handle(page, "Choux")).toHaveAccessibleDescription(
    "Flèche haut ou bas pour la déplacer d'une place.",
  );
  await page.keyboard.press("ArrowUp");
  await expect.poll(() => first.received.length).toBe(1);
  await page.keyboard.press("ArrowUp");
  const second = answerTheMove(page, CHOUX, 1, [CHOUX, TARTS, BISCUITS]);
  expect(second).toHaveLength(0);
  first.release();

  await expect.poll(() => second.length).toBe(1);
  expect(first.received).toHaveLength(1);
  await expect(choiceButtons(page)).toHaveText(["Choux", "Tartes et flans", "Biscuits"]);
  await expect(handle(page, "Choux")).toBeFocused();
  await expect(popover(page).getByText("Choux, place 1 sur 3")).toBeAttached();

  await page.keyboard.press("Escape");
  await openTheList(page, [CHOUX, TARTS, BISCUITS]);
  await expect(lineHeadings(page)).toHaveText([/^Choux/u, /^Tartes et flans/u, /^Biscuits/u]);
});

test("CPT-07.13 AC3: the first category does not go up, nor the last down: nothing is sent", async ({
  page,
}) => {
  await openTheTart(page, "category-not-moved");

  await openThePopover(page, "Tartes et flans");
  await handle(page, "Tartes et flans").press("ArrowUp");
  await handle(page, "Choux").press("ArrowDown");

  await expect(handle(page, "Choux")).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("move_category");
});

test("CPT-07.13 AC3: a category dragged by its handle onto the first row goes first", async ({
  page,
}) => {
  await openTheTart(page, "category-dragged");
  const sent = answerTheMove(page, CHOUX, 1, [CHOUX, TARTS, BISCUITS]);

  await openThePopover(page, "Tartes et flans");
  const target = await handle(page, "Tartes et flans").boundingBox();
  const from = await handle(page, "Choux").boundingBox();
  if (target === null || from === null) {
    throw new Error("The handles are not drawn.");
  }
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(target.x + target.width / 2, target.y + 2, { steps: 5 });
  await page.mouse.up();

  // Answered only for the choux, to the first place.
  await expect.poll(() => sent.length).toBe(1);
  await expect(choiceButtons(page)).toHaveText(["Choux", "Tartes et flans", "Biscuits"]);
});

test("High Sierra: without pointer events, a category dragged by its handle with the mouse onto the first row goes first", async ({
  page,
}) => {
  await withoutPointerEvents(page);
  await openTheTart(page, "category-dragged");
  const sent = answerTheMove(page, CHOUX, 1, [CHOUX, TARTS, BISCUITS]);

  await openThePopover(page, "Tartes et flans");
  const target = await handle(page, "Tartes et flans").boundingBox();
  const from = await handle(page, "Choux").boundingBox();
  if (target === null || from === null) {
    throw new Error("The handles are not drawn.");
  }
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(target.x + target.width / 2, target.y + 2, { steps: 5 });
  await page.mouse.up();

  await expect.poll(() => sent.length).toBe(1);
  await expect(choiceButtons(page)).toHaveText(["Choux", "Tartes et flans", "Biscuits"]);
});

const liveRegions = (page: Page) => popover(page).locator("[aria-live='polite']");
const refusal = (page: Page) => popover(page).locator(".category-picker-refusal");

test("CPT-07.13 AC1: the chip says what it changes, and opening it puts the focus on the recipe's choice, so that an arrow moves nothing", async ({
  page,
}) => {
  await openTheTart(page, "category-focus");

  await expect(categoryChip(page, "Tartes et flans")).toHaveText("Tartes et flans");
  await categoryChip(page, "Tartes et flans").focus();
  await page.keyboard.press("Enter");
  await expect(choice(page, "Tartes et flans")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");

  await expect(categoryChip(page, "Tartes et flans")).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("move_category");
  expect(commandsCalledBy(page)).not.toContain("change_recipe");
});

test("CPT-07.13 AC1: for a recipe in no category, opening the chip puts the focus on the first choice", async ({
  page,
}) => {
  const loose = aRecipe().withId(TART_ID).build();
  await openTheTart(page, "category-focus-first", { ...THE_TART, recipe: loose });

  await openThePopover(page, "Sans catégorie");

  await expect(choice(page, "Tartes et flans")).toBeFocused();
});

test("CPT-07.13 AC1: a refusal said in the popover is gone when it opens again", async ({
  page,
}) => {
  await openTheTart(page, "category-refusal-cleared");
  failToReachCommand(page, { command: "changeRecipe", arguments: choiceOf(BISCUITS) });

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Biscuits").click();
  await expect(refusal(page)).not.toBeEmpty();
  await page.keyboard.press("Escape");
  await openThePopover(page, "Tartes et flans");

  await expect(refusal(page)).toBeEmpty();
});

test("CPT-07.13 AC2: a category created whose recipe change fails says it exists but is not the recipe's", async ({
  page,
}) => {
  await openTheTart(page, "category-created-not-chosen");
  answerTheCreation(page, createdNamed("Entremets", "entremets"), ENTREMETS);
  answerTheCategories(page, [...CATEGORIES, ENTREMETS]);
  failCommand(page, {
    command: "changeRecipe",
    arguments: choiceOf(ENTREMETS),
    refusal: { kind: "database", message: MESSAGE },
  });

  await openThePopover(page, "Tartes et flans");
  await newName(page).fill("Entremets");
  await create(page).click();

  await expect(refusal(page)).toHaveText(
    "La catégorie « Entremets » est créée, mais la recette n'a pas pu y être mise. Choisis-la dans la liste pour réessayer.",
  );
  await expect(choiceButtons(page)).toHaveText([
    "Tartes et flans",
    "Biscuits",
    "Choux",
    "Entremets",
  ]);
  await expect(choice(page, "Tartes et flans")).toHaveAttribute("aria-current", "true");
  await expect(newName(page)).toHaveValue("");
});

test("CPT-07.13 AC2: the choice that follows a creation waits for a choice under way, and is sent after it", async ({
  page,
}) => {
  await openTheTart(page, "category-created-after-a-choice");
  const first = answerCommandOnceReleased(page, {
    command: "changeRecipe",
    arguments: choiceOf(BISCUITS),
    answer: { ...TART, categoryId: BISCUITS.id },
  });
  answerTheCost(page);

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Biscuits").click();
  await expect.poll(() => first.received.length).toBe(1);
  const creation = answerTheCreation(page, createdNamed("Entremets", "entremets"), ENTREMETS);
  answerTheCategories(page, [...CATEGORIES, ENTREMETS]);
  const second = answerTheChoice(page, ENTREMETS, { ...TART, categoryId: ENTREMETS.id });
  await newName(page).fill("Entremets");
  await create(page).click();
  // The creation has started: its button says so, and nothing has been sent yet.
  await expect(
    popover(page).getByRole("button", { name: "Création en cours", exact: true }),
  ).toHaveAttribute("aria-busy", "true");
  expect(creation).toHaveLength(0);
  first.release();

  await expect(categoryChip(page, "Entremets")).toBeVisible();
  expect(creation).toHaveLength(1);
  expect(second).toHaveLength(1);
});

test("CPT-07.13 AC2: Escape in a name being typed for a new category keeps it, and the popover stays open", async ({
  page,
}) => {
  await openTheTart(page, "category-new-name-kept");

  await openThePopover(page, "Tartes et flans");
  await newName(page).fill("Entremets");
  await newName(page).press("Escape");

  await expect(newName(page)).toBeFocused();
  await expect(newName(page)).toHaveValue("Entremets");
});

test("CPT-07.13 AC3: a move waits for a rename under way, and the list holds both", async ({
  page,
}) => {
  await openTheTart(page, "category-rename-then-move");
  const renamed = { ...BISCUITS, name: "Sablés" };
  const rename = answerCommandOnceReleased(page, {
    command: "changeCategory",
    arguments: [BISCUITS.id, { name: "Sablés" }],
    answer: renamed,
  });
  const moves = answerTheMove(page, CHOUX, 2, [TARTS, CHOUX, renamed]);

  await openThePopover(page, "Tartes et flans");
  await renameButton(page, "Biscuits").click();
  await nameInPlace(page, "Biscuits").fill("Sablés");
  await nameInPlace(page, "Biscuits").press("Enter");
  await expect.poll(() => rename.received.length).toBe(1);
  await handle(page, "Choux").press("ArrowUp");
  expect(moves).toHaveLength(0);
  rename.release();

  await expect(choiceButtons(page)).toHaveText(["Tartes et flans", "Choux", "Sablés"]);
  expect(moves).toHaveLength(1);
});

test("CPT-07.13 AC3: a move asked while a category is created is judged on the order the core reads after it", async ({
  page,
}) => {
  await openTheTart(page, "category-create-then-move");
  const creation = answerCommandOnceReleased(page, {
    command: "createCategory",
    arguments: [createdNamed("Entremets", "entremets")],
    answer: ENTREMETS,
  });
  answerTheCategories(page, [...CATEGORIES, ENTREMETS]);
  answerTheChoice(page, ENTREMETS, { ...TART, categoryId: ENTREMETS.id });
  answerTheCost(page);
  const moves = answerTheMove(page, CHOUX, 4, [TARTS, BISCUITS, ENTREMETS, CHOUX]);

  await openThePopover(page, "Tartes et flans");
  await newName(page).fill("Entremets");
  await create(page).click();
  await expect.poll(() => creation.received.length).toBe(1);
  // Choux is last until the creation is answered: one place down is then the fourth.
  await handle(page, "Choux").press("ArrowDown");
  creation.release();

  // Answered only for the fourth place.
  await expect.poll(() => moves.length).toBe(1);
});

test("CPT-07.13 AC3: Up on the first and Down on the last say it can go no further, in a live region", async ({
  page,
}) => {
  await openTheTart(page, "category-at-the-edges");

  await openThePopover(page, "Tartes et flans");
  await handle(page, "Tartes et flans").press("ArrowUp");
  await expect(
    liveRegions(page).filter({ hasText: "Tartes et flans est déjà la première." }),
  ).toHaveCount(1);
  await handle(page, "Choux").press("ArrowDown");
  await expect(liveRegions(page).filter({ hasText: "Choux est déjà la dernière." })).toHaveCount(1);

  expect(commandsCalledBy(page)).not.toContain("move_category");
});

test("CPT-07.13 AC3: the place a category moved to is said in a live region", async ({ page }) => {
  await openTheTart(page, "category-move-said");
  answerTheMove(page, CHOUX, 2, [TARTS, CHOUX, BISCUITS]);

  await openThePopover(page, "Tartes et flans");
  await handle(page, "Choux").press("ArrowUp");

  await expect(liveRegions(page).filter({ hasText: "Choux, place 2 sur 3" })).toHaveCount(1);
  await expect(handle(page, "Choux")).toBeFocused();
});

test("CPT-07.13 AC3: a move refused or not answered is said, and the order stays", async ({
  page,
}) => {
  await openTheTart(page, "category-move-refused");
  failCommand(page, {
    command: "moveCategory",
    arguments: [CHOUX.id, { position: 2 }],
    refusal: { kind: "unknown_category", message: MESSAGE },
  });

  await openThePopover(page, "Tartes et flans");
  await handle(page, "Choux").press("ArrowUp");
  await expect(refusal(page)).toHaveText(
    "Cette catégorie n'existe plus : recharge la page pour voir les autres.",
  );
  failToReachCommand(page, { command: "moveCategory", arguments: [BISCUITS.id, { position: 1 }] });
  await handle(page, "Biscuits").press("ArrowUp");

  await expect(refusal(page)).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(choiceButtons(page)).toHaveText(["Tartes et flans", "Biscuits", "Choux"]);
});

test("CPT-07.13 AC3: a drag starts from the main button of the pointer only", async ({ page }) => {
  await openTheTart(page, "category-not-dragged");

  await openThePopover(page, "Tartes et flans");
  const target = await handle(page, "Tartes et flans").boundingBox();
  const from = await handle(page, "Choux").boundingBox();
  if (target === null || from === null) {
    throw new Error("The handles are not drawn.");
  }
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down({ button: "middle" });
  await page.mouse.move(target.x + target.width / 2, target.y + 2, { steps: 5 });
  await page.mouse.up({ button: "middle" });

  await expect(choiceButtons(page)).toHaveText(["Tartes et flans", "Biscuits", "Choux"]);
  expect(commandsCalledBy(page)).not.toContain("move_category");
});

test("CPT-07.13 AC4, CPT-23.9: an empty name in place, sent as typed, is refused by the core as empty and said beside the field", async ({
  page,
}) => {
  await openTheTart(page, "category-rename-empty");
  const refused = failCommand(page, {
    command: "changeCategory",
    arguments: [BISCUITS.id, { name: " " }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "name", reason: "empty" },
    },
  });

  await openThePopover(page, "Tartes et flans");
  await renameButton(page, "Biscuits").click();
  await nameInPlace(page, "Biscuits").fill(" ");
  await nameInPlace(page, "Biscuits").press("Enter");

  await expect(nameInPlace(page, "Biscuits")).toHaveAccessibleDescription(
    "Écris le nom de la catégorie.",
  );
  expect(refused).toHaveLength(1);
});

const VIENNOISERIES = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c6")
  .named("Viennoiseries")
  .coloured("amber")
  .withIcon("croissant")
  .build();

/**
 * Answers the sidebar from now on, as the core counts it once the tart is in the category given:
 * every category in the order given, the tart's counting it.
 */
function answerTheSidebar(page: Page, categories: readonly Category[], tartIn: Category): void {
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: {
        toLookAtShown: "0",
        categories: categories.map((category) => ({
          category,
          countShown: category.id === tartIn.id ? "1" : "0",
        })),
      },
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
}

/** The entry of a category in the sidebar, by its name. */
const sidebarEntry = (page: Page, name: string) =>
  page.getByRole("navigation").getByRole("link", { name: new RegExp(`^${name}`, "u") });

test("CPT-25.18 AC3: a category created with one of the eight hues and an icon of the catalogue is kept by the core, and the chip of the toolbar and the sidebar show it", async ({
  page,
}) => {
  await openTheTart(page, "category-new");
  const creation = answerTheCreation(
    page,
    { name: "Viennoiseries", colour: "amber", icon: "croissant" },
    VIENNOISERIES,
  );
  const withIt = [...CATEGORIES, VIENNOISERIES];
  answerTheCategories(page, withIt);
  const choice = answerTheChoice(page, VIENNOISERIES, { ...TART, categoryId: VIENNOISERIES.id });
  answerTheCost(page);
  answerTheSidebar(page, withIt, VIENNOISERIES);

  await openThePopover(page, "Tartes et flans");
  const hues = popover(page).getByRole("group", { name: "Couleur" }).getByRole("radio");
  await expect(hues).toHaveCount(8);
  const icons = popover(page).getByRole("group", { name: "Icône" }).getByRole("radio");
  await expect(icons.first()).toHaveAccessibleName("Tartelette");
  await expect(icons).toHaveCount(7);
  await newName(page).fill("Viennoiseries");
  await popover(page).getByRole("radio", { name: "Ambre" }).check();
  // The core proposes the croissant for the name: first in the grid, and chosen.
  await expect(icons.first()).toHaveAccessibleName("Croissant");
  await expect(icons.first()).toBeChecked();
  // The icon chosen is filled with the hue chosen.
  await expect(popover(page).locator(".category-creation-icon[data-colour]")).toHaveAttribute(
    "data-colour",
    "amber",
  );
  await keepScreen(page);
  await create(page).click();

  await expect(categoryChip(page, "Viennoiseries")).toBeFocused();
  expect(creation).toHaveLength(1);
  expect(choice).toHaveLength(1);
  const chipBadge = categoryChip(page, "Viennoiseries").locator(".ui-badge");
  await expect(chipBadge).toHaveAttribute("data-colour", "amber");
  await expect(chipBadge.locator("svg")).toHaveAttribute("data-icon", "croissant");
  await expect(sidebarEntry(page, "Viennoiseries")).toHaveAttribute("aria-current", "page");
});

test("CPT-25.18 AC3: another category chosen is kept by the core, and the chip of the toolbar and the sidebar show it", async ({
  page,
}) => {
  await openTheTart(page, "category-chosen-shown");
  const sent = answerTheChoice(page, CHOUX, { ...TART, categoryId: CHOUX.id });
  answerTheCost(page);
  answerTheSidebar(page, CATEGORIES, CHOUX);

  await openThePopover(page, "Tartes et flans");
  await choice(page, "Choux").click();

  await expect(categoryChip(page, "Choux")).toBeFocused();
  expect(sent).toHaveLength(1);
  await expect(categoryChip(page, "Choux").locator(".ui-badge")).toHaveAttribute(
    "data-colour",
    "copper",
  );
  await expect(sidebarEntry(page, "Choux")).toHaveAttribute("aria-current", "page");
  await expect(sidebarEntry(page, "Tartes et flans")).not.toHaveAttribute("aria-current");
});

test("CPT-25.18 AC3: the recipe's category renamed is kept by the core, and the chip of the toolbar and the sidebar show its new name", async ({
  page,
}) => {
  await openTheTart(page, "category-renamed-shown");
  const tarts = { ...TARTS, name: "Tartes fines" };
  const sent = answerTheRename(page, TARTS, { name: "Tartes fines" }, tarts);
  answerTheSidebar(page, [tarts, BISCUITS, CHOUX], tarts);

  await openThePopover(page, "Tartes et flans");
  await renameButton(page, "Tartes et flans").click();
  await nameInPlace(page, "Tartes et flans").fill("Tartes fines");
  await nameInPlace(page, "Tartes et flans").press("Enter");

  await expect(choice(page, "Tartes fines")).toBeVisible();
  expect(sent).toHaveLength(1);
  await page.keyboard.press("Escape");
  await expect(categoryChip(page, "Tartes fines")).toBeVisible();
  await expect(sidebarEntry(page, "Tartes fines")).toHaveAttribute("aria-current", "page");
});

test("Recette rc.5, entries 21 and 22: the categories are the rows of a menu, and a new category offers seven icons of its name and the whole catalogue in a popover of its own behind its last button", async ({
  page,
}) => {
  await openTheTart(page, "category-catalogue");

  await openThePopover(page, "Tartes et flans");
  // A row of 24, as a menu's, in the blue of the system under the pointer.
  const row = choices(page).getByRole("listitem").nth(1);
  expect((await boxOf(row)).height).toBe(24);
  await row.hover();
  await expect(row).toHaveCSS("background-color", "rgb(10, 104, 216)");
  await expect(renameButton(page, "Biscuits")).toHaveCSS("opacity", "1");
  await expect(renameButton(page, "Choux")).toHaveCSS("opacity", "0");

  // The labels on the left of the name, the hues and the icons.
  await expect(popover(page).getByText("Nouvelle catégorie", { exact: true })).toBeVisible();
  expect(await roomAcross(popover(page).getByText("Nom", { exact: true }), newName(page))).toBe(8);

  const icons = popover(page).getByRole("group", { name: "Icône" }).getByRole("radio");
  await expect(icons).toHaveCount(7);
  const every = popover(page).getByRole("button", { name: "Toutes les icônes" });
  // Recette rc.6: "…" is a cell of the row as an icon is, its points centred in it.
  const [cell, button, points, icon] = await Promise.all([
    boxOf(popover(page).locator(".category-creation-option[data-every]")),
    boxOf(every),
    boxOf(every.locator("svg")),
    boxOf(popover(page).locator(".category-creation-icon").first()),
  ]);
  const middle = ({
    x,
    y,
    width,
    height,
  }: {
    x: number;
    y: number;
    width: number;
    height: number;
  }) => [x + width / 2, y + height / 2];
  expect([button.width, button.height]).toEqual([icon.width, icon.height]);
  expect(middle(button)).toEqual(middle(cell));
  for (const [axis, value] of middle(points).entries()) {
    expect(Math.abs(value - (middle(button)[axis] ?? 0))).toBeLessThanOrEqual(0.5);
  }
  await every.click();
  const ofTheCatalogue = page.getByRole("dialog", { name: "Toutes les icônes" });
  const catalogue = ofTheCatalogue.getByRole("listbox", { name: "Icônes" });
  // Recette rc.6: the whole catalogue by its groups, as the popover of a recipe's icon.
  await expect(catalogue.getByRole("group")).toHaveCount(9);
  await expect(catalogue.getByRole("option")).toHaveCount(183);
  await expect(
    ofTheCatalogue.getByRole("toolbar", { name: "Groupes d'icônes" }).getByRole("button"),
  ).toHaveCount(9);
  await expect(ofTheCatalogue.getByRole("combobox", { name: "Chercher une icône" })).toBeFocused();
  // Its own popover, beside the one of the category, which stays open.
  expect(await popover(page).locator("[role=listbox]").count()).toBe(0);
  await expect(popover(page)).toBeVisible();
  await keepScreen(page);

  // An icon of the catalogue chosen: first of the row and chosen, the catalogue closed.
  await ofTheCatalogue.getByRole("button", { name: "Thé et boissons" }).click();
  await catalogue.getByRole("option", { name: "Thé en feuilles" }).click();
  await expect(ofTheCatalogue).toHaveCount(0);
  await expect(popover(page)).toBeVisible();
  await expect(icons.first()).toHaveAccessibleName("Thé en feuilles");
  await expect(icons.first()).toBeChecked();
  await expect(icons).toHaveCount(7);
  await expect(every).toBeFocused();

  // Escape in the catalogue closes it alone: the popover stays open.
  await every.click();
  await ofTheCatalogue.getByRole("combobox", { name: "Chercher une icône" }).press("Escape");
  await expect(ofTheCatalogue).toHaveCount(0);
  await expect(every).toBeFocused();
  await expect(popover(page)).toBeVisible();
});
