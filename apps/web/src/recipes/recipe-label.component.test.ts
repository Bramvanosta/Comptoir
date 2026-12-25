import type { Locator, Page } from "@playwright/test";
import { generatePath } from "react-router";
import type {
  RecipeAllergensShown,
  RecipeLabelShown,
  ScreenAction,
  ShownRecipeSheet,
} from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { MenuItem } from "../shell/menu-items.ts";
import { LIME_HELD } from "../testing/article-facts-of-the-example.ts";
import { aCategory } from "../testing/category-builder.ts";
import {
  answerCommand,
  answerEveryCallUnlessAnswered,
  commandsCalledBy,
} from "../testing/command-answers.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { LIME_ID, TART_ALLERGENS } from "../testing/recipe-facts-of-the-example.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import {
  COOKIE_LABEL_OF_THE_EXAMPLE,
  COOKIE_SHEET_OF_THE_EXAMPLE,
  LEMON_CURD_LABEL_OF_THE_EXAMPLE,
  LEMON_CURD_SHEET_OF_THE_EXAMPLE,
  PARIS_BREST_LABEL_OF_THE_EXAMPLE,
  PARIS_BREST_SHEET_OF_THE_EXAMPLE,
  TART_LABEL_OF_THE_EXAMPLE,
  TART_SHEET_OF_THE_EXAMPLE,
  TEA_LABEL_OF_THE_EXAMPLE,
  TEA_SHEET_OF_THE_EXAMPLE,
} from "../testing/recipes-facts-answered-by-the-core.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set (CPT-26.15): the tabs Étiquette of the tartelette,
// the cookie, the Paris-brest, the crème citron and the thé vert sencha, and their sheets, as the
// core answers them on the example data, word for word (recipes-facts-answered-by-the-core.ts),
// laid out as `AL-etiquette`, `AL-M1-onglet`, `AL-M9-complete`, `AL-M9-base` and `AL-M13-onglet`
// of `SCREENS_AL` draw them.

/** The categories of the example data, as the core holds them. */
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

const TART = { sheet: TART_SHEET_OF_THE_EXAMPLE, label: TART_LABEL_OF_THE_EXAMPLE };
const COOKIE = { sheet: COOKIE_SHEET_OF_THE_EXAMPLE, label: COOKIE_LABEL_OF_THE_EXAMPLE };
const PARIS_BREST = {
  sheet: PARIS_BREST_SHEET_OF_THE_EXAMPLE,
  label: PARIS_BREST_LABEL_OF_THE_EXAMPLE,
};
const LEMON_CURD = {
  sheet: LEMON_CURD_SHEET_OF_THE_EXAMPLE,
  label: LEMON_CURD_LABEL_OF_THE_EXAMPLE,
};
const TEA = { sheet: TEA_SHEET_OF_THE_EXAMPLE, label: TEA_LABEL_OF_THE_EXAMPLE };
type Recipe = { readonly sheet: ShownRecipeSheet; readonly label: RecipeLabelShown };

/**
 * The tartelette once the citron vert is typed with none, as an example: nothing to type, and
 * nothing under reservation.
 */
const TART_LABEL_COMPLETE: RecipeLabelShown = {
  ...TART.label,
  toType: [],
  notContainedShown: "11",
};

const labelPath = (id: string) => generatePath(Path.RecipeLabel, { id });

