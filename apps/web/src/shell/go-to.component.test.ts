import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { SearchResult, SearchResults, ShownRecipes } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, failCommand, failToReachCommand } from "../testing/command-answers.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { answerTheRecipes } from "../testing/recipes-answered.ts";
import { aShownRecipe } from "../testing/shown-recipe-builder.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { MenuItem } from "./menu-items.ts";

// Examples, on the fictional tea room of the mockup (Prune A's "Aller à…" over Recettes): the core
// is the test's, in the stage, and answers the search as it groups and writes it.
const MESSAGE = "An example of a message.";

const TARTS = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c1")
  .named("Tartes et flans")
  .coloured("gold")
  .withIcon("citrus")
  .build();
const BISCUITS = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c2")
  .named("Biscuits")
  .coloured("amber")
  .withIcon("cookie")
  .build();
const TART_ID = "00000000-0000-4000-8000-000000000701";
const BOX_ID = "00000000-0000-4000-8000-0000000006b1";
const PER_PIECE = "/ pièce";

const TART = aShownRecipe()
  .withId(TART_ID)
  .named("Tartelette citron meringuée")
  .withIcon("tartelette")
  .ofBatch("12 pièces")
  .costing("3,74 €", PER_PIECE)
  .build();
const FLAN = aShownRecipe()
  .withId("00000000-0000-4000-8000-000000000702")
  .named("Flan vanille")
  .withIcon("flan")
  .ofBatch("8 parts")
  .costing("0,62 €", PER_PIECE)
  .build();
const COOKIE = aShownRecipe()
  .withId("00000000-0000-4000-8000-000000000703")
  .named("Cookie chocolat noisette")
  .withIcon("cookie")
  .ofBatch("24 pièces")
  .costing("0,96 €", PER_PIECE)
  .build();
const FINANCIER = aShownRecipe()
  .withId("00000000-0000-4000-8000-000000000704")
  .named("Financier noisette")
  .withIcon("financier")
  .ofBatch("30 pièces")
  .costing("0,71 €", PER_PIECE)
  .build();

// The list behind the palette, as the core writes it with no filter.
const RECIPES: ShownRecipes = {
  lines: [
    { category: TARTS, countShown: "2 recettes", recipes: [FLAN, TART] },
    { category: BISCUITS, countShown: "2 recettes", recipes: [COOKIE, FINANCIER] },
  ],
  count: 4,
  countShown: "4 recettes",
  toCompleteShown: null,
  keptShown: null,
  chips: {
    everyShown: "4",
    toCompleteShown: "0",
    categories: [
      { category: TARTS, countShown: "2" },
      { category: BISCUITS, countShown: "2" },
    ],
  },
};

const NEW_RECIPE: SearchResult = {
  found: { kind: "action", action: "new_recipe", keysShown: "⌘N" },
  icon: "plus",
  name: "Nouvelle recette",
  detail: null,
  colour: null,
};
const SETTINGS: SearchResult = {
  found: { kind: "action", action: "settings", keysShown: "⌘," },
  icon: "settings",
  name: "Réglages…",
  detail: null,
  colour: null,
};
const EXPORT: SearchResult = {
  found: { kind: "action", action: "export", keysShown: null },
  icon: "download",
  name: "Exporter les données…",
  detail: null,
  colour: null,
};

// What the core answers for "tar", as the mockup draws it.
const FOUND_FOR_TAR: SearchResults = {
  groups: [
    {
      group: "recipes",
      title: "Recettes",
      results: [
        {
          found: { kind: "recipe", id: TART_ID },
          icon: "tartelette",
          name: "Tartelette citron meringuée",
          detail: "3,74 € / pièce",
          colour: "gold",
        },
        {
          found: { kind: "category", id: TARTS.id },
          icon: "citrus",
          name: "Tartes et flans",
          detail: "catégorie, 4 recettes",
          colour: "gold",
        },
      ],
    },
    {
      group: "articles",
      title: "Articles",
      results: [
        {
          found: { kind: "article", id: BOX_ID },
          icon: "boite",
          name: "Boîte à tartelette",
          detail: "0,28 € / pièce",
          colour: null,
        },
      ],
    },
    { group: "actions", title: "Commandes", results: [NEW_RECIPE] },
  ],
};

