import type { Page } from "@playwright/test";
import type {
  LineOfRecipes,
  Quantity,
  RecipeCreation,
  RecipeFilter,
  RecipeOnItsPage,
  ShownRecipes,
  Sidebar,
  Unit,
} from "../api/bindings.ts";
import { REST_BEFORE_ASKING } from "../listing/asked-listing.ts";
import { aCategory } from "../testing/category-builder.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  failCommand,
  failToReachCommand,
  type RefusalOf,
} from "../testing/command-answers.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import {
  answerNoRecipe,
  answerTheReadingOff,
  answerTheRecipes,
  keptOf,
  NO_FILTER,
} from "../testing/recipes-answered.ts";
import { aShownRecipe } from "../testing/shown-recipe-builder.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional recipes of the mockup (m1.html, view 2, and Prune A's Recettes): the
// core is the test's, in the stage, and answers the list as it writes it.
const MESSAGE = "An example of a message.";

const category = (number: number) =>
  aCategory().withId(`00000000-0000-4000-8000-0000000005c${number}`);
const TARTS = category(1).named("Tartes et flans").coloured("gold").withIcon("citrus").build();
const BISCUITS = category(2).named("Biscuits").coloured("amber").withIcon("cookie").build();
const CHOUX = category(3).named("Choux").coloured("copper").withIcon("croissant").build();
const ENTREMETS = category(4).named("Entremets").coloured("rose").withIcon("cake-slice").build();
const BASES = category(5).named("Bases").coloured("lavender").withIcon("layers").build();
const CATEGORIES = [TARTS, BISCUITS, CHOUX, ENTREMETS, BASES];

const recipe = (number: number) =>
  aShownRecipe().withId(`00000000-0000-4000-8000-0000000007${String(number).padStart(2, "0")}`);
const PER_PIECE = "/ pièce";
const PER_KILOGRAM = "/ kg";

// The recipes of the mockup, each with its icon, its batch and its material cost per unit as the
// core writes them.
const TART = recipe(1)
  .named("Tartelette citron meringuée")
  .withIcon("tartelette")
  .ofBatch("12 pièces")
  .costing("0,77 €", PER_PIECE)
  .missing("1 ingrédient sans prix")
  .build();
const FLAN = recipe(2)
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
const PARIS_BREST = recipe(5)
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
const PASTRY = recipe(7)
  .named("Pâte sucrée")
  .withIcon("layers")
  .ofBatch("1,2 kg")
  .costing("4,61 €", PER_KILOGRAM)
  .build();
const LEMON_CURD = recipe(8)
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
const CUSTARD = recipe(10)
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
const BISCUITS_LINE: LineOfRecipes = {
  category: BISCUITS,
  countShown: "2 recettes",
  recipes: [COOKIE, FINANCIER],
};
const CHOUX_LINE: LineOfRecipes = {
  category: CHOUX,
  countShown: "1 recette",
  recipes: [PARIS_BREST],
};
const BASES_LINE: LineOfRecipes = {
  category: BASES,
  countShown: "4 recettes",
  recipes: [LEMON_CURD, CUSTARD, MERINGUE, PASTRY],
};

// The list of the mockup as the core writes it with no filter.
const OF_THE_MOCKUP: ShownRecipes = {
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

// The line of the tartlet alone, the one recipe to complete.
const TART_TO_COMPLETE: LineOfRecipes = {
  category: TARTS,
  countShown: "1 recette",
  recipes: [TART],
};

/** A filter the list sends: a search, a category, or the recipes to complete. */
const filterOf = (filter: Partial<RecipeFilter>): RecipeFilter => ({ ...NO_FILTER, ...filter });

/** Answers the sidebar as the core counts it, from now on. */
function answerTheSidebar(page: Page, recipes: Sidebar["recipes"]): void {
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: { recipes, purchasing: { articlesShown: "0", suppliersShown: "0" } },
  });
}

/** Opens the list of recipes in the desktop window, in a state that names its screenshots. */
function openTheRecipes(page: Page, state: string): Promise<void> {
  return openScreen(page, { screen: Screen.RecipesList, state });
}

const sectionHeadings = (page: Page) => page.getByRole("heading", { level: 2 });
/** The header of a section, its title and its count, by its title. */
const headerOf = (page: Page, title: string) =>
  page.getByRole("heading", { level: 2, name: title, exact: true }).locator("..");
/** The cards of a section, each the link to its recipe, by the title of the section. */
const cardsOf = (page: Page, title: string) =>
  page.getByRole("list", { name: title, exact: true }).getByRole("link");
const allCards = (page: Page) => page.getByRole("main").getByRole("listitem").getByRole("link");
const navigation = (page: Page) => page.getByRole("navigation", { name: "Navigation" });
/** The entry of the sidebar by its label, its count after it. */
const entry = (page: Page, label: string) =>
  navigation(page).getByRole("link", { name: new RegExp(`^${label}( ?\\d+)?$`, "u") });