/** Answers the sheet, the label and the categories of the recipe, then the sidebar, from now on. */
function answerTheLabel(page: Page, { sheet, label }: Recipe): void {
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

async function openTheLabel(page: Page, state: string, recipe: Recipe): Promise<void> {
  answerTheLabel(page, recipe);
  await openScreen(page, { screen: Screen.RecipeLabel, state, path: labelPath(recipe.sheet.id) });
}

/** A part of the content, by its heading. */
const partOf = (page: Page, title: string) =>
  page
    .locator(".recipe-label > .ui-section")
    .filter({ has: page.getByRole("heading", { name: title, exact: true }) });
const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'étiquette" });
/** A part of the inspector, by its heading. */
const inspectorPart = (page: Page, title: string) =>
  inspector(page)
    .locator(".ui-section")
    .filter({ has: page.getByRole("heading", { name: title, exact: true }) });
const rowsOf = (list: Locator) => list.getByRole("listitem");
const valuesTable = (page: Page) => page.getByRole("table", { name: "Valeurs nutritionnelles" });
const paper = (page: Page) => inspector(page).locator(".recipe-label-paper");
const modeSwitch = (page: Page) => page.getByRole("radiogroup", { name: "Mode de la recette" });

test("CPT-26.9 AC1, AC5: the tartelette's tab gives « Gluten (blé) », « Œufs » and « Lait » with what brings each and the seven values for 100 g and a piece; its inspector the label, « Incomplet » « Citron vert » with « Saisir », and « Ne contient pas » « 11, sous réserve de Citron vert », as AL-etiquette lays them out", async ({
  page,
}) => {
  await openTheLabel(page, "label", TART);

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART.sheet.name);
  await expect(modeSwitch(page).getByRole("radio")).toHaveText([
    "Fiche technique",
    "Édition",
    "Étiquette",
  ]);
  await expect(modeSwitch(page).getByRole("radio", { name: "Étiquette" })).toHaveAttribute(
    "aria-checked",
    "true",
  );

  const allergens = partOf(page, "Allergènes");
  await expect(allergens.locator(".ui-section-meta")).toHaveText("3 sur 14, tirés des composants");
  await expect(rowsOf(allergens.getByRole("list", { name: "Allergènes" }))).toHaveText([
    "Gluten (blé)Crème citron, pâte sucrée, par farine T55",
    "ŒufsCrème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides",
    "LaitCrème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %",
  ]);
  await expect(partOf(page, "Peut contenir")).toHaveCount(0);

  const values = partOf(page, "Valeurs");
  await expect(values.locator(".ui-section-meta")).toHaveText(
    "tirées des composants, cuisson comprise",
  );
  await expect(valuesTable(page).locator("thead th")).toHaveText(["Pour 100 g", "Une pièce"]);
  await expect(valuesTable(page).locator("tbody tr")).toHaveText([
    "Énergie494 kcal494 kcal",
    "Matières grasses27 g27 g",
    "dont saturées16 g16 g",
    "Glucides57 g57 g",
    "dont sucres47 g47 g",
    "Protéines6,3 g6,3 g",
    "Sel0,13 g0,13 g",
  ]);
  await expect(valuesTable(page).locator("tbody .recipe-facts-muted")).toHaveText([
    "dont saturées",
    "dont sucres",
  ]);

  await expect(inspector(page).getByRole("heading")).toHaveText([
    "Étiquette produit",
    "Incomplet",
    "Ne contient pas",
  ]);
  await expect(inspector(page).locator(".ui-section-meta")).toHaveText([
    "70 × 42,3 mm",
    "11, sous réserve de Citron vert",
  ]);
  await expect(paper(page).locator("p").first()).toHaveText("Tartelette citron meringuée");
  const toType = inspectorPart(page, "Incomplet").locator(".ui-line");
  await expect(toType).toHaveText([/^Citron vertallergènes et valeurs pas saisis\s*Saisir$/u]);
  await expect(toType.locator(".ui-line-swatch")).toHaveAttribute("data-swatch", "warn");
  const notContained = inspectorPart(page, "Ne contient pas").locator(".ui-tag");
  await expect(notContained).toHaveText(TART.label.notContained.map((tag) => tag.shown));
  for (const tag of await notContained.all()) {
    await expect(tag).toHaveAttribute("data-tone", "outline");
  }
  // The content and the inspector side by side, the label 236 points wide on its paper.
  const [content, side, label] = await Promise.all([
    page.locator(".recipe-label").boundingBox(),
    inspector(page).boundingBox(),
    paper(page).boundingBox(),
  ]);
  expect((content?.x ?? 0) + (content?.width ?? 0)).toBeLessThanOrEqual(side?.x ?? 0);
  expect(label?.width).toBe(236);
  await keepScreen(page);
});

