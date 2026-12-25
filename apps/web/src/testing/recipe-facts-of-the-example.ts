import type {
  AllergenTag,
  RecipeAllergensShown,
  RecipeValuesShown,
  SheetAllergens,
  SheetValues,
  ValuesRow,
} from "../api/bindings.ts";
import { LIME_HELD } from "./article-facts-of-the-example.ts";

// Examples, on the fictional example data set (CPT-26.15): the allergens and the values of the
// tartelette, the cookie, the Paris-brest and a coulis de framboise, in the narrow column of their
// technical sheet and in its two details, as the core writes them (`src-tauri/tests/
// recipe_label_operations.rs` pins the tartelette's); the coulis and the tartelette once its
// citron vert is typed are the mockups' (`AL-M5-sans-allergene`, `AL-M10`), the core of these
// tests.

/** The fourteen as the core tags them: their key, the key of their icon, their words. */
const FOURTEEN = {
  gluten: ["wheat", "Gluten"],
  crustaceans: ["shrimp", "Crustacés"],
  eggs: ["egg", "Œufs"],
  fish: ["fish", "Poissons"],
  peanuts: ["arachide", "Arachides"],
  soybeans: ["bean", "Soja"],
  milk: ["milk", "Lait"],
  nuts: ["nut", "Fruits à coque"],
  celery: ["celeri", "Céleri"],
  mustard: ["moutarde", "Moutarde"],
  sesame: ["sesame", "Sésame"],
  sulphites: ["sulfites", "Sulfites"],
  lupin: ["lupin", "Lupin"],
  molluscs: ["shell", "Mollusques"],
} as const;
type Allergen = keyof typeof FOURTEEN;
const IN_THEIR_ORDER = Object.keys(FOURTEEN).filter((key): key is Allergen => key in FOURTEEN);

/** An allergen as a tag shows it, by its name or by the words given: `Gluten (blé)`. */
export function tagOf(key: Allergen, shown?: string): AllergenTag {
  const [icon, name] = FOURTEEN[key];
  return { key, icon, shown: shown ?? name };
}

/** The tags of the fourteen but those given, in the order of Annex II. */
const notContained = (...left: readonly Allergen[]): AllergenTag[] =>
  IN_THEIR_ORDER.filter((key) => !left.includes(key)).map((key) => tagOf(key));

const GLUTEN = tagOf("gluten", "Gluten (blé)");

/** The article of the example data whose allergens and values are not typed. */
export const LIME_ID = LIME_HELD.article.id;

/** What the citron vert misses, and what its "Saisir" opens: its sheet "Modifier". */
const LIME_TO_TYPE = {
  label: "Citron vert",
  detail: "allergènes et valeurs pas saisis",
  opens: { kind: "article", articleId: LIME_ID },
} as const;

/** The tartelette in its column: three allergens, the citron vert to type. */
export const TART_ALLERGENS_IN_THE_COLUMN: SheetAllergens = {
  countShown: "3 sur 14",
  contained: [GLUTEN, tagOf("eggs"), tagOf("milk")],
  traces: [],
  noneShown: null,
  toType: [LIME_TO_TYPE],
};

/** The four lines of a piece of the tartelette. */
export const TART_VALUES_IN_THE_COLUMN: SheetValues = {
  state: "drawn",
  givenFor: "une pièce de 100 g",
  lines: [
    { label: "Énergie", values: ["494 kcal"], muted: false },
    { label: "Matières grasses", values: ["27 g"], muted: false },
    { label: "Sucres", values: ["47 g"], muted: false },
    { label: "Sel", values: ["0,13 g"], muted: false },
  ],
  toType: [],
};

/** The tartelette's column once the citron vert is typed with none and its values. */
export const TART_ALLERGENS_COMPLETE: SheetAllergens = {
  ...TART_ALLERGENS_IN_THE_COLUMN,
  toType: [],
};
export const TART_VALUES_COMPLETE: SheetValues = {
  ...TART_VALUES_IN_THE_COLUMN,
  lines: [
    { label: "Énergie", values: ["496 kcal"], muted: false },
    { label: "Matières grasses", values: ["27 g"], muted: false },
    { label: "Sucres", values: ["47 g"], muted: false },
    { label: "Sel", values: ["0,13 g"], muted: false },
  ],
};

