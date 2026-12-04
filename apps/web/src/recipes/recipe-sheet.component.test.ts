import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { ShownRecipeSheet } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, commandsCalledBy, failCommand } from "../testing/command-answers.ts";
import { aRecipe, aStep } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional tart of the mockup (m1.html, view 4): the core is the test's, in the
// stage, and every value it writes is a literal here, as it writes it. The
// totals of the steps and the facts are those `src-tauri/tests/recipe_sheet.rs` pins.
const MESSAGE = "An example of a message.";

const TARTS = aCategory().build();
const BASES = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c2")
  .named("Bases")
  .coloured("lavender")
  .withIcon("layers")
  .build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const DOUGH_ID = "00000000-0000-4000-8000-0000000007a3";
const TOTALS = "40 min de travail, 25 min de Four exemple, 2 h de repos";

const TART: ShownRecipeSheet = {
  id: TART_ID,
  name: "Tartelette citron meringuée",
  categoryId: TARTS.id,
  icon: "tarte",
  batchShown: "12 pièces",
  facts: [
    { kind: "batch", value: "12", said: "pièces" },
    { kind: "working", value: "40 min", said: "de travail" },
    { kind: "appliance", value: "25 min", said: "de Four exemple" },
    { kind: "resting", value: "2 h", said: "de repos" },
  ],
  bases: [
    {
      id: "00000000-0000-4000-8000-0000000008b1",
      recipeId: "00000000-0000-4000-8000-0000000007a2",
      categoryId: BASES.id,
      icon: "pot-pate",
      nameShown: "Crème citron",
      quantityShown: "600 g",
    },
    {
      id: "00000000-0000-4000-8000-0000000008b2",
      recipeId: DOUGH_ID,
      categoryId: BASES.id,
      icon: "pot-pate",
      nameShown: "Pâte sucrée",
      quantityShown: "360 g",
    },
    {
      id: "00000000-0000-4000-8000-0000000008b3",
      recipeId: "00000000-0000-4000-8000-0000000007a4",
      categoryId: BASES.id,
      icon: "pot-pate",
      nameShown: "Meringue italienne",
      quantityShown: "300 g",
    },
  ],
  basesShown: "3 recettes",
  ingredients: [
    {
      id: "00000000-0000-4000-8000-0000000008b4",
      type: "ingredient",
      nameShown: "Beurre doux, pour les moules",
      quantityShown: "20 g",
    },
    {
      id: "00000000-0000-4000-8000-0000000008b5",
      type: "ingredient",
      nameShown: "Citron vert, zestes",
      quantityShown: "1 pièce",
    },
  ],
  ingredientsShown: "2 ingrédients",
  steps: [
    aStep(
      "01",
      "1",
      "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm en chassant l'air dans les angles, puis araser le bord au couteau. Piquer le fond.",
      { workingTime: ["15", "15 min"] },
    ),
    aStep(
      "02",
      "2",
      "Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler à la sortie du four et laisser refroidir sur grille.",
      { appliance: ["Four exemple", ["25", "25 min"]] },
    ),
    aStep(
      "03",
      "3",
      "Détendre la crème citron au fouet pour la lisser. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.",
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
      "Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau en gardant la flamme en mouvement.",
      { workingTime: ["15", "15 min"] },
    ),
    aStep(
      "06",
      "6",
      "Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.",
    ),
  ],
  stepTotals: TOTALS,
  dayShown: "30 nov. 2026",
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
      nameShown: "Farine T55",
      quantityShown: "475 g",
    },
  ],
  ingredientsShown: "1 ingrédient",
  steps: [],
  stepTotals: null,
  dayShown: "30 nov. 2026",
  printAvailable: true,
};

const sheetPath = (id: string) => generatePath(Path.RecipeSheet, { id });

/** Answers the two commands the sheet starts with, from now on: the sheet and the categories. */
function answerTheSheet(page: Page, sheet: ShownRecipeSheet): void {
  answerCommand(page, { command: "readRecipeSheet", arguments: [sheet.id], answer: sheet });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [TARTS, BASES] },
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

const section = (page: Page, name: RegExp) => page.getByRole("region", { name });
const bases = (page: Page) => section(page, /^Bases à préparer/u);
const toWeigh = (page: Page) => section(page, /^À peser/u);
const method = (page: Page) => section(page, /^Déroulé/u);
/** The names of the buttons of the screen, in its order: the back and forward of the toolbar first. */
const buttonsOf = (page: Page) =>
  page
    .getByRole("main")
    .getByRole("button")
    .evaluateAll((buttons) =>
      buttons.map((button) => button.getAttribute("aria-label") ?? button.textContent?.trim()),
    );