test("CPT-26.9 AC2: the label in the inspector reads the list of ingredients of CPT-26.8 with its allergens in bold, and the declaration of CPT-26.19 in the words of Annex XV, then its foot", async ({
  page,
}) => {
  await openTheLabel(page, "label-read", TART);

  const { list, declaration, foot } = TART.label.label;
  const lines = paper(page).locator("p");
  await expect(lines).toHaveText([
    "Tartelette citron meringuée",
    list.map((run) => run.text).join(""),
    declaration ?? "",
    foot,
  ]);
  await expect(lines.nth(1).locator("b")).toHaveText(
    list.filter((run) => run.bold).map((run) => run.text),
  );
  await expect(lines.nth(1)).toHaveText(
    /^Ingrédients : crème citron \(jus de citron, beurre, sucre, crème pâtissière vanille \(œufs, sucre, farine de blé\), œufs\), pâte sucrée/u,
  );
  await expect(lines.nth(2)).toHaveText(
    /^Pour 100 g : énergie 2 065 kJ \/ 494 kcal ; matières grasses 27 g, dont acides gras saturés 16 g ;/u,
  );
});

test("CPT-26.9 AC3: the Paris-brest before its weight after baking says « Poids après cuisson à saisir » in « Incomplet », gives a piece alone, and its « Saisir » opens the yield's form in Édition, as AL-M1-onglet draws it", async ({
  page,
}) => {
  await openTheLabel(page, "label-no-weight", PARIS_BREST);

  await expect(partOf(page, "Valeurs").locator(".ui-section-meta")).toHaveText(
    "tirées des composants, cuisson comprise ; pour 100 g, le poids après cuisson manque",
  );
  await expect(valuesTable(page).locator("thead th")).toHaveText(["Une pièce"]);
  await expect(valuesTable(page).locator("tbody tr")).toHaveCount(7);
  const toType = inspectorPart(page, "Incomplet").locator(".ui-line");
  await expect(toType).toHaveText([
    /^Poids après cuisson à saisirles valeurs pour 100 g l'attendent, l'étiquette les imprime sans\s*Saisir$/u,
  ]);
  // The label prints what is known: no declaration for 100 g.
  await expect(paper(page).locator("p")).toHaveCount(3);
  await keepScreen(page);
  const editing = aRecipe().withId(PARIS_BREST.sheet.id).named("Paris-brest individuel").build();
  answerTheRecipePage(page, {
    recipe: editing,
    cost: aRecipeCost().of(editing).build(),
    categories: EXAMPLE_CATEGORIES,
  });

  await toType.getByRole("button", { name: "Saisir" }).click();

  await expect(page).toHaveURL(
    new RegExp(`${generatePath(Path.Recipe, { id: PARIS_BREST.sheet.id })}$`, "u"),
  );
  await expect(
    page.getByRole("textbox", { name: "Poids d'une pièce après cuisson", exact: true }),
  ).toBeVisible();
});

test("CPT-26.9 AC3, AC5: the cookie, complete, has no « Incomplet »; « Gluten (blé) » comes first, and « Peut contenir » « 1, les traces de ses composants » « Fruits à coque », with no nut, follows its allergens, as AL-M9-complete draws it", async ({
  page,
}) => {
  await openTheLabel(page, "label-complete", COOKIE);

  await expect(page.locator(".recipe-label > .ui-section h2")).toHaveText([
    "Allergènes",
    "Peut contenir",
    "Valeurs",
  ]);
  await expect(
    rowsOf(partOf(page, "Allergènes").getByRole("list", { name: "Allergènes" })),
  ).toHaveText([
    "Gluten (blé)Farine T55",
    "ŒufsOeufs entiers liquides",
    "SojaChocolat noir 64 %",
    "LaitBeurre doux 82 %, chocolat noir 64 %",
  ]);
  const traces = partOf(page, "Peut contenir");
  await expect(traces.locator(".ui-section-meta")).toHaveText("1, les traces de ses composants");
  await expect(rowsOf(traces.getByRole("list", { name: "Peut contenir" }))).toHaveText([
    "Fruits à coqueChocolat noir 64 %",
  ]);
  await expect(inspectorPart(page, "Incomplet")).toHaveCount(0);
  await expect(inspector(page).getByRole("heading")).toHaveText([
    "Étiquette produit",
    "Ne contient pas",
  ]);
  await expect(inspector(page).locator(".ui-section-meta")).toHaveText(["70 × 42,3 mm", "9"]);
  await expect(paper(page).locator("p").nth(2)).toHaveText("Peut contenir : fruits à coque.");
  await keepScreen(page);
});

