import type { Page } from "@playwright/test";
import type {
  LineOfTiles,
  Quantity,
  RecipeCreation,
  RecipeOnItsPage,
  RecipesInTheSidebar,
  RecipeTiles,
  RecipeTilesFilter,
  Sidebar,
  Unit,
} from "../api/bindings.ts";
import { REST_BEFORE_ASKING } from "../listing/asked-listing.ts";
import { MenuItem } from "../shell/menu-items.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  failCommand,
  failToReachCommand,
  type RefusalOf,
} from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART } from "../testing/counted-parts.ts";
import { DRINKS_ON_THE_TEA_ROOM, SIDEBAR_OF_THE_DRINKS } from "../testing/drinks-of-the-example.ts";
import { written } from "../testing/full-costs-of-the-mockup.ts";
import { roomAcross, scrollingBeyondTheColumns } from "../testing/geometry.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import {
  SIDEBAR_ON_NO_CHANNEL,
  SIDEBAR_ON_THE_MARKET,
  SIDEBAR_ON_THE_TEA_ROOM,
  SIDEBAR_WITHOUT_LABOUR,
  TILES_ON_NO_CHANNEL,
  TILES_ON_THE_MARKET,
  TILES_ON_THE_TEA_ROOM,
  TILES_WITHOUT_LABOUR,
} from "../testing/recipe-tiles-of-the-example.ts";
import {
  answerNoRecipe,
  answerTheReadingOff,
  answerTheRecipes,
  keptOf,
  type ListedRecipes,
  NEVER_CHOSEN,
  NO_FILTER,
  type ShownOn,
} from "../testing/recipes-answered.ts";
import {
  BASES,
  BASES_LINE,
  BISCUITS,
  BISCUITS_LINE,
  CATEGORIES,
  CHOUX,
  CHOUX_LINE,
  CUSTARD,
  FLAN,
  LEMON_CURD,
  OF_THE_MOCKUP,
  PARIS_BREST,
  PASTRY,
  PER_KILOGRAM,
  recipe,
  TART,
  TARTS,
} from "../testing/recipes-of-the-mockup.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional recipes of the mockup (m1.html, view 2, and Prune A's Recettes): the
// core is the test's, in the stage, and answers the list as it writes it.
const MESSAGE = "An example of a message.";

// The line of the tartlet alone, the one recipe to look at.
const TART_TO_LOOK_AT: LineOfTiles = {
  category: TARTS,
  countShown: "1 recette",
  recipes: [TART],
};

/** A filter the list sends: a search, a category, or the recipes to look at. */
const filterOf = (filter: Partial<RecipeTilesFilter>): RecipeTilesFilter => ({
  ...NO_FILTER,
  ...filter,
});

