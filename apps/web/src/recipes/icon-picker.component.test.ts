import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type { FoundIcon } from "../api/bindings.ts";
import { anArticle } from "../testing/article-builder.ts";
import {
  OF_THE_MOCKUP as ARTICLES_OF_THE_MOCKUP,
  BUTTER_HELD,
  BUTTER_ROW,
  listing,
  listingTheSuppliersOfTheMockup,
  MOCKUP_COUNTS,
  openTheArticles,
} from "../testing/articles-of-the-mockup.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, commandsCalledBy, failToReachCommand } from "../testing/command-answers.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { Path } from "../routes/paths.ts";

// Examples, on the fictional tart of the tests and the butter of the mockup of Articles: the core
// is the test's, in the stage, and answers the search of the icons as its catalogue would.

/** The first eight icons of the catalogue, which the core proposes for an empty search. */
const FIRST_EIGHT: readonly FoundIcon[] = [
  { key: "tartelette", name: "Tartelette" },
  { key: "tarte", name: "Tarte" },
  { key: "flan", name: "Flan" },
  { key: "eclair", name: "Éclair" },
  { key: "chou", name: "Chou, chouquette" },
  { key: "paris-brest", name: "Paris-brest" },
  { key: "macaron", name: "Macaron" },
  { key: "madeleine", name: "Madeleine" },
];

/** Answers the core's search of the icons for a text with these icons, from now on. */
const searching = (page: Page, text: string, icons: readonly FoundIcon[]) =>
  answerCommand(page, { command: "searchIcons", arguments: [text], answer: { icons: [...icons] } });

const TARTS = aCategory().build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const TART = aRecipe().withId(TART_ID).inCategory(TARTS).build();
const COST = aRecipeCost().of(TART).build();
/** What the core proposes for the name of the tart: the icons of its words. */
const OF_THE_TART: readonly FoundIcon[] = [
  { key: "tartelette", name: "Tartelette" },
  { key: "citron", name: "Citron" },
];
/** The grid of the tart while nothing is typed: its name's icons, then the rest of the catalogue. */
const GRID_OF_THE_TART = [...OF_THE_TART, ...FIRST_EIGHT.filter(({ key }) => key !== "tartelette")];

const grid = (page: Page, title: string) => page.getByRole("dialog", { name: title });
const tiles = (page: Page, title: string) =>
  grid(page, title).getByRole("listbox", { name: "Icônes" }).getByRole("option");
/** The names of the icons of the grid, which the compact grid says under the pointer only. */
const namesIn = (page: Page, title: string) =>
  tiles(page, title).evaluateAll((options) =>
    options.map((option) => option.getAttribute("aria-label")),
  );
const searchField = (page: Page, title: string) =>
  grid(page, title).getByRole("combobox", { name: "Chercher une icône" });

async function openTheTart(page: Page, state: string): Promise<void> {
  answerTheRecipePage(page, { recipe: TART, cost: COST, categories: [TARTS] });
  searching(page, TART.name, OF_THE_TART);
  searching(page, "", FIRST_EIGHT);
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: generatePath(Path.Recipe, { id: TART_ID }),
  });
}

/** The badge of the recipe in the toolbar, by the icon it shows. */
const recipeBadge = (page: Page, icon: string) =>
  page.locator(".ui-toolbar").getByRole("button", { name: `Icône : ${icon}`, exact: true });

test("CPT-25.24 AC1: the badge of a recipe opens the grid of the eight icons the core proposes for its name, its own marked and highlighted, and a text typed is searched by the core", async ({
  page,
}) => {
  await openTheTart(page, "icon");

  await recipeBadge(page, "Tarte").click();
  await expect(grid(page, "Icône de la recette").getByText("Icône de la recette")).toBeVisible();
  await expect(searchField(page, "Icône de la recette")).toBeFocused();
  await expect
    .poll(() => namesIn(page, "Icône de la recette"))
    .toEqual(GRID_OF_THE_TART.map(({ name }) => name));
  const own = tiles(page, "Icône de la recette").nth(2);
  await expect(own).toHaveAttribute("aria-current", "true");
  await expect(own).toHaveAttribute("aria-selected", "true");
  await keepScreen(page);

  searching(page, "citron", [{ key: "citron", name: "Citron" }]);
  await searchField(page, "Icône de la recette").fill("citron");
  await expect.poll(() => namesIn(page, "Icône de la recette")).toEqual(["Citron"]);
  // The recipe's own icon not among them, the first is highlighted.
  await expect(tiles(page, "Icône de la recette").first()).toHaveAttribute("aria-selected", "true");
});

test("CPT-25.24 AC1: a search that finds no icon says so in the grid's place", async ({ page }) => {
  await openTheTart(page, "icon-nothing");
  searching(page, "exemple", []);

  await recipeBadge(page, "Tarte").click();
  await searchField(page, "Icône de la recette").fill("exemple");

  await expect(
    grid(page, "Icône de la recette").getByText("Aucune icône ne correspond."),
  ).toBeVisible();
  await expect(tiles(page, "Icône de la recette")).toHaveCount(0);
  await keepScreen(page);
});

