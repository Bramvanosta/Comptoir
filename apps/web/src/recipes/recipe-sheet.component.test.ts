import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { ShownRecipeSheet } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, commandsCalledBy, failCommand } from "../testing/command-answers.ts";
import { aRecipe, aStep } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { roomAcross } from "../testing/geometry.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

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
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const DOUGH_ID = "00000000-0000-4000-8000-0000000007a3";
const TOTALS = "40 min de travail, 25 min de Four ventilé, 2 h de repos";

const TART: ShownRecipeSheet = {
  id: TART_ID,
  name: "Tartelette citron meringuée",
  categoryId: TARTS.id,
  icon: "tartelette",
  batchShown: "12 pièces",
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
  answerCommand(page, { command: "readRecipeSheet", arguments: [sheet.id], answer: sheet });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [TARTS, BASES] },
  });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: {
        toLookAtShown: "0",
        categories: [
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
    "Tartes et flans, 12 pièces par fournée",
  );
  // The recipe's own icon, in the hue of its category.
  await expect(toolbar.locator("> .ui-badge")).toHaveAttribute("data-colour", "gold");
  await expect(toolbar.getByRole("button", { name: "Précédent" })).toBeVisible();
  // The mode switch, a separator, then "Imprimer", in the mockup's order.
  await expect(toolbar.locator(".ui-toolbar-actions > *")).toHaveText([
    "Fiche techniqueÉdition",
    "",
    "Imprimer",
  ]);
  await expect(toolbar.locator(".ui-toolbar-actions > .ui-toolbar-separator")).toHaveCount(1);

  const sheet = page.locator(".recipe-sheet");
  await expect(sheet.getByRole("heading", { level: 2 })).toHaveText([
    "Bases à préparer",
    "À peser",
    "Déroulé",
  ]);
  await expect(sheet.locator(".ui-section-meta")).toHaveText([
    "3 recettes",
    "2 ingrédients",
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
  await expect(page.locator(".recipe-sheet .ui-section-meta")).toHaveText(["1 ingrédient"]);
  await expect(toWeigh(page).getByRole("listitem")).toHaveText(["Farine T55Ingrédient475 g"]);
  await expect(method(page)).toHaveCount(0);
  await expect(page.getByText("Aucune étape pour l'instant.", { exact: true })).toBeVisible();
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