/** Answers the sidebar as the core counts it, from now on. */
function answerTheSidebar(page: Page, recipes: Sidebar["recipes"]): void {
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes,
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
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

test("CPT-25.16 AC1: the recipes show as in the mockup in its version of M1, À regarder first since CPT-14.4, then a section per category with its badge and its count, each recipe a card with its icon, its batch and its material cost per unit", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "default");

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(page.getByText("10 recettes, 1 à regarder sur Salon de thé")).toBeVisible();
  await expect(sectionHeadings(page)).toHaveText([
    "À regarder",
    "Tartes et flans",
    "Biscuits",
    "Choux",
    "Entremets",
    "Bases",
  ]);
  await expect(headerOf(page, "À regarder")).toHaveText("À regarder1 recette");
  await expect(headerOf(page, "Bases")).toHaveText("Bases4 recettes");
  // The recipe to look at is in its category too, each section in the order of the names in
  // French, where the mockup set its cards by hand.
  await expect(cardsOf(page, "À regarder")).toHaveText([
    "Tartelette citron meringuée12 piècesincomplet0,77 €/ pièceAu moins : Citron vert exemple, aucune offre",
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

test("CPT-25.16 AC1: the sidebar shows under Recettes À regarder, then every category in its order, each with its count as the core writes it", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "sidebar");

  await expect(navigation(page).getByRole("link")).toHaveText([
    "Recettes",
    "À regarder1",
    "Tartes et flans2",
    "Biscuits2",
    "Choux1",
    "Entremets1",
    "Bases4",
    "Achats",
    "Rentabilité",
    "Prévisionnel",
    "Activité",
  ]);
  // The dot of each category in its hue.
  await expect(entry(page, "Choux").locator("[data-colour]")).toHaveAttribute(
    "data-colour",
    "copper",
  );
});

test("CPT-25.16 AC1, CPT-14.4 AC5: with no recipe under its target nor incomplete, neither the sidebar nor the list shows À regarder, and a category without a recipe has its entry", async ({
  page,
}) => {
  const complete: ListedRecipes = {
    ...OF_THE_MOCKUP,
    lines: [{ category: TARTS, countShown: "1 recette", recipes: [FLAN] }],
    count: 1,
    countShown: "1 recette",
    toLookAtShown: null,
    sidebar: {
      toLookAtShown: "0",
      categories: [{ category: TARTS, countShown: "1" }],
    },
  };
  answerTheRecipes(page, complete);
  answerTheSidebar(page, {
    toLookAtShown: "0",
    categories: [
      { category: TARTS, countShown: "1" },
      { category: BISCUITS, countShown: "0" },
    ],
  });
  await openTheRecipes(page, "complete");

  await expect(sectionHeadings(page)).toHaveText(["Tartes et flans"]);
  await expect(page.getByText("1 recette", { exact: true })).toHaveCount(2);
  await expect(entry(page, "Biscuits")).toHaveText("Biscuits0");
  await expect(entry(page, "À regarder")).toHaveCount(0);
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
    toLookAtShown: null,
    keptShown: null,
    sidebar: {
      toLookAtShown: "0",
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
    toLookAtShown: null,
    keptShown: null,
    sidebar: { toLookAtShown: "0", categories: [] },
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

test("Recette rc.5, entry 33: once the database changed, an assistant's write, the list and the sidebar are read again without a gesture", async ({
  page,
}) => {
  const firstRead = answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "data-changed");
  await expect(cardsOf(page, "Choux")).toHaveCount(1);
  const renamed: ListedRecipes = JSON.parse(
    JSON.stringify(OF_THE_MOCKUP).replaceAll(PARIS_BREST.name, "Paris-brest praliné"),
  );
  const readAgain = answerTheRecipes(page, renamed);

  await page.evaluate(() => window.dispatchEvent(new Event("comptoir:data-changed")));

  await expect(cardsOf(page, "Choux")).toContainText(["Paris-brest praliné"]);
  expect(firstRead.length).toBeGreaterThan(0);
  expect(readAgain.length).toBe(1);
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
          incomplete(3, "Cake exemple", "Au moins : Beurre exemple, aucune offre"),
          incomplete(2, "Gâteau exemple", "Au moins : Lait exemple, pas de conversion en kg"),
          incomplete(1, "Tarte exemple", "Au moins : Citron exemple, aucune offre"),
        ],
      },
    ],
    count: 3,
    countShown: "3 recettes",
    toLookAtShown: "3",
    keptShown: null,
    sidebar: { toLookAtShown: "3", categories: [] },
  });
  await openTheRecipes(page, "incomplete");

  await expect(page.getByText("3 recettes, 3 à regarder sur Salon de thé")).toBeVisible();
  await expect(headerOf(page, "À regarder")).toHaveText("À regarder3 recettes");
  const cards = cardsOf(page, "À regarder");
  await expect(cards).toHaveText([
    "Cake exemple12 piècesincomplet0,77 €/ pièceAu moins : Beurre exemple, aucune offre",
    "Gâteau exemple12 piècesincomplet0,77 €/ pièceAu moins : Lait exemple, pas de conversion en kg",
    "Tarte exemple12 piècesincomplet0,77 €/ pièceAu moins : Citron exemple, aucune offre",
  ]);
  // The foot, the core's sentence, is a line of its own.
  await expect(cards.nth(2).getByText(/aucune offre$/u)).toHaveCSS("display", "block");
  await expect(cards.nth(2)).toHaveAccessibleName(
    /^Tarte exemple.*incomplet.*0,77.*Au moins : Citron exemple, aucune offre$/u,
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
    toLookAtShown: null,
    keptShown: null,
    sidebar: { toLookAtShown: "0", categories: [] },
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
    arguments: [NO_FILTER, null, COUNTING_EVERY_PART],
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
    "Rentabilité",
    "Prévisionnel",
    "Activité",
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
  failToReachCommand(page, {
    command: "listRecipes",
    arguments: [NO_FILTER, null, COUNTING_EVERY_PART],
  });
  await openTheRecipes(page, "unreachable");

  await expect(page.getByRole("alert").getByRole("heading")).toHaveText(
    "Les recettes n'ont pas pu être chargées",
  );
});