test("CPT-25.16 AC1: the recipes show as in the mockup in its version of M1, À compléter first, then a section per category with its badge and its count, each recipe a card with its icon, its batch and its material cost per unit", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "default");

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(page.getByText("10 recettes, 1 à compléter")).toBeVisible();
  await expect(sectionHeadings(page)).toHaveText([
    "À compléter",
    "Tartes et flans",
    "Biscuits",
    "Choux",
    "Entremets",
    "Bases",
  ]);
  await expect(headerOf(page, "À compléter")).toHaveText("À compléter1 recette");
  await expect(headerOf(page, "Bases")).toHaveText("Bases4 recettes");
  // The recipe to complete is in its category too, each section in the order of the names in
  // French, where the mockup set its cards by hand.
  await expect(cardsOf(page, "À compléter")).toHaveText([
    "Tartelette citron meringuée12 piècesincomplet0,77 €/ pièceau moins : 1 ingrédient sans prix",
  ]);
  await expect(cardsOf(page, "Tartes et flans")).toHaveText([
    "Flan vanille8 parts0,62 €/ pièce",
    /^Tartelette citron meringuée12 piècesincomplet/u,
  ]);
  await expect(cardsOf(page, "Biscuits")).toHaveText([
    "Cookie chocolat noisette24 pièces0,41 €/ pièce",
    "Financier noisette30 pièces0,28 €/ pièce",
  ]);
  await expect(cardsOf(page, "Choux")).toHaveText(["Paris-brest individuel10 pièces0,98 €/ pièce"]);
  await expect(cardsOf(page, "Bases")).toHaveText([
    "Crème citron1,5 kg10,25 €/ kg",
    "Crème pâtissière vanille1,8 kg4,10 €/ kg",
    "Meringue italienne600 g4,00 €/ kg",
    "Pâte sucrée1,2 kg4,61 €/ kg",
  ]);
  // Each card carries the recipe's own icon, in the hue of its category.
  const flan = cardsOf(page, "Tartes et flans").first().locator("..");
  await expect(flan).toHaveAttribute("data-colour", "gold");
  await expect(flan.locator("svg").first()).toHaveAttribute("data-icon", "flan");
  await expect(entry(page, "Recettes")).toHaveAttribute("aria-current", "page");
  await keepScreen(page);
});

test("CPT-25.16 AC1: the sidebar shows under Recettes À compléter, then every category in its order, each with its count as the core writes it", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "sidebar");

  await expect(navigation(page).getByRole("link")).toHaveText([
    "Recettes",
    "À compléter1",
    "Tartes et flans2",
    "Biscuits2",
    "Choux1",
    "Entremets1",
    "Bases4",
    "Achats",
    "Activité",
    "Réglages",
  ]);
  // The dot of each category in its hue.
  await expect(entry(page, "Choux").locator("[data-colour]")).toHaveAttribute(
    "data-colour",
    "copper",
  );
});

test("CPT-25.16 AC1: with no recipe to complete, neither the sidebar nor the list shows À compléter, and a category without a recipe has its entry", async ({
  page,
}) => {
  const complete: ShownRecipes = {
    ...OF_THE_MOCKUP,
    lines: [{ category: TARTS, countShown: "1 recette", recipes: [FLAN] }],
    count: 1,
    countShown: "1 recette",
    toCompleteShown: null,
    chips: {
      everyShown: "1",
      toCompleteShown: "0",
      categories: [{ category: TARTS, countShown: "1" }],
    },
  };
  answerTheRecipes(page, complete);
  answerTheSidebar(page, {
    toCompleteShown: "0",
    categories: [
      { category: TARTS, countShown: "1" },
      { category: BISCUITS, countShown: "0" },
    ],
  });
  await openTheRecipes(page, "complete");

  await expect(sectionHeadings(page)).toHaveText(["Tartes et flans"]);
  await expect(page.getByText("1 recette", { exact: true })).toHaveCount(2);
  await expect(entry(page, "Biscuits")).toHaveText("Biscuits0");
  await expect(entry(page, "À compléter")).toHaveCount(0);
  await expect(cardsOf(page, "Tartes et flans")).toHaveText(["Flan vanille8 parts0,62 €/ pièce"]);
});

test("CPT-07.5 AC1: the recipes in no category show last under a heading of their own, grey, each line and its recipes in the order the core answers them", async ({
  page,
}) => {
  // As the core answers them, with no cost yet. The order of French and a category without a
  // recipe having no line are the core's: cpt_23_7_ac1_answers_the_categories_in_their_order_…
  // in src-tauri/tests/recipes_operations.rs.
  answerTheRecipes(page, {
    lines: [
      {
        category: BASES,
        countShown: "2 recettes",
        recipes: [
          recipe(3).named("Écorces exemple").ofBatch("500 g").withoutACost().build(),
          recipe(2).named("Fond exemple").ofBatch("1 kg").withoutACost().build(),
        ],
      },
      {
        category: null,
        countShown: "1 recette",
        recipes: [recipe(1).named("Sirop exemple").ofBatch("1 l").withoutACost().build()],
      },
    ],
    count: 3,
    countShown: "3 recettes",
    toCompleteShown: null,
    keptShown: null,
    chips: {
      everyShown: "3",
      toCompleteShown: "0",
      categories: [{ category: BASES, countShown: "2" }],
    },
  });
  await openTheRecipes(page, "without-category");

  await expect(sectionHeadings(page)).toHaveText(["Bases", "Sans catégorie"]);
  await expect(headerOf(page, "Sans catégorie")).toHaveText("Sans catégorie1 recette");
  await expect(cardsOf(page, "Bases")).toHaveText(["Écorces exemple500 g", "Fond exemple1 kg"]);
  await expect(cardsOf(page, "Sans catégorie")).toHaveText(["Sirop exemple1 l"]);
  await expect(cardsOf(page, "Sans catégorie").locator("..")).toHaveAttribute(
    "data-colour",
    "grey",
  );
});

