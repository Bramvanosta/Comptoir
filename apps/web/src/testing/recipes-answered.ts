import type { Page } from "@playwright/test";
import type { LineOfRecipes, RecipeFilter, ShownRecipes } from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";

/** The filter the list sends with no search and no chip chosen. */
export const NO_FILTER: RecipeFilter = { search: "", toComplete: false, categoryId: null };

/** What the core answers for a filter other than none: the lines it keeps and their number, written. */
export type KeptBy = {
  readonly filter: RecipeFilter;
  readonly lines: readonly LineOfRecipes[];
  readonly keptShown: string | null;
};

/**
 * The list the core answers for a filter: the lines and the number it keeps, written in full by the
 * test, with the counts and the chips of every recipe as `every`, the list with no filter, writes
 * them.
 */
export function keptOf(every: ShownRecipes, { lines, keptShown }: KeptBy): ShownRecipes {
  return { ...every, lines: [...lines], keptShown };
}

/**
 * Answers `readSidebar` from now on with the counts of `every`, the list with no filter, as the
 * core counts them under Recettes, and none under Achats; a test that wants a category without a
 * recipe answers the sidebar after.
 */
export function answerTheSidebarOf(page: Page, every: ShownRecipes): void {
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: {
        toCompleteShown: every.chips.toCompleteShown,
        categories: every.chips.categories,
      },
      purchasing: { articlesShown: "0", suppliersShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
    },
  });
}

/**
 * Answers `listRecipes` from now on: `every`, the list with no filter written in full, or for the
 * filter of `kept` what it keeps; returns the arguments of each call answered. The sidebar, which
 * the list reads once it answered, is answered with the counts of `every`.
 */
export function answerTheRecipes(
  page: Page,
  every: ShownRecipes,
  kept?: KeptBy,
): readonly unknown[] {
  answerTheReadingOff(page);
  answerTheSidebarOf(page, every);
  return answerCommand(page, {
    command: "listRecipes",
    arguments: [kept?.filter ?? NO_FILTER],
    answer: kept === undefined ? every : keptOf(every, kept),
  });
}

/**
 * Answers the settings of the assistant with the reading of a photo off, which the button
 * Nouvelle recette asks (CPT-24.8): its menu then does not show. A test that wants it on answers
 * the settings after.
 */
export function answerTheReadingOff(page: Page): void {
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: false, keyEnding: null },
  });
}

/** The list with no recipe at all, as the core writes it. */
export const NO_RECIPE: ShownRecipes = {
  lines: [],
  count: 0,
  countShown: "0 recette",
  toCompleteShown: null,
  keptShown: null,
  chips: { everyShown: "0", toCompleteShown: "0", categories: [] },
};

/** Answers the list of recipes, the home page, with no recipe at all, from now on. */
export function answerNoRecipe(page: Page): void {
  answerTheRecipes(page, NO_RECIPE);
}
