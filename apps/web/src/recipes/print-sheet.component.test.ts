import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { PrinterShown, RecipeTiles } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import {
  COOKIE_POSTER_IN_BLACK_AND_WHITE,
  TART_POSTER_IN_BLACK_AND_WHITE,
  TART_POSTER_IN_COLOUR,
} from "../testing/posters-answered-by-the-core.ts";
import { answerTheLabel, type LabelOfTheExample } from "../testing/recipe-label-answered.ts";
import {
  COOKIE_LABEL_OF_THE_EXAMPLE,
  COOKIE_SHEET_OF_THE_EXAMPLE,
  TART_LABEL_OF_THE_EXAMPLE,
  TART_SHEET_OF_THE_EXAMPLE,
} from "../testing/recipes-facts-answered-by-the-core.ts";
import {
  LONG,
  MADE_REFUSED,
  MID,
  PRODUCT_LABELS_ANSWERED,
  TARTELETTE_AND_COOKIE,
  TARTELETTE_SAID,
} from "../testing/product-labels-answered-by-the-core.ts";
import { RECIPES } from "../testing/sales-of-the-forecast.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  VITRINE_TARTELETTE,
  WINDOW_LABELS_ANSWERED,
} from "../testing/window-labels-answered-by-the-core.ts";

// Examples, on the fictional example data set (CPT-26.15): the sheet "Imprimer" of the tab
// Étiquette of the tartelette and of the cookie, their posters as the core writes them on the
// example data, word for word (posters-answered-by-the-core.ts), laid out as `AL-R-affiche` and
// `AL-R-affiche-traces` of `SCREENS_AL` draw them. The printers are examples: no test reaches a
// printer of the system.

const TART: LabelOfTheExample = {
  sheet: TART_SHEET_OF_THE_EXAMPLE,
  label: TART_LABEL_OF_THE_EXAMPLE,
};
const COOKIE: LabelOfTheExample = {
  sheet: COOKIE_SHEET_OF_THE_EXAMPLE,
  label: COOKIE_LABEL_OF_THE_EXAMPLE,
};

/** Three printers, the default one first, as the core lists them. */
const PRINTERS: PrinterShown[] = [
  { name: "Imprimante du bureau", isDefault: true },
  { name: "Imprimante de la cuisine", isDefault: false },
  { name: "Imprimante du salon", isDefault: false },
];

/** What the core says of a printer the system no longer lists, word for word. */
const UNKNOWN_PRINTER =
  "L'imprimante «\u00a0Imprimante du bureau\u00a0» n'est plus disponible\u00a0: choisis-en une autre.";

const sheetOf = (page: Page) => page.getByRole("dialog", { name: "Imprimer" });
const previewOf = (page: Page) => sheetOf(page).locator(".print-sheet-paper img");

/** The tab of the recipe, the printers and its poster in black and white answered. */
function answerThePrint(
  page: Page,
  recipe: LabelOfTheExample,
  poster = TART_POSTER_IN_BLACK_AND_WHITE,
) {
  answerTheLabel(page, recipe);
  answerCommand(page, { command: "listPrinters", arguments: [], answer: PRINTERS });
  return answerCommand(page, {
    command: "writeAllergenPoster",
    arguments: [recipe.sheet.id, "black_and_white"],
    answer: poster,
  });
}

/** Opens the tab and presses "Imprimer" in its toolbar, then waits for the page drawn. */
async function openTheSheet(page: Page, state: string, recipe: LabelOfTheExample): Promise<void> {
  await openScreen(page, {
    screen: Screen.RecipeLabel,
    state,
    path: generatePath(Path.RecipeLabel, { id: recipe.sheet.id }),
  });
  await page.getByRole("button", { name: "Imprimer", exact: true }).click();
  await expect(sheetOf(page)).toBeVisible();
  await expect(previewOf(page)).toBeVisible();
  await expect(sheetOf(page).getByRole("combobox", { name: "Imprimante" })).toHaveText(
    "Imprimante du bureau",
  );
}

