import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { ComponentOnItsPage, DeletedKind, Recipe } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  callsHandedBackTo,
  commandsCalledBy,
  failCommand,
} from "../testing/command-answers.ts";
import { aRecipe, aStep } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage, type RecipePageHeld } from "../testing/recipe-page-answered.ts";
import { answerTheRecipes, type ListedRecipes } from "../testing/recipes-answered.ts";
import { aRecipeTile } from "../testing/recipe-tile-builder.ts";
import { BARE_FIXTURE_PATH } from "../testing/stage/fixture-paths.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional tart of the mockup (m1.html, view 3, the menu "…"; the banner is
// described under the mockup, not drawn): the core is the test's, in the stage, and the clock of the page is the test's, so that "however late" is an hour it runs.
const MESSAGE = "An example of a message.";
const AN_HOUR = 3_600_000;

const TARTS = aCategory().build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const COPY_ID = "00000000-0000-4000-8000-0000000007a2";
const BUTTER = {
  id: "00000000-0000-4000-8000-0000000006a2",
  name: "Beurre doux",
  unit: "gram",
} as const;
const LIME = {
  id: "00000000-0000-4000-8000-0000000006a3",
  name: "Citron vert",
  unit: "piece",
} as const;
const ROLL = aStep("01", "1", "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles.", {
  workingTime: ["15", "15 min"],
});
const FILL = aStep("02", "2", "Garnir chaque fond à ras bord de crème citron.");

const tart = (): ReturnType<typeof aRecipe> =>
  aRecipe()
    .withId(TART_ID)
    .inCategory(TARTS)
    .withIngredient(BUTTER, ["20", "gram", "g"], { note: "pour les moules" })
    .withIngredient(LIME, ["1", "piece", "pièce"], { lossValue: "60", canNudgeDown: false })
    .counting("2");
const TART = tart().withSteps([ROLL, FILL], "15 min de travail").build();
const THE_TART: RecipePageHeld = {
  recipe: TART,
  cost: aRecipeCost().of(TART).build(),
  categories: [TARTS],
};
/** The line of the tart at a place, from 0. */
function lineAt(place: number): ComponentOnItsPage {
  const line = TART.components[place];
  if (line === undefined) {
    throw new Error(`The tart has no line at ${place}.`);
  }
  return line;
}
const BUTTER_LINE = lineAt(0);
const LIME_LINE = lineAt(1);

const PATH_OF_THE_TART = generatePath(Path.Recipe, { id: TART_ID });

// The tart as the list of the recipes shows it, alone in its category, then without it.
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
const WITHOUT_THE_TART: ListedRecipes = {
  lines: [],
  count: 0,
  countShown: "0 recette",
  toLookAtShown: null,
  keptShown: null,
  sidebar: {
    toLookAtShown: "0",
    categories: [{ category: TARTS, countShown: "0" }],
  },
};

async function openTheTart(page: Page, state: string): Promise<void> {
  answerTheRecipePage(page, THE_TART);
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: PATH_OF_THE_TART,
  });
}

/** Takes the clock of the page in the hands of the test, stopped, before the page opens. */
async function holdTheClock(page: Page): Promise<void> {
  await page.clock.install();
}

const menuButton = (page: Page) => page.getByRole("button", { name: "Autres actions" });
const entry = (page: Page, name: string) => page.getByRole("menuitem", { name });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const undo = (page: Page) => page.getByRole("button", { name: "Annuler", exact: true });
const close = (page: Page) => page.getByRole("button", { name: "Fermer", exact: true });
/** The lines of the components, without the row that adds one, last. */
const lines = (page: Page) =>
  page
    .getByRole("region", { name: /^Composants/u })
    .locator("li.ui-row:not([data-add], [data-sunken])");
const binOfLine = (page: Page, name: string) =>
  page.getByRole("button", { name: `Retirer ${name} de la recette` });
const numbers = (page: Page) =>
  page.getByRole("list", { name: "Étapes de la recette" }).locator(".ui-step-number");
const binOfStep = (page: Page, number: string) =>
  page.getByRole("button", { name: `Supprimer l'étape ${number}`, exact: true });
const removals = (page: Page, command: string) =>
  commandsCalledBy(page).filter((called) => called === command);

const answerTheLineRemoval = (page: Page, id: string) =>
  answerCommand(page, { command: "removeComponent", arguments: [TART_ID, id], answer: null });
const answerTheStepRemoval = (page: Page, id: string, kept: readonly (typeof ROLL)[]) =>
  answerCommand(page, {
    command: "removeStep",
    arguments: [TART_ID, id],
    answer: { steps: [...kept] },
  });