// What the core answers for an empty text: the recipes changed last, then every command.
const FOUND_FOR_NOTHING: SearchResults = {
  groups: [
    {
      group: "recipes",
      title: "Recettes",
      results: [
        {
          found: { kind: "recipe", id: COOKIE.id },
          icon: "cookie",
          name: "Cookie chocolat noisette",
          detail: "0,96 € / pièce",
          colour: "amber",
        },
      ],
    },
    { group: "actions", title: "Commandes", results: [NEW_RECIPE, EXPORT, SETTINGS] },
  ],
};

const palette = (page: Page) => page.getByRole("dialog", { name: "Aller à" });
const field = (page: Page) =>
  palette(page).getByRole("combobox", {
    name: "Chercher une recette, une catégorie, un article ou une commande",
  });
const results = (page: Page) => palette(page).getByRole("option");

/** Answers the search of a text from now on, and gives the texts each call searched. */
function answerTheSearch(page: Page, text: string, answer: SearchResults): readonly unknown[] {
  return answerCommand(page, { command: "searchEverything", arguments: [text], answer });
}

/** Opens the list of recipes, then "Aller à…" by its item (⌘K), the core answering an empty text. */
async function openThePalette(page: Page, state: string): Promise<void> {
  answerTheRecipes(page, RECIPES);
  answerTheSearch(page, "", FOUND_FOR_NOTHING);
  await openScreen(page, { screen: Screen.RecipesList, state });
  await chooseInTheMenu(page, MenuItem.GoTo);
  await expect(field(page)).toBeFocused();
}

/** Types "tar" in the palette and waits for what the core answers. */
async function typeTar(page: Page): Promise<readonly unknown[]> {
  const asked = answerTheSearch(page, "tar", FOUND_FOR_TAR);
  await field(page).pressSequentially("tar");
  await expect(results(page).first()).toHaveText("Tartelette citron meringuée Ouvrir⏎");
  return asked;
}

test("CPT-25.25 AC1: Aller à… (⌘K) opens the palette on the content with its field focused, drawn as its mockup without the line of a new window", async ({
  page,
}) => {
  await openThePalette(page, "palette");
  await typeTar(page);

  const box = await palette(page).boundingBox();
  // 640 wide, centred on the content column beside the sidebar of 232, 112 under the top.
  expect(box).toEqual({ x: 436, y: 112, width: 640, height: box?.height });
  await expect(palette(page).getByText("Échap")).toBeVisible();
  await expect(palette(page).getByText("↑ ↓ pour choisir")).toBeVisible();
  await expect(palette(page).getByText("⏎ pour ouvrir")).toBeVisible();
  await expect(palette(page)).not.toContainText("nouvelle fenêtre");
  // The page under it is hidden from assistive technology while it is open.
  await expect(page.getByRole("navigation", { name: "Navigation" })).toHaveCount(0);
  await keepScreen(page);
});

