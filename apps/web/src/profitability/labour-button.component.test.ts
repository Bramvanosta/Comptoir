import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { Labour, ShownFullCost, StationPreferences } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, callsHandedBackTo, failCommand } from "../testing/command-answers.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { answerTheRecipes } from "../testing/recipes-answered.ts";
import { OF_THE_MOCKUP } from "../testing/recipes-of-the-mockup.ts";
import { FIXTURE_RECIPE_ID } from "../testing/stage/fixture-paths.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional recipes and tart of the mockups (Recettes-marge-marche,
// Recette-sans-main-oeuvre): the core and the shell are the test's, in the stage, which answers the
// preferences of the station as a station that never touched them unless a test answers others.

const INCLUDED: StationPreferences = { labour: "included", channelId: null };
const LEFT_OUT: StationPreferences = { labour: "left_out", channelId: null };

const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const TART = aRecipe().withId(TART_ID).inCategory(aCategory().build()).build();

const labourButton = (page: Page) => page.getByRole("button", { name: "Main d'oeuvre" });

/** Answers the preferences read when the frame shows, from now on. */
const answerThePreferences = (page: Page, preferences: StationPreferences) =>
  answerCommand(page, { command: "readStationPreferences", arguments: [], answer: preferences });

/** Answers the choice of `labour` with the preferences it keeps; returns the calls answered. */
const answerTheChoice = (page: Page, labour: Labour) =>
  answerCommand(page, {
    command: "chooseLabour",
    arguments: [labour],
    answer: { labour, channelId: null },
  });

/** The full cost of the example recipe as the core writes it, with labour or without it. */
function fullCostOf(labour: Labour, costShown: string): ShownFullCost {
  return {
    recipeId: FIXTURE_RECIPE_ID,
    labour,
    costShown,
    amountShown: costShown,
    perShown: "par pièce",
    batchShown: "Exemple de fournée",
    yieldShown: "12 pièces",
    batchSaid: "Exemple de fournée de 12 pièces.",
    isIncomplete: false,
    parts: [],
    sharesShown: "Exemple de parts",
    totalLabelShown: "Par pièce",
    missing: [],
    atLeastSaid: null,
    incompleteSaid: null,
    causes: [],
  };
}

test("CPT-14.8 AC3: on the list of recipes, Main d'oeuvre is pressed while labour counts; pressed, it leaves labour out and says so", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openScreen(page, { screen: Screen.RecipesList, state: "labour-on" });

  await expect(labourButton(page)).toHaveAttribute("aria-pressed", "true");
  await expect(labourButton(page)).toHaveAccessibleDescription(
    "Les coûts comptent la main d'oeuvre",
  );
  await keepScreen(page);

  const chosen = answerTheChoice(page, "left_out");
  // The list is read again without labour, as the core writes it then.
  answerTheRecipes(page, OF_THE_MOCKUP, undefined, { channelId: null, labour: "left_out" });
  await labourButton(page).click();

  await expect(labourButton(page)).toHaveAttribute("aria-pressed", "false");
  await expect(labourButton(page)).toHaveAccessibleDescription(
    "Les coûts sont sans la main d'oeuvre",
  );
  expect(chosen).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-14.8 AC3: on a recipe in editing, Main d'oeuvre reads labour left out as the station kept it, and pressed counts it again", async ({
  page,
}) => {
  answerThePreferences(page, LEFT_OUT);
  answerTheRecipePage(page, {
    recipe: TART,
    cost: aRecipeCost().of(TART).build(),
    categories: [aCategory().build()],
  });
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state: "labour-off",
    path: generatePath(Path.Recipe, { id: TART_ID }),
  });

  await expect(labourButton(page)).toHaveAttribute("aria-pressed", "false");
  await keepScreen(page);

  const chosen = answerTheChoice(page, "included");
  await labourButton(page).click();

  await expect(labourButton(page)).toHaveAttribute("aria-pressed", "true");
  expect(chosen).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-14.8 AC3: the screen on view asks the core again with the labour chosen and shows the cost it answers", async ({
  page,
}) => {
  answerThePreferences(page, INCLUDED);
  answerCommand(page, {
    command: "readFullCost",
    arguments: [FIXTURE_RECIPE_ID, "included"],
    answer: fullCostOf("included", "3,74 €"),
  });
  await openScreen(page, { screen: Screen.LabourCost, state: "included" });
  await expect(page.getByText("3,74 € par pièce")).toBeVisible();

  const withoutLabour = answerCommand(page, {
    command: "readFullCost",
    arguments: [FIXTURE_RECIPE_ID, "left_out"],
    answer: fullCostOf("left_out", "1,74 €"),
  });
  answerTheChoice(page, "left_out");
  await labourButton(page).click();

  await expect(page.getByText("1,74 € par pièce")).toBeVisible();
  await expect(labourButton(page)).toHaveAttribute("aria-pressed", "false");
  expect(withoutLabour).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-14.8 AC3: a choice the shell could not keep leaves the button as it was", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openScreen(page, { screen: Screen.RecipesList, state: "labour-not-kept" });
  failCommand(page, {
    command: "chooseLabour",
    arguments: ["left_out"],
    refusal: {
      kind: "preference_not_kept",
      message: "Le réglage s'applique, mais n'a pas pu être gardé pour le prochain démarrage.",
    },
  });

  await labourButton(page).click();

  await expect.poll(() => callsHandedBackTo(page, "choose_labour")).toBe(1);
  await expect(labourButton(page)).toHaveAttribute("aria-pressed", "true");
  await checkScreen(page);
});