test("CPT-26.9 AC3: « Saisir » on the citron vert opens its sheet « Modifier » over the tab; saved, the tab is read again, the recipe complete", async ({
  page,
}) => {
  await openTheLabel(page, "label-typed", TART);
  answerCommand(page, { command: "readArticle", arguments: [LIME_ID], answer: LIME_HELD.article });
  answerEveryCallUnlessAnswered(page, "preview_label_name", {
    runs: [{ text: "citron vert", bold: false }],
    note: null,
  });

  await inspectorPart(page, "Incomplet").getByRole("button", { name: "Saisir" }).click();

  const sheet = page.getByRole("dialog", { name: "Citron vert" });
  await expect(sheet).toBeVisible();
  answerEveryCallUnlessAnswered(page, "change_article", LIME_HELD.article);
  answerCommand(page, {
    command: "readRecipeLabel",
    arguments: [TART.sheet.id],
    answer: TART_LABEL_COMPLETE,
  });
  const labelReads = () =>
    commandsCalledBy(page).filter((command) => command === "read_recipe_label").length;
  const readBefore = labelReads();

  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toBeHidden();
  expect(commandsCalledBy(page).filter((command) => command === "change_article")).toHaveLength(1);
  await expect(inspectorPart(page, "Incomplet")).toHaveCount(0);
  await expect(inspectorPart(page, "Ne contient pas").locator(".ui-section-meta")).toHaveText("11");
  expect(labelReads()).toBeGreaterThan(readBefore);
  await checkScreen(page);
});

test("CPT-26.9 AC4, AC5: the crème citron, whose yield is 1,5 kg, gives « Pour 100 g » alone, as AL-M9-base draws it", async ({
  page,
}) => {
  await openTheLabel(page, "label-base", LEMON_CURD);

  await expect(partOf(page, "Valeurs").locator(".ui-section-meta")).toHaveText(
    "pour 100 g de ce qu'elle donne, tirées des composants, cuisson comprise",
  );
  await expect(valuesTable(page).locator("thead th")).toHaveText(["Pour 100 g"]);
  await expect(valuesTable(page).locator("tbody tr")).toHaveText([
    "Énergie437 kcal",
    "Matières grasses29 g",
    "dont saturées17 g",
    "Glucides39 g",
    "dont sucres37 g",
    "Protéines5,6 g",
    "Sel0,12 g",
  ]);
  await expect(inspector(page).getByRole("heading")).toHaveText([
    "Étiquette produit",
    "Ne contient pas",
  ]);
  await expect(inspector(page).locator(".ui-section-meta")).toHaveText(["70 × 42,3 mm", "11"]);
  await keepScreen(page);
});

test("CPT-26.9 AC4, AC5: the thé vert sencha, marked without values, gives its allergens and no values: « aucune », what that means and « Modifier », which opens the yield's form, as AL-M13-onglet draws it", async ({
  page,
}) => {
  await openTheLabel(page, "label-without-values", TEA);

  await expect(
    rowsOf(partOf(page, "Allergènes").getByRole("list", { name: "Allergènes" })),
  ).toHaveText(["LaitSur demande, par lait entier"]);
  const values = partOf(page, "Valeurs");
  await expect(values.locator(".ui-section-meta")).toHaveText("aucune");
  await expect(values.locator(".ui-callout")).toHaveText(
    "Sans valeurs nutritionnelles, comme marqué dans son rendement : ses allergènes seuls sont donnés.",
  );
  await expect(valuesTable(page)).toHaveCount(0);
  await expect(paper(page).locator("p")).toHaveText([
    "Thé vert sencha",
    "Ingrédients : sucre, thé vert en vrac.",
    "Pâtisserie exemple, fait le 30 nov. 2026",
  ]);
  await expect(inspector(page).getByRole("heading")).toHaveText([
    "Étiquette produit",
    "Ne contient pas",
  ]);
  await expect(inspector(page).locator(".ui-section-meta")).toHaveText(["70 × 42,3 mm", "13"]);
  await keepScreen(page);
  const editing = aRecipe().withId(TEA.sheet.id).named("Thé vert sencha").build();
  answerTheRecipePage(page, {
    recipe: editing,
    cost: aRecipeCost().of(editing).build(),
    categories: EXAMPLE_CATEGORIES,
  });

  await values.getByRole("button", { name: "Modifier" }).click();

  await expect(page).toHaveURL(
    new RegExp(`${generatePath(Path.Recipe, { id: TEA.sheet.id })}$`, "u"),
  );
  await expect(
    page.getByRole("checkbox", { name: "Sans valeurs nutritionnelles", exact: true }),
  ).toBeVisible();
});