test("CPT-26.10 AC1, AC2: « Imprimer » on the tartelette's tab opens the sheet on « Affiche », its preview the poster's page, « A4, une recette par page », the default printer, 1 copy and « Noir et blanc », and says the citron vert is not typed, as AL-R-affiche lays it out", async ({
  page,
}) => {
  const written = answerThePrint(page, TART);
  await openTheSheet(page, "label-print-poster", TART);

  const sheet = sheetOf(page);
  await expect(sheet).toHaveAccessibleDescription("Tartelette citron meringuée");
  await expect(sheet.getByRole("radiogroup", { name: "Format" }).getByRole("radio")).toHaveText([
    "Affiche",
    "Étiquettes vitrine",
    "Étiquettes produit",
  ]);
  await expect(sheet.getByRole("radio", { name: "Affiche" })).toBeChecked();
  await expect(previewOf(page)).toHaveAccessibleName(
    "Aperçu de l'affiche de Tartelette citron meringuée",
  );
  await expect(sheet.locator(".print-sheet-caption")).toHaveText("A4, une recette par page");
  await expect(sheet.getByRole("group", { name: "Copies" })).toContainText("1");
  await expect(sheet.getByRole("button", { name: "Une copie de moins" })).toBeDisabled();
  await expect(sheet.getByRole("radio", { name: "Noir et blanc" })).toBeChecked();
  await expect(sheet.locator(".ui-callout")).toHaveText(
    "Citron vert, allergènes pas saisis. L'affiche imprime les trois allergènes connus.",
  );
  await expect(sheet.locator(".ui-sheet-actions").getByRole("button")).toHaveText([
    "Annuler",
    "Enregistrer en PDF",
    "Imprimer",
  ]);
  await expect(sheet.getByRole("button", { name: "Enregistrer en PDF" })).toBeEnabled();
  expect(written).toHaveLength(1);
  // The page on its paper, 236 points wide, as tall as an A4 page is for its width.
  const paper = await sheet.locator(".print-sheet-paper").boundingBox();
  expect([paper?.width, paper?.height]).toEqual([236, 334]);
  await keepScreen(page);
});

test("CPT-26.10 AC3: the cookie's sheet says nothing before printing, its preview the poster with « Peut contenir », as AL-R-affiche-traces lays it out", async ({
  page,
}) => {
  answerThePrint(page, COOKIE, COOKIE_POSTER_IN_BLACK_AND_WHITE);
  await openTheSheet(page, "label-print-poster-traces", COOKIE);

  await expect(sheetOf(page)).toHaveAccessibleDescription("Cookie chocolat");
  await expect(sheetOf(page).locator(".ui-callout")).toHaveCount(0);
  await expect(previewOf(page)).toHaveAccessibleName("Aperçu de l'affiche de Cookie chocolat");
  await keepScreen(page);
});

test("CPT-26.10 AC4: « Couleur » writes the poster again in colour, its page shown in place of the one in black and white", async ({
  page,
}) => {
  answerThePrint(page, TART);
  const inColour = answerCommand(page, {
    command: "writeAllergenPoster",
    arguments: [TART.sheet.id, "colour"],
    answer: TART_POSTER_IN_COLOUR,
  });
  await openTheSheet(page, "label-print-poster-colour", TART);
  const before = await previewOf(page).getAttribute("src");

  await sheetOf(page).getByRole("radio", { name: "Couleur", exact: true }).click();

  await expect.poll(() => inColour.length).toBe(1);
  await expect(sheetOf(page).getByRole("radio", { name: "Couleur", exact: true })).toBeChecked();
  await expect(previewOf(page)).toBeVisible();
  await expect(previewOf(page)).not.toHaveAttribute("src", before ?? "");
  await checkScreen(page);
});

