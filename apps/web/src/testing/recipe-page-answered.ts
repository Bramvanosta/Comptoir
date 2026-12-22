import type { Page } from "@playwright/test";
import type {
  Category,
  RecipeCostOnItsPage,
  RecipeOnItsPage,
  ShownChannelsOfARecipe,
  ShownFullCost,
  StepCostsOnItsPage,
} from "../api/bindings.ts";
import { answerCommand, answerEveryCallUnlessAnswered } from "./command-answers.ts";
import {
  EVERY_PART_COUNTED,
  fullCostOfTheTart,
  fullCostOfTheTartWithoutLabour,
  LABOUR_LEFT_OUT,
  stepCostsOfTheTart,
} from "./full-costs-of-the-mockup.ts";

/** The channels of a recipe at a venue that has none, as the core answers them. */
const NO_CHANNELS: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: null,
  metaShown: "prix saisis TTC, marge et taux de marque hors taxes",
  channels: [],
};

/**
 * What the core holds for the page of a recipe, for a test: the recipe and its material cost, the
 * categories, which the picker lists and the badges of the recipe and of the recipes it nests are
 * drawn from, and the full cost of its inspector with labour and without it, with the costs of
 * its steps, those of the tart of the mockups unless given.
 */
export type RecipePageHeld = {
  readonly recipe: RecipeOnItsPage;
  readonly cost: RecipeCostOnItsPage;
  readonly categories?: readonly Category[];
  readonly fullCost?: ShownFullCost;
  readonly fullCostWithoutLabour?: ShownFullCost;
  readonly stepCosts?: StepCostsOnItsPage | undefined;
};

/**
 * Answers the three commands the page of a recipe starts with, from now on: the recipe and its
 * cost, read by the identifier of the recipe, and the categories; the full cost of its inspector
 * with labour and without it, and the costs of its steps; the offers of the article of each
 * line and the channels, none unless the test answers them; and the sidebar, which the page
 * reads once it shows, as the core counts the recipe alone: in its category, to complete when its
 * cost is incomplete. A test that wants other counts answers the sidebar after.
 */
export function answerTheRecipePage(
  page: Page,
  {
    recipe,
    cost,
    categories = [],
    fullCost = fullCostOfTheTart(recipe.id),
    fullCostWithoutLabour = fullCostOfTheTartWithoutLabour(recipe.id),
    stepCosts,
  }: RecipePageHeld,
): void {
  answerCommand(page, { command: "readRecipe", arguments: [recipe.id], answer: recipe });
  answerTheFullCost(page, recipe.id, { fullCost, fullCostWithoutLabour, stepCosts });
  // The offers and the variants of the article of each line, read once the line shows: none,
  // unless the test answers them.
  answerEveryCallUnlessAnswered(page, "list_offers_of_article", { offers: [], variants: [] });
  // Its channels, under its components (CPT-14.7): none, unless the test answers them.
  answerEveryCallUnlessAnswered(page, "read_channels_of_recipe", NO_CHANNELS);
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
        toLookAtShown: cost.isIncomplete ? "1" : "0",
        categories: categories.map((category) => ({
          category,
          countShown: category.id === recipe.categoryId ? "1" : "0",
        })),
      },
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
}

/**
 * Answers the full cost of the recipe of the identifier given, with labour and without it, and
 * the costs of its steps, from now on: those of the tart of the mockups unless given.
 */
export function answerTheFullCost(
  page: Page,
  id: string,
  {
    fullCost = fullCostOfTheTart(id),
    fullCostWithoutLabour = fullCostOfTheTartWithoutLabour(id),
    stepCosts,
  }: Pick<RecipePageHeld, "fullCost" | "fullCostWithoutLabour" | "stepCosts">,
): void {
  const every = EVERY_PART_COUNTED.countedParts;
  const withoutLabour = LABOUR_LEFT_OUT.countedParts;
  answerCommand(page, { command: "readFullCost", arguments: [id, every], answer: fullCost });
  answerCommand(page, {
    command: "readFullCost",
    arguments: [id, withoutLabour],
    answer: fullCostWithoutLabour,
  });
  for (const counted of [every, withoutLabour]) {
    answerCommand(page, {
      command: "readStepCosts",
      arguments: [id, counted],
      answer: stepCosts ?? stepCostsOfTheTart(counted),
    });
  }
}