const answerTheUndo = (page: Page, kind: DeletedKind, id: string) =>
  answerCommand(page, { command: "undoDeletion", arguments: [{ kind, id }], answer: null });

test("CPT-07.12, CPT-25.17: the menu of the recipe sits on the right of its toolbar, with Dupliquer and Supprimer la recette, without an ellipsis, and their keys", async ({
  page,
}) => {
  await openTheTart(page, "menu");

  await menuButton(page).click();

  const entries = page.getByRole("menu", { name: "Autres actions" }).getByRole("menuitem");
  await expect(entries).toHaveText(["Dupliquer⌘D", "Supprimer la recette⌘⌫"]);
  await expect(entries.nth(1)).toHaveAccessibleName("Supprimer la recette");
  // Last of the actions of the toolbar, 16 points from its right edge (CPT-25.6).
  const toolbar = await page.locator(".ui-toolbar").boundingBox();
  const button = await menuButton(page).boundingBox();
  expect((button?.x ?? 0) + (button?.width ?? 0)).toBeCloseTo(
    (toolbar?.x ?? 0) + (toolbar?.width ?? 0) - 16,
    0,
  );
  await keepScreen(page);
});

const NAME_OF_THE_COPY = "Tartelette citron meringuée (copie)";

/** Answers the duplication of the tart with its copy, which has no line, and the page of the copy. */
function answerTheCopy(page: Page): readonly unknown[] {
  // What the command answers, the copy as a recipe is read: the page then reads it as it shows it.
  const copy: Recipe = {
    id: COPY_ID,
    name: NAME_OF_THE_COPY,
    yield: { value: { numerator: "12", denominator: "1" }, unit: "piece" },
    yieldNoun: "pièces",
    categoryId: TARTS.id,
    icon: "tarte",
    pieceWeightAfterBaking: null,
    withoutNutritionValues: false,
    components: [],
    steps: [],
    stepTotals: { workingTime: 0, applianceTimes: [], restingTime: 0 },
  };
  const duplicated = answerCommand(page, {
    command: "duplicateRecipe",
    arguments: [TART_ID],
    answer: copy,
  });
  const ofTheCopy = aRecipe().withId(COPY_ID).named(NAME_OF_THE_COPY).inCategory(TARTS).build();
  answerTheRecipePage(page, {
    recipe: ofTheCopy,
    cost: aRecipeCost().of(ofTheCopy).build(),
    categories: [TARTS],
  });
  return duplicated;
}

test("CPT-07.12 AC1: Dupliquer opens the copy the core made, in editing, under the name it gave", async ({
  page,
}) => {
  await openTheTart(page, "duplicated");
  const duplicated = answerTheCopy(page);

  await menuButton(page).click();
  await entry(page, "Dupliquer").click();

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(NAME_OF_THE_COPY);
  await expect(page.getByRole("textbox", { name: "Nom de la recette" })).toHaveValue(
    NAME_OF_THE_COPY,
  );
  expect(new URL(page.url()).pathname).toBe(generatePath(Path.Recipe, { id: COPY_ID }));
  expect(duplicated).toHaveLength(1);
});

test("CPT-07.12 AC1, AC3: Dupliquer while the core has not answered a removal waits for it, and the copy is made once the core answered it", async ({
  page,
}) => {
  await openTheTart(page, "duplicated-after-a-removal");
  const removed = answerCommandOnceReleased(page, {
    command: "removeComponent",
    arguments: [TART_ID, BUTTER_LINE.id],
    answer: null,
  });
  answerTheCopy(page);

  await binOfLine(page, "Beurre doux").click();
  await menuButton(page).click();
  await entry(page, "Dupliquer").click();

  await expect.poll(() => removed.received.length).toBe(1);
  expect(commandsCalledBy(page)).not.toContain("duplicate_recipe");
  removed.release();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(NAME_OF_THE_COPY);
  await expect(lines(page).filter({ hasText: "Beurre doux" })).toHaveCount(0);
  const called = commandsCalledBy(page);
  expect(removals(page, "remove_component")).toHaveLength(1);
  expect(called.indexOf("remove_component")).toBeLessThan(called.indexOf("duplicate_recipe"));
  await expect(banner(page)).toHaveCount(0);
});