/** Answers the items a screen says apply, from now on; returns the arguments of each call. */
const answerTheItemsApplying = (page: Page, applying: readonly ScreenAction[]) =>
  answerCommand(page, { command: "enableMenuItems", arguments: [[...applying]], answer: null });

test("CPT-26.9 AC5: « Étiquette » in Présentation applies on a recipe and is checked while its tab shows; chosen on the sheet it opens the tab, and « Fiche technique ou édition » there opens the sheet", async ({
  page,
}) => {
  const onTheTab = answerTheItemsApplying(page, [
    "print_sheet",
    "sheet_or_editing",
    "label",
    "label_shown",
  ]);
  await openTheLabel(page, "label-menu", TART);
  await expect.poll(() => onTheTab.length).toBeGreaterThan(0);

  const onTheSheet = answerTheItemsApplying(page, ["print_sheet", "sheet_or_editing", "label"]);
  await chooseInTheMenu(page, MenuItem.SheetOrEditing);
  await expect(page).toHaveURL(
    new RegExp(`${generatePath(Path.RecipeSheet, { id: TART.sheet.id })}$`, "u"),
  );
  await expect.poll(() => onTheSheet.length).toBeGreaterThan(0);

  const backOnTheTab = onTheTab.length;
  await chooseInTheMenu(page, MenuItem.Label);
  await expect(page).toHaveURL(new RegExp(`${labelPath(TART.sheet.id)}$`, "u"));
  await expect.poll(() => onTheTab.length).toBeGreaterThan(backOnTheTab);
  // Chosen again on the tab, macOS having turned its mark, the shell is told it again.
  const chosenAgain = onTheTab.length;
  await chooseInTheMenu(page, MenuItem.Label);
  await expect.poll(() => onTheTab.length).toBeGreaterThan(chosenAgain);
  await checkScreen(page);
});

test("CPT-26.9 (G-26.7-3): « Saisir » on a base to complete in the detail of the allergens of a sheet opens the base on its tab Étiquette", async ({
  page,
}) => {
  const lemonCurd = TART.sheet.bases.find((base) => base.nameShown === "Crème citron");
  const component = TART_ALLERGENS.components.find((one) => one.name === "Crème citron");
  if (lemonCurd === undefined || component === undefined) {
    throw new Error("The tartelette of the example data holds the crème citron.");
  }
  // As an example: the crème citron of the tartelette to complete, which the set does not hold.
  const allergens: RecipeAllergensShown = {
    ...TART_ALLERGENS,
    components: TART_ALLERGENS.components.map((one) =>
      one.id === component.id
        ? {
            ...one,
            kindShown: "Base, à compléter",
            toType: { kind: "base", recipeId: lemonCurd.recipeId },
          }
        : one,
    ),
  };
  answerTheLabel(page, TART);
  answerCommand(page, {
    command: "readRecipeAllergens",
    arguments: [TART.sheet.id],
    answer: allergens,
  });
  await openScreen(page, {
    screen: Screen.RecipeSheet,
    state: "base-to-complete",
    path: generatePath(Path.RecipeSheet, { id: TART.sheet.id }),
  });
  await page
    .locator(".recipe-sheet-quantities > .ui-section")
    .filter({ has: page.getByRole("heading", { name: "Allergènes", exact: true }) })
    .getByRole("button", { name: "Détail" })
    .click();
  const detail = page.getByRole("dialog", { name: "Allergènes" });
  answerTheLabel(page, LEMON_CURD);

  await detail
    .getByRole("listitem")
    .filter({ has: page.getByText("Crème citron", { exact: true }) })
    .getByRole("button", { name: "Saisir" })
    .click();

  await expect(page).toHaveURL(new RegExp(`${labelPath(lemonCurd.recipeId)}$`, "u"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName("Crème citron");
  await expect(inspector(page)).toBeVisible();
});
