import type { Page } from "@playwright/test";
import type { RecipeLabelShown, ShownRecipeSheet } from "../api/bindings.ts";
import { aCategory } from "./category-builder.ts";
import { answerCommand } from "./command-answers.ts";

// Examples, on the fictional example data set (CPT-26.15): what the tab Étiquette of a recipe
// reads, its sheet, its label, the categories and the sidebar, as the core answers them on the
// example data (recipes-facts-answered-by-the-core.ts).

/** The categories of the example data, as the core holds them. */
export const EXAMPLE_CATEGORIES = [
  aCategory().withId("50000000-0000-4000-8000-000000000001").build(),
  aCategory()
    .withId("50000000-0000-4000-8000-000000000002")
    .named("Biscuits")
    .coloured("amber")
    .withIcon("cookie")
    .build(),
  aCategory()
    .withId("50000000-0000-4000-8000-000000000003")
    .named("Choux")
    .coloured("copper")
    .withIcon("croissant")
    .build(),
  aCategory()
    .withId("50000000-0000-4000-8000-000000000004")
    .named("Entremets")
    .coloured("rose")
    .withIcon("cake-slice")
    .build(),
  aCategory()
    .withId("50000000-0000-4000-8000-000000000005")
    .named("Bases")
    .coloured("lavender")
    .withIcon("layers")
    .build(),
  aCategory()
    .withId("50000000-0000-4000-8000-000000000006")
    .named("Boissons")
    .coloured("green")
    .withIcon("tasse-the")
    .build(),
];
/** The recipes the example data holds in each category, in the order of `EXAMPLE_CATEGORIES`. */
const COUNTS = ["2", "2", "1", "1", "4", "4"];

/** A recipe of the example data as its tab Étiquette reads it: its sheet and its label. */
export type LabelOfTheExample = {
  readonly sheet: ShownRecipeSheet;
  readonly label: RecipeLabelShown;
};

/** Answers the sheet, the label and the categories of the recipe, then the sidebar, from now on. */
export function answerTheLabel(page: Page, { sheet, label }: LabelOfTheExample): void {
  answerCommand(page, { command: "readRecipeSheet", arguments: [sheet.id], answer: sheet });
  answerCommand(page, { command: "readRecipeLabel", arguments: [sheet.id], answer: label });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: EXAMPLE_CATEGORIES },
  });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: "Pâtisserie exemple",
      recipes: {
        toLookAtShown: "0",
        categories: EXAMPLE_CATEGORIES.map((category, at) => ({
          category,
          countShown: COUNTS[at] ?? "0",
        })),
      },
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
}