// CPT-14.4: the tiles on a channel, as the core writes them on the example data
// (recipe-tiles-of-the-example.ts), the station never having chosen its channel unless a test says
// otherwise: the core then shows the first channel created, Salon de thé.
const MARKET_ID = "97000000-0000-4000-8000-000000000003";

/**
 * Answers from now on the list of every recipe on a channel and a labour with what the core writes,
 * and the sidebar with its counts on them; returns the calls of the list answered.
 */
function answerTheTiles(
  page: Page,
  tiles: RecipeTiles,
  counted: RecipesInTheSidebar,
  { channelId, countedParts }: ShownOn = NEVER_CHOSEN,
): readonly unknown[] {
  answerTheReadingOff(page);
  answerTheSidebar(page, counted);
  return answerCommand(page, {
    command: "listRecipes",
    arguments: [NO_FILTER, channelId, countedParts],
    answer: tiles,
  });
}

/** What the bar of the tart says on Salon de thé, as the core writes it, line by line. */
const TART_TOLD_ON_THE_TEA_ROOM = [
  "Vendue 6,90\u00a0€ TTC sur Salon de thé, coût complet 3,74\u00a0€, marge 2,53\u00a0€",
  "Taux de marque 40,3\u00a0%, objectif 40\u00a0%\u202f: objectif atteint",
] as const;

/**
 * The accessible name of a text, matched whole: assistive technology reads a line break and the
 * spaces that never break as plain spaces.
 */
const nameOf = (text: string): RegExp =>
  new RegExp(
    `^${text.replaceAll(/[.*+?^${}()|[\]\\/]/gu, "\\$&").replaceAll(/\s/gu, "\\s")}$`,
    "u",
  );

/** The card of a recipe, wherever it shows, by its name. */
const cardOf = (page: Page, title: string, name: string) =>
  cardsOf(page, title).filter({ hasText: name });
const channelPopUp = (page: Page) => page.getByRole("button", { name: /^Marge sur /u });

test("CPT-14.4 AC1: on Salon de thé, À regarder comes first with the paris-brest and the entremets, also in their categories, the tart reads 3,74 €, Vendue 6,90 € TTC and 40,3 % in green with its bar past the tick, told on hover, and the sidebar counts 2", async ({
  page,
}) => {
  answerTheTiles(page, TILES_ON_THE_TEA_ROOM, SIDEBAR_ON_THE_TEA_ROOM);
  await openTheRecipes(page, "margins");

  await expect(page.getByText("10 recettes, 2 à regarder sur Salon de thé")).toBeVisible();
  await expect(channelPopUp(page)).toHaveText("Marge sur Salon de thé");
  await expect(page.getByRole("button", { name: "Main d'oeuvre" })).toHaveCount(0);
  await expect(sectionHeadings(page)).toHaveText([
    "À regarder",
    "Tartes et flans",
    "Biscuits",
    "Choux",
    "Entremets",
    "Bases",
  ]);
  await expect(headerOf(page, "À regarder")).toHaveText("À regarder2 recettes");
  await expect(cardsOf(page, "À regarder")).toHaveText([
    /^Paris-brest individuel10 pièces31,2\u00a0%2,88\u00a0€\/ pièceVendue 4,60\u00a0€ TTC$/u,
    /^Entremets framboise pistache2 entremetsincomplet16,65\u00a0€\/ pièceAu moins : Purée de framboise, aucune offre$/u,
  ]);
  await expect(cardOf(page, "Choux", "Paris-brest")).toHaveCount(1);
  await expect(cardOf(page, "Entremets", "Entremets framboise")).toHaveCount(1);

  const tart = cardOf(page, "Tartes et flans", "Tartelette");
  await expect(tart).toHaveText(
    /^Tartelette citron meringuée12 pièces40,3\u00a0%3,74\u00a0€\/ pièceVendue 6,90\u00a0€ TTC$/u,
  );
  await expect(tart.locator(".ui-rate", { hasText: "40,3\u00a0%" })).toHaveAttribute(
    "data-tone",
    "good",
  );
  // The bar says what the core writes of the margin, on two lines, to assistive technology and
  // in the tooltip of the system on hover.
  const told = TART_TOLD_ON_THE_TEA_ROOM.join("\n");
  const bar = tart.getByRole("img", { name: nameOf(told) });
  await expect(bar).toHaveAttribute("data-tone", "good");
  await expect(bar).toHaveAttribute("aria-label", told);
  await expect(tart.locator(".ui-margin-bar-holder")).toHaveAttribute("title", told);
  // The rate the core draws, 40.31, past the tick of the target it draws, 40.
  const filled = await bar.locator("rect").boundingBox();
  const tick = await tart.locator(".ui-margin-bar-target line").boundingBox();
  expect(filled !== null && tick !== null && filled.x + filled.width > tick.x).toBe(true);
  // The entremets, incomplete, says so in amber without a bar.
  const entremets = cardOf(page, "Entremets", "Entremets framboise");
  await expect(entremets.locator(".ui-rate", { hasText: "incomplet" })).toHaveAttribute(
    "data-tone",
    "warn",
  );
  await expect(entremets.getByRole("img")).toHaveCount(0);
  await expect(entry(page, "À regarder")).toHaveText("À regarder2");
  await keepScreen(page);
});