test("CPT-07.5 AC1: a cost per litre, and one under a cent, show with their unit", async ({
  page,
}) => {
  answerTheRecipes(page, {
    lines: [
      {
        category: null,
        countShown: "2 recettes",
        recipes: [
          recipe(1).named("Sirop exemple").ofBatch("2 l").costing("1,50 €", "/ l").build(),
          recipe(2)
            .named("Sucre glace exemple")
            .ofBatch("5 kg")
            .costing("0,0045 €", PER_KILOGRAM)
            .build(),
        ],
      },
    ],
    count: 2,
    countShown: "2 recettes",
    toCompleteShown: null,
    keptShown: null,
    chips: { everyShown: "2", toCompleteShown: "0", categories: [] },
  });
  await openTheRecipes(page, "per-litre");

  await expect(cardsOf(page, "Sans catégorie")).toHaveText([
    "Sirop exemple2 l1,50 €/ l",
    "Sucre glace exemple5 kg0,0045 €/ kg",
  ]);
});

test("CPT-07.5 AC1: a card opens the page of its recipe", async ({ page }) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "card");

  const parisBrest = aRecipe().withId(PARIS_BREST.id).named(PARIS_BREST.name).build();
  answerTheRecipePage(page, {
    recipe: parisBrest,
    cost: aRecipeCost().of(parisBrest).build(),
    categories: CATEGORIES,
  });
  await cardsOf(page, "Choux").click();

  await expect(page).toHaveURL(new RegExp(`/recettes/${PARIS_BREST.id}$`, "u"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(PARIS_BREST.name);
});

test("CPT-07.5 AC3, CPT-25.16: the card of a recipe whose cost is incomplete says incomplet, and at its foot what its cost is at least and what it misses", async ({
  page,
}) => {
  const incomplete = (number: number, name: string, missing: string) =>
    recipe(number).named(name).ofBatch("12 pièces").missing(missing).build();
  answerTheRecipes(page, {
    lines: [
      {
        category: null,
        countShown: "3 recettes",
        recipes: [
          incomplete(3, "Cake exemple", "2 conversions manquantes"),
          incomplete(2, "Gâteau exemple", "2 ingrédients sans prix, 1 conversion manquante"),
          incomplete(1, "Tarte exemple", "1 ingrédient sans prix"),
        ],
      },
    ],
    count: 3,
    countShown: "3 recettes",
    toCompleteShown: "3",
    keptShown: null,
    chips: { everyShown: "3", toCompleteShown: "3", categories: [] },
  });
  await openTheRecipes(page, "incomplete");

  await expect(page.getByText("3 recettes, 3 à compléter")).toBeVisible();
  await expect(headerOf(page, "À compléter")).toHaveText("À compléter3 recettes");
  const cards = cardsOf(page, "À compléter");
  await expect(cards).toHaveText([
    "Cake exemple12 piècesincomplet0,77 €/ pièceau moins : 2 conversions manquantes",
    "Gâteau exemple12 piècesincomplet0,77 €/ pièceau moins : 2 ingrédients sans prix, 1 conversion manquante",
    "Tarte exemple12 piècesincomplet0,77 €/ pièceau moins : 1 ingrédient sans prix",
  ]);
  // The foot starts as a sentence to the eye.
  await expect(cards.nth(2).getByText(/sans prix$/u)).toHaveCSS("display", "block");
  await expect(cards.nth(2)).toHaveAccessibleName(
    /^Tarte exemple.*incomplet.*0,77.*au moins\s: 1 ingrédient sans prix$/u,
  );
  await keepScreen(page);
});

test("CPT-07.5 AC3: the card of a recipe whose cost is complete says nothing more", async ({
  page,
}) => {
  answerTheRecipes(page, {
    lines: [
      {
        category: null,
        countShown: "1 recette",
        recipes: [recipe(1).named("Tarte exemple").build()],
      },
    ],
    count: 1,
    countShown: "1 recette",
    toCompleteShown: null,
    keptShown: null,
    chips: { everyShown: "1", toCompleteShown: "0", categories: [] },
  });
  await openTheRecipes(page, "complete-card");

  await expect(page.getByRole("paragraph").filter({ hasText: /^1 recette$/u })).toBeVisible();
  await expect(sectionHeadings(page)).toHaveText(["Sans catégorie"]);
  await expect(cardsOf(page, "Sans catégorie")).toHaveText(["Tarte exemple12 pièces0,77 €/ pièce"]);
});

test("CPT-25.16: when the core fails to give the recipes or their costs, the screen says so as in the mockup, the sidebar without sub-entries, and asks again on demand", async ({
  page,
}) => {
  answerTheReadingOff(page);
  failCommand(page, {
    command: "listRecipes",
    arguments: [NO_FILTER],
    refusal: { kind: "database", message: MESSAGE },
  });
  await openTheRecipes(page, "not-loaded");

  const alert = page.getByRole("alert");
  await expect(alert.getByRole("heading", { level: 2 })).toHaveText(
    "Les recettes n'ont pas pu être chargées",
  );
  await expect(page.getByRole("button", { name: "Nouvelle recette" })).toBeVisible();
  await expect(navigation(page).getByRole("link")).toHaveText([
    "Recettes",
    "Achats",
    "Activité",
    "Réglages",
  ]);
  await keepScreen(page);

  answerTheRecipes(page, OF_THE_MOCKUP);
  await alert.getByRole("button", { name: "Réessayer" }).click();
  await expect(cardsOf(page, "Choux")).toHaveCount(1);
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(entry(page, "Choux")).toHaveText("Choux1");
});

test("when the core is not reached for the recipes, the screen says so", async ({ page }) => {
  answerTheReadingOff(page);
  failToReachCommand(page, { command: "listRecipes", arguments: [NO_FILTER] });
  await openTheRecipes(page, "unreachable");

  await expect(page.getByRole("alert").getByRole("heading")).toHaveText(
    "Les recettes n'ont pas pu être chargées",
  );
});

const search = (page: Page) => page.getByRole("searchbox", { name: "Chercher une recette" });