test("CPT-07.12 AC1: a duplication the core refuses is said under the head, and the recipe stays", async ({
  page,
}) => {
  await openTheTart(page, "duplication-refused");
  failCommand(page, {
    command: "duplicateRecipe",
    arguments: [TART_ID],
    refusal: { kind: "database", message: MESSAGE },
  });

  await menuButton(page).click();
  await entry(page, "Dupliquer").click();

  await expect(page.locator(".recipe-page-said")).toHaveText(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  expect(new URL(page.url()).pathname).toBe(PATH_OF_THE_TART);
});

test("CPT-07.12 AC2: a component whose bin is pressed is removed at once and the banner shows; Annuler, however late, has the core bring it back from the journal at its place, the focus on its bin", async ({
  page,
}) => {
  await holdTheClock(page);
  await openTheTart(page, "undo");
  const removed = answerTheLineRemoval(page, BUTTER_LINE.id);
  const undone = answerTheUndo(page, "component", BUTTER_LINE.id);

  await binOfLine(page, "Beurre doux").click();

  await expect(lines(page)).toHaveCount(1);
  await expect(banner(page)).toContainText("Beurre doux retiré de la recette");
  await keepScreen(page);

  await page.clock.runFor(AN_HOUR);
  await expect(banner(page)).toBeVisible();
  await undo(page).focus();
  await undo(page).press("Enter");

  await expect(lines(page)).toHaveCount(2);
  await expect(lines(page).first()).toContainText("Beurre doux");
  await expect(binOfLine(page, "Beurre doux")).toBeFocused();
  await expect(banner(page)).toHaveCount(0);
  expect(removed).toHaveLength(1);
  expect(undone).toHaveLength(1);
  // The recipe and its cost are read again once the core brought the line back.
  const called = commandsCalledBy(page);
  const undoneAt = called.indexOf("undo_deletion");
  expect(called.indexOf("read_recipe", undoneAt)).toBeGreaterThan(undoneAt);
  expect(called.indexOf("read_recipe_cost", undoneAt)).toBeGreaterThan(undoneAt);
});

test("CPT-07.12 AC2: an undo the core refuses leaves the component removed and says why where the banner was", async ({
  page,
}) => {
  await openTheTart(page, "undo-refused");
  answerTheLineRemoval(page, BUTTER_LINE.id);
  failCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "component", id: BUTTER_LINE.id }],
    refusal: {
      kind: "deletion_not_undone",
      message: MESSAGE,
      data: { reason: "gone", said: "Ce dont il dépend a été supprimé depuis." },
    },
  });

  await binOfLine(page, "Beurre doux").click();
  await expect(banner(page)).toBeVisible();
  await undo(page).click();

  await expect(page.getByRole("alert").filter({ hasText: "annulée" })).toHaveText(
    "La suppression n'a pas été annulée. Ce dont il dépend a été supprimé depuis.",
  );
  await expect(lines(page)).toHaveCount(1);
  await expect(banner(page)).toHaveCount(0);
});

test("CPT-07.12 AC2: a step whose bin is pressed is removed at once and the banner shows; Annuler, however late, has the core bring it back at its place", async ({
  page,
}) => {
  await holdTheClock(page);
  await openTheTart(page, "step-undone");
  const removed = answerTheStepRemoval(page, ROLL.id, [{ ...FILL, number: "1" }]);
  const undone = answerTheUndo(page, "step", ROLL.id);

  await binOfStep(page, "1").click();

  await expect(numbers(page)).toHaveText(["2"]);
  await expect(banner(page)).toContainText("Étape 1 supprimée.");

  await page.clock.runFor(AN_HOUR);
  await undo(page).click();

  await expect(numbers(page)).toHaveText(["1", "2"]);
  expect(removed).toHaveLength(1);
  expect(undone).toHaveLength(1);
});

test("CPT-07.12 AC3: a removal is sent at once, the recipe and its cost read again, and its banner closed sends nothing more", async ({
  page,
}) => {
  await openTheTart(page, "removal-sent");
  answerTheLineRemoval(page, LIME_LINE.id);
  const without = tart().counting("1").withSteps([ROLL, FILL], "15 min de travail").build();
  answerCommand(page, {
    command: "readRecipe",
    arguments: [TART_ID],
    answer: { ...without, components: [BUTTER_LINE] },
  });

  await binOfLine(page, "Citron vert").click();

  await expect(page.getByRole("heading", { level: 2, name: "Composants 1" })).toBeVisible();
  await expect(banner(page)).toBeVisible();
  expect(removals(page, "remove_component")).toHaveLength(1);
  // The channels of the recipe are read again too (CPT-14.7), beside the recipe and its cost.
  const called = commandsCalledBy(page).filter((command) => command !== "read_channels_of_recipe");
  expect(called.slice(-3)).toEqual(["remove_component", "read_recipe", "read_recipe_cost"]);

  await close(page).click();
  await expect(banner(page)).toHaveCount(0);
  expect(removals(page, "remove_component")).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("undo_deletion");
});