test("CPT-14.4 AC2: Marge sur set to Marché, the tiles, the group, its count and the subtitle follow the prices and the target of Marché, the tart 4,17 € and 11,9 % in red, a recipe not sold there Pas vendue ici without a rate", async ({
  page,
}) => {
  answerTheTiles(page, TILES_ON_THE_TEA_ROOM, SIDEBAR_ON_THE_TEA_ROOM);
  await openTheRecipes(page, "market");
  const chosen = answerCommand(page, {
    command: "chooseChannel",
    arguments: [MARKET_ID],
    answer: { countedParts: { labour: true, energy: true, workshop: true }, channelId: MARKET_ID },
  });
  answerTheTiles(page, TILES_ON_THE_MARKET, SIDEBAR_ON_THE_MARKET, {
    channelId: MARKET_ID,
    countedParts: { labour: true, energy: true, workshop: true },
  });

  await channelPopUp(page).click();
  // The channels in the order the core gives them, the one shown checked.
  await expect(page.getByRole("menuitemradio")).toHaveText([
    /Salon de thé$/u,
    "Commande",
    "Marché",
    "Événement",
  ]);
  await expect(page.getByRole("menuitemradio", { name: "Salon de thé" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await page.getByRole("menuitemradio", { name: "Marché" }).click();

  await expect(page.getByText("10 recettes, 2 à regarder sur Marché")).toBeVisible();
  await expect(channelPopUp(page)).toHaveText("Marge sur Marché");
  expect(chosen).toHaveLength(1);
  await expect(cardsOf(page, "À regarder")).toHaveText([
    /^Tartelette citron meringuée/u,
    /^Entremets framboise pistache/u,
  ]);
  const tart = cardOf(page, "Tartes et flans", "Tartelette");
  await expect(tart).toHaveText(
    /^Tartelette citron meringuée12 pièces11,9\u00a0%4,17\u00a0€\/ pièceVendue 5,00\u00a0€ TTC$/u,
  );
  await expect(tart.locator(".ui-rate", { hasText: "11,9\u00a0%" })).toHaveAttribute(
    "data-tone",
    "bad",
  );
  await expect(
    tart.getByRole("img", {
      name: nameOf(
        "Vendue 5,00\u00a0€ TTC sur Marché, coût complet 4,17\u00a0€, marge 0,57\u00a0€\n" +
          "Taux de marque 11,9\u00a0%, objectif 35\u00a0%\u202f: sous l'objectif",
      ),
    }),
  ).toHaveAttribute("data-tone", "bad");
  const parisBrest = cardOf(page, "Choux", "Paris-brest");
  await expect(parisBrest).toHaveText(
    /^Paris-brest individuel10 pièces2,88\u00a0€\/ piècePas vendue ici$/u,
  );
  await expect(parisBrest.getByRole("img")).toHaveCount(0);
  await expect(entry(page, "À regarder")).toHaveText("À regarder2");
  await keepScreen(page);
});

test("CPT-14.4 AC3: labour left out in Réglages on Salon de thé, the costs, the rates and the group are those the core answers, the tart 1,74 € and 72,2 %", async ({
  page,
}) => {
  answerTheTiles(page, TILES_ON_THE_TEA_ROOM, SIDEBAR_ON_THE_TEA_ROOM);
  await openTheRecipes(page, "without-labour");
  await expect(page.getByText("10 recettes, 2 à regarder sur Salon de thé")).toBeVisible();
  // Réglages keeps labour left out, and the shell tells the main window.
  answerCommand(page, {
    command: "readStationPreferences",
    arguments: [],
    answer: { countedParts: { labour: false, energy: true, workshop: true }, channelId: null },
  });
  answerTheTiles(page, TILES_WITHOUT_LABOUR, SIDEBAR_WITHOUT_LABOUR, {
    channelId: null,
    countedParts: { labour: false, energy: true, workshop: true },
  });

  await page.evaluate(() =>
    window.dispatchEvent(new Event("comptoir:station-preferences-changed")),
  );

  await expect(page.getByText("10 recettes, 1 à regarder sur Salon de thé")).toBeVisible();
  await expect(cardOf(page, "Tartes et flans", "Tartelette")).toHaveText(
    /^Tartelette citron meringuée12 pièces72,2\u00a0%1,74\u00a0€\/ pièceVendue 6,90\u00a0€ TTC$/u,
  );
  await expect(cardsOf(page, "À regarder")).toHaveText([/^Entremets framboise pistache/u]);
  await expect(entry(page, "À regarder")).toHaveText("À regarder1");
});

test("CPT-14.4 AC4: a base reads its cost per kilogram and no bar", async ({ page }) => {
  answerTheTiles(page, TILES_ON_THE_TEA_ROOM, SIDEBAR_ON_THE_TEA_ROOM);
  await openTheRecipes(page, "base");

  const pastry = cardOf(page, "Bases", "Pâte sucrée");
  await expect(pastry).toHaveText(/^Pâte sucrée1,2 kg12,67\u00a0€\/ kg$/u);
  await expect(pastry.getByRole("img")).toHaveCount(0);
});

test("CPT-14.4 AC4: with no channel, the callout and Créer un canal show, which opens Canaux, each tile says Sur aucun canal, without the pop-up, as in Recettes-sans-canal", async ({
  page,
}) => {
  answerTheTiles(page, TILES_ON_NO_CHANNEL, SIDEBAR_ON_NO_CHANNEL);
  await openTheRecipes(page, "no-channel");

  await expect(page.getByText("10 recettes, 1 à regarder", { exact: true })).toBeVisible();
  await expect(
    page.getByText(
      "Pas encore de canal de vente\u202f: les marges s'affichent dès qu'une recette a un prix sur un canal.",
    ),
  ).toBeVisible();
  await expect(channelPopUp(page)).toHaveCount(0);
  await expect(cardOf(page, "Tartes et flans", "Tartelette")).toHaveText(
    /^Tartelette citron meringuée12 pièces3,74\u00a0€\/ pièceSur aucun canal$/u,
  );
  await expect(cardsOf(page, "Biscuits")).toHaveText([/Sur aucun canal$/u, /Sur aucun canal$/u]);
  await expect(cardOf(page, "Bases", "Pâte sucrée")).toHaveText(
    /^Pâte sucrée1,2 kg12,67\u00a0€\/ kg$/u,
  );
  await expect(cardsOf(page, "À regarder")).toHaveText([/^Entremets framboise pistache/u]);
  await keepScreen(page);

  answerCommand(page, {
    command: "listChannels",
    arguments: [],
    answer: { channels: [], countShown: "0 canal de vente" },
  });
  await page.getByRole("button", { name: "Créer un canal" }).click();
  await expect(page).toHaveURL(/\/rentabilite\/canaux$/u);
});

test("CPT-14.4 AC5: Marché chosen and the application started again, the list opens on Marché", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readStationPreferences",
    arguments: [],
    answer: { countedParts: { labour: true, energy: true, workshop: true }, channelId: MARKET_ID },
  });
  answerTheTiles(page, TILES_ON_THE_MARKET, SIDEBAR_ON_THE_MARKET, {
    channelId: MARKET_ID,
    countedParts: { labour: true, energy: true, workshop: true },
  });
  await openTheRecipes(page, "market-kept");

  await expect(channelPopUp(page)).toHaveText("Marge sur Marché");
  await expect(page.getByText("10 recettes, 2 à regarder sur Marché")).toBeVisible();
  await expect(cardOf(page, "Tartes et flans", "Tartelette")).toContainText("11,9\u00a0%");
});