test("CPT-25.16 AC2: a category chosen in the sidebar keeps its recipes alone and its entry is the current one; À compléter keeps the recipes whose cost is incomplete; Recettes shows every recipe again", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ categoryId: BASES.id }),
    lines: [BASES_LINE],
    keptShown: "4 recettes",
  });
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ toComplete: true }),
    lines: [TART_TO_COMPLETE],
    keptShown: "1 recette",
  });
  await openTheRecipes(page, "filtered");
  const results = page.getByRole("status");
  await expect(results).toHaveAttribute("aria-live", "polite");
  await expect(results).toHaveText("");

  await entry(page, "Bases").click();
  await expect(page).toHaveURL(new RegExp(`/\\?categorie=${BASES.id}$`, "u"));
  await expect(sectionHeadings(page)).toHaveText(["Bases"]);
  await expect(allCards(page)).toHaveCount(4);
  await expect(entry(page, "Bases")).toHaveAttribute("aria-current", "page");
  await expect(entry(page, "Recettes")).not.toHaveAttribute("aria-current");
  await keepScreen(page);

  await entry(page, "À compléter").click();
  await expect(entry(page, "Bases")).not.toHaveAttribute("aria-current");
  await expect(entry(page, "À compléter")).toHaveAttribute("aria-current", "page");
  await expect(sectionHeadings(page)).toHaveText(["À compléter"]);
  await expect(allCards(page)).toHaveText([/^Tartelette citron meringuée/u]);
  // The counts of the sidebar stay those of every recipe.
  await expect(entry(page, "Tartes et flans")).toHaveText("Tartes et flans2");

  await entry(page, "Recettes").click();
  await expect(allCards(page)).toHaveCount(11);
  await expect(entry(page, "Recettes")).toHaveAttribute("aria-current", "page");
  await expect(results).toHaveText("");
});

test("CPT-25.16 AC2: a category opened at its address is the one shown, its entry current", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ categoryId: CHOUX.id }),
    lines: [CHOUX_LINE],
    keptShown: "1 recette",
  });
  await openScreen(page, {
    screen: Screen.RecipesList,
    state: "category-address",
    path: `/?categorie=${CHOUX.id}`,
  });

  await expect(sectionHeadings(page)).toHaveText(["Choux"]);
  await expect(entry(page, "Choux")).toHaveAttribute("aria-current", "page");
});

test("CPT-07.5 AC4: a name typed in the search keeps the recipes whose name holds it, whatever its accents and the case of its letters, with the category chosen too", async ({
  page,
}) => {
  const keeping = (
    filter: Partial<RecipeFilter>,
    lines: readonly LineOfRecipes[],
    keptShown: string,
  ) => answerTheRecipes(page, OF_THE_MOCKUP, { filter: filterOf(filter), lines, keptShown });
  answerTheRecipes(page, OF_THE_MOCKUP);
  keeping(
    { search: "CREME" },
    [{ category: BASES, countShown: "2 recettes", recipes: [LEMON_CURD, CUSTARD] }],
    "2 recettes",
  );
  // Sent as typed, the spaces around it kept: the core folds them.
  keeping(
    { search: " pâte" },
    [{ category: BASES, countShown: "1 recette", recipes: [PASTRY] }],
    "1 recette",
  );
  keeping({ search: "noisette" }, [BISCUITS_LINE], "2 recettes");
  keeping({ search: "noisette", categoryId: CHOUX.id }, [], "0 recette");
  keeping({ search: "noisette", categoryId: BISCUITS.id }, [BISCUITS_LINE], "2 recettes");
  keeping({ categoryId: BISCUITS.id }, [BISCUITS_LINE], "2 recettes");
  await openTheRecipes(page, "search");
  const results = page.getByRole("status");

  await search(page).fill("CREME");
  await expect(allCards(page)).toHaveText([/^Crème citron/u, /^Crème pâtissière vanille/u]);
  await expect(results).toHaveText("2 recettes");
  await search(page).fill(" pâte");
  await expect(allCards(page)).toHaveText([/^Pâte sucrée/u]);
  await search(page).fill("noisette");
  await expect(allCards(page)).toHaveCount(2);
  await keepScreen(page);

  await entry(page, "Choux").click();
  await expect(allCards(page)).toHaveCount(0);
  await expect(results).toHaveText("Aucune recette ne correspond.");
  await expect(results).toBeVisible();
  await entry(page, "Biscuits").click();
  await expect(allCards(page)).toHaveCount(2);
  await search(page).fill("");
  await expect(sectionHeadings(page)).toHaveText(["Biscuits"]);
  await entry(page, "Recettes").click();
  await expect(allCards(page)).toHaveCount(11);
});

test("CPT-07.5 AC4: the search reads œ as oe and æ as ae, in what is typed and in the names", async ({
  page,
}) => {
  const eggsInSnow = recipe(1).named("Œufs en neige exemple").build();
  const scrambled = recipe(2).named("Oeufs brouillés exemple").build();
  const exAequo = recipe(3).named("Ex æquo exemple").build();
  const ligatures: ShownRecipes = {
    lines: [
      { category: null, countShown: "3 recettes", recipes: [exAequo, scrambled, eggsInSnow] },
    ],
    count: 3,
    countShown: "3 recettes",
    toCompleteShown: null,
    keptShown: null,
    chips: { everyShown: "3", toCompleteShown: "0", categories: [] },
  };
  const eggs: readonly LineOfRecipes[] = [
    { category: null, countShown: "2 recettes", recipes: [scrambled, eggsInSnow] },
  ];
  const keeping = (search: string, lines: readonly LineOfRecipes[], keptShown: string) =>
    answerTheRecipes(page, ligatures, { filter: filterOf({ search }), lines, keptShown });
  answerTheRecipes(page, ligatures);
  keeping("oeufs", eggs, "2 recettes");
  keeping("Œufs", eggs, "2 recettes");
  keeping("AEQUO", [{ category: null, countShown: "1 recette", recipes: [exAequo] }], "1 recette");
  await openTheRecipes(page, "ligatures");

  await search(page).fill("oeufs");
  await expect(allCards(page)).toHaveCount(2);
  await search(page).fill("Œufs");
  await expect(allCards(page)).toHaveCount(2);
  await search(page).fill("AEQUO");
  await expect(allCards(page)).toHaveText([/^Ex æquo exemple/u]);
});