test("CPT-07.12 AC3: a page left inside the application with a banner open closes it and sends nothing more, the removal sent once", async ({
  page,
}) => {
  await openTheTart(page, "removal-sent-on-leaving");
  const removed = answerCommandOnceReleased(page, {
    command: "removeComponent",
    arguments: [TART_ID, BUTTER_LINE.id],
    answer: null,
  });
  answerTheRecipes(page, WITH_THE_TART);

  await binOfLine(page, "Beurre doux").click();
  await expect.poll(() => removed.received.length).toBe(1);
  await page.getByRole("link", { name: "Recettes" }).click();

  removed.release();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(banner(page)).toHaveCount(0);
  expect(removals(page, "remove_component")).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("undo_deletion");
});

test("CPT-07.12 AC3: a removal outlives the frame, a bare screen opened with its banner open, the removal sent once", async ({
  page,
}) => {
  await openTheTart(page, "removal-sent-on-a-bare-screen");
  const removed = answerTheLineRemoval(page, BUTTER_LINE.id);

  await binOfLine(page, "Beurre doux").click();
  await expect(banner(page)).toBeVisible();
  // A path opened inside the application without a link, as the router follows the history.
  await page.evaluate((path) => {
    window.history.pushState(null, "", path);
    window.dispatchEvent(new PopStateEvent("popstate"));
  }, BARE_FIXTURE_PATH);

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Exemple d'écran sans cadre",
  );
  await expect.poll(() => removed.length).toBe(1);
  expect(removals(page, "remove_component")).toHaveLength(1);
});

test("CPT-07.12: an application that quits with a banner open sends nothing more, the removal written already", async ({
  page,
}) => {
  await openTheTart(page, "removal-not-sent-on-quitting");
  answerTheStepRemoval(page, FILL.id, [ROLL]);

  await binOfStep(page, "2").click();
  await expect(banner(page)).toBeVisible();
  await expect.poll(() => removals(page, "remove_step").length).toBe(1);
  // The page loaded again is the window opened again: what the closed one held is gone with it.
  await page.reload();

  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect(banner(page)).toHaveCount(0);
  expect(removals(page, "remove_step")).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("undo_deletion");
});

test("CPT-07.12 AC4: Supprimer la recette on a recipe others hold names them as the core joins them, and hides nothing", async ({
  page,
}) => {
  await openTheTart(page, "deletion-kept");
  answerCommand(page, {
    command: "readRecipeUses",
    arguments: [TART_ID],
    answer: {
      uses: [
        { kind: "recipe", name: "Assortiment exemple" },
        { kind: "recipe", name: "Plateau exemple" },
      ],
      usesShown: "« Assortiment exemple » et « Plateau exemple »",
    },
  });

  await menuButton(page).click();
  await entry(page, "Supprimer la recette").click();

  await expect(page.getByRole("alert").filter({ hasText: "utilisée" })).toHaveText(
    "Cette recette ne peut pas être supprimée tant qu'elle est utilisée dans « Assortiment exemple » et « Plateau exemple ».",
  );
  expect(new URL(page.url()).pathname).toBe(PATH_OF_THE_TART);
  await expect(lines(page)).toHaveCount(2);
  await expect(banner(page)).toHaveCount(0);
  expect(commandsCalledBy(page)).not.toContain("delete_recipe");
});

test("CPT-07.12 AC4, CPT-25.17 AC4: Supprimer la recette on a recipe no other holds opens the list with the banner, the recipe hidden, without a question; the banner offers Annuler and Fermer and stays until one is pressed; the deletion is sent at once, and Annuler has the core bring the recipe back, the focus on its tile", async ({
  page,
}) => {
  await holdTheClock(page);
  await openTheTart(page, "deletion-undone");
  answerCommand(page, {
    command: "readRecipeUses",
    arguments: [TART_ID],
    answer: { uses: [], usesShown: "" },
  });
  answerTheRecipes(page, WITH_THE_TART);
  const deleted = answerCommand(page, {
    command: "deleteRecipe",
    arguments: [TART_ID],
    answer: null,
  });
  const undone = answerTheUndo(page, "recipe", TART_ID);

  await menuButton(page).click();
  await entry(page, "Supprimer la recette").click();

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(banner(page)).toContainText("Recette supprimée : Tartelette citron meringuée.");
  await expect(page.getByRole("link", { name: /^Tartelette citron meringuée/u })).toHaveCount(0);
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(undo(page)).toBeVisible();
  await expect(close(page)).toBeVisible();

  await page.clock.runFor(AN_HOUR);
  await expect(banner(page)).toBeVisible();
  await expect(close(page)).toBeVisible();
  await undo(page).focus();
  await undo(page).press("Enter");

  await expect(page.getByRole("link", { name: /^Tartelette citron meringuée/u })).toBeFocused();
  expect(deleted).toHaveLength(1);
  expect(undone).toHaveLength(1);
});

