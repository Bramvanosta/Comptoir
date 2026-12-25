import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { PrinterShown } from "../api/bindings.ts";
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
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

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
