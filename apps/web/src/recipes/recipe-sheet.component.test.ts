import type { Locator, Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { PrinterShown, RecipeAllergensShown, ShownRecipeSheet } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import { LIME_HELD } from "../testing/article-facts-of-the-example.ts";
import {
  answerCommand,
  answerEveryCallUnlessAnswered,
  commandsCalledBy,
  failCommand,
} from "../testing/command-answers.ts";
import {
  COOKIE_ALLERGENS,
  COOKIE_SHEET,
  COULIS_ALLERGENS_IN_THE_COLUMN,
  COULIS_VALUES_IN_THE_COLUMN,
  LIME_ID,
  PARIS_BREST_SHEET,
  TART_ALLERGENS,
  TART_ALLERGENS_IN_THE_COLUMN,
  TART_ALLERGENS_TYPED,
  TART_SHEET,
  TART_SHEET_COMPLETE,
  TART_VALUES,
  TART_VALUES_IN_THE_COLUMN,
} from "../testing/recipe-facts-of-the-example.ts";
import {
  TART_PRINTED_SHEET_IN_BLACK_AND_WHITE,
  TART_PRINTED_SHEET_IN_COLOUR,
} from "../testing/printed-sheets-answered-by-the-core.ts";
import { aRecipe, aStep } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { roomAcross } from "../testing/geometry.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  nameTheScreen,
  openScreen,
  Screen,
  test,
} from "../testing/stage.ts";

// Examples, on the fictional tart of the mockup (Prune A's `Recette-fiche`): the core is the test's,
// in the stage, and every value it writes is a literal here, as it writes it. The totals of the
// steps and the facts are written as `src-tauri/tests/recipe_sheet.rs` pins them.
const MESSAGE = "An example of a message.";

const TARTS = aCategory().build();
const BASES = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c2")
  .named("Bases")
  .coloured("lavender")
  .withIcon("layers")
  .build();
/**
 * The categories of the example data the recipes of its sheets are in, as the core holds them,
 * with the count of its recipes in each.
 */
const EXAMPLE_CATEGORIES = [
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
    .withId("50000000-0000-4000-8000-000000000005")
    .named("Bases")
    .coloured("lavender")
    .withIcon("layers")
    .build(),
];
const EXAMPLE_RECIPES: ReadonlySet<string> = new Set([
  TART_SHEET.id,
  COOKIE_SHEET.id,
  PARIS_BREST_SHEET.id,
]);
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const DOUGH_ID = "00000000-0000-4000-8000-0000000007a3";
const TOTALS = "40 min de travail, 25 min de Four ventilé, 2 h de repos";

const TART: ShownRecipeSheet = {
  id: TART_ID,
  name: "Tartelette citron meringuée",
  categoryId: TARTS.id,
  icon: "tartelette",
  batchShown: "12 pièces de 100 g",
  facts: [
    { kind: "batch", value: "12", said: "pièces" },
    { kind: "working", value: "40 min", said: "de travail" },
    { kind: "appliance", value: "25 min", said: "de Four ventilé" },
    { kind: "resting", value: "2 h", said: "de repos" },
  ],
  bases: [
    {
      id: "00000000-0000-4000-8000-0000000008b1",
      recipeId: "00000000-0000-4000-8000-0000000007a2",
      categoryId: BASES.id,
      icon: "citron",
      nameShown: "Crème citron",
      quantityShown: "600 g",
    },
    {
      id: "00000000-0000-4000-8000-0000000008b2",
      recipeId: DOUGH_ID,
      categoryId: BASES.id,
      icon: "rouleau",
      nameShown: "Pâte sucrée",
      quantityShown: "360 g",
    },
    {
      id: "00000000-0000-4000-8000-0000000008b3",
      recipeId: "00000000-0000-4000-8000-0000000007a4",
      categoryId: BASES.id,
      icon: "meringue",
      nameShown: "Meringue italienne",
      quantityShown: "300 g",
    },
  ],
  basesShown: "3 recettes",
  ingredients: [
    {
      id: "00000000-0000-4000-8000-0000000008b4",
      type: "ingredient",
      icon: "beurre",
      nameShown: "Beurre doux, pour les moules",
      quantityShown: "20 g",
      offerShown: null,
      offerTags: [],
    },
    {
      id: "00000000-0000-4000-8000-0000000008b5",
      type: "ingredient",
      icon: "citron",
      nameShown: "Citron vert, zestes",
      quantityShown: "1 pièce",
      offerShown: null,
      offerTags: [],
    },
  ],
  ingredientsShown: "2 ingrédients",
  steps: [
    aStep(
      "01",
      "1",
      "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm, araser et piquer le fond.",
      { workingTime: ["15", "15 min"] },
    ),
    aStep(
      "02",
      "2",
      "Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler et laisser refroidir sur grille.",
      { appliance: ["Four ventilé", ["25", "25 min"]] },
    ),
    aStep(
      "03",
      "3",
      "Détendre la crème citron au fouet. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.",
      { workingTime: ["10", "10 min"] },
    ),
    aStep(
      "04",
      "4",
      "Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement.",
      { restingTime: ["120", "2 h"] },
    ),
    aStep(
      "05",
      "5",
      "Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau.",
      { workingTime: ["15", "15 min"] },
    ),
    aStep(
      "06",
      "6",
      "Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.",
    ),
  ],
  stepTotals: TOTALS,
  allergens: TART_ALLERGENS_IN_THE_COLUMN,
  values: TART_VALUES_IN_THE_COLUMN,
  dayShown: "30 nov. 2026",
  venueName: null,
  printAvailable: true,
};

