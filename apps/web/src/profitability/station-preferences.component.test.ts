import type { Page } from "@playwright/test";
import type { ShownFullCost, StationPreferences } from "../api/bindings.ts";
import { answerCommand } from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART, COUNTING_NO_LABOUR } from "../testing/counted-parts.ts";
import { FIXTURE_RECIPE_ID } from "../testing/stage/fixture-paths.ts";
import { checkScreen, expect, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on a fictional recipe: the core and the shell are the test's, in the stage.

/** Answers the preferences read by the frame, from now on. */
const answerThePreferences = (page: Page, preferences: StationPreferences) =>
  answerCommand(page, { command: "readStationPreferences", arguments: [], answer: preferences });

/** The full cost of the example recipe as the core writes it, of the parts counted. */
function fullCostOf(
  countedParts: ShownFullCost["countedParts"],
  leftOutShown: string | null,
  costShown: string,
): ShownFullCost {
  return {
    recipeId: FIXTURE_RECIPE_ID,
    countedParts,
    leftOutShown,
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

test("CPT-14.8 AC3, acceptance of M2 entry 1: Réglages changed the labour, the screen on view reads the preferences again and shows the cost the core answers", async ({
  page,
}) => {
  answerThePreferences(page, { countedParts: COUNTING_EVERY_PART, channelId: null });
  answerCommand(page, {
    command: "readFullCost",
    arguments: [FIXTURE_RECIPE_ID, COUNTING_EVERY_PART],
    answer: fullCostOf(COUNTING_EVERY_PART, null, "3,74 €"),
  });
  await openScreen(page, { screen: Screen.LabourCost, state: "labour-changed" });
  await expect(page.getByText("3,74 € par pièce")).toBeVisible();
  await expect(page.getByRole("button", { name: "Main d'oeuvre" })).toHaveCount(0);

  answerThePreferences(page, { countedParts: COUNTING_NO_LABOUR, channelId: null });
  const withoutLabour = answerCommand(page, {
    command: "readFullCost",
    arguments: [FIXTURE_RECIPE_ID, COUNTING_NO_LABOUR],
    answer: fullCostOf(COUNTING_NO_LABOUR, "sans main d'oeuvre", "1,74 €"),
  });
  await page.evaluate(() =>
    window.dispatchEvent(new Event("comptoir:station-preferences-changed")),
  );

  await expect(page.getByText("1,74 € par pièce")).toBeVisible();
  expect(withoutLabour).toHaveLength(1);
  await checkScreen(page);
});