test("CPT-26.10 AC5: « Imprimer » with 2 copies sends the poster held and 2 copies to the printer chosen, and the sheet closes", async ({
  page,
}) => {
  answerThePrint(page, TART);
  const printed = answerCommand(page, {
    command: "printDocument",
    arguments: [TART_POSTER_IN_BLACK_AND_WHITE.document, "Imprimante du bureau", 2],
    answer: null,
  });
  await openTheSheet(page, "label-print-poster-copies", TART);

  await sheetOf(page).getByRole("button", { name: "Une copie de plus" }).click();
  await expect(sheetOf(page).getByRole("group", { name: "Copies" })).toContainText("2");
  await sheetOf(page).getByRole("button", { name: "Imprimer", exact: true }).click();

  await expect.poll(() => printed.length).toBe(1);
  await expect(sheetOf(page)).toBeHidden();
});

test("CPT-26.10 AC5: a printer the system no longer lists is said under « Imprimante », the sheet staying open", async ({
  page,
}) => {
  answerThePrint(page, TART);
  failCommand(page, {
    command: "printDocument",
    arguments: [TART_POSTER_IN_BLACK_AND_WHITE.document, "Imprimante du bureau", 1],
    refusal: {
      kind: "unknown_printer",
      message: UNKNOWN_PRINTER,
      data: { field: "printer" },
    },
  });
  await openTheSheet(page, "label-print-poster-refused", TART);

  await sheetOf(page).getByRole("button", { name: "Imprimer", exact: true }).click();

  await expect(
    sheetOf(page).getByRole("combobox", { name: "Imprimante" }),
  ).toHaveAccessibleDescription(UNKNOWN_PRINTER);
  await expect(sheetOf(page)).toBeVisible();
  await checkScreen(page);
});

test("CPT-26.10 AC5: « Enregistrer en PDF » asks the core to save the poster held; cancelled the sheet stays, written it closes", async ({
  page,
}) => {
  answerThePrint(page, TART);
  const saved = answerCommand(page, {
    command: "saveDocument",
    arguments: [TART_POSTER_IN_BLACK_AND_WHITE.document],
    answer: { outcome: "cancelled" },
  });
  await openTheSheet(page, "label-print-poster-save", TART);
  const save = sheetOf(page).getByRole("button", { name: "Enregistrer en PDF" });

  await save.click();
  await expect.poll(() => saved.length).toBe(1);
  await expect(sheetOf(page)).toBeVisible();
  await expect(save).toBeEnabled();

  answerCommand(page, {
    command: "saveDocument",
    arguments: [TART_POSTER_IN_BLACK_AND_WHITE.document],
    answer: { outcome: "written", file: "/Exemple/Allergènes, Tartelette citron meringuée.pdf" },
  });
  await save.click();
  await expect(sheetOf(page)).toBeHidden();
});

// Examples, on the fictional example data set (CPT-26.15): the format "Étiquettes vitrine" of the
// tartelette's sheet "Imprimer", the labels as the core writes them on the example data for each
// sheet the steps reach, word for word (window-labels-answered-by-the-core.ts), and the recipes of
// the station as the core lists them, laid out as `AL-imprimer-vitrine` and `AL-R-ajouter` draw
// them.

const EVERY_RECIPE = { search: "", toLookAt: false, categoryId: null };
const EVERY_PART = { labour: true, energy: true, workshop: true };

const rowsOf = (page: Page) =>
  sheetOf(page).getByRole("list", { name: "Sur la feuille" }).getByRole("listitem");
const countOf = (page: Page) => sheetOf(page).locator(".window-labels-count");
const stepperOf = (page: Page, name: string) =>
  sheetOf(page).getByRole("group", { name: `Étiquettes de ${name}` });
const popoverOf = (page: Page) => page.getByRole("dialog", { name: "Ajouter une recette" });

/** The poster's sheet answered, then the labels of every sheet the steps reach, and the recipes. */
function answerTheLabels(page: Page) {
  answerThePrint(page, TART);
  answerCommand(page, {
    command: "listRecipes",
    arguments: [EVERY_RECIPE, null, EVERY_PART],
    answer: RECIPES,
  });
  for (const { labels, sheet, answer } of WINDOW_LABELS_ANSWERED) {
    answerCommand(page, { command: "writeWindowLabels", arguments: [labels, sheet], answer });
  }
}