test("CPT-23.7: the search is sent once the typing rests, a category at once, and an answer to an earlier search that arrives after a later one is dropped", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  const held = answerCommandOnceReleased(page, {
    command: "listRecipes",
    arguments: [filterOf({ search: "crème" })],
    answer: keptOf(OF_THE_MOCKUP, {
      filter: filterOf({ search: "crème" }),
      lines: [{ category: BASES, countShown: "2 recettes", recipes: [LEMON_CURD, CUSTARD] }],
      keptShown: "2 recettes",
    }),
  });
  const later = answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ search: "crème c" }),
    lines: [{ category: BASES, countShown: "1 recette", recipes: [LEMON_CURD] }],
    keptShown: "1 recette",
  });
  await openTheRecipes(page, "search-rests");

  await search(page).pressSequentially("crème", { delay: 20 });
  await expect.poll(() => held.received.length).toBe(1);
  await search(page).pressSequentially(" c", { delay: 20 });
  await expect(allCards(page)).toHaveText([/^Crème citron/u]);
  expect(later).toHaveLength(1);
  held.release();
  await held.handedBack();
  await expect(allCards(page)).toHaveText([/^Crème citron/u]);
  expect(held.received).toHaveLength(1);
});

test("CPT-23.7: a category chosen is asked at once, only what is typed waiting for the typing to rest", async ({
  page,
}) => {
  await page.clock.install();
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ categoryId: CHOUX.id }),
    lines: [CHOUX_LINE],
    keptShown: "1 recette",
  });
  const typed = answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ search: "paris", categoryId: CHOUX.id }),
    lines: [CHOUX_LINE],
    keptShown: "1 recette",
  });
  await openTheRecipes(page, "category-at-once");
  await expect(allCards(page)).toHaveCount(11);
  // The page's clock stands still from now on, unless the test moves it.
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);

  await entry(page, "Choux").click();
  await expect(allCards(page)).toHaveText([/^Paris-brest/u]);
  await search(page).fill("paris");
  await page.clock.runFor(REST_BEFORE_ASKING - 1);
  expect(typed).toHaveLength(0);
  await page.clock.runFor(1);
  await expect.poll(() => typed.length).toBe(1);
  await expect(page.getByRole("status")).toHaveText("1 recette");
});

test("CPT-23.7: a list the core fails to give after the first keeps the recipes listed, says so politely, and asks again for the same filter on demand", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  const choux = filterOf({ categoryId: CHOUX.id });
  failToReachCommand(page, { command: "listRecipes", arguments: [choux] });
  await openTheRecipes(page, "failed-after");

  await entry(page, "Choux").click();
  await expect(page.getByRole("status")).toHaveText("Les recettes n'ont pas pu être chargées.");
  await expect(page.getByRole("status")).toBeVisible();
  // What was listed stays, every line of it, until the core answers.
  await expect(allCards(page)).toHaveCount(10);
  await expect(page.getByRole("alert")).toHaveCount(0);

  const asked = answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: choux,
    lines: [CHOUX_LINE],
    keptShown: "1 recette",
  });
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(allCards(page)).toHaveText([/^Paris-brest/u]);
  await expect(page.getByRole("status")).toHaveText("");
  expect(asked).toHaveLength(1);
});

const NEW_RECIPE = { id: "00000000-0000-4000-8000-0000000007f0", name: "Chou vanille" };
const sheet = (page: Page) => page.getByRole("dialog", { name: "Nouvelle recette" });
const field = (page: Page, name: string) => sheet(page).getByRole("textbox", { name, exact: true });
const PAGE_OF_THE_NEW_RECIPE = new RegExp(`/recettes/${NEW_RECIPE.id}$`, "u");

/** A yield of pieces as it was typed, which the form sends as typed. */
const typedPieces = (typed: string): RecipeCreation["yield"] => ({ value: typed, unit: "piece" });

/** A yield of whole pieces as the core answers it. */
const pieces = (count: number): Quantity => ({
  value: { numerator: String(count), denominator: "1" },
  unit: "piece",
});

/** What the form sends for a name and a yield of pieces typed, its noun the one it gives by default. */
const creationOf = (name: string, typed: string): RecipeCreation => ({
  name,
  yield: typedPieces(typed),
  yieldNoun: "pièces",
});

/** The recipe the core answers once created, as it was sent: without a component nor a step. */
function created(yielded: Quantity, noun: string | null) {
  return {
    ...NEW_RECIPE,
    yield: yielded,
    yieldNoun: noun,
    categoryId: null,
    icon: "chef-hat",
    components: [],
    steps: [],
    stepTotals: { workingTime: 0, applianceTimes: [], restingTime: 0 },
  };
}

/** Answers the page of the new recipe as the core reads it, which opens once it is created. */
function answerOpening(page: Page, opened: RecipeOnItsPage): void {
  answerTheRecipePage(page, { recipe: opened, cost: aRecipeCost().of(opened).build() });
}