test("CPT-25.24 AC1: an icon chosen in the grid is written by the core and the toolbar shows it, the focus back on the badge", async ({
  page,
}) => {
  await openTheTart(page, "icon-chosen");
  searching(page, "tartel", [{ key: "tartelette", name: "Tartelette" }]);
  const sent = answerCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { icon: "tartelette" }],
    answer: { ...TART, icon: "tartelette" },
  });

  await recipeBadge(page, "Tarte").click();
  await searchField(page, "Icône de la recette").fill("tartel");
  await expect.poll(() => namesIn(page, "Icône de la recette")).toEqual(["Tartelette"]);
  await page.keyboard.press("Enter");

  await expect(grid(page, "Icône de la recette")).toHaveCount(0);
  expect(sent).toHaveLength(1);
  await expect(recipeBadge(page, "Tartelette")).toBeFocused();
  await expect(recipeBadge(page, "Tartelette").locator("svg")).toHaveAttribute(
    "data-icon",
    "tartelette",
  );
  // The badge keeps the hue of the category of the recipe.
  await expect(recipeBadge(page, "Tartelette")).toHaveAttribute("data-colour", "gold");
});

test("CPT-25.24 AC1: the icon the recipe has, chosen again, sends nothing; an icon the core does not answer for is said in the grid, which stays open", async ({
  page,
}) => {
  await openTheTart(page, "icon-refused");
  failToReachCommand(page, { command: "changeRecipe", arguments: [TART_ID, { icon: "flan" }] });

  await recipeBadge(page, "Tarte").click();
  await tiles(page, "Icône de la recette").nth(2).click();
  await expect(grid(page, "Icône de la recette")).toHaveCount(0);
  expect(commandsCalledBy(page)).not.toContain("change_recipe");

  await recipeBadge(page, "Tarte").click();
  await tiles(page, "Icône de la recette").nth(3).click();
  await expect(grid(page, "Icône de la recette").getByRole("alert")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(recipeBadge(page, "Tarte")).toBeVisible();
});

/** The badge of the article in the head of its inspector, by the icon it shows. */
const articleBadge = (page: Page, icon: string) =>
  page
    .getByRole("region", { name: "Inspecteur de l'article" })
    .getByRole("button", { name: `Icône : ${icon}`, exact: true });

test("CPT-25.24 AC2: an icon chosen from the badge of an article is written by the core, and the table and the inspector show it", async ({
  page,
}) => {
  listing(page, ARTICLES_OF_THE_MOCKUP, MOCKUP_COUNTS);
  listingTheSuppliersOfTheMockup(page);
  searching(page, "", FIRST_EIGHT);
  searching(page, BUTTER_HELD.article.name, [{ key: "beurre", name: "Beurre" }]);
  await openTheArticles(page, "icon", BUTTER_ROW);

  await articleBadge(page, "Beurre").click();
  await expect(searchField(page, "Icône de l'article")).toBeFocused();
  await expect(tiles(page, "Icône de l'article")).toHaveCount(1 + FIRST_EIGHT.length);
  await expect(tiles(page, "Icône de l'article").first()).toHaveAttribute("aria-current", "true");
  await keepScreen(page);

  // The core keeps the cream: the list, read again, and the inspector answer it.
  const cream = anArticle().build();
  const withTheCream = { ...cream, icon: "creme" };
  listing(
    page,
    ARTICLES_OF_THE_MOCKUP.map((row) =>
      row.id === BUTTER_ROW.id ? { ...row, icon: "creme" } : row,
    ),
    MOCKUP_COUNTS,
  );
  answerCommand(page, {
    command: "readArticle",
    arguments: [cream.id],
    answer: withTheCream,
  });
  searching(page, "crème", [{ key: "creme", name: "Crème" }]);
  const sent = answerCommand(page, {
    command: "changeArticle",
    arguments: [cream.id, { icon: "creme" }],
    answer: withTheCream,
  });

  await searchField(page, "Icône de l'article").fill("crème");
  await tiles(page, "Icône de l'article").first().click();

  await expect(articleBadge(page, "Crème").locator("svg")).toHaveAttribute("data-icon", "creme");
  expect(sent).toHaveLength(1);
  await expect(articleBadge(page, "Crème")).toHaveAttribute("data-colour", "blue");
  const row = page.getByRole("table", { name: "Articles" }).getByRole("row", {
    name: new RegExp(`^${BUTTER_HELD.article.name}`, "u"),
  });
  await expect(row.locator(".ui-badge svg")).toHaveAttribute("data-icon", "creme");
});

test("Recette rc.5, entry 20: the grid of the icons is compact, nine to a row with no name under them, each named under the pointer, and the arrows move through it by row", async ({
  page,
}) => {
  await openTheTart(page, "icon-compact");
  const more: readonly FoundIcon[] = [
    { key: "croissant", name: "Croissant" },
    { key: "brioche", name: "Brioche" },
    { key: "cookie", name: "Cookie" },
    { key: "the", name: "Thé" },
  ];
  searching(page, "", [...FIRST_EIGHT, ...more]);

  await recipeBadge(page, "Tarte").click();
  const cells = tiles(page, "Icône de la recette");
  await expect(cells).toHaveCount(GRID_OF_THE_TART.length + more.length);
  await expect(cells.first()).toHaveAttribute("title", "Tartelette");
  await expect(cells.first()).toHaveText("");
  const [first, ninth, tenth] = await Promise.all([
    cells.nth(0).boundingBox(),
    cells.nth(8).boundingBox(),
    cells.nth(9).boundingBox(),
  ]);
  expect(ninth?.y).toBe(first?.y);
  expect(tenth?.y).toBeGreaterThan(first?.y ?? 0);
  expect(first?.height).toBe(34);

  // The tart's own icon is highlighted: down moves nine further, to the next row.
  await expect(cells.nth(2)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("ArrowDown");
  await expect(cells.nth(11)).toHaveAttribute("aria-selected", "true");
  await keepScreen(page);
});