/** Opens the sheet of the tartelette's tab, then chooses "Étiquettes vitrine". */
async function openTheLabels(page: Page, state: string): Promise<void> {
  await openTheSheet(page, state, TART);
  await sheetOf(page).getByRole("radio", { name: "Étiquettes vitrine" }).click();
  await expect(countOf(page)).toHaveText("1 sur 8");
  await expect(previewOf(page)).toBeVisible();
}

/** Adds a recipe from the popover of "Ajouter une recette", then waits for its count. */
async function add(page: Page, name: string, count: string): Promise<void> {
  await sheetOf(page).getByRole("button", { name: "Ajouter une recette" }).click();
  await popoverOf(page)
    .getByRole("option", { name: new RegExp(`^${name}`, "u") })
    .click();
  await expect(popoverOf(page)).toBeHidden();
  await expect(countOf(page)).toHaveText(count);
}

/** One label more of a recipe, then waits for the count. */
async function more(page: Page, name: string, count: string): Promise<void> {
  await stepperOf(page, name).getByRole("button", { name: "Une étiquette de plus" }).click();
  await expect(countOf(page)).toHaveText(count);
}

/** The flan, the cookie and the financier added, then each recipe raised to 2: "8 sur 8". */
async function fillTheSheet(page: Page): Promise<void> {
  await add(page, "Flan vanille", "2 sur 8");
  await add(page, "Cookie chocolat", "3 sur 8");
  await add(page, "Financier", "4 sur 8");
  await more(page, "Tartelette citron meringuée", "5 sur 8");
  await more(page, "Flan vanille", "6 sur 8");
  await more(page, "Cookie chocolat", "7 sur 8");
  await more(page, "Financier", "8 sur 8");
}

test("CPT-26.11 AC1, AC5: « Étiquettes vitrine » starts on the tartelette at 1 label, « 1 sur 8 »; « Ajouter une recette » opens the recipes of the station without the tartelette, as AL-R-ajouter lays it out", async ({
  page,
}) => {
  answerTheLabels(page);
  await openTheLabels(page, "label-print-window-add");

  const sheet = sheetOf(page);
  await expect(sheet.getByRole("radiogroup", { name: "Format" }).getByRole("radio")).toHaveText([
    "Affiche",
    "Étiquettes vitrine",
    "Étiquettes produit",
  ]);
  await expect(sheet.getByRole("radio", { name: "Étiquettes vitrine" })).toBeChecked();
  await expect(rowsOf(page)).toHaveText(["Tartelette citron meringuée1"]);
  await expect(sheet.locator(".print-sheet-caption")).toHaveText("A4, 8 étiquettes de 105 × 74 mm");
  await expect(previewOf(page)).toHaveAccessibleName(
    "Aperçu de la feuille 1 des étiquettes vitrine",
  );
  await expect(sheet.getByRole("group", { name: "Feuilles" })).toContainText("1");
  await expect(sheet.locator(".ui-callout")).toHaveText(VITRINE_TARTELETTE.said ?? "");
  await expect(sheet.locator(".ui-pager")).toHaveCount(0);

  await sheet.getByRole("button", { name: "Ajouter une recette" }).click();
  await expect(
    popoverOf(page).getByRole("combobox", { name: "Chercher une recette" }),
  ).toBeFocused();
  const options = popoverOf(page).getByRole("option");
  await expect(options.first()).toHaveText("Flan vanilleTartes et flans");
  await expect(options.filter({ hasText: "Tartelette citron meringuée" })).toHaveCount(0);
  await expect(options).toHaveCount(14);
  await keepScreen(page);
});