// CPT-14.14: the drinks of the example data, "Boissons" chosen on Salon de thé, as the core writes
// their cards and the table of their cups (drinks-of-the-example.ts).
const BOISSONS_ID = "50000000-0000-4000-8000-000000000006";
const cupsTable = (page: Page) =>
  page.getByRole("main").getByRole("table", { name: "Ce qu'il y a dans une tasse" });
const cupRows = (page: Page) => cupsTable(page).locator("tbody tr");

/** Answers the list of a category chosen on the channel never chosen, and the sidebar of the drinks. */
function answerTheCategory(page: Page, categoryId: string, tiles: RecipeTiles): void {
  answerTheReadingOff(page);
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: "Pâtisserie exemple",
      recipes: SIDEBAR_OF_THE_DRINKS,
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
  answerCommand(page, {
    command: "listRecipes",
    arguments: [{ ...NO_FILTER, categoryId }, null, COUNTING_EVERY_PART],
    answer: tiles,
  });
}

test("CPT-14.14 AC2: Boissons chosen, the toolbar names it with its four cups, each card gives the cost per cup and the rate on Salon de thé, and the table one line per drink in the order of the cards, as the core writes them", async ({
  page,
}) => {
  answerTheCategory(page, BOISSONS_ID, DRINKS_ON_THE_TEA_ROOM);
  await openScreen(page, {
    screen: Screen.RecipesList,
    state: "drinks-list",
    path: `/?categorie=${BOISSONS_ID}`,
  });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Boissons");
  await expect(page.getByText("4 recettes d'une tasse", { exact: true })).toBeVisible();
  await expect(channelPopUp(page)).toHaveText("Marge sur Salon de thé");
  await expect(entry(page, "Boissons")).toHaveAttribute("aria-current", "page");
  await expect(sectionHeadings(page)).toHaveText(["Boissons", "Ce qu'il y a dans une tasse"]);
  const cards = cardsOf(page, "Boissons");
  await expect(cards).toHaveText(
    [
      /^Café crème1 tasse73,4 %0,85 €\/ pièceVendue 3,50 € TTC$/u,
      /^Chocolat chaud1 tasse57,3 %1,63 €\/ pièceVendue 4,20 € TTC$/u,
      /^Matcha latte1 tasse64,8 %1,60 €\/ pièceVendue 5,00 € TTC$/u,
      /^Thé vert sencha1 tasse83,9 %0,66 €\/ pièceVendue 4,50 € TTC$/u,
    ].map((pattern) => new RegExp(written(pattern.source), "u")),
  );
  await expect(cupsTable(page).locator("thead th")).toHaveText([
    "Boisson",
    "Matière",
    "Travail",
    "Coût complet",
    "Prix TTC",
    "Taux de marque",
  ]);
  await expect(cupRows(page)).toHaveText(
    [
      "Café crème8 g de café en grains, 120 ml de lait entier0,32 €1 min0,85 €3,50 €73,4 %",
      "Chocolat chaud25 g de chocolat en poudre, 200 ml de lait entier0,61 €2 min1,63 €4,20 €57,3 %",
      "Matcha latte3 g de thé matcha, 200 ml de lait entier0,59 €2 min1,60 €5,00 €64,8 %",
      "Thé vert sencha4 g de thé vert en vrac, 5 g de sucre semoule0,16 €1 min0,66 €4,50 €83,9 %",
    ].map(written),
  );
  const tea = cupRows(page).filter({ hasText: "Thé vert sencha" });
  await expect(tea.locator(".ui-cell-figure")).toHaveAttribute("data-tone", "good");
  await expect(tea.locator(".ui-cell-text[data-muted]")).toHaveText("1 min");
  await keepScreen(page);
});