/** The new recipe as its page reads it, with the yield written by the core. */
const newRecipeYielding = (value: string, unit: Unit, batch: string, noun: string | null = null) =>
  aRecipe().withId(NEW_RECIPE.id).named(NEW_RECIPE.name).yielding(value, unit, batch, noun).build();

async function openCreation(page: Page, state: string): Promise<void> {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, state);
  await page.getByRole("button", { name: "Nouvelle recette" }).click();
}

async function chooseUnit(page: Page, unit: string): Promise<void> {
  await sheet(page).getByRole("combobox", { name: "Unité", exact: true }).click();
  await page.getByRole("option", { name: unit, exact: true }).click();
}

test("CPT-25.16 AC3: with no recipe, the empty state shows the badges of the categories, offers Nouvelle recette, Importer des données…, which starts the import, and Commencer toward Articles", async ({
  page,
}) => {
  answerNoRecipe(page);
  answerTheSidebar(page, {
    toCompleteShown: "0",
    categories: CATEGORIES.map((category) => ({ category, countShown: "0" })),
  });
  const started = answerCommand(page, { command: "startImport", arguments: [], answer: null });
  await openTheRecipes(page, "empty");

  await expect(page.getByText("Aucune recette", { exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Pas encore de recette");
  await expect(search(page)).toHaveCount(0);
  await expect(page.locator(".ui-empty-marks .ui-badge")).toHaveCount(5);
  await expect(entry(page, "À compléter")).toHaveCount(0);
  await expect(entry(page, "Bases")).toHaveText("Bases0");
  await expect(page.getByRole("list", { name: "Par où commencer" })).toHaveText(
    "1Les articles et leurs prixAchats, ArticlesCommencer",
  );
  await keepScreen(page);

  await page.getByRole("button", { name: "Importer des données…" }).click();
  await expect.poll(() => started.length).toBe(1);
  await expect(page.getByRole("alert")).toHaveCount(0);

  failToReachCommand(page, { command: "listArticles", arguments: [{ search: "", type: null }] });
  await page.getByRole("button", { name: "Commencer" }).click();
  await expect(page).toHaveURL(/\/achats$/u);
});

test("CPT-25.16 AC3: an import that does not start is said under its button", async ({ page }) => {
  answerNoRecipe(page);
  failToReachCommand(page, { command: "startImport", arguments: [] });
  await openTheRecipes(page, "import-failed");

  await page.getByRole("button", { name: "Importer des données…" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "L'import n'a pas pu commencer. Réessaie dans un instant.",
  );
});

test("CPT-25.16 AC3: with no recipe, Nouvelle recette of the empty state opens the sheet of a new recipe", async ({
  page,
}) => {
  answerNoRecipe(page);
  await openTheRecipes(page, "empty-creation");
  // The toolbar's, then the empty state's.
  const newRecipe = page.getByRole("button", { name: "Nouvelle recette" });
  await expect(newRecipe).toHaveCount(2);

  await newRecipe.nth(1).click();

  await expect(sheet(page)).toBeVisible();
  await expect(field(page, "Nom")).toBeFocused();
});

test("CPT-25.16 AC4, CPT-07.5 AC5: Nouvelle recette opens its sheet, and a recipe created by its name and a yield in pieces, with the noun of a piece, opens its page", async ({
  page,
}) => {
  await openCreation(page, "new");
  await expect(sheet(page)).toHaveAccessibleDescription("Son nom et ce qu'elle donne.");
  await expect(field(page, "Nom")).toBeFocused();
  await expect(field(page, "Nom d'une pièce")).toHaveValue("pièces");
  const sent = answerCommand(page, {
    command: "createRecipe",
    // Sent as typed: the core trims the name and reads the yield.
    arguments: [{ name: `  ${NEW_RECIPE.name} `, yield: typedPieces("16"), yieldNoun: "choux" }],
    answer: created(pieces(16), "choux"),
  });
  answerOpening(page, newRecipeYielding("16", "piece", "16 choux", "choux"));

  await field(page, "Nom").fill(`  ${NEW_RECIPE.name} `);
  await field(page, "Rendement").fill("16");
  await field(page, "Nom d'une pièce").fill("choux");
  await keepScreen(page);
  await page.getByRole("button", { name: "Créer la recette" }).click();

  await expect(page).toHaveURL(PAGE_OF_THE_NEW_RECIPE);
  expect(sent).toHaveLength(1);
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(NEW_RECIPE.name);
});

test("CPT-07.5 AC5: a recipe created with a yield in kilograms is sent without a noun", async ({
  page,
}) => {
  await openCreation(page, "creation-kilograms");
  const oneAndAHalfKilograms: Quantity = {
    value: { numerator: "3", denominator: "2" },
    unit: "kilogram",
  };
  const sent = answerCommand(page, {
    command: "createRecipe",
    arguments: [{ name: NEW_RECIPE.name, yield: { value: "1,5", unit: "kilogram" } }],
    answer: created(oneAndAHalfKilograms, null),
  });
  answerOpening(page, newRecipeYielding("1,5", "kilogram", "1,5 kg"));

  await field(page, "Nom").fill(NEW_RECIPE.name);
  await field(page, "Rendement").fill("1,5");
  await chooseUnit(page, "Kilogramme");
  await expect(field(page, "Nom d'une pièce")).toHaveCount(0);
  await page.getByRole("button", { name: "Créer la recette" }).click();

  await expect(page).toHaveURL(PAGE_OF_THE_NEW_RECIPE);
  expect(sent).toHaveLength(1);
});

test("CPT-25.16 AC4, CPT-07.5 AC5: a name another recipe has is said beside the field, which takes the focus, and the sheet stays", async ({
  page,
}) => {
  await openCreation(page, "name-used");
  failCommand(page, {
    command: "createRecipe",
    arguments: [creationOf("flan vanille", "8")],
    refusal: {
      kind: "recipe_name_already_used",
      message: MESSAGE,
      data: { recipe: { id: FLAN.id, name: FLAN.name } },
    },
  });

  await field(page, "Nom").fill("flan vanille");
  await field(page, "Rendement").fill("8");
  await page.getByRole("button", { name: "Créer la recette" }).click();

  await expect(field(page, "Nom")).toHaveAccessibleDescription(
    "Ce nom est déjà celui de la recette « Flan vanille ».",
  );
  await expect(field(page, "Nom")).toBeFocused();
  await expect(page).toHaveURL(/\/$/u);
  await keepScreen(page);
});

test("CPT-07.24: a name another recipe has, the core naming none, is said beside the field without a name", async ({
  page,
}) => {
  await openCreation(page, "name-used-by-another");
  failCommand(page, {
    command: "createRecipe",
    arguments: [creationOf("flan vanille", "8")],
    refusal: { kind: "recipe_name_already_used", message: MESSAGE, data: {} },
  });

  await field(page, "Nom").fill("flan vanille");
  await field(page, "Rendement").fill("8");
  await page.getByRole("button", { name: "Créer la recette" }).click();

  await expect(field(page, "Nom")).toHaveAccessibleDescription(
    "Ce nom est déjà celui d'une autre recette.",
  );
  await expect(field(page, "Nom")).toBeFocused();
});

test("CPT-07.5 AC5, CPT-23.9 AC4: an empty name, then an empty yield, sent as typed, are each refused by the core as empty and said beside their field, which takes the focus", async ({
  page,
}) => {
  await openCreation(page, "fields-refused");
  const emptyName = failCommand(page, {
    command: "createRecipe",
    arguments: [{ name: "   ", yield: typedPieces(""), yieldNoun: " " }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "name", reason: "empty" },
    },
  });
  const emptyYield = failCommand(page, {
    command: "createRecipe",
    arguments: [{ name: NEW_RECIPE.name, yield: typedPieces(""), yieldNoun: " " }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "yield.value", reason: "empty" },
    },
  });

  await field(page, "Nom").fill("   ");
  await field(page, "Rendement").fill("");
  await field(page, "Nom d'une pièce").fill(" ");
  await page.getByRole("button", { name: "Créer la recette" }).click();

  // The core refuses one field at a time, the first of the form.
  await expect(field(page, "Nom")).toHaveAccessibleDescription("Écris le nom de la recette.");
  await expect(field(page, "Nom")).toBeFocused();
  await expect(field(page, "Rendement")).toHaveAccessibleDescription("");
  expect(emptyName).toHaveLength(1);

  await field(page, "Nom").fill(NEW_RECIPE.name);
  await page.getByRole("button", { name: "Créer la recette" }).click();
  await expect(field(page, "Rendement")).toHaveAccessibleDescription(
    "Écris ce que donne la recette, comme 12 ou 1,5.",
  );
  await expect(field(page, "Rendement")).toBeFocused();
  await expect(field(page, "Nom")).toHaveAccessibleDescription("");
  expect(emptyYield).toHaveLength(1);
});

test("CPT-07.5 AC5: a creation that does not reach the core says so under the form, which keeps what was typed", async ({
  page,
}) => {
  await openCreation(page, "creation-unreachable");
  failToReachCommand(page, {
    command: "createRecipe",
    arguments: [creationOf(NEW_RECIPE.name, "16")],
  });

  await field(page, "Nom").fill(NEW_RECIPE.name);
  await field(page, "Rendement").fill("16");
  await page.getByRole("button", { name: "Créer la recette" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(field(page, "Nom")).toHaveValue(NEW_RECIPE.name);
});

test("CPT-07.5 AC5: cancelling the creation closes the sheet and gives the focus back to its button", async ({
  page,
}) => {
  await openCreation(page, "creation-cancelled");

  await page.getByRole("button", { name: "Annuler" }).click();

  await expect(sheet(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Nouvelle recette" })).toBeFocused();
});

test("CPT-25.16: Escape closes the sheet, which opens empty again", async ({ page }) => {
  await openCreation(page, "creation-escaped");
  await field(page, "Nom").fill(NEW_RECIPE.name);

  await page.keyboard.press("Escape");
  await expect(sheet(page)).toHaveCount(0);
  await page.getByRole("button", { name: "Nouvelle recette" }).click();

  await expect(field(page, "Nom")).toHaveValue("");
});

test("CPT-25.16: a recipe created while a category is shown is created in it", async ({ page }) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ categoryId: CHOUX.id }),
    lines: [CHOUX_LINE],
    keptShown: "1 recette",
  });
  await openTheRecipes(page, "creation-in-a-category");
  await entry(page, "Choux").click();
  await expect(sectionHeadings(page)).toHaveText(["Choux"]);
  const sent = answerCommand(page, {
    command: "createRecipe",
    arguments: [{ ...creationOf(NEW_RECIPE.name, "16"), categoryId: CHOUX.id }],
    answer: { ...created(pieces(16), "pièces"), categoryId: CHOUX.id },
  });
  answerOpening(page, newRecipeYielding("16", "piece", "16 pièces", "pièces"));

  await page.getByRole("button", { name: "Nouvelle recette" }).click();
  await field(page, "Nom").fill(NEW_RECIPE.name);
  await field(page, "Rendement").fill("16");
  await sheet(page).getByRole("button", { name: "Créer la recette" }).click();

  await expect(page).toHaveURL(PAGE_OF_THE_NEW_RECIPE);
  expect(sent).toHaveLength(1);
});

test("CPT-07.5 AC5: a yield the core refuses is said beside the field Rendement, which takes the focus", async ({
  page,
}) => {
  await openCreation(page, "yield-refused");
  failCommand(page, {
    command: "createRecipe",
    arguments: [creationOf(NEW_RECIPE.name, "16")],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "yield", reason: "not_above_zero" },
    },
  });

  await field(page, "Nom").fill(NEW_RECIPE.name);
  await field(page, "Rendement").fill("16");
  await page.getByRole("button", { name: "Créer la recette" }).click();

  await expect(field(page, "Rendement")).toHaveAccessibleDescription(
    "Écris un nombre plus grand que zéro, comme 12 ou 1,5.",
  );
  await expect(field(page, "Rendement")).toBeFocused();
  await expect(field(page, "Nom")).toHaveAccessibleDescription("");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

// The arguments the core names in a refusal, each with the field of the form it is said beside.
const ARGUMENTS_REFUSED = [
  ["name", "too_long", "Nom", "Écris un nom d'une ligne, de 120 caractères au plus."],
  [
    "yieldNoun",
    "not_one_line",
    "Nom d'une pièce",
    "Au pluriel, comme parts ou entremets. Écris un nom d'une ligne, de 40 caractères au plus.",
  ],
  [
    "yieldNoun",
    "empty",
    "Nom d'une pièce",
    "Au pluriel, comme parts ou entremets. Écris comment s'appelle une pièce, comme parts.",
  ],
] as const;

for (const [argument, reason, label, said] of ARGUMENTS_REFUSED) {
  test(`CPT-07.24, CPT-23.9 AC4: an argument ${argument} the core refuses as ${reason} is said beside the field ${label}, which takes the focus`, async ({
    page,
  }) => {
    await openCreation(page, "argument-refused");
    failCommand(page, {
      command: "createRecipe",
      arguments: [creationOf(NEW_RECIPE.name, "16")],
      refusal: { kind: "invalid_input", message: MESSAGE, data: { field: argument, reason } },
    });

    await field(page, "Nom").fill(NEW_RECIPE.name);
    await field(page, "Rendement").fill("16");
    await page.getByRole("button", { name: "Créer la recette" }).click();

    await expect(field(page, label)).toHaveAccessibleDescription(said);
    await expect(field(page, label)).toBeFocused();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
}

const UNEXPECTED_REFUSALS: readonly (readonly [string, RefusalOf<"createRecipe">])[] = [
  [
    "a refusal of a field the form does not have",
    { kind: "invalid_input", message: MESSAGE, data: { field: "category" } },
  ],
  ["a failure of the core", { kind: "database", message: MESSAGE }],
];

for (const [name, refusal] of UNEXPECTED_REFUSALS) {
  test(`CPT-07.5 AC5: ${name} is said under the form, which keeps what was typed`, async ({
    page,
  }) => {
    await openCreation(page, "creation-unexpected");
    failCommand(page, {
      command: "createRecipe",
      arguments: [creationOf(NEW_RECIPE.name, "16")],
      refusal,
    });

    await field(page, "Nom").fill(NEW_RECIPE.name);
    await field(page, "Rendement").fill("16");
    await page.getByRole("button", { name: "Créer la recette" }).click();

    await expect(page.getByRole("alert")).toHaveText(
      "La création n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
    );
    await expect(field(page, "Nom")).toHaveValue(NEW_RECIPE.name);
    await expect(page).toHaveURL(/\/$/u);
  });
}

test("CPT-07.5 AC4: a search of spaces alone keeps every recipe and says nothing", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "search-spaces");

  await search(page).fill("   ");

  await expect(allCards(page)).toHaveCount(11);
  await expect(page.getByRole("status")).toHaveText("");
});

const OTHER_WAYS = "Autres façons de créer une recette";

test("CPT-24.8 AC1: with the reading of a photo off, Nouvelle recette is the button of today, with no menu", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "reading-off");

  await expect(page.getByRole("button", { name: "Nouvelle recette" })).toBeVisible();
  await expect(page.getByRole("button", { name: OTHER_WAYS })).toHaveCount(0);
});