test("CPT-26.11 AC1: the flan, the cookie and the financier added and each recipe raised to 2, it says « 8 sur 8 » and the preview is full, as AL-imprimer-vitrine lays it out", async ({
  page,
}) => {
  answerTheLabels(page);
  await openTheLabels(page, "label-print-window");

  await fillTheSheet(page);

  await expect(rowsOf(page)).toHaveText([
    "Tartelette citron meringuée2",
    "Flan vanille2",
    "Cookie chocolat2",
    "Financier2",
  ]);
  await expect(previewOf(page)).toBeVisible();
  await expect(sheetOf(page).locator(".ui-callout")).toHaveText(VITRINE_TARTELETTE.said ?? "");
  // The pointer off the last stepper pressed, as the mockup draws no hover.
  await page.mouse.move(0, 0);
  await keepScreen(page);
  // The recipes on the sheet are not offered again.
  await sheetOf(page).getByRole("button", { name: "Ajouter une recette" }).click();
  await expect(popoverOf(page).getByRole("option")).toHaveCount(11);
  await page.keyboard.press("Escape");
  await expect(popoverOf(page)).toBeHidden();
  await checkScreen(page);
});

test("CPT-26.11 AC3: the tartelette raised to 6, it says « 12 sur 16, 2 feuilles » and the pager shows the second sheet", async ({
  page,
}) => {
  answerTheLabels(page);
  await openTheLabels(page, "label-print-window-two-sheets");
  await fillTheSheet(page);

  await more(page, "Tartelette citron meringuée", "9 sur 16, 2 feuilles");
  await more(page, "Tartelette citron meringuée", "10 sur 16, 2 feuilles");
  await more(page, "Tartelette citron meringuée", "11 sur 16, 2 feuilles");
  await more(page, "Tartelette citron meringuée", "12 sur 16, 2 feuilles");
  await expect(sheetOf(page).locator(".ui-pager")).toContainText("Feuille 1 sur 2");

  await sheetOf(page).getByRole("button", { name: "Feuille suivante" }).click();

  await expect(sheetOf(page).locator(".ui-pager")).toContainText("Feuille 2 sur 2");
  await expect(previewOf(page)).toHaveAccessibleName(
    "Aperçu de la feuille 2 des étiquettes vitrine",
  );
  await keepScreen(page);
});

test("CPT-26.11 AC3: a recipe brought to 0 leaves the sheet, the tab's recipe included, and nothing is left to print", async ({
  page,
}) => {
  answerTheLabels(page);
  await openTheLabels(page, "label-print-window-empty");
  await add(page, "Flan vanille", "2 sur 8");

  await stepperOf(page, "Flan vanille")
    .getByRole("button", { name: "Une étiquette de moins" })
    .click();
  await expect(countOf(page)).toHaveText("1 sur 8");
  await expect(rowsOf(page)).toHaveText(["Tartelette citron meringuée1"]);
  await stepperOf(page, "Tartelette citron meringuée")
    .getByRole("button", { name: "Une étiquette de moins" })
    .click();

  await expect(countOf(page)).toHaveText("0 sur 8");
  await expect(rowsOf(page)).toHaveCount(0);
  await expect(sheetOf(page).getByRole("button", { name: "Imprimer", exact: true })).toBeDisabled();
  await expect(sheetOf(page).getByRole("button", { name: "Enregistrer en PDF" })).toBeDisabled();
  await expect(sheetOf(page).locator(".ui-callout")).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-26.11 AC4: « Imprimer » with « Feuilles » at 2 sends the labels held and 2 copies to the printer, and the sheet closes", async ({
  page,
}) => {
  answerTheLabels(page);
  const printed = answerCommand(page, {
    command: "printDocument",
    arguments: [VITRINE_TARTELETTE.document ?? "", "Imprimante du bureau", 2],
    answer: null,
  });
  await openTheLabels(page, "label-print-window-sheets");

  await sheetOf(page).getByRole("button", { name: "Une feuille de plus" }).click();
  await expect(sheetOf(page).getByRole("group", { name: "Feuilles" })).toContainText("2");
  await sheetOf(page).getByRole("button", { name: "Imprimer", exact: true }).click();

  await expect.poll(() => printed.length).toBe(1);
  await expect(sheetOf(page)).toBeHidden();
});