/** The components of the tartelette, by the identifiers of its sheet. */
export const TART_COMPONENTS = {
  lemonCream: "00000000-0000-4000-8000-0000000008b1",
  dough: "00000000-0000-4000-8000-0000000008b2",
  meringue: "00000000-0000-4000-8000-0000000008b3",
  butter: "00000000-0000-4000-8000-0000000008b4",
  lime: "00000000-0000-4000-8000-0000000008b5",
} as const;

const THE_THREE = [GLUTEN, tagOf("eggs"), tagOf("milk")];

/** The detail of the tartelette's allergens, the citron vert to complete. */
export const TART_ALLERGENS: RecipeAllergensShown = {
  text: "Tirés des composants, à jour du 30 nov. 2026.",
  containedShown: "Contient, 3",
  contained: [
    { tag: GLUTEN, broughtBy: "Crème citron, pâte sucrée, par farine T55" },
    {
      tag: tagOf("eggs"),
      broughtBy: "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides",
    },
    {
      tag: tagOf("milk"),
      broughtBy:
        "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %",
    },
  ],
  tracesShown: null,
  traces: [],
  notContainedShown: "Ne contient pas, 11",
  reservation: "sous réserve de Citron vert",
  notContained: notContained("gluten", "eggs", "milk"),
  componentsShown: "Par composant, 1 à compléter",
  components: [
    {
      id: TART_COMPONENTS.lemonCream,
      name: "Crème citron",
      kindShown: "Base",
      contained: THE_THREE,
      traces: [],
      noneShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.dough,
      name: "Pâte sucrée",
      kindShown: "Base",
      contained: THE_THREE,
      traces: [],
      noneShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.meringue,
      name: "Meringue italienne",
      kindShown: "Base",
      contained: [tagOf("eggs")],
      traces: [],
      noneShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.butter,
      name: "Beurre doux 82 %, pour les moules",
      kindShown: "Ingrédient",
      contained: [tagOf("milk")],
      traces: [],
      noneShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.lime,
      name: "Citron vert, zestes",
      kindShown: "Ingrédient, allergènes pas saisis",
      contained: [],
      traces: [],
      noneShown: null,
      toType: { kind: "article", articleId: LIME_ID },
    },
  ],
};

/** The same once the citron vert is typed with none. */
export const TART_ALLERGENS_TYPED: RecipeAllergensShown = {
  ...TART_ALLERGENS,
  reservation: null,
  componentsShown: "Par composant, tous saisis",
  components: TART_ALLERGENS.components.map((component) =>
    component.id === TART_COMPONENTS.lime
      ? { ...component, kindShown: "Ingrédient", noneShown: "aucun", toType: null }
      : component,
  ),
};

const row = (label: string, value: string, muted = false): ValuesRow => ({
  label,
  values: [value, value],
  muted,
});

/** The detail of the tartelette's values, the citron vert counting for nothing. */
export const TART_VALUES: RecipeValuesShown = {
  state: "drawn",
  text: "Tirées des composants, cuisson comprise.",
  table: {
    columns: ["Pour 100 g", "Une pièce"],
    rows: [
      row("Énergie", "494 kcal"),
      row("Matières grasses", "27 g"),
      row("dont saturées", "16 g", true),
      row("Glucides", "57 g"),
      row("dont sucres", "47 g", true),
      row("Protéines", "6,3 g"),
      row("Sel", "0,13 g"),
    ],
  },
  componentsShown: "Par composant, une fournée",
  components: [
    {
      id: TART_COMPONENTS.lemonCream,
      name: "Crème citron",
      quantityShown: "600 g",
      tone: "plain",
      energyShown: "2 623 kcal",
      whyShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.dough,
      name: "Pâte sucrée",
      quantityShown: "360 g",
      tone: "plain",
      energyShown: "1 889 kcal",
      whyShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.meringue,
      name: "Meringue italienne",
      quantityShown: "300 g",
      tone: "plain",
      energyShown: "1 265 kcal",
      whyShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.butter,
      name: "Beurre doux 82 %, pour les moules",
      quantityShown: "20 g",
      tone: "plain",
      energyShown: "149 kcal",
      whyShown: null,
      toType: null,
    },
    {
      id: TART_COMPONENTS.lime,
      name: "Citron vert, zestes",
      quantityShown: "1 pièce",
      tone: "warn",
      energyShown: null,
      whyShown: "valeurs pas saisies",
      toType: { kind: "article", articleId: LIME_ID },
    },
  ],
};