test("CPT-24.8 AC1: with the reading of a photo on, the arrow of Nouvelle recette opens the menu of its two ways, and Depuis une photo… opens its screen", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: true, keyEnding: "7Qa2" },
  });
  answerCommand(page, { command: "readPhotoReading", arguments: [], answer: { state: "none" } });
  await openTheRecipes(page, "new-recipe-menu");

  await page.getByRole("button", { name: OTHER_WAYS }).click();

  await expect(page.getByRole("menuitem")).toHaveText(["Recette vide⌘N", "Depuis une photo…⇧⌘N"]);
  await keepScreen(page);
  await page.getByRole("menuitem", { name: "Depuis une photo…" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Nouvelle recette depuis une photo",
  );
});

test("CPT-24.8 AC1: Recette vide opens the creation of a recipe, as the button does", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: true, keyEnding: "7Qa2" },
  });
  await openTheRecipes(page, "empty-recipe");

  await page.getByRole("button", { name: OTHER_WAYS }).click();
  await page.getByRole("menuitem", { name: "Recette vide" }).click();

  await expect(sheet(page)).toBeVisible();
});

test("CPT-24.8: Nouvelle recette in the menu Fichier opens the list on the creation of a recipe", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "menu-new-recipe");

  await page.evaluate(() => window.dispatchEvent(new CustomEvent("comptoir:new-recipe")));

  await expect(sheet(page)).toBeVisible();
});