test("CPT-26.11 AC4: « Enregistrer en PDF » asks the core to save the labels held", async ({
  page,
}) => {
  answerTheLabels(page);
  const saved = answerCommand(page, {
    command: "saveDocument",
    arguments: [VITRINE_TARTELETTE.document ?? ""],
    answer: { outcome: "written", file: "/Exemple/Étiquettes vitrine.pdf" },
  });
  await openTheLabels(page, "label-print-window-save");

  await sheetOf(page).getByRole("button", { name: "Enregistrer en PDF" }).click();

  await expect.poll(() => saved.length).toBe(1);
  await expect(sheetOf(page)).toBeHidden();
});

test("CPT-26.11 AC5: « Ajouter une recette » is reached with the keyboard, and Enter adds the recipe highlighted", async ({
  page,
}) => {
  answerTheLabels(page);
  await openTheLabels(page, "label-print-window-keyboard");
  const more = stepperOf(page, "Tartelette citron meringuée").getByRole("button", {
    name: "Une étiquette de plus",
  });
  await more.focus();

  await page.keyboard.press("Tab");
  await expect(sheetOf(page).getByRole("button", { name: "Ajouter une recette" })).toBeFocused();
  await page.keyboard.press("Enter");
  const search = popoverOf(page).getByRole("combobox", { name: "Chercher une recette" });
  await expect(search).toBeFocused();
  await expect(popoverOf(page).getByRole("option")).toHaveCount(14);
  await page.keyboard.press("ArrowDown");
  await expect(popoverOf(page).getByRole("option", { selected: true })).toHaveText(
    "Cookie chocolatBiscuits",
  );
  await page.keyboard.press("ArrowUp");
  await expect(popoverOf(page).getByRole("option", { selected: true })).toHaveText(
    "Flan vanilleTartes et flans",
  );
  await page.keyboard.press("Enter");

  await expect(countOf(page)).toHaveText("2 sur 8");
  await expect(rowsOf(page)).toHaveText(["Tartelette citron meringuée1", "Flan vanille1"]);
  await checkScreen(page);
});

// Examples, on the fictional example data set (CPT-26.15) and two recipes of the tests added to it:
// the format "Étiquettes produit" of the tartelette's sheet "Imprimer", the labels as the core
// writes them for each sheet the steps reach, word for word
// (product-labels-answered-by-the-core.ts), laid out as `AL-imprimer-produit`,
// `AL-M8-deux-feuilles` and `AL-R-declaration-courte` draw them.

const madeOf = (page: Page) => sheetOf(page).getByRole("textbox", { name: "Fait le" });

/**
 * The recipes of the station with the two recipes of the tests in the entremets, "Recette
 * mi-longue exemple" and "Recette longue exemple": their tiles are examples, only their names and
 * their category read by "Ajouter une recette".
 */
function withTheRecipesOfTheTests(): RecipeTiles {
  const lines = RECIPES.lines.map((line) => {
    const first = line.recipes[0];
    if (line.category?.name !== "Entremets" || first === undefined) {
      return line;
    }
    const ofTheTests = [
      { id: MID, name: "Recette mi-longue exemple" },
      { id: LONG, name: "Recette longue exemple" },
    ].map(({ id, name }) => ({
      ...first,
      id,
      name,
      batchShown: "10 pièces",
      tile: first.tile === null ? null : { ...first.tile, recipeId: id },
    }));
    return {
      ...line,
      countShown: "3 recettes",
      recipes: [...line.recipes, ...ofTheTests],
    };
  });
  return { ...RECIPES, count: RECIPES.count + 2, countShown: "17 recettes", lines };
}

/** The poster's sheet answered, then the product labels of every sheet the steps reach. */
function answerTheProductLabels(page: Page, recipes: RecipeTiles = RECIPES) {
  answerThePrint(page, TART);
  answerCommand(page, {
    command: "listRecipes",
    arguments: [EVERY_RECIPE, null, EVERY_PART],
    answer: recipes,
  });
  for (const { labels, made, sheet, answer } of PRODUCT_LABELS_ANSWERED) {
    answerCommand(page, {
      command: "writeProductLabels",
      arguments: [labels, made, sheet],
      answer,
    });
  }
}