const DOUGH: ShownRecipeSheet = {
  id: DOUGH_ID,
  name: "Pâte sucrée",
  categoryId: BASES.id,
  icon: "pot-pate",
  batchShown: "1,2 kg",
  facts: [{ kind: "batch", value: "1,2", said: "kg" }],
  bases: [],
  basesShown: "0 recette",
  ingredients: [
    {
      id: "00000000-0000-4000-8000-0000000008c1",
      type: "ingredient",
      icon: "farine",
      nameShown: "Farine T55",
      quantityShown: "475 g",
      offerShown: null,
      offerTags: [],
    },
  ],
  ingredientsShown: "1 ingrédient",
  steps: [],
  stepTotals: null,
  allergens: {
    countShown: "aucun sur 14",
    contained: [],
    traces: [],
    noneShown: "Ne contient aucun des 14, ni trace.",
    toType: [],
  },
  values: { state: "none", shown: "aucune" },
  dayShown: "30 nov. 2026",
  venueName: null,
  printAvailable: true,
};

const sheetPath = (id: string) => generatePath(Path.RecipeSheet, { id });

/**
 * Answers the commands the sheet starts with, from now on: the sheet and the categories, then the
 * sidebar, which the sheet reads once it shows: the tart in its category, the three bases in
 * theirs, no recipe to complete.
 */
function answerTheSheet(page: Page, sheet: ShownRecipeSheet): void {
  const ofTheExample = EXAMPLE_RECIPES.has(sheet.id);
  const categories = ofTheExample ? EXAMPLE_CATEGORIES : [TARTS, BASES];
  answerCommand(page, { command: "readRecipeSheet", arguments: [sheet.id], answer: sheet });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories },
  });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: {
        toLookAtShown: "0",
        categories: ofTheExample
          ? EXAMPLE_CATEGORIES.map((category, at) => ({
              category,
              countShown: ["2", "2", "1", "4"][at] ?? "0",
            }))
          : [
              { category: TARTS, countShown: "1" },
              { category: BASES, countShown: "3" },
            ],
      },
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
}

async function openTheSheet(page: Page, state: string, sheet = TART): Promise<void> {
  answerTheSheet(page, sheet);
  await openScreen(page, {
    screen: Screen.RecipeSheet,
    state,
    path: sheetPath(sheet.id),
  });
}

const list = (page: Page, name: string) => page.getByRole("list", { name, exact: true });
const bases = (page: Page) => list(page, "Bases à préparer");
const toWeigh = (page: Page) => list(page, "À peser");
const method = (page: Page) => list(page, "Déroulé");
/** The names of the buttons of the screen, in its order: the back and forward of the toolbar first. */
const buttonsOf = (page: Page) =>
  page
    .getByRole("main")
    .getByRole("button")
    .evaluateAll((buttons) =>
      buttons.map((button) => button.getAttribute("aria-label") ?? button.textContent?.trim()),
    );
const modeSwitch = (page: Page) => page.getByRole("radiogroup", { name: "Mode de la recette" });

test("CPT-07.7 AC1, CPT-25.19 AC1: the sheet is drawn as its mockup: in the toolbar the recipe's icon, its name, its category and its batch, the mode switch then « Imprimer »; « Bases à préparer » and « À peser » in a column of 328 points, each row its badge, its name, what is under it and its quantity as a figure, right-aligned in one column; « Déroulé » beside it, its steps read with their times; the sidebar shows the category current", async ({
  page,
}) => {
  await openTheSheet(page, "default");

  const toolbar = page.locator(".ui-toolbar");
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART.name);
  await expect(toolbar.locator(".ui-toolbar-title p")).toHaveText(
    "Tartes et flans, 12 pièces de 100 g par fournée",
  );
  // The recipe's own icon, in the hue of its category.
  await expect(toolbar.locator("> .ui-badge")).toHaveAttribute("data-colour", "gold");
  await expect(toolbar.getByRole("button", { name: "Précédent" })).toBeVisible();
  // The mode switch, a separator, then "Imprimer", in the mockup's order.
  await expect(toolbar.locator(".ui-toolbar-actions > *")).toHaveText([
    "Fiche techniqueÉditionÉtiquette",
    "",
    "Imprimer",
  ]);
  await expect(toolbar.locator(".ui-toolbar-actions > .ui-toolbar-separator")).toHaveCount(1);

  const sheet = page.locator(".recipe-sheet");
  await expect(sheet.getByRole("heading", { level: 2 })).toHaveText([
    "Bases à préparer",
    "À peser",
    "Allergènes",
    "Valeurs",
    "Déroulé",
  ]);
  await expect(sheet.locator(".ui-section-meta")).toHaveText([
    "3 recettes",
    "2 ingrédients",
    "3 sur 14",
    "une pièce de 100 g",
    TOTALS,
  ]);
  await expect(bases(page).getByRole("listitem")).toHaveText([
    "Crème citronVoir sa fiche600 g",
    "Pâte sucréeVoir sa fiche360 g",
    "Meringue italienneVoir sa fiche300 g",
  ]);
  // A base in its own icon, in the hue of its category.
  for (const badge of await bases(page).locator(".ui-badge").all()) {
    await expect(badge).toHaveAttribute("data-colour", "lavender");
  }
  await expect(toWeigh(page).getByRole("listitem")).toHaveText([
    "Beurre doux, pour les moulesIngrédient20 g",
    "Citron vert, zestesIngrédient1 pièce",
  ]);
  const figures = sheet.locator(".ui-row-figure");
  await expect(figures).toHaveText(["600 g", "360 g", "300 g", "20 g", "1 pièce"]);
  await expect(figures.first()).toHaveCSS("font-size", "19px");

  // The steps read: each its number and its text, its times as tags, no grip and no bin.
  await expect(method(page).locator(".ui-step[data-reading]")).toHaveCount(6);
  await expect(method(page).locator(".ui-step-number")).toHaveText(["1", "2", "3", "4", "5", "6"]);
  await expect(method(page).getByRole("button")).toHaveCount(0);
  const steps = method(page).getByRole("listitem");
  await expect(steps.nth(0).locator(".ui-tags")).toHaveText("Travail 15 min");
  await expect(steps.nth(1).locator(".ui-tags")).toHaveText("Four ventilé 25 min");
  await expect(steps.nth(3).locator(".ui-tags")).toHaveText("Repos 2 h");
  await expect(steps.nth(5).locator(".ui-tags")).toHaveCount(0);

  // The quantities in a column of 328 points, the method 24 beside it.
  const left = await page.locator(".recipe-sheet-quantities").boundingBox();
  const right = await page.locator(".recipe-sheet > .ui-section").boundingBox();
  expect(left?.width).toBe(328);
  expect(right?.x).toBe((left?.x ?? 0) + 328 + 24);
  // One column of quantities, every one ending at the same right edge: the right edge of the
  // text itself, wherever its box ends.
  const rights = await figures.evaluateAll((all) =>
    all.map((quantity) => {
      const text = document.createRange();
      text.selectNodeContents(quantity);
      return Math.round(text.getBoundingClientRect().right);
    }),
  );
  expect(rights).toHaveLength(5);
  expect(new Set(rights).size).toBe(1);

  await expect(
    page.getByRole("navigation").getByRole("link", { name: /^Tartes et flans/u }),
  ).toHaveAttribute("aria-current", "page");
  await keepScreen(page);
});