test("CPT-14.14 AC3: a category whose recipes do not all yield one cup has no table, nor has the list of every recipe", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ categoryId: BASES.id }),
    lines: [BASES_LINE],
    keptShown: "4 recettes",
  });
  await openTheRecipes(page, "no-cups");
  await expect(allCards(page)).toHaveCount(11);
  await expect(cupsTable(page)).toHaveCount(0);

  await entry(page, "Bases").click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Bases");
  await expect(allCards(page)).toHaveCount(4);
  await expect(cupsTable(page)).toHaveCount(0);
});

const search = (page: Page) => page.getByRole("searchbox", { name: "Chercher une recette" });

test("CPT-25.16 AC2: a category chosen in the sidebar keeps its recipes alone and its entry is the current one; À regarder keeps the recipes to look at (CPT-14.4); Recettes shows every recipe again", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ categoryId: BASES.id }),
    lines: [BASES_LINE],
    keptShown: "4 recettes",
  });
  answerTheRecipes(page, OF_THE_MOCKUP, {
    filter: filterOf({ toLookAt: true }),
    lines: [TART_TO_LOOK_AT],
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

  await entry(page, "À regarder").click();
  await expect(entry(page, "Bases")).not.toHaveAttribute("aria-current");
  await expect(entry(page, "À regarder")).toHaveAttribute("aria-current", "page");
  await expect(sectionHeadings(page)).toHaveText(["À regarder"]);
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
    filter: Partial<RecipeTilesFilter>,
    lines: readonly LineOfTiles[],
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
  const ligatures: ListedRecipes = {
    lines: [
      { category: null, countShown: "3 recettes", recipes: [exAequo, scrambled, eggsInSnow] },
    ],
    count: 3,
    countShown: "3 recettes",
    toLookAtShown: null,
    keptShown: null,
    sidebar: { toLookAtShown: "0", categories: [] },
  };
  const eggs: readonly LineOfTiles[] = [
    { category: null, countShown: "2 recettes", recipes: [scrambled, eggsInSnow] },
  ];
  const keeping = (search: string, lines: readonly LineOfTiles[], keptShown: string) =>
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
    arguments: [filterOf({ search: "crème" }), null, COUNTING_EVERY_PART],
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
  failToReachCommand(page, {
    command: "listRecipes",
    arguments: [choux, null, COUNTING_EVERY_PART],
  });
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

test("CPT-25.16 AC3: with no recipe, the empty state shows the badges of the categories, offers Nouvelle recette, Importer des données, which starts the import, Réglages on Établissement for the name, and Commencer toward Articles", async ({
  page,
}) => {
  answerNoRecipe(page);
  answerTheSidebar(page, {
    toLookAtShown: "0",
    categories: CATEGORIES.map((category) => ({ category, countShown: "0" })),
  });
  const started = answerCommand(page, { command: "startImport", arguments: [], answer: null });
  await openTheRecipes(page, "empty");

  await expect(page.getByText("Aucune recette", { exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Pas encore de recette");
  await expect(search(page)).toHaveCount(0);
  await expect(page.locator(".ui-empty-marks .ui-badge")).toHaveCount(5);
  await expect(entry(page, "À regarder")).toHaveCount(0);
  await expect(entry(page, "Bases")).toHaveText("Bases0");
  await expect(page.getByRole("list", { name: "Par où commencer" })).toHaveText(
    "1Le nom de ton établissementRéglages, ÉtablissementOuvrir les Réglages2Les articles et leurs prixAchats, ArticlesCommencer",
  );
  await keepScreen(page);

  // The name of the venue is given in Réglages, on its pane Établissement (CPT-35).
  const opened = answerCommand(page, {
    command: "openSettings",
    arguments: ["venue"],
    answer: null,
  });
  await page.getByRole("button", { name: "Ouvrir les Réglages" }).click();
  await expect.poll(() => opened.length).toBe(1);

  await page.getByRole("button", { name: "Importer des données" }).click();
  await expect.poll(() => started.length).toBe(1);
  await expect(page.getByRole("alert")).toHaveCount(0);

  failToReachCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
  });
  await page.getByRole("button", { name: "Commencer" }).click();
  await expect(page).toHaveURL(/\/achats$/u);
});

test("CPT-25.16 AC3: an import that does not start is said under its button", async ({ page }) => {
  answerNoRecipe(page);
  failToReachCommand(page, { command: "startImport", arguments: [] });
  await openTheRecipes(page, "import-failed");

  await page.getByRole("button", { name: "Importer des données" }).click();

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

const NEW_RECIPE_BUTTON = "Nouvelle recette";

/** Answers the settings of the assistant with the reading of a photo on, from now on. */
function answerTheReadingOn(page: Page): void {
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: true, keyEnding: "7Qa2" },
  });
}

test("CPT-24.8 AC1: with the reading of a photo off, Nouvelle recette is the button of today, with no menu", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "reading-off");

  await expect(page.getByRole("button", { name: NEW_RECIPE_BUTTON })).toHaveAttribute(
    "aria-haspopup",
    "dialog",
  );
});

