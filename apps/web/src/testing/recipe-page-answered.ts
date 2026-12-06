import type { Page } from "@playwright/test";
import type { Category, RecipeCostOnItsPage, RecipeOnItsPage } from "../api/bindings.ts";
import { answerCommand, answerEveryCallUnlessAnswered } from "./command-answers.ts";

/**
 * What the core holds for the page of a recipe, for a test: the recipe and its cost, and the
 * categories, which the picker lists and the badges of the recipe and of the recipes it nests are
 * drawn from.
 */
export type RecipePageHeld = {
  readonly recipe: RecipeOnItsPage;
  readonly cost: RecipeCostOnItsPage;
  readonly categories?: readonly Category[];
};

/**
 * Answers the three commands the page of a recipe starts with, from now on: the recipe and its
 * cost, read by the identifier of the recipe, and the categories; the offers of the article of each
 * line, none unless the test answers them; and the sidebar, which the page
 * reads once it shows, as the core counts the recipe alone: in its category, to complete when its
 * cost is incomplete. A test that wants other counts answers the sidebar after.
 */
export function answerTheRecipePage(
  page: Page,
  { recipe, cost, categories = [] }: RecipePageHeld,
): void {
  answerCommand(page, { command: "readRecipe", arguments: [recipe.id], answer: recipe });
  // The offers and the variants of the article of each line, read once the line shows: none,
  // unless the test answers them.
  answerEveryCallUnlessAnswered(page, "list_offers_of_article", { offers: [], variants: [] });
  answerCommand(page, { command: "readRecipeCost", arguments: [recipe.id], answer: cost });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [...categories] },
  });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: {
        toCompleteShown: cost.isIncomplete ? "1" : "0",
        categories: categories.map((category) => ({
          category,
          countShown: category.id === recipe.categoryId ? "1" : "0",
        })),
      },
      purchasing: { articlesShown: "0", suppliersShown: "0" },
      profitability: { appliancesShown: "0" },
    },
  });
}