/** Opens the sheet of the tartelette's tab, then chooses "Étiquettes produit". */
async function openTheProductLabels(page: Page, state: string): Promise<void> {
  await openTheSheet(page, state, TART);
  await sheetOf(page).getByRole("radio", { name: "Étiquettes produit" }).click();
  await expect(countOf(page)).toHaveText("12 sur 21");
  await expect(stepperOf(page, "Tartelette citron meringuée")).toContainText("12");
  await expect(previewOf(page)).toBeVisible();
}

test("CPT-26.12 AC1: « Étiquettes produit » starts the tartelette at 12; the cookie added starts at 9, what is left, « 21 sur 21 », « Fait le » « 30 nov. 2026 » and the callout, as AL-imprimer-produit lays it out", async ({
  page,
}) => {
  answerTheProductLabels(page);
  await openTheProductLabels(page, "label-print-product");
  const sheet = sheetOf(page);
  await expect(sheet.getByRole("radio", { name: "Étiquettes produit" })).toBeChecked();
  await expect(rowsOf(page)).toHaveText(["Tartelette citron meringuée12"]);

  await add(page, "Cookie chocolat", "21 sur 21");

  await expect(rowsOf(page)).toHaveText(["Tartelette citron meringuée12", "Cookie chocolat9"]);
  await expect(madeOf(page)).toHaveValue("30 nov. 2026");
  await expect(sheet.locator(".print-sheet-caption")).toHaveText(
    "A4, 21 étiquettes de 70 × 42,3 mm",
  );
  await expect(previewOf(page)).toHaveAccessibleName(
    "Aperçu de la feuille 1 des étiquettes produit",
  );
  await expect(sheet.locator(".ui-callout")).toHaveText(TARTELETTE_SAID);
  await expect(sheet.locator(".ui-pager")).toHaveCount(0);
  await expect(sheet.getByRole("group", { name: "Feuilles" })).toHaveCount(0);
  await expect(sheet.getByRole("button", { name: "Imprimer", exact: true })).toBeEnabled();
  await page.mouse.move(0, 0);
  await keepScreen(page);
});

test("CPT-26.12 AC1: the cookie raised to 24, it says « 36 sur 42, 2 feuilles » and the pager shows the second sheet, as AL-M8-deux-feuilles lays it out", async ({
  page,
}) => {
  answerTheProductLabels(page);
  await openTheProductLabels(page, "label-print-product-two-sheets");
  await add(page, "Cookie chocolat", "21 sur 21");

  for (let labels = 10; labels <= 24; labels += 1) {
    await more(page, "Cookie chocolat", `${12 + labels} sur 42, 2 feuilles`);
  }

  await expect(rowsOf(page)).toHaveText(["Tartelette citron meringuée12", "Cookie chocolat24"]);
  await expect(sheetOf(page).locator(".ui-pager")).toContainText("Feuille 1 sur 2");
  await page.mouse.move(0, 0);
  await keepScreen(page);
  await sheetOf(page).getByRole("button", { name: "Feuille suivante" }).click();
  await expect(sheetOf(page).locator(".ui-pager")).toContainText("Feuille 2 sur 2");
  await expect(previewOf(page)).toHaveAccessibleName(
    "Aperçu de la feuille 2 des étiquettes produit",
  );
  await checkScreen(page);
});