test("CPT-24.8 AC1, CPT-25.23 AC1: with the reading of a photo on, Nouvelle recette opens Prune A's context menu of its ways, the photo after a separator, and Depuis une photo opens its sheet over the list", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerTheReadingOn(page);
  answerCommand(page, { command: "readPhotoReading", arguments: [], answer: { state: "none" } });
  await openTheRecipes(page, "new-recipe-menu");

  await page.getByRole("button", { name: NEW_RECIPE_BUTTON }).click();

  const menu = page.getByRole("menu", { name: NEW_RECIPE_BUTTON });
  await expect(menu.getByRole("menuitem")).toHaveText(["Recette vide⌘N", "Depuis une photo⌥⌘N"]);
  await expect(menu.getByRole("separator")).toHaveCount(1);
  const fromAPhoto = menu.getByRole("menuitem", { name: "Depuis une photo" });
  await fromAPhoto.hover();
  await expect(fromAPhoto).toHaveAttribute("data-highlighted", "");
  await keepScreen(page);
  await fromAPhoto.click();
  await expect(
    page.getByRole("dialog", { name: "Nouvelle recette depuis une photo" }),
  ).toBeVisible();
  await expect(page).toHaveURL(/\/recettes\/depuis-une-photo$/u);
});

test("CPT-24.8 AC1: Recette vide opens the creation of a recipe, as the button does", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerTheReadingOn(page);
  await openTheRecipes(page, "empty-recipe");

  await page.getByRole("button", { name: NEW_RECIPE_BUTTON }).click();
  await page.getByRole("menuitem", { name: "Recette vide" }).click();

  await expect(sheet(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: NEW_RECIPE_BUTTON })).toBeFocused();
});