test("CPT-25.25 AC2: the text typed shows the groups of the core and their details, each badge in the hue of its category or of its icon, and the arrows move the highlight", async ({
  page,
}) => {
  await openThePalette(page, "palette-empty");
  // An empty text answers the recipes changed last and the commands the palette runs.
  await expect(palette(page).getByRole("group")).toHaveText([/^Recettes/u, /^Commandes/u]);
  await expect(results(page)).toHaveText([
    "Cookie chocolat noisette Ouvrir⏎",
    "Nouvelle recette⌘N",
    "Exporter les données…",
    "Réglages…⌘,",
  ]);

  const asked = await typeTar(page);

  // The typing rests before the core is asked: one call for the three letters.
  expect(asked).toEqual([["tar"]]);
  await expect(palette(page).getByRole("group")).toHaveText([
    /^Recettes/u,
    /^Articles/u,
    /^Commandes/u,
  ]);
  await expect(results(page)).toHaveText([
    "Tartelette citron meringuée Ouvrir⏎",
    "Tartes et flans catégorie, 4 recettes",
    "Boîte à tartelette 0,28 € / pièce",
    "Nouvelle recette⌘N",
  ]);
  const hueOf = (index: number) =>
    results(page).nth(index).locator(".ui-badge").getAttribute("data-colour");
  expect([await hueOf(0), await hueOf(1), await hueOf(2)]).toEqual(["gold", "gold", "blue"]);
  await expect(palette(page).getByRole("status")).toHaveText("4 résultats");

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(results(page).nth(2)).toHaveAttribute("data-highlighted");
  await expect(results(page).nth(2)).toHaveText("Boîte à tartelette Ouvrir⏎");
  await expect(results(page).first()).toHaveText("Tartelette citron meringuée 3,74 € / pièce");

  answerTheSearch(page, "tarzzz", { groups: [] });
  await field(page).pressSequentially("zzz");
  await expect(palette(page).getByText("Aucun résultat")).toBeVisible();
  await expect(results(page)).toHaveCount(0);
});

test("CPT-25.25 AC3: Return opens the page of the result highlighted or runs its command, and Escape closes the palette", async ({
  page,
}) => {
  await openThePalette(page, "palette-chosen");
  await typeTar(page);
  const tart = aRecipe().withId(TART_ID).inCategory(TARTS).build();
  answerTheRecipePage(page, {
    recipe: tart,
    cost: aRecipeCost().of(tart).perUnit("3,74 €", "par pièce").build(),
    categories: [TARTS, BISCUITS],
  });

  await page.keyboard.press("Enter");

  await expect(palette(page)).toHaveCount(0);
  await expect(page).toHaveURL(new RegExp(`${generatePath(Path.Recipe, { id: TART_ID })}$`, "u"));

  // Escape closes it, the text typed forgotten the next time.
  await chooseInTheMenu(page, MenuItem.GoTo);
  await expect(field(page)).toHaveValue("");
  await page.keyboard.press("Escape");
  await expect(palette(page)).toHaveCount(0);

  // A command that does not start keeps the palette open and says so; one that starts closes it.
  failCommand(page, {
    command: "startExport",
    arguments: [],
    refusal: { kind: "database", message: MESSAGE },
  });
  await chooseInTheMenu(page, MenuItem.GoTo);
  await results(page).filter({ hasText: "Exporter les données…" }).click();
  await expect(
    palette(page).getByText("L'export n'a pas pu commencer.", { exact: false }),
  ).toBeVisible();

  answerTheRecipes(page, RECIPES);
  await results(page).filter({ hasText: "Nouvelle recette" }).click();
  await expect(palette(page)).toHaveCount(0);
  await expect(page.getByRole("dialog", { name: "Nouvelle recette" })).toBeVisible();
});

test("CPT-25.28 AC1: Réglages… opens the window Réglages through the shell and closes the palette, and says so when it does not open", async ({
  page,
}) => {
  await openThePalette(page, "palette-settings");
  failToReachCommand(page, { command: "openSettings", arguments: [] });

  await results(page).filter({ hasText: "Réglages…" }).click();
  await expect(
    palette(page).getByText("Les réglages n'ont pas pu s'ouvrir.", { exact: false }),
  ).toBeVisible();

  const opened = answerCommand(page, { command: "openSettings", arguments: [], answer: null });
  await results(page).filter({ hasText: "Réglages…" }).click();
  await expect(palette(page)).toHaveCount(0);
  expect(opened).toHaveLength(1);
  await expect(page).not.toHaveURL(/\/reglages$/u);
});
