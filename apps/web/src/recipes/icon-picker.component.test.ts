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
// is the test's, in the stage, and answers the search of the icons as its catalogue would. While
// nothing is typed, the grid shows the catalogue of @comptoir/icons by its groups, as the emoji
// picker of macOS, without asking the core.

/** The groups of the catalogue, in its order, and how many icons it has in all. */
const GROUPS: readonly [string, ...string[]] = [
  "Pâtisseries et viennoiseries",
  "Salé",
  "Fruits et fruits secs",
  "Épicerie et crèmerie",
  "Thé et boissons",
  "Ustensiles et appareils",
  "Boutique et emballages",
  "Fêtes et saisons",
  "Allergènes",
];
const ICONS_OF_THE_CATALOGUE = 183;

/** Answers the core's search of the icons for a text with these icons, from now on. */
const searching = (page: Page, text: string, icons: readonly FoundIcon[]) =>
  answerCommand(page, { command: "searchIcons", arguments: [text], answer: { icons: [...icons] } });

const TARTS = aCategory().build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const TART = aRecipe().withId(TART_ID).inCategory(TARTS).build();
const COST = aRecipeCost().of(TART).build();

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
const groupsOf = (page: Page, title: string) =>
  grid(page, title).getByRole("listbox", { name: "Icônes" }).getByRole("group");
const groupsBar = (page: Page, title: string) =>
  grid(page, title).getByRole("toolbar", { name: "Groupes d'icônes" });
/** Whether an element shows whole inside the grid, which scrolls under the field. */
const isInTheGrid = (element: ReturnType<Page["locator"]>) =>
  element.evaluate((cell) => {
    const scroller = cell.closest(".ui-icon-grid");
    if (scroller === null) return false;
    const [inner, outer] = [cell.getBoundingClientRect(), scroller.getBoundingClientRect()];
    return inner.top >= outer.top - 1 && inner.bottom <= outer.bottom + 1;
  });

async function openTheTart(page: Page, state: string): Promise<void> {
  answerTheRecipePage(page, { recipe: TART, cost: COST, categories: [TARTS] });
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: generatePath(Path.Recipe, { id: TART_ID }),
  });
}

/** The badge of the recipe in the toolbar, by the icon it shows. */
const recipeBadge = (page: Page, icon: string) =>
  page.locator(".ui-toolbar").getByRole("button", { name: `Icône : ${icon}`, exact: true });

test("Recette rc.6, CPT-25.24 AC1: the badge of a recipe opens the whole catalogue by its groups, each under its name, its own icon marked, highlighted and in view; a text typed is searched by the core, its icons without groups", async ({
  page,
}) => {
  await openTheTart(page, "icon");

  await recipeBadge(page, "Tarte").click();
  await expect(grid(page, "Icône de la recette")).toHaveAccessibleName("Icône de la recette");
  await expect(searchField(page, "Icône de la recette")).toBeFocused();
  await expect(groupsOf(page, "Icône de la recette")).toHaveCount(GROUPS.length);
  for (const [place, name] of GROUPS.entries()) {
    await expect(groupsOf(page, "Icône de la recette").nth(place)).toHaveAccessibleName(name);
  }
  await expect(tiles(page, "Icône de la recette")).toHaveCount(ICONS_OF_THE_CATALOGUE);
  expect((await namesIn(page, "Icône de la recette")).slice(0, 3)).toEqual([
    "Tartelette",
    "Tarte",
    "Flan",
  ]);
  const own = tiles(page, "Icône de la recette").nth(1);
  await expect(own).toHaveAttribute("aria-current", "true");
  await expect(own).toHaveAttribute("aria-selected", "true");
  await expect(grid(page, "Icône de la recette").locator('[aria-current="true"]')).toHaveCount(1);
  expect(await isInTheGrid(own)).toBe(true);
  expect(commandsCalledBy(page)).not.toContain("search_icons");
  await keepScreen(page);

  searching(page, "citron", [{ key: "citron", name: "Citron" }]);
  await searchField(page, "Icône de la recette").fill("citron");
  await expect.poll(() => namesIn(page, "Icône de la recette")).toEqual(["Citron"]);
  await expect(groupsOf(page, "Icône de la recette")).toHaveCount(0);
  await expect(groupsBar(page, "Icône de la recette")).toHaveCount(0);
  // The recipe's own icon not among them, the first is highlighted.
  await expect(tiles(page, "Icône de la recette").first()).toHaveAttribute("aria-selected", "true");
});

test("Recette 0.3.0-rc.3, CPT-42: the badge at the head of a recipe holds its icon in its centre, by the centring of a flex container that the WebKit of High Sierra applies", async ({
  page,
}) => {
  await openTheTart(page, "icon-centred");

  const placed = await recipeBadge(page, "Tarte").evaluate((badge) => {
    const square = badge.getBoundingClientRect();
    const icon = badge.querySelector("svg")?.getBoundingClientRect() ?? square;
    return {
      display: getComputedStyle(badge).display,
      across: Math.abs(icon.left + icon.width / 2 - (square.left + square.width / 2)),
      down: Math.abs(icon.top + icon.height / 2 - (square.top + square.height / 2)),
    };
  });

  // `place-items` in a grid left the icon at the start of its row on Safari 11.1.
  expect(placed.display).toMatch(/^(?:inline-)?flex$/u);
  expect(placed.across).toBeLessThanOrEqual(0.5);
  expect(placed.down).toBeLessThanOrEqual(0.5);
});