test("CPT-26.12 AC3: « Recette mi-longue exemple » takes the short declaration, said on its row unflagged; « Recette longue exemple » stays at 0, flagged, and the callout says why, as AL-R-declaration-courte lays it out", async ({
  page,
}) => {
  answerTheProductLabels(page, withTheRecipesOfTheTests());
  await openTheProductLabels(page, "label-print-product-short");

  await add(page, "Recette mi-longue exemple", "21 sur 21");
  await expect(stepperOf(page, "Recette mi-longue exemple")).toContainText("9");
  await add(page, "Recette longue exemple", "21 sur 21");

  await expect(rowsOf(page)).toHaveText([
    "Tartelette citron meringuée12",
    "Recette mi-longue exempleavec la déclaration courte9",
    "Recette longue exemplene tient pas sur l'étiquette0",
  ]);
  const mid = rowsOf(page).filter({ hasText: "Recette mi-longue exemple" });
  const long = rowsOf(page).filter({ hasText: "Recette longue exemple" });
  await expect(mid.locator("[data-flagged]")).toHaveCount(0);
  await expect(long.locator("[data-flagged]")).toHaveCount(1);
  await expect(
    stepperOf(page, "Recette longue exemple").getByRole("button", {
      name: "Une étiquette de plus",
    }),
  ).toBeDisabled();
  await expect(sheetOf(page).locator(".ui-callout p")).toHaveText([
    TARTELETTE_SAID,
    "Recette mi-longue exemple : avec toute sa déclaration, elle ne tient pas. Elle s'imprime avec la déclaration courte : énergie, matières grasses, acides gras saturés, sucres et sel.",
    "Recette longue exemple : même avec la déclaration courte, son étiquette ne tient pas sans réduire le texte sous 1,2 mm de hauteur de x. Elle n'est pas imprimée.",
  ]);
  await page.mouse.move(0, 0);
  await keepScreen(page);
});

test("CPT-26.12 AC4: « Fait le » changed to 1/12/2026 writes the labels again on that day, shown as the core writes it; a day not read is said under the field and nothing is printed", async ({
  page,
}) => {
  answerTheProductLabels(page);
  failCommand(page, {
    command: "writeProductLabels",
    arguments: [MADE_REFUSED.labels, MADE_REFUSED.made, MADE_REFUSED.sheet],
    refusal: MADE_REFUSED.refusal,
  });
  await openTheProductLabels(page, "label-print-product-made");
  await add(page, "Cookie chocolat", "21 sur 21");

  await madeOf(page).fill("1/12/2026");
  await madeOf(page).press("Enter");
  await expect(madeOf(page)).toHaveValue("1 déc. 2026");
  await expect(sheetOf(page).getByRole("button", { name: "Imprimer", exact: true })).toBeEnabled();

  await madeOf(page).fill("31 nov.");
  await madeOf(page).blur();

  await expect(
    sheetOf(page).getByText("Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11."),
  ).toBeVisible();
  await expect(madeOf(page)).toHaveValue("31 nov.");
  await expect(sheetOf(page).getByRole("button", { name: "Imprimer", exact: true })).toBeDisabled();
  await expect(sheetOf(page).getByRole("button", { name: "Enregistrer en PDF" })).toBeDisabled();
  await checkScreen(page);
});

test("CPT-26.12 AC5: « Imprimer » sends the labels held to the printer, one copy, and the sheet closes", async ({
  page,
}) => {
  answerTheProductLabels(page);
  const printed = answerCommand(page, {
    command: "printDocument",
    arguments: [TARTELETTE_AND_COOKIE.document ?? "", "Imprimante du bureau", 1],
    answer: null,
  });
  await openTheProductLabels(page, "label-print-product-print");
  await add(page, "Cookie chocolat", "21 sur 21");

  await sheetOf(page).getByRole("button", { name: "Imprimer", exact: true }).click();

  await expect.poll(() => printed.length).toBe(1);
  await expect(sheetOf(page)).toBeHidden();
});

test("CPT-26.12 AC5: « Enregistrer en PDF » asks the core to save the labels held", async ({
  page,
}) => {
  answerTheProductLabels(page);
  const saved = answerCommand(page, {
    command: "saveDocument",
    arguments: [TARTELETTE_AND_COOKIE.document ?? ""],
    answer: { outcome: "written", file: "/Exemple/Étiquettes produit.pdf" },
  });
  await openTheProductLabels(page, "label-print-product-save");
  await add(page, "Cookie chocolat", "21 sur 21");

  await sheetOf(page).getByRole("button", { name: "Enregistrer en PDF" }).click();

  await expect.poll(() => saved.length).toBe(1);
  await expect(sheetOf(page)).toBeHidden();
});
