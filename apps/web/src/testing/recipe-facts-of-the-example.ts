import type {
  RecipeAllergensShown,
  SheetAllergens,
  SheetValues,
  ShownRecipeSheet,
} from "../api/bindings.ts";
import { LIME_HELD } from "./article-facts-of-the-example.ts";
import {
  COOKIE_ALLERGENS_OF_THE_EXAMPLE,
  COOKIE_SHEET_OF_THE_EXAMPLE,
  PARIS_BREST_SHEET_OF_THE_EXAMPLE,
  TART_ALLERGENS_OF_THE_EXAMPLE,
  TART_SHEET_OF_THE_EXAMPLE,
  TART_VALUES_OF_THE_EXAMPLE,
} from "./recipes-facts-answered-by-the-core.ts";

// Examples, on the fictional example data set (CPT-26.15): the technical sheets of the
// tartelette, the cookie and the Paris-brest and their details, as the core answers them
// (recipes-facts-answered-by-the-core.ts); the tartelette once its citron vert is typed, as the
// mockups give it (`AL-M10`); and a coulis de framboise, the base `AL-M5-sans-allergene` adds for a
// recipe with no allergen, which the example data does not hold (call 2 of the missing mockups),
// in the mockup's figures. Those last two are the core of these tests.

/** The article of the example data whose allergens and values are not typed. */
export const LIME_ID = LIME_HELD.article.id;

/** The tartelette, the cookie and the Paris-brest as the core answers them on the example data. */
export const TART_SHEET = TART_SHEET_OF_THE_EXAMPLE;
export const TART_ALLERGENS = TART_ALLERGENS_OF_THE_EXAMPLE;
export const TART_VALUES = TART_VALUES_OF_THE_EXAMPLE;
export const COOKIE_SHEET = COOKIE_SHEET_OF_THE_EXAMPLE;
export const COOKIE_ALLERGENS = COOKIE_ALLERGENS_OF_THE_EXAMPLE;
export const PARIS_BREST_SHEET = PARIS_BREST_SHEET_OF_THE_EXAMPLE;
export const TART_ALLERGENS_IN_THE_COLUMN = TART_SHEET.allergens;
export const TART_VALUES_IN_THE_COLUMN = TART_SHEET.values;

/** The component of the tartelette that is the citron vert, as its sheet and details name it. */
const LIME_COMPONENT = "70000000-0000-4000-8000-000000000505";

/**
 * The tartelette once the citron vert is typed with none and the values of a reference table
 * (30 kcal for 100 g): no line to type, and 496 kcal a piece, as `AL-M10` draws it.
 */
export const TART_SHEET_COMPLETE: ShownRecipeSheet = {
  ...TART_SHEET,
  allergens: { ...TART_SHEET.allergens, toType: [] },
  values:
    TART_SHEET.values.state === "drawn"
      ? {
          ...TART_SHEET.values,
          lines: TART_SHEET.values.lines.map((line) =>
            line.label === "Énergie" ? { ...line, values: ["496 kcal"] } : line,
          ),
        }
      : TART_SHEET.values,
};

/** The detail of the tartelette's allergens once the citron vert is typed with none. */
export const TART_ALLERGENS_TYPED: RecipeAllergensShown = {
  ...TART_ALLERGENS,
  reservation: null,
  componentsShown: "Par composant, tous saisis",
  components: TART_ALLERGENS.components.map((component) =>
    component.id === LIME_COMPONENT
      ? { ...component, kindShown: "Ingrédient", noneShown: "aucun", toType: null }
      : component,
  ),
};

/** A coulis de framboise, a base with no allergen, its values per 100 g (AL-M5-sans-allergene). */
export const COULIS_ALLERGENS_IN_THE_COLUMN: SheetAllergens = {
  countShown: "aucun sur 14",
  contained: [],
  traces: [],
  noneShown: "Ne contient aucun des 14, ni trace.",
  toType: [],
};

export const COULIS_VALUES_IN_THE_COLUMN: SheetValues = {
  state: "drawn",
  givenFor: "pour 100 g",
  lines: [
    { label: "Énergie", values: ["113 kcal"], muted: false },
    { label: "Matières grasses", values: ["< 0,5 g"], muted: false },
    { label: "Sucres", values: ["27 g"], muted: false },
    { label: "Sel", values: ["0 g"], muted: false },
  ],
  toType: [],
};
