import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import { expect, test } from "@playwright/test";
import { applicationAddress } from "./testing/application.ts";
import { test as onTheExampleData } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";
import { familiesOf, tokenColour, tokenFamilies, tokenValue } from "./testing/tokens.ts";

// Since CPT-07.5 the home page is the list of recipes, and the name of the product is in the
// navigation. Since CPT-05.10 the journeys run on the Rust core, through the journeys' shell: the
// page runs as in the desktop window. Since CPT-07.24 the list calls the
// commands, and on the empty station of the journeys it invites to create the first recipe. Since
// CPT-25.16 it is Prune A's: its empty state, and on the example data its sections and the
// categories in the sidebar.
test("CPT-03.1 AC1: the page shows the name of the product", async ({ page }) => {
  await page.goto(applicationAddress());

  await expect(page.getByRole("navigation").getByText("Comptoir", { exact: true })).toBeVisible();
});

test("CPT-07.24 AC2, CPT-25.16 AC3: on an empty station, the frame of the desktop shows, and the list of recipes shows its empty state, accessible and kept at the width of the window", async ({
  page,
}) => {
  await page.goto(applicationAddress());

  await expect(page).toHaveURL(applicationAddress());
  await expect(page.getByRole("navigation").getByText("Comptoir", { exact: true })).toBeVisible();
  await expect(page.getByRole("link", { name: "Compte" })).toHaveCount(0);
  await expect(page.getByLabel("Mot de passe")).toHaveCount(0);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Pas encore de recette");
  await expect(page.getByRole("button", { name: "Importer des données" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Commencer" })).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "empty" });

  for (const width of [1280]) {
    const file = `recipes-list-empty-light-${width}.png`;
    const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}`);
    expect(widthOfPng(screenshot), file).toBe(width);
  }
});

test("CPT-03.2 AC1: the background, the text and the title of the page are those of the tokens, the text in the system font and the title in a font the page loads itself", async ({
  page,
}) => {
  await page.goto(applicationAddress());

  const title = page.getByRole("heading", { level: 1 });
  const body = page.locator("body");
  const [bodyFont = ""] = await tokenFamilies("--font-ui");
  const [titleFont = ""] = await tokenFamilies("--font-display");
  await expect(body).toHaveCSS("background-color", await tokenColour("--bg"));
  await expect(body).toHaveCSS("color", await tokenColour("--fg"));
  await expect(title).toHaveCSS("color", await tokenColour("--fg"));
  await expect(title).toHaveCSS("font-weight", await tokenValue("--font-display-weight"));
  // Polled: the title can be drawn again between its locator and its reading, which a detached
  // element answers with an empty stack.
  const stackOf = (element: Element): string => getComputedStyle(element).fontFamily;
  await expect
    .poll(async () => familiesOf(await title.evaluate(stackOf)))
    .toEqual(await tokenFamilies("--font-display"));
  await expect
    .poll(async () => familiesOf(await body.evaluate(stackOf)))
    .toEqual(await tokenFamilies("--font-ui"));

  // The text is set in the system font, which the page does not load (Prune A). A browser fetches
  // a font only for a text that needs it: the title's is asked for, as a text would, through the
  // policy of the page, whatever the screen shows.
  expect(bodyFont).toBe("-apple-system");
  const loaded = await page.evaluate(
    async (families) => {
      await Promise.allSettled(families.map((family) => document.fonts.load(`1em "${family}"`)));
      return [...document.fonts]
        .filter((face) => face.status === "loaded")
        .map((face) => face.family.replace(/^["']|["']$/g, ""))
        .sort();
    },
    [titleFont],
  );
  expect(loaded).toEqual([titleFont]);
});

onTheExampleData(
  "CPT-25.16 AC1, CPT-14.4 AC1: on the example data, the list shows À regarder on Salon de thé then a section per category, each recipe a card with its tile, and the categories with their counts in the sidebar",
  async ({ page, exampleStation }) => {
    await page.goto(exampleStation.address());

    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
    await expect(
      page.getByText("15 recettes, 2 à regarder sur Salon de thé", { exact: true }),
    ).toBeVisible();
    await expect(page.getByRole("heading", { level: 2 })).toHaveText([
      "À regarder",
      "Tartes et flans",
      "Biscuits",
      "Choux",
      "Entremets",
      "Boissons",
      "Bases",
      "Formules",
    ]);
    const toLookAt = page.getByRole("list", { name: "À regarder", exact: true });
    await expect(toLookAt.getByRole("link")).toHaveText([
      /^Paris-brest individuel10 pièces31,2\s%2,88\s€\/ pièceVendue 4,60\s€ TTC$/u,
      /^Entremets framboise pistache2 entremetsincomplet16,65\s€\/ pièceAu moins : Purée de framboise, aucune offre$/u,
    ]);
    await expect(
      page
        .getByRole("list", { name: "Tartes et flans", exact: true })
        .getByRole("link", { name: /^Tartelette/u }),
    ).toHaveText(/^Tartelette citron meringuée12 pièces40,3\s%3,74\s€\/ pièceVendue 6,90\s€ TTC$/u);
    await expect(
      page.getByRole("list", { name: "Bases", exact: true }).getByRole("link"),
    ).toHaveCount(4);
    const navigation = page.getByRole("navigation", { name: "Navigation" });
    await expect(navigation.getByRole("link")).toHaveText([
      "Recettes",
      "À regarder2",
      "Tartes et flans2",
      "Biscuits2",
      "Choux1",
      "Entremets1",
      "Boissons4",
      "Bases4",
      "Formules1",
      "Achats",
      "Rentabilité",
      "Prévisionnel",
      "Activité",
    ]);
    await checkAndKeepScreen(page, { screen: "recipes-list", state: "example-data" });
  },
);