test("CPT-24.8: Nouvelle recette in the menu Fichier opens the list on the creation of a recipe", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "menu-new-recipe");

  await chooseInTheMenu(page, MenuItem.NewRecipe);

  await expect(sheet(page)).toBeVisible();
});

test("Recette rc.5, entry 3: the search stands 8 points before Nouvelle recette", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "search-apart");

  const actions = page.locator(".ui-toolbar-actions > *");
  await expect(actions.last()).toHaveText("Nouvelle recette");

  expect(await roomAcross(actions.nth(-2), actions.last())).toBe(8);
});

test("Recette rc.5, entry 5: with no recipe and the reading of a photo on, the Nouvelle recette of the empty list offers its ways too", async ({
  page,
}) => {
  answerNoRecipe(page);
  answerTheReadingOn(page);
  answerCommand(page, { command: "readPhotoReading", arguments: [], answer: { state: "none" } });
  await openTheRecipes(page, "empty-new-recipe-menu");

  await page.getByRole("main").getByRole("button", { name: NEW_RECIPE_BUTTON }).last().click();

  const menu = page.getByRole("menu", { name: NEW_RECIPE_BUTTON });
  await expect(menu.getByRole("menuitem")).toHaveText(["Recette vide⌘N", "Depuis une photo⌥⌘N"]);
  await keepScreen(page);
  await menu.getByRole("menuitem", { name: "Depuis une photo" }).click();
  await expect(
    page.getByRole("dialog", { name: "Nouvelle recette depuis une photo" }),
  ).toBeVisible();
});

test("CPT-32: the recipes scroll in their column under the toolbar, and the window never scrolls", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openTheRecipes(page, "columns");

  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
  const column = page.locator(".ui-main");
  await column.hover();
  await page.mouse.wheel(0, 600);
  await expect.poll(() => column.evaluate((main) => main.scrollTop)).toBeGreaterThan(0);
  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
});