test("CPT-07.7 AC2, CPT-26.7: nothing on the sheet changes the recipe and no cost shows: no field, no cost asked, the print button, the mode switch, the two « Détail » and « Saisir » the only controls", async ({
  page,
}) => {
  await openTheSheet(page, "read-only");

  await expect(page.getByRole("main").getByRole("textbox")).toHaveCount(0);
  await expect(page.getByRole("main").getByRole("combobox")).toHaveCount(0);
  await expect(page.getByRole("main").getByRole("spinbutton")).toHaveCount(0);
  await expect
    .poll(() => buttonsOf(page))
    .toEqual(["Précédent", "Suivant", "Imprimer", "Détail", "Saisir", "Détail"]);
  await expect(modeSwitch(page).getByRole("radio")).toHaveText([
    "Fiche technique",
    "Édition",
    "Étiquette",
  ]);
  await expect(modeSwitch(page).getByRole("radio", { name: "Fiche technique" })).toBeChecked();
  await expect(page.getByRole("main")).not.toContainText("€");
  await expect(page.getByRole("main")).not.toContainText("Coût");
  expect(commandsCalledBy(page)).toContain("read_recipe_sheet");
  expect(commandsCalledBy(page)).not.toContain("read_recipe_cost");
});

test("Recette rc.5 A: an ingredient pinned on an offer says its supplier on the sheet, which the cook buys, in the place of its type", async ({
  page,
}) => {
  const [butter, lime] = TART.ingredients;
  if (butter === undefined || lime === undefined) {
    throw new Error("The tart has two ingredients.");
  }
  await openTheSheet(page, "offer-pinned", {
    ...TART,
    ingredients: [{ ...butter, offerShown: "Crémerie exemple" }, lime],
  });

  await expect(toWeigh(page).getByRole("listitem")).toHaveText([
    "Beurre doux, pour les moulesCrémerie exemple20 g",
    "Citron vert, zestesIngrédient1 pièce",
  ]);
  await keepScreen(page);
});

test("Recette rc.5 A: the offer an ingredient is pinned on says its brand, range and label as tags under its supplier, its note kept on the page of the article", async ({
  page,
}) => {
  const [butter, lime] = TART.ingredients;
  if (butter === undefined || lime === undefined) {
    throw new Error("The tart has two ingredients.");
  }
  await openTheSheet(page, "offer-tags", {
    ...TART,
    ingredients: [
      {
        ...butter,
        offerShown: "Crémerie exemple",
        offerTags: ["Marque exemple", "Baratte", "bio"],
      },
      lime,
    ],
  });

  const pinned = toWeigh(page).getByRole("listitem").nth(0);
  await expect(pinned.locator(".offer-tag")).toHaveText(["Marque exemple", "Baratte", "bio"]);
  await expect(toWeigh(page).getByRole("listitem").nth(1).locator(".offer-tag")).toHaveCount(0);
  // Under the supplier: lower than the title and the line of the supplier under it.
  const [title, firstTag] = await Promise.all([
    pinned.getByText("Beurre doux, pour les moules", { exact: true }).boundingBox(),
    pinned.locator(".offer-tag").nth(0).boundingBox(),
  ]);
  expect(firstTag?.y).toBeGreaterThan((title?.y ?? 0) + 2 * (title?.height ?? 0));
  await keepScreen(page);
});

test("Recette rc.5 J: an ingredient that asks a variant, or is pinned on an offer of one, is named with its variant on the sheet, as the core names it", async ({
  page,
}) => {
  await openTheSheet(page, "variants", {
    ...TART,
    ingredients: [
      {
        id: "00000000-0000-4000-8000-0000000008b4",
        type: "ingredient",
        icon: "chocolat",
        nameShown: "Chocolat noir 70 %, copeaux",
        quantityShown: "40 g",
        offerShown: "Épicerie fine exemple",
        offerTags: ["Guanaja 70 %", "pistoles"],
      },
      {
        id: "00000000-0000-4000-8000-0000000008b5",
        type: "ingredient",
        icon: "chocolat",
        nameShown: "Chocolat noir 50 %, ganache",
        quantityShown: "120 g",
        offerShown: null,
        offerTags: [],
      },
      {
        id: "00000000-0000-4000-8000-0000000008b6",
        type: "ingredient",
        icon: "farine",
        nameShown: "Farine, pour le fond",
        quantityShown: "200 g",
        offerShown: null,
        offerTags: [],
      },
    ],
    ingredientsShown: "3 ingrédients",
  });

  await expect(toWeigh(page).getByRole("listitem")).toHaveText([
    "Chocolat noir 70 %, copeauxÉpicerie fine exempleGuanaja 70 %pistoles40 g",
    "Chocolat noir 50 %, ganacheIngrédient120 g",
    "Farine, pour le fondIngrédient200 g",
  ]);
  await keepScreen(page);
});

