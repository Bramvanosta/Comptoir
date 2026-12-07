import type { Ratio } from "../api/bindings.ts";
import { aCategory } from "./category-builder.ts";
import { aListedRecipe, aRatio } from "./listed-recipe-builder.ts";
import { aRecipe } from "./recipe-builder.ts";
import { aRecipeCost } from "./recipe-cost-builder.ts";
import type { RecipePageHeld } from "./recipe-page-answered.ts";

// Examples, on the fictional tart of the mockups of the page of a recipe (Recette-edition): its
// category, its five components and its cost, for the tests of its page.

export const TARTS = aCategory().build();
export const TART_ID = "00000000-0000-4000-8000-0000000007a1";
export const TART = aRecipe().withId(TART_ID).inCategory(TARTS).build();

// The tart of the mockup with its five components: three bases, the butter and the lime, which
// has no price.
export const BASES = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c5")
  .named("Bases")
  .coloured("lavender")
  .withIcon("layers")
  .build();
const base = (number: number, name: string, value: Ratio) =>
  aListedRecipe()
    .withId(`00000000-0000-4000-8000-0000000007b${number}`)
    .named(name)
    .yielding(value, "kilogram")
    .inCategory(BASES)
    .build();
export const LEMON_CURD = base(1, "Crème citron", aRatio("3", "2"));
export const PASTRY = base(2, "Pâte sucrée", aRatio("6", "5"));
export const MERINGUE = base(3, "Meringue italienne", aRatio("3", "5"));
export const BUTTER = {
  id: "00000000-0000-4000-8000-0000000006a2",
  name: "Beurre doux",
  unit: "gram",
} as const;
export const LIME = {
  id: "00000000-0000-4000-8000-0000000006a3",
  name: "Citron vert",
  unit: "piece",
} as const;

export const FULL_TART = aRecipe()
  .withId(TART_ID)
  .inCategory(TARTS)
  .withRecipe(LEMON_CURD, ["600", "gram", "g"], { category: BASES })
  .withRecipe(PASTRY, ["360", "gram", "g"], { category: BASES })
  .withRecipe(MERINGUE, ["300", "gram", "g"], { category: BASES })
  .withIngredient(BUTTER, ["20", "gram", "g"], { note: "pour les moules" })
  .withIngredient(LIME, ["1", "piece", "pièce"], {
    note: "zestes",
    lossValue: "60",
    canNudgeDown: false,
  })
  .counting("5")
  .build();
/** The component of the tart at a place, from 0. */
function componentAt(place: number) {
  const component = FULL_TART.components[place];
  if (component === undefined) {
    throw new Error(`The tart has no component at ${place}.`);
  }
  return component;
}
export const CURD_LINE = componentAt(0);
export const PASTRY_LINE = componentAt(1);
export const MERINGUE_LINE = componentAt(2);
export const BUTTER_LINE = componentAt(3);
export const LIME_LINE = componentAt(4);

// The shares of the four priced lines of 6,15, 1,66, 1,20 and 0,19 € in 9,20 €, as the core
// writes them and draws them, the first two the values its own test pins.
export const SHARES_OF_THE_PRICED_TART = [
  ["67 %", "0", "66.85"],
  ["18 %", "66.85", "18.04"],
  ["13 %", "84.89", "13.04"],
  ["2 %", "97.93", "2.07"],
] as const;
// The same shares, said for assistive technology as the core says them.
export const SHARES_SAID_OF_THE_PRICED_TART =
  "Crème citron 67 %, Pâte sucrée 18 %, Meringue italienne 13 %, Beurre doux 2 %";

export function costOfTheFullTart(builder = aRecipeCost()) {
  const [curd, pastry, meringue, butter] = SHARES_OF_THE_PRICED_TART;
  return builder
    .of(FULL_TART)
    .perUnit("0,77 €", "par pièce")
    .totalling("au moins 9,20 €")
    .withLine(CURD_LINE, "6,15 €", curd)
    .withLine(PASTRY_LINE, "1,66 €", pastry)
    .withLine(MERINGUE_LINE, "1,20 €", meringue)
    .withLine(BUTTER_LINE, "0,19 €", butter)
    .sayingTheShares(SHARES_SAID_OF_THE_PRICED_TART)
    .withMissingLine(LIME_LINE)
    .missing(LIME, "aucun prix")
    .incomplete();
}

export const THE_FULL_TART: RecipePageHeld = {
  recipe: FULL_TART,
  cost: costOfTheFullTart().build(),
  categories: [TARTS, BASES],
};

// The full tart of the mockup Recette-edition, its lime priced: 9,60 € of material the batch.
export const THE_TART_PRICED: RecipePageHeld = {
  ...THE_FULL_TART,
  recipe: { ...FULL_TART, batchShown: "12 pièces" },
  cost: (() => {
    const [curd, pastry, meringue, butter] = SHARES_OF_THE_PRICED_TART;
    return aRecipeCost()
      .of(FULL_TART)
      .perUnit("0,80 €", "par pièce")
      .totalling("9,60 €")
      .withLine(CURD_LINE, "6,15 €", curd)
      .withLine(PASTRY_LINE, "1,66 €", pastry)
      .withLine(MERINGUE_LINE, "1,20 €", meringue)
      .withLine(BUTTER_LINE, "0,19 €", butter)
      .withLine(LIME_LINE, "0,40 €", ["4 %", "97.93", "4.00"])
      .build();
  })(),
};
