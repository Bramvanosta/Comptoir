import type { LineOfRecipes, ShownRecipes } from "../api/bindings.ts";
import { aCategory } from "./category-builder.ts";
import { aShownRecipe } from "./shown-recipe-builder.ts";

// Examples, the fictional recipes of the mockup (m1.html, view 2, and Prune A's Recettes), as the
// core writes the list of them: the list the component tests of the recipes and of a recipe read
// from a photo show.

const category = (number: number) =>
  aCategory().withId(`00000000-0000-4000-8000-0000000005c${number}`);
export const TARTS = category(1)
  .named("Tartes et flans")
  .coloured("gold")
  .withIcon("citrus")
  .build();
export const BISCUITS = category(2).named("Biscuits").coloured("amber").withIcon("cookie").build();
export const CHOUX = category(3).named("Choux").coloured("copper").withIcon("croissant").build();
const ENTREMETS = category(4).named("Entremets").coloured("rose").withIcon("cake-slice").build();
export const BASES = category(5).named("Bases").coloured("lavender").withIcon("layers").build();
export const CATEGORIES = [TARTS, BISCUITS, CHOUX, ENTREMETS, BASES];

export const recipe = (number: number) =>
  aShownRecipe().withId(`00000000-0000-4000-8000-0000000007${String(number).padStart(2, "0")}`);
const PER_PIECE = "/ pièce";
export const PER_KILOGRAM = "/ kg";

// The recipes of the mockup, each with its icon, its batch and its material cost per unit as the
// core writes them.
export const TART = recipe(1)
  .named("Tartelette citron meringuée")
  .withIcon("tartelette")
  .ofBatch("12 pièces")
  .costing("0,77 €", PER_PIECE)
  .missing("1 ingrédient sans prix")
  .build();
export const FLAN = recipe(2)
  .named("Flan vanille")
  .withIcon("flan")
  .ofBatch("8 parts")
  .costing("0,62 €", PER_PIECE)
  .build();
const COOKIE = recipe(3)
  .named("Cookie chocolat noisette")
  .withIcon("cookie")
  .ofBatch("24 pièces")
  .costing("0,41 €", PER_PIECE)
  .build();
const FINANCIER = recipe(4)
  .named("Financier noisette")
  .withIcon("financier")
  .ofBatch("30 pièces")
  .costing("0,28 €", PER_PIECE)
  .build();
export const PARIS_BREST = recipe(5)
  .named("Paris-brest individuel")
  .withIcon("paris-brest")
  .ofBatch("10 pièces")
  .costing("0,98 €", PER_PIECE)
  .build();
const ENTREMETS_CAKE = recipe(6)
  .named("Entremets framboise pistache")
  .withIcon("entremets")
  .ofBatch("2 entremets")
  .costing("9,40 €", PER_PIECE)
  .build();
export const PASTRY = recipe(7)
  .named("Pâte sucrée")
  .withIcon("layers")
  .ofBatch("1,2 kg")
  .costing("4,61 €", PER_KILOGRAM)
  .build();
export const LEMON_CURD = recipe(8)
  .named("Crème citron")
  .withIcon("citron")
  .ofBatch("1,5 kg")
  .costing("10,25 €", PER_KILOGRAM)
  .build();
const MERINGUE = recipe(9)
  .named("Meringue italienne")
  .withIcon("meringue")
  .ofBatch("600 g")
  .costing("4,00 €", PER_KILOGRAM)
  .build();
export const CUSTARD = recipe(10)
  .named("Crème pâtissière vanille")
  .withIcon("creme")
  .ofBatch("1,8 kg")
  .costing("4,10 €", PER_KILOGRAM)
  .build();

// The lines of the mockup as the core orders and writes them: the categories in their order, each
// line's recipes in the order of French.
const TARTS_LINE: LineOfRecipes = {
  category: TARTS,
  countShown: "2 recettes",
  recipes: [FLAN, TART],
};
export const BISCUITS_LINE: LineOfRecipes = {
  category: BISCUITS,
  countShown: "2 recettes",
  recipes: [COOKIE, FINANCIER],
};
export const CHOUX_LINE: LineOfRecipes = {
  category: CHOUX,
  countShown: "1 recette",
  recipes: [PARIS_BREST],
};
export const BASES_LINE: LineOfRecipes = {
  category: BASES,
  countShown: "4 recettes",
  recipes: [LEMON_CURD, CUSTARD, MERINGUE, PASTRY],
};

// The list of the mockup as the core writes it with no filter.
export const OF_THE_MOCKUP: ShownRecipes = {
  lines: [
    TARTS_LINE,
    BISCUITS_LINE,
    CHOUX_LINE,
    { category: ENTREMETS, countShown: "1 recette", recipes: [ENTREMETS_CAKE] },
    BASES_LINE,
  ],
  count: 10,
  countShown: "10 recettes",
  toCompleteShown: "1",
  keptShown: null,
  chips: {
    everyShown: "10",
    toCompleteShown: "1",
    categories: [
      { category: TARTS, countShown: "2" },
      { category: BISCUITS, countShown: "2" },
      { category: CHOUX, countShown: "1" },
      { category: ENTREMETS, countShown: "1" },
      { category: BASES, countShown: "4" },
    ],
  },
};