test("CPT-07.7 AC3: following the link of a base opens the sheet of that recipe", async ({
  page,
}) => {
  await openTheSheet(page, "base-followed");
  answerTheSheet(page, DOUGH);

  await bases(page)
    .getByRole("link", { name: /^Pâte sucrée/u })
    .click();

  await expect(page).toHaveURL(new RegExp(`${sheetPath(DOUGH_ID)}$`, "u"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName("Pâte sucrée");
  await expect(bases(page)).toHaveCount(0);
  await expect(page.locator(".recipe-sheet .ui-section-meta")).toHaveText([
    "1 ingrédient",
    "aucun sur 14",
    "aucune",
  ]);
  await expect(toWeigh(page).getByRole("listitem")).toHaveText(["Farine T55Ingrédient475 g"]);
  await expect(method(page)).toHaveCount(0);
  await expect(page.getByText("Aucune étape pour l'instant.", { exact: true })).toBeVisible();
});

/** Two printers, the default one first, as the core lists them. */
const PRINTERS: PrinterShown[] = [
  { name: "Imprimante du bureau", isDefault: true },
  { name: "Imprimante de la cuisine", isDefault: false },
];

const printSheetOf = (page: Page) => page.getByRole("dialog", { name: "Imprimer" });
const printPreviewOf = (page: Page) => printSheetOf(page).locator(".print-sheet-paper img");

/** The printers and the tartelette's sheet on paper in black and white answered. */
function answerThePrintedSheet(page: Page) {
  answerCommand(page, { command: "listPrinters", arguments: [], answer: PRINTERS });
  return answerCommand(page, {
    command: "writePrintedSheet",
    arguments: [EXAMPLE_TART.id, "black_and_white"],
    answer: TART_PRINTED_SHEET_IN_BLACK_AND_WHITE,
  });
}

/** Opens the tartelette's sheet and presses "Imprimer" in its toolbar, then waits for the page. */
async function openThePrintSheet(page: Page, state: string): Promise<void> {
  await openTheSheet(page, state, EXAMPLE_TART);
  await page.locator(".ui-toolbar").getByRole("button", { name: "Imprimer", exact: true }).click();
  await expect(printSheetOf(page)).toBeVisible();
  await expect(printPreviewOf(page)).toBeVisible();
  await expect(printSheetOf(page).getByRole("combobox", { name: "Imprimante" })).toHaveText(
    "Imprimante du bureau",
  );
}

test("CPT-26.13 AC3: « Imprimer » on the technical sheet opens the sheet « Imprimer » on « Fiche technique », its preview the first page the core wrote, « A4, une page », the default printer, 1 copy and « Noir et blanc », and says the citron vert is not typed, as AL-R-fiche lays it out", async ({
  page,
}) => {
  const written = answerThePrintedSheet(page);
  await openThePrintSheet(page, "print-sheet");

  const sheet = printSheetOf(page);
  await expect(sheet).toHaveAccessibleDescription("Tartelette citron meringuée");
  await expect(sheet.getByRole("radiogroup", { name: "Format" }).getByRole("radio")).toHaveText([
    "Fiche technique",
  ]);
  await expect(sheet.getByRole("radio", { name: "Fiche technique" })).toBeChecked();
  await expect(printPreviewOf(page)).toHaveAccessibleName(
    "Aperçu de la fiche technique de Tartelette citron meringuée",
  );
  await expect(sheet.locator(".print-sheet-caption")).toHaveText("A4, une page");
  await expect(sheet.getByRole("group", { name: "Copies" })).toContainText("1");
  await expect(sheet.getByRole("radio", { name: "Noir et blanc" })).toBeChecked();
  await expect(sheet.locator(".ui-callout")).toHaveText(
    "Citron vert, allergènes pas saisis\u00a0: la fiche imprime les trois allergènes connus.",
  );
  await expect(sheet.locator(".ui-sheet-actions").getByRole("button")).toHaveText([
    "Annuler",
    "Enregistrer en PDF",
    "Imprimer",
  ]);
  expect(written).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-26.13 AC3: « Couleur » writes the sheet again in colour, its page shown in place of the one in black and white", async ({
  page,
}) => {
  answerThePrintedSheet(page);
  const inColour = answerCommand(page, {
    command: "writePrintedSheet",
    arguments: [EXAMPLE_TART.id, "colour"],
    answer: TART_PRINTED_SHEET_IN_COLOUR,
  });
  await openThePrintSheet(page, "print-sheet-colour");
  const before = await printPreviewOf(page).getAttribute("src");

  await printSheetOf(page).getByRole("radio", { name: "Couleur", exact: true }).click();

  await expect.poll(() => inColour.length).toBe(1);
  await expect(printPreviewOf(page)).toBeVisible();
  await expect(printPreviewOf(page)).not.toHaveAttribute("src", before ?? "");
  await keepScreen(page);
});

test("CPT-26.13 AC3: « Imprimer » with 2 copies sends the sheet held and 2 copies to the printer chosen, and the sheet closes", async ({
  page,
}) => {
  answerThePrintedSheet(page);
  const printed = answerCommand(page, {
    command: "printDocument",
    arguments: [TART_PRINTED_SHEET_IN_BLACK_AND_WHITE.document, "Imprimante du bureau", 2],
    answer: null,
  });
  await openThePrintSheet(page, "print-sheet-copies");

  await printSheetOf(page).getByRole("button", { name: "Une copie de plus" }).click();
  await printSheetOf(page).getByRole("button", { name: "Imprimer", exact: true }).click();

  await expect.poll(() => printed.length).toBe(1);
  await expect(printSheetOf(page)).toBeHidden();
});

test("CPT-26.13 AC4: « Enregistrer en PDF » asks the core to save the sheet held, under the name the core proposes, and the sheet closes once written", async ({
  page,
}) => {
  answerThePrintedSheet(page);
  const saved = answerCommand(page, {
    command: "saveDocument",
    arguments: [TART_PRINTED_SHEET_IN_BLACK_AND_WHITE.document],
    answer: {
      outcome: "written",
      file: "/Exemple/Tartelette citron meringuée, fiche technique.pdf",
    },
  });
  await openThePrintSheet(page, "print-sheet-save");

  await printSheetOf(page).getByRole("button", { name: "Enregistrer en PDF" }).click();

  await expect.poll(() => saved.length).toBe(1);
  await expect(printSheetOf(page)).toBeHidden();
});

test("CPT-26.13: « Imprimer » shows on every Mac, the core writing the PDF, even where the window could not print", async ({
  page,
}) => {
  await openTheSheet(page, "no-webview-print", { ...TART, printAvailable: false });

  await expect
    .poll(() => buttonsOf(page))
    .toEqual(["Précédent", "Suivant", "Imprimer", "Détail", "Saisir", "Détail"]);
});

test("CPT-07.7: the mode switch opens the editing of the recipe and back its sheet, the focus kept on the mode chosen", async ({
  page,
}) => {
  await openTheSheet(page, "mode-switch");
  const editing = aRecipe().withId(TART_ID).inCategory(TARTS).build();
  answerTheRecipePage(page, {
    recipe: editing,
    cost: aRecipeCost().of(editing).build(),
    categories: [TARTS, BASES],
  });

  await modeSwitch(page).getByRole("radio", { name: "Fiche technique" }).focus();
  await page.keyboard.press("ArrowRight");

  await expect(page).toHaveURL(new RegExp(`${generatePath(Path.Recipe, { id: TART_ID })}$`, "u"));
  await expect(page.getByRole("textbox", { name: "Nom de la recette" })).toBeVisible();
  const chosen = modeSwitch(page).getByRole("radio", { name: "Édition" });
  await expect(chosen).toBeChecked();
  await expect(chosen).toBeFocused();

  await page.keyboard.press("ArrowLeft");

  await expect(page).toHaveURL(new RegExp(`${sheetPath(TART_ID)}$`, "u"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART.name);
  await expect(modeSwitch(page).getByRole("radio", { name: "Fiche technique" })).toBeFocused();
});

test("CPT-07.7: the sheet of a recipe that is no longer there says so", async ({ page }) => {
  failCommand(page, {
    command: "readRecipeSheet",
    arguments: [TART_ID],
    refusal: { kind: "unknown_recipe", message: MESSAGE },
  });
  answerCommand(page, { command: "listCategories", arguments: [], answer: { categories: [] } });
  await openScreen(page, {
    screen: Screen.RecipeSheet,
    state: "unknown",
    path: sheetPath(TART_ID),
  });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recette introuvable");
});

test("CPT-07.7: a sheet the core could not read says it failed", async ({ page }) => {
  failCommand(page, {
    command: "readRecipeSheet",
    arguments: [TART_ID],
    refusal: { kind: "database", message: MESSAGE },
  });
  answerCommand(page, { command: "listCategories", arguments: [], answer: { categories: [] } });
  await openScreen(page, {
    screen: Screen.RecipeSheet,
    state: "failed",
    path: sheetPath(TART_ID),
  });

  await expect(page.getByText("La recette n'a pas pu être chargée.")).toBeVisible();
});

test("Recette rc.5, entry 24: Imprimer stands 12 points after the separator, as far as the mode switch before it", async ({
  page,
}) => {
  await openTheSheet(page, "print-apart");

  const actions = page.locator(".ui-toolbar-actions > *");

  expect(await roomAcross(actions.nth(0), actions.nth(1))).toBe(12);
  expect(await roomAcross(actions.nth(1), actions.nth(2))).toBe(12);
});

test("Recette rc.5, entry 6: what to weigh shows each article's own icon", async ({ page }) => {
  await openTheSheet(page, "article-icons");

  const icons = toWeigh(page).locator(".ui-badge [data-icon]");
  await expect(icons).toHaveCount(2);
  expect(
    await icons.evaluateAll((all) => all.map((icon) => icon.getAttribute("data-icon"))),
  ).toEqual(["beurre", "citron"]);
});

test("Recette rc.5, entry 23: going from the sheet to the editing and back, the toolbar keeps the name and the badge of the recipe in their place, and the sidebar its categories", async ({
  page,
}) => {
  await openTheSheet(page, "no-flash");
  const editing = aRecipe().withId(TART_ID).inCategory(TARTS).build();
  answerTheRecipePage(page, {
    recipe: editing,
    cost: aRecipeCost().of(editing).build(),
    categories: [TARTS, BASES],
  });
  const title = page.locator(".ui-toolbar .ui-toolbar-title").first();
  const badge = page.locator(".ui-toolbar .ui-badge").first();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART.name);
  const onTheSheet = { title: await title.boundingBox(), badge: await badge.boundingBox() };
  // Every title of the toolbar and every sidebar the page draws from now on, change by change: the
  // name is the heading on the sheet and the value of its field in editing.
  await page.evaluate(() => {
    const titles: string[] = [];
    const sidebars: string[] = [];
    const seen = { titles, sidebars };
    Reflect.set(window, "seen", seen);
    new MutationObserver(() => {
      const title = document.querySelector(".ui-toolbar-title");
      const field = title?.querySelector("input");
      seen.titles.push(
        field === null || field === undefined ? (title?.textContent ?? "") : field.value,
      );
      seen.sidebars.push(document.querySelector("nav")?.textContent ?? "");
    }).observe(document.body, { subtree: true, childList: true, characterData: true });
  });

  await modeSwitch(page).getByRole("radio", { name: "Édition" }).click();
  await expect(page.getByRole("textbox", { name: "Nom de la recette" })).toBeVisible();
  const inEditing = { title: await title.boundingBox(), badge: await badge.boundingBox() };
  await modeSwitch(page).getByRole("radio", { name: "Fiche technique" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART.name);

  const seen: { titles: string[]; sidebars: string[] } = await page.evaluate(() =>
    Reflect.get(window, "seen"),
  );
  expect(seen.titles.filter((title) => !title.includes(TART.name))).toEqual([]);
  expect(seen.sidebars.filter((sidebar) => !sidebar.includes(TARTS.name))).toEqual([]);
  expect(inEditing.badge).toEqual(onTheSheet.badge);
  expect(inEditing.title?.x).toBe(onTheSheet.title?.x);
  // The field of the name keeps the room of its underline: a point at most.
  expect(Math.abs((inEditing.title?.y ?? 0) - (onTheSheet.title?.y ?? 0))).toBeLessThanOrEqual(1);
});

// The allergens and the values in the column of the sheet and their two details (CPT-26.7,
// `AL-fiche`, `AL-detail-allergenes`, `AL-detail-valeurs`, and M1, M4 and M5 of `SCREENS_AL`), on
// the recipes of the example data, as the core writes them (recipe-facts-of-the-example.ts).

const COULIS_ID = "00000000-0000-4000-8000-0000000007b1";

const anIngredient = (id: string, icon: string, nameShown: string, quantityShown: string) => ({
  id,
  type: "ingredient" as const,
  icon,
  nameShown,
  quantityShown,
  offerShown: null,
  offerTags: [],
});

const EXAMPLE_TART = TART_SHEET;
const COOKIE = COOKIE_SHEET;
const PARIS_BREST = PARIS_BREST_SHEET;

const COULIS: ShownRecipeSheet = {
  ...DOUGH,
  id: COULIS_ID,
  name: "Coulis de framboise",
  icon: "framboise",
  batchShown: "450 g",
  ingredients: [
    anIngredient(
      "00000000-0000-4000-8000-0000000008d1",
      "framboise",
      "Purée de framboise",
      "400 g",
    ),
    anIngredient("00000000-0000-4000-8000-0000000008d2", "sucre", "Sucre semoule", "80 g"),
  ],
  ingredientsShown: "2 ingrédients",
  allergens: COULIS_ALLERGENS_IN_THE_COLUMN,
  values: COULIS_VALUES_IN_THE_COLUMN,
};

/** A part of the column, by its heading. */
const partOf = (page: Page, title: string) =>
  page
    .locator(".recipe-sheet-quantities > .ui-section")
    .filter({ has: page.getByRole("heading", { name: title, exact: true }) });
const allergensPart = (page: Page) => partOf(page, "Allergènes");
const valuesPart = (page: Page) => partOf(page, "Valeurs");
const allergensDetail = (page: Page) => page.getByRole("dialog", { name: "Allergènes" });
const valuesDetail = (page: Page) => page.getByRole("dialog", { name: "Valeurs nutritionnelles" });
const rowNamed = (list: Locator, name: string) =>
  list.getByRole("listitem").filter({ has: list.page().getByText(name, { exact: true }) });

/** Opens the detail of the allergens of a sheet, the core answering it as given. */
async function openTheAllergens(page: Page, detail: RecipeAllergensShown, id = EXAMPLE_TART.id) {
  answerCommand(page, { command: "readRecipeAllergens", arguments: [id], answer: detail });
  await allergensPart(page).getByRole("button", { name: "Détail" }).click();
  await expect(allergensDetail(page)).toBeVisible();
}

test("CPT-26.7 AC1, AC5: under « À peser » come « Allergènes » « 3 sur 14 » with « Gluten (blé) », « Œufs » and « Lait », the citron vert to type with « Saisir », and « Valeurs » « une pièce de 100 g » with its four lines, each part with « Détail », as AL-fiche and AL-M5-incomplete lay them out", async ({
  page,
}) => {
  await openTheSheet(page, "allergens", EXAMPLE_TART);

  await expect(allergensPart(page).getByRole("heading")).toHaveText("Allergènes");
  await expect(allergensPart(page).locator(".ui-section-meta")).toHaveText("3 sur 14");
  await expect(allergensPart(page).locator(".ui-tag")).toHaveText(["Gluten (blé)", "Œufs", "Lait"]);
  for (const tag of await allergensPart(page).locator(".ui-tag").all()) {
    await expect(tag).toHaveAttribute("data-tone", "quiet");
  }
  const toType = allergensPart(page).locator(".ui-line");
  await expect(toType).toHaveText([/^Citron vertallergènes et valeurs pas saisis\s*Saisir$/u]);
  await expect(toType.locator(".ui-line-swatch")).toHaveAttribute("data-swatch", "warn");
  await expect(allergensPart(page).getByRole("button", { name: "Détail" })).toBeVisible();

  await expect(valuesPart(page).locator(".ui-section-meta")).toHaveText("une pièce de 100 g");
  await expect(valuesPart(page).locator(".ui-line")).toHaveText([
    /^Énergie\s*494 kcal$/u,
    /^Matières grasses\s*27 g$/u,
    /^Sucres\s*47 g$/u,
    /^Sel\s*0,13 g$/u,
  ]);
  await expect(valuesPart(page).getByRole("button", { name: "Détail" })).toBeVisible();
  // Under "À peser", in the column of 328 points, 32 under it.
  const [weighed, allergens] = await Promise.all([
    partOf(page, "À peser").boundingBox(),
    allergensPart(page).boundingBox(),
  ]);
  expect(allergens?.width).toBe(328);
  expect(Math.round((allergens?.y ?? 0) - (weighed?.y ?? 0) - (weighed?.height ?? 0))).toBe(32);
  await keepScreen(page);
});

test("CPT-26.7 AC2, AC5: « Détail » of the allergens opens their sheet: « Contient, 3 » « Gluten (blé) » first with what brings each, « Ne contient pas, 11 » « sous réserve de Citron vert », « Par composant, 1 à compléter » with « Saisir » on the citron vert and « Gluten (blé) » on the crème citron and the pâte sucrée; « Fermer » closes it", async ({
  page,
}) => {
  await openTheSheet(page, "allergens-detail", EXAMPLE_TART);
  await openTheAllergens(page, TART_ALLERGENS);

  const detail = allergensDetail(page);
  await expect(detail).toHaveAccessibleDescription("Tirés des composants, à jour du 30 nov. 2026.");
  await expect(detail.locator(".recipe-facts-label")).toHaveText([
    "Contient, 3",
    "Ne contient pas, 11 sous réserve de Citron vert",
    "Par composant, 1 à compléter",
  ]);
  await expect(detail.getByRole("list", { name: "Contient, 3" }).getByRole("listitem")).toHaveText([
    "Gluten (blé)Crème citron, pâte sucrée, par farine T55",
    "ŒufsCrème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides",
    "LaitCrème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %",
  ]);
  const notContained = detail.locator(".recipe-facts-column").first().locator(".ui-tag");
  await expect(notContained).toHaveCount(11);
  await expect(notContained.first()).toHaveText("Crustacés");
  await expect(notContained.first()).toHaveAttribute("data-tone", "outline");

  const components = detail.getByRole("list", { name: "Par composant, 1 à compléter" });
  await expect(components.getByRole("listitem")).toHaveText([
    "Crème citronBaseGluten (blé)ŒufsLait",
    "Pâte sucréeBaseGluten (blé)ŒufsLait",
    "Meringue italienneBaseŒufs",
    "Beurre doux 82 %, pour les moulesIngrédientLait",
    "Citron vert, zestesIngrédient, allergènes pas saisisSaisir",
  ]);
  const lime = rowNamed(components, "Citron vert, zestes");
  await expect(lime).toHaveAttribute("data-flagged", "");
  await expect(lime.locator("small")).toHaveAttribute("data-tone", "warn");
  await expect(components.getByRole("button")).toHaveText(["Saisir"]);
  await keepScreen(page);

  await detail.getByRole("button", { name: "Fermer" }).click();

  await expect(detail).toBeHidden();
  await expect(allergensPart(page).getByRole("button", { name: "Détail" })).toBeFocused();
});

test("CPT-26.7 AC2, AC5: the cookie says « Peut contenir » and « Fruits à coque » outlined in its column, and its detail « Peut contenir, 1 » « Fruits à coque » alone, with no nut, between « Contient » and « Ne contient pas, 9 », as AL-M4-fiche and AL-M4-detail draw them", async ({
  page,
}) => {
  await openTheSheet(page, "traces", COOKIE);

  await expect(allergensPart(page).locator(".ui-section-meta")).toHaveText("4 sur 14");
  const lines = allergensPart(page).locator(".recipe-facts-tags");
  await expect(lines).toHaveText(["Gluten (blé)ŒufsSojaLait", "Peut contenirFruits à coque"]);
  await expect(lines.nth(1).locator(".ui-tag")).toHaveAttribute("data-tone", "outline");
  await expect(valuesPart(page).locator(".ui-section-meta")).toHaveText("une pièce de 55 g");
  await keepScreen(page);

  await openTheAllergens(page, COOKIE_ALLERGENS, COOKIE.id);
  nameTheScreen(page, { screen: Screen.RecipeSheet, state: "allergens-detail-traces" });

  const detail = allergensDetail(page);
  await expect(detail.locator(".recipe-facts-label")).toHaveText([
    "Contient, 4",
    "Peut contenir, 1",
    "Ne contient pas, 9",
    "Par composant, tous saisis",
  ]);
  await expect(
    detail.getByRole("list", { name: "Peut contenir, 1" }).getByRole("listitem"),
  ).toHaveText(["Fruits à coqueChocolat noir 64 %"]);
  const chocolate = rowNamed(
    detail.getByRole("list", { name: "Par composant, tous saisis" }),
    "Chocolat noir 64 %",
  );
  await expect(chocolate.locator(".ui-tag")).toHaveText([
    "Soja",
    "Lait",
    "traces de fruits à coque",
  ]);
  await expect(chocolate.locator(".ui-tag").last()).toHaveAttribute("data-tone", "outline");
  await expect(
    rowNamed(detail.getByRole("list", { name: "Par composant, tous saisis" }), "Sucre semoule"),
  ).toContainText("aucun");
  await keepScreen(page);
});

test("CPT-26.7 AC3: « Saisir » on the citron vert opens its sheet « Modifier » over the recipe; saved with none and its values, the detail comes back read again, all typed, and the column reads again, the recipe complete", async ({
  page,
}) => {
  await openTheSheet(page, "allergens-typed", EXAMPLE_TART);
  await openTheAllergens(page, TART_ALLERGENS);
  answerCommand(page, { command: "readArticle", arguments: [LIME_ID], answer: LIME_HELD.article });
  answerEveryCallUnlessAnswered(page, "preview_label_name", {
    runs: [{ text: "citron vert", bold: false }],
    note: null,
  });

  await rowNamed(allergensDetail(page), "Citron vert, zestes")
    .getByRole("button", { name: "Saisir" })
    .click();

  const sheet = page.getByRole("dialog", { name: "Citron vert" });
  await expect(sheet).toBeVisible();
  await expect(allergensDetail(page)).toHaveCount(0);
  await sheet.getByRole("combobox", { name: "D'après" }).click();
  await page.getByRole("option", { name: "Table de référence" }).click();
  const typed = ["30", "0,2", "0", "1,9", "1,7", "0,7", "0"];
  const labels = [
    "Énergie",
    "Matières grasses",
    "dont saturées",
    "Glucides",
    "dont sucres",
    "Protéines",
    "Sel",
  ];
  for (const [at, label] of labels.entries()) {
    await sheet.getByRole("textbox", { name: label, exact: true }).fill(typed[at] ?? "");
  }
  const changes = answerCommand(page, {
    command: "changeArticle",
    arguments: [
      LIME_ID,
      {
        labelName: "",
        allergens: [],
        cereals: [],
        nutKinds: [],
        traces: [],
        nutrition: {
          energy: "30",
          fat: "0,2",
          saturates: "0",
          carbohydrate: "1,9",
          sugars: "1,7",
          protein: "0,7",
          salt: "0",
        },
        valuesSource: "reference_table",
      },
    ],
    answer: LIME_HELD.article,
  });
  answerCommand(page, {
    command: "readRecipeSheet",
    arguments: [EXAMPLE_TART.id],
    answer: TART_SHEET_COMPLETE,
  });
  answerCommand(page, {
    command: "readRecipeAllergens",
    arguments: [EXAMPLE_TART.id],
    answer: TART_ALLERGENS_TYPED,
  });

  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toBeHidden();
  expect(changes).toHaveLength(1);
  const detail = allergensDetail(page);
  await expect(detail).toBeVisible();
  await expect(detail.locator(".recipe-facts-label")).toHaveText([
    "Contient, 3",
    "Ne contient pas, 11",
    "Par composant, tous saisis",
  ]);
  await expect(rowNamed(detail, "Citron vert, zestes")).toHaveText(
    "Citron vert, zestesIngrédientaucun",
  );
  await expect(detail.getByRole("button", { name: "Saisir" })).toHaveCount(0);
  await detail.getByRole("button", { name: "Fermer" }).click();
  await expect(allergensPart(page).locator(".ui-line")).toHaveCount(0);
  await expect(valuesPart(page).locator(".ui-line").first()).toHaveText(/^Énergie\s*496 kcal$/u);
  await checkScreen(page);
});

test("CPT-26.7: a detail open reads again when what the database holds changed, an assistant's write", async ({
  page,
}) => {
  await openTheSheet(page, "detail-read-again", EXAMPLE_TART);
  await openTheAllergens(page, TART_ALLERGENS);
  answerCommand(page, {
    command: "readRecipeAllergens",
    arguments: [EXAMPLE_TART.id],
    answer: TART_ALLERGENS_TYPED,
  });
  answerCommand(page, {
    command: "readRecipeSheet",
    arguments: [EXAMPLE_TART.id],
    answer: TART_SHEET_COMPLETE,
  });

  await page.evaluate(() => window.dispatchEvent(new Event("comptoir:data-changed")));

  await expect(allergensDetail(page).locator(".recipe-facts-label").last()).toHaveText(
    "Par composant, tous saisis",
  );
  await expect(allergensPart(page).locator(".ui-line")).toHaveCount(0);
});

test("CPT-26.7 AC4, AC5: « Détail » of the values opens their sheet: the seven rows « Pour 100 g » and « Une pièce », the « dont » muted, and what each component brings to a batch, the citron vert flagged with « Saisir », as AL-detail-valeurs lays it out", async ({
  page,
}) => {
  await openTheSheet(page, "values-detail", EXAMPLE_TART);
  answerCommand(page, {
    command: "readRecipeValues",
    arguments: [EXAMPLE_TART.id],
    answer: TART_VALUES,
  });

  await valuesPart(page).getByRole("button", { name: "Détail" }).click();

  const detail = valuesDetail(page);
  await expect(detail).toHaveAccessibleDescription("Tirées des composants, cuisson comprise.");
  const table = detail.getByRole("table", { name: "Valeurs nutritionnelles" });
  await expect(table.getByRole("columnheader")).toHaveText(["Pour 100 g", "Une pièce"]);
  await expect(table.locator("tbody tr")).toHaveText([
    "Énergie494 kcal494 kcal",
    "Matières grasses27 g27 g",
    "dont saturées16 g16 g",
    "Glucides57 g57 g",
    "dont sucres47 g47 g",
    "Protéines6,3 g6,3 g",
    "Sel0,13 g0,13 g",
  ]);
  await expect(table.locator(".recipe-facts-muted")).toHaveText(["dont saturées", "dont sucres"]);
  const components = detail.getByRole("list", { name: "Par composant, une fournée" });
  await expect(components.getByRole("listitem")).toHaveText([
    "Crème citron600 g2 623 kcal",
    "Pâte sucrée360 g1 889 kcal",
    "Meringue italienne300 g1 265 kcal",
    "Beurre doux 82 %, pour les moules20 g149 kcal",
    "Citron vert, zestes1 pièce, valeurs pas saisiesSaisir",
  ]);
  const lime = rowNamed(components, "Citron vert, zestes");
  await expect(lime).toHaveAttribute("data-flagged", "");
  await expect(lime.locator("small")).toHaveAttribute("data-tone", "warn");
  await keepScreen(page);

  await detail.getByRole("button", { name: "Fermer" }).click();
  await expect(detail).toBeHidden();
});

test("CPT-26.7 AC4, AC5: the Paris-brest before its weight after baking gives a piece in « Valeurs » and says that per 100 g waits for it, whose « Saisir » opens the yield's form in Édition, as AL-M1-colonne draws it", async ({
  page,
}) => {
  await openTheSheet(page, "values-no-weight", PARIS_BREST);

  await expect(valuesPart(page).locator(".ui-section-meta")).toHaveText("une pièce");
  await expect(valuesPart(page).locator(".ui-line")).toHaveText([
    /^Énergie\s*621 kcal$/u,
    /^Matières grasses\s*48 g$/u,
    /^Sucres\s*13 g$/u,
    /^Sel\s*0,40 g$/u,
    /^Pour 100 gpoids d'une pièce après cuisson à saisir\s*Saisir$/u,
  ]);
  await keepScreen(page);
  const editing = aRecipe().withId(PARIS_BREST.id).named("Paris-brest individuel").build();
  answerTheRecipePage(page, {
    recipe: editing,
    cost: aRecipeCost().of(editing).build(),
    categories: [TARTS, BASES],
  });

  await valuesPart(page).getByRole("button", { name: "Saisir" }).click();

  await expect(page).toHaveURL(
    new RegExp(`${generatePath(Path.Recipe, { id: PARIS_BREST.id })}$`, "u"),
  );
  await expect(
    page.getByRole("textbox", { name: "Poids d'une pièce après cuisson", exact: true }),
  ).toBeVisible();
});

test("CPT-26.7 AC5: a base with no allergen says « aucun sur 14 » and what that means, and its values per 100 g, as AL-M5-sans-allergene draws it", async ({
  page,
}) => {
  await openTheSheet(page, "no-allergen", COULIS);

  await expect(allergensPart(page).locator(".ui-section-meta")).toHaveText("aucun sur 14");
  await expect(allergensPart(page).locator(".ui-tag")).toHaveCount(0);
  await expect(allergensPart(page).getByText("Ne contient aucun des 14, ni trace.")).toBeVisible();
  await expect(valuesPart(page).locator(".ui-section-meta")).toHaveText("pour 100 g");
  await expect(valuesPart(page).locator(".ui-line")).toHaveText([
    /^Énergie\s*113 kcal$/u,
    /^Matières grasses\s*< 0,5 g$/u,
    /^Sucres\s*27 g$/u,
    /^Sel\s*0 g$/u,
  ]);
  await keepScreen(page);
});