test("CPT-07.12 AC3, AC4: the deletion of a recipe is sent at once, the list read again, and its banner closed sends nothing more", async ({
  page,
}) => {
  await openTheTart(page, "deletion-sent");
  answerCommand(page, {
    command: "readRecipeUses",
    arguments: [TART_ID],
    answer: { uses: [], usesShown: "" },
  });
  answerTheRecipes(page, WITH_THE_TART);

  // The core answers the list without the tart once it deleted it.
  const deletion = answerCommandOnceReleased(page, {
    command: "deleteRecipe",
    arguments: [TART_ID],
    answer: null,
  });
  await menuButton(page).click();
  await entry(page, "Supprimer la recette").click();
  await expect(banner(page)).toBeVisible();
  // The list's first read, asked as it opens under the banner, has its answer before the core's
  // answer changes: else it reads the list without the tart before the deletion is answered.
  await expect.poll(() => callsHandedBackTo(page, "list_recipes")).toBe(1);
  answerTheRecipes(page, WITHOUT_THE_TART);
  deletion.release();

  await expect(page.getByText("Pas encore de recette")).toBeVisible();
  // The list and the sidebar are read again once the core answered the deletion, without the menu
  // bar's items, which the empty list tells the shell no longer apply, and the settings of the
  // assistant, which it reads to offer a recipe from a photo.
  await expect.poll(() => callsHandedBackTo(page, "list_recipes")).toBe(2);
  await expect
    .poll(() =>
      commandsCalledBy(page)
        .filter(
          (command) => command !== "enable_menu_items" && command !== "read_assistant_settings",
        )
        .slice(-2),
    )
    .toEqual(["list_recipes", "read_sidebar"]);
  expect(deletion.received).toHaveLength(1);
  await close(page).click();
  await expect(banner(page)).toHaveCount(0);
  expect(commandsCalledBy(page).filter((command) => command === "delete_recipe")).toHaveLength(1);
});

test("CPT-07.12 AC4: a deletion the core refuses, since a recipe took the recipe meanwhile, shows it again, closes its banner and says why", async ({
  page,
}) => {
  await openTheTart(page, "deletion-refused");
  answerCommand(page, {
    command: "readRecipeUses",
    arguments: [TART_ID],
    answer: { uses: [], usesShown: "" },
  });
  answerTheRecipes(page, WITH_THE_TART);
  failCommand(page, {
    command: "deleteRecipe",
    arguments: [TART_ID],
    refusal: {
      kind: "recipe_in_use",
      message: MESSAGE,
      data: {
        uses: [{ kind: "recipe", name: "Plateau exemple" }],
        usesShown: "« Plateau exemple »",
      },
    },
  });

  await menuButton(page).click();
  await entry(page, "Supprimer la recette").click();

  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByRole("alert").filter({ hasText: "Plateau" })).toHaveText(
    "La recette « Tartelette citron meringuée » n'a pas été supprimée. Elle est utilisée dans « Plateau exemple ».",
  );
  await expect(page.getByRole("link", { name: /^Tartelette citron meringuée/u })).toBeVisible();
});

test("CPT-07.12 AC5: a second removal shows its banner in place of the first, each sent at once, the first left removed", async ({
  page,
}) => {
  await openTheTart(page, "removal-replaced");
  answerTheLineRemoval(page, BUTTER_LINE.id);
  answerCommand(page, {
    command: "readRecipe",
    arguments: [TART_ID],
    answer: {
      ...tart().counting("1").withSteps([ROLL, FILL], "15 min de travail").build(),
      components: [LIME_LINE],
    },
  });

  answerTheStepRemoval(page, FILL.id, [ROLL]);

  await binOfLine(page, "Beurre doux").click();
  await expect(banner(page)).toContainText("Beurre doux");
  await expect.poll(() => removals(page, "remove_component").length).toBe(1);
  await binOfStep(page, "2").click();

  await expect(banner(page)).toHaveCount(1);
  await expect(banner(page)).toContainText("Étape 2 supprimée.");
  await expect.poll(() => removals(page, "remove_step").length).toBe(1);
  await expect(page.getByRole("heading", { level: 2, name: "Composants 1" })).toBeVisible();
  expect(removals(page, "remove_component")).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("undo_deletion");
});