test("Recette rc.6: the bar under the grid has the icon of each group; a press scrolls the grid to its group, pressed while it is in view, the field keeping the focus", async ({
  page,
}) => {
  await openTheTart(page, "icon-groups-bar");

  await recipeBadge(page, "Tarte").click();
  const bar = groupsBar(page, "Icône de la recette");
  await expect(bar.getByRole("button")).toHaveCount(GROUPS.length);
  await expect(bar.getByRole("button", { name: GROUPS[0] })).toHaveAttribute(
    "aria-pressed",
    "true",
  );

  await bar.getByRole("button", { name: "Allergènes" }).click();
  await expect(bar.getByRole("button", { name: "Allergènes" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(bar.getByRole("button", { name: GROUPS[0] })).toHaveAttribute(
    "aria-pressed",
    "false",
  );
  const allergens = groupsOf(page, "Icône de la recette").last();
  expect(await isInTheGrid(allergens.getByRole("option").first())).toBe(true);
  await expect(searchField(page, "Icône de la recette")).toBeFocused();
  await keepScreen(page);

  // The wheel scrolls the grid back to the top: the bar follows it, and the grid stays put.
  const scroller = grid(page, "Icône de la recette").locator(".ui-icon-grid");
  await scroller.evaluate((element) => {
    element.scrollTop = 0;
    element.dispatchEvent(new Event("scroll"));
  });
  await expect(bar.getByRole("button", { name: GROUPS[0] })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  expect(await scroller.evaluate((element) => element.scrollTop)).toBe(0);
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
  await tiles(page, "Icône de la recette").nth(1).click();
  await expect(grid(page, "Icône de la recette")).toHaveCount(0);
  expect(commandsCalledBy(page)).not.toContain("change_recipe");

  await recipeBadge(page, "Tarte").click();
  await tiles(page, "Icône de la recette").nth(2).click();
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
  await openTheArticles(page, "icon", BUTTER_ROW);

  await articleBadge(page, "Beurre").click();
  await expect(searchField(page, "Icône de l'article")).toBeFocused();
  await expect(tiles(page, "Icône de l'article")).toHaveCount(ICONS_OF_THE_CATALOGUE);
  const butter = grid(page, "Icône de l'article").locator('[aria-current="true"]');
  await expect(butter).toHaveAccessibleName("Beurre");
  await expect(butter).toHaveAttribute("aria-selected", "true");
  expect(await isInTheGrid(butter)).toBe(true);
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

test("Recette rc.5, entry 20, rc.6: the grid of the icons is compact, nine to a row in each group with no name under them, each named in a bubble under the pointer, and the arrows move through it by row, from one group to the next", async ({
  page,
}) => {
  await openTheTart(page, "icon-compact");

  await recipeBadge(page, "Tarte").click();
  const cells = tiles(page, "Icône de la recette");
  // Recette rc.6: the field as wide as the grid, as the mockup draws it.
  const [field, content] = await Promise.all([
    searchField(page, "Icône de la recette").boundingBox(),
    grid(page, "Icône de la recette").locator(".icon-picker-grid").boundingBox(),
  ]);
  expect(field?.width).toBe(content?.width);
  await expect(cells.first()).toHaveAttribute("data-name", "Tartelette");
  await expect(cells.first()).toHaveText("");
  const [first, ninth, tenth] = await Promise.all([
    cells.nth(0).boundingBox(),
    cells.nth(8).boundingBox(),
    cells.nth(9).boundingBox(),
  ]);
  expect(ninth?.y).toBe(first?.y);
  expect(tenth?.y).toBeGreaterThan(first?.y ?? 0);
  expect(tenth?.x).toBe(first?.x);
  expect(first?.height).toBe(34);
  // The first group has 32 icons: its last row has five, and the next group opens a row its own.
  const [lastOfTheFirst, firstOfTheSecond] = await Promise.all([
    cells.nth(31).boundingBox(),
    cells.nth(32).boundingBox(),
  ]);
  expect(firstOfTheSecond?.x).toBe(first?.x);
  expect(firstOfTheSecond?.y).toBeGreaterThan(lastOfTheFirst?.y ?? 0);

  await cells.nth(3).hover();
  const bubble = await cells.nth(3).evaluate((cell) => getComputedStyle(cell, "::after").content);
  expect(bubble).toBe('"Éclair"');

  // The tart's own icon is highlighted: down moves to the next row of its group, then past the
  // short last row of the pastries to the same column of the first row of Salé.
  await expect(cells.nth(1)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("ArrowDown");
  await expect(cells.nth(10)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(cells.nth(28)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("ArrowDown");
  await expect(cells.nth(33)).toHaveAttribute("aria-selected", "true");
  expect(await isInTheGrid(cells.nth(33))).toBe(true);
  await page.keyboard.press("ArrowRight");
  await expect(cells.nth(34)).toHaveAttribute("aria-selected", "true");
  await keepScreen(page);
});