const modeSwitch = (page: Page) => page.getByRole("radiogroup", { name: "Mode de la recette" });

test("CPT-07.7 AC1: the bases show under « Bases à préparer » and the ingredients under « À peser », with their notes, the counts and the quantities as the core wrote them, right-aligned in one column", async ({
  page,
}) => {
  await openTheSheet(page, "default");

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART.name);
  await expect(bases(page).getByRole("heading")).toHaveText("Bases à préparer 3 recettes");
  await expect(bases(page).getByRole("listitem")).toHaveText([
    "Crème citronVoir sa fiche600 g",
    "Pâte sucréeVoir sa fiche360 g",
    "Meringue italienneVoir sa fiche300 g",
  ]);
  await expect(toWeigh(page).getByRole("heading")).toHaveText("À peser 2 ingrédients");
  await expect(toWeigh(page).getByRole("listitem")).toHaveText([
    "Beurre doux, pour les moules20 g",
    "Citron vert, zestes1 pièce",
  ]);
  await expect(method(page).getByRole("heading")).toHaveText(`Déroulé ${TOTALS}`);
  await expect(method(page).locator(".recipe-sheet-step-number")).toHaveText([
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
  ]);
  await expect(method(page).getByRole("listitem").nth(1)).toContainText("Four exemple 25 min");
  await expect(method(page).getByRole("listitem").nth(3)).toContainText("Repos 2 h");
  await expect(page.getByText("12 pièces par fournée", { exact: true })).toBeVisible();
  // One column of quantities, every one ending at the same right edge, beside a wider method.
  const quantities = page.locator(".recipe-sheet-quantity");
  // The right edge of the text itself, wherever its box ends.
  const rights = await quantities.evaluateAll((all) =>
    all.map((quantity) => {
      const text = document.createRange();
      text.selectNodeContents(quantity);
      return Math.round(text.getBoundingClientRect().right);
    }),
  );
  expect(rights).toHaveLength(5);
  expect(new Set(rights).size).toBe(1);
  const left = await bases(page).boundingBox();
  const right = await method(page).boundingBox();
  expect(right?.width ?? 0).toBeGreaterThan((left?.width ?? 0) * 1.5);
  expect(right?.x ?? 0).toBeGreaterThan((left?.x ?? 0) + (left?.width ?? 0));
  await keepScreen(page);
});

test("CPT-07.7 AC2: nothing on the sheet changes the recipe and no cost shows: no field, no cost asked, the print button and the mode switch the only controls", async ({
  page,
}) => {
  await openTheSheet(page, "read-only");

  await expect(page.getByRole("main").getByRole("textbox")).toHaveCount(0);
  await expect(page.getByRole("main").getByRole("combobox")).toHaveCount(0);
  await expect(page.getByRole("main").getByRole("spinbutton")).toHaveCount(0);
  await expect.poll(() => buttonsOf(page)).toEqual(["Précédent", "Suivant", "Imprimer"]);
  await expect(modeSwitch(page).getByRole("radio")).toHaveText(["Fiche technique", "Édition"]);
  await expect(modeSwitch(page).getByRole("radio", { name: "Fiche technique" })).toBeChecked();
  await expect(page.getByRole("main")).not.toContainText("€");
  await expect(page.getByRole("main")).not.toContainText("Coût");
  expect(commandsCalledBy(page)).toContain("read_recipe_sheet");
  expect(commandsCalledBy(page)).not.toContain("read_recipe_cost");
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
  await expect(toWeigh(page).getByRole("heading")).toHaveText("À peser 1 ingrédient");
  await expect(method(page)).toContainText("Aucune étape pour l'instant.");
});

test("CPT-07.7: the print button prints the page through the window, once", async ({ page }) => {
  // The print of the page counted instead of opened: a test never opens a dialog of printing.
  await page.addInitScript(() => {
    let printed = 0;
    window.print = () => {
      printed += 1;
      document.body.dataset.printed = String(printed);
    };
  });
  await openTheSheet(page, "printed");

  await page.getByRole("button", { name: "Imprimer" }).click();

  await expect(page.locator("body")).toHaveAttribute("data-printed", "1");
});

test("CPT-07.7: on a system whose window cannot print, as the core says, the sheet offers no print", async ({
  page,
}) => {
  await openTheSheet(page, "no-print", { ...TART, printAvailable: false });

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART.name);
  await expect.poll(() => buttonsOf(page)).toEqual(["Précédent", "Suivant"]);
  await expect(modeSwitch(page).getByRole("radio")).toHaveText(["Fiche technique", "Édition"]);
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
