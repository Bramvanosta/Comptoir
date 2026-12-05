import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journey of an icon chosen by hand (docs/decisions.md, "How a recipe or an article gets its
// icon"), on the example data: the flan, whose name suggested the flan, takes the tartelette
// searched in the grid of its badge, which its page, the list and the proposals of another recipe
// then show; the butter takes the cream, which the table of Articles and its inspector show. Every
// icon the journey reads is the one the core keeps.

const RECIPE = "Flan vanille";
const BUTTER = "Beurre doux 82 %";

/** The tile of a recipe in the list, by its name. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name} `, "u") });
/** The grid a badge opens, by its title. */
const grid = (page: Page, title: string) => page.getByRole("dialog", { name: title });
const searchField = (page: Page, title: string) =>
  grid(page, title).getByRole("combobox", { name: "Chercher une icône" });
const tiles = (page: Page, title: string) =>
  grid(page, title).getByRole("listbox", { name: "Icônes" }).getByRole("option");
/** The badge that opens the grid, by the icon it shows. */
const badge = (page: Page, icon: string) =>
  page.getByRole("button", { name: `Icône : ${icon}`, exact: true });
/** That an element draws the icon of the key: its badge's, the first icon it holds. */
const drawsTheIcon = (holder: Locator, key: string) =>
  expect(holder.locator("svg[data-icon]").first()).toHaveAttribute("data-icon", key);

test("CPT-25.24 AC1 and AC2: an icon chosen by hand from the badge of a recipe and of an article is kept by the core, and every screen that shows them shows it", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address());
  await tileOf(page, RECIPE).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(RECIPE);

  // The badge of the recipe: the grid, a text searched by the core, and Return on the first icon.
  await badge(page, "Flan").click();
  await expect(searchField(page, "Icône de la recette")).toBeFocused();
  // The whole catalogue, after the icons of the name: far more than a row.
  await expect(tiles(page, "Icône de la recette").nth(100)).toBeAttached();
  await searchField(page, "Icône de la recette").fill("tartel");
  await expect(tiles(page, "Icône de la recette").first()).toHaveAccessibleName("Tartelette");
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-icon" });
  await page.keyboard.press("Enter");
  await expect(grid(page, "Icône de la recette")).toHaveCount(0);
  await expect(badge(page, "Tartelette")).toBeFocused();

  // Kept by the core: the page read again, the list and the proposals of another recipe show it.
  await page.reload();
  await expect(badge(page, "Tartelette")).toBeVisible();
  await page.getByRole("navigation").getByRole("link", { name: "Recettes" }).click();
  await drawsTheIcon(tileOf(page, RECIPE), "tartelette");
  await tileOf(page, "Cookie chocolat noisette").click();
  await page.getByRole("button", { name: /^Ajouter un article ou une recette/u }).click();
  await page.getByRole("combobox", { name: "Ajouter un article ou une recette" }).fill("Flan");
  const proposal = page
    .getByRole("listbox", { name: "Propositions" })
    .getByRole("option", { name: new RegExp(`^${RECIPE}`, "u") });
  await drawsTheIcon(proposal, "tartelette");
  await page.keyboard.press("Escape");

  // The badge of an article: the butter takes the cream.
  await page.getByRole("navigation").getByRole("link", { name: "Achats" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Articles");
  const row = page
    .getByRole("table", { name: "Articles" })
    .getByRole("row")
    .filter({ has: page.getByText(BUTTER, { exact: true }) });
  await row.click();
  await expect(page.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(BUTTER);
  await badge(page, "Beurre").click();
  await searchField(page, "Icône de l'article").fill("crème");
  await tiles(page, "Icône de l'article")
    .and(page.getByRole("option", { name: "Crème", exact: true }))
    .click();
  await expect(badge(page, "Crème")).toBeVisible();
  await drawsTheIcon(row, "creme");

  await page.reload();
  await expect(badge(page, "Crème")).toBeVisible();
  await drawsTheIcon(row, "creme");
});