/** The cookie in its column: four allergens, then the traces of fruits à coque of its chocolate. */
export const COOKIE_ALLERGENS_IN_THE_COLUMN: SheetAllergens = {
  countShown: "4 sur 14",
  contained: [GLUTEN, tagOf("eggs"), tagOf("soybeans"), tagOf("milk")],
  traces: [tagOf("nuts")],
  noneShown: null,
  toType: [],
};

export const COOKIE_VALUES_IN_THE_COLUMN: SheetValues = {
  state: "drawn",
  givenFor: "une pièce de 55 g",
  lines: [
    { label: "Énergie", values: ["285 kcal"], muted: false },
    { label: "Matières grasses", values: ["18 g"], muted: false },
    { label: "Sucres", values: ["14 g"], muted: false },
    { label: "Sel", values: ["0,03 g"], muted: false },
  ],
  toType: [],
};

/** The components of the cookie, by the identifiers of its sheet. */
export const COOKIE_COMPONENTS = {
  butter: "00000000-0000-4000-8000-0000000009c1",
  sugar: "00000000-0000-4000-8000-0000000009c2",
  flour: "00000000-0000-4000-8000-0000000009c3",
  eggs: "00000000-0000-4000-8000-0000000009c4",
  chocolate: "00000000-0000-4000-8000-0000000009c5",
} as const;

const ingredient = (
  id: string,
  name: string,
  contained: AllergenTag[],
  traces: AllergenTag[] = [],
) => ({
  id,
  name,
  kindShown: "Ingrédient",
  contained,
  traces,
  noneShown: contained.length + traces.length === 0 ? "aucun" : null,
  toType: null,
});

/** The detail of the cookie's allergens, complete, with its trace. */
export const COOKIE_ALLERGENS: RecipeAllergensShown = {
  text: "Tirés des composants, à jour du 30 nov. 2026.",
  containedShown: "Contient, 4",
  contained: [
    { tag: GLUTEN, broughtBy: "Farine T55" },
    { tag: tagOf("eggs"), broughtBy: "Oeufs entiers liquides" },
    { tag: tagOf("soybeans"), broughtBy: "Chocolat noir 64 %" },
    { tag: tagOf("milk"), broughtBy: "Beurre doux 82 %, chocolat noir 64 %" },
  ],
  tracesShown: "Peut contenir, 1",
  traces: [{ tag: tagOf("nuts"), broughtBy: "Chocolat noir 64 %" }],
  notContainedShown: "Ne contient pas, 9",
  reservation: null,
  notContained: notContained("gluten", "eggs", "soybeans", "milk", "nuts"),
  componentsShown: "Par composant, tous saisis",
  components: [
    ingredient(COOKIE_COMPONENTS.butter, "Beurre doux 82 %", [tagOf("milk")]),
    ingredient(COOKIE_COMPONENTS.sugar, "Sucre semoule", []),
    ingredient(COOKIE_COMPONENTS.flour, "Farine T55", [GLUTEN]),
    ingredient(COOKIE_COMPONENTS.eggs, "Oeufs entiers liquides", [tagOf("eggs")]),
    ingredient(
      COOKIE_COMPONENTS.chocolate,
      "Chocolat noir 64 %",
      [tagOf("soybeans"), tagOf("milk")],
      [tagOf("nuts", "traces de fruits à coque")],
    ),
  ],
};

/** The Paris-brest before its weight after baking: a piece, and per 100 g to type. */
export const PARIS_BREST_VALUES_IN_THE_COLUMN: SheetValues = {
  state: "drawn",
  givenFor: "une pièce",
  lines: [
    { label: "Énergie", values: ["621 kcal"], muted: false },
    { label: "Matières grasses", values: ["48 g"], muted: false },
    { label: "Sucres", values: ["13 g"], muted: false },
    { label: "Sel", values: ["0,40 g"], muted: false },
  ],
  toType: [
    {
      label: "Pour 100 g",
      detail: "poids d'une pièce après cuisson à saisir",
      opens: { kind: "yield" },
    },
  ],
};

export const PARIS_BREST_ALLERGENS_IN_THE_COLUMN: SheetAllergens = {
  countShown: "3 sur 14",
  contained: THE_THREE,
  traces: [],
  noneShown: null,
  toType: [],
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
