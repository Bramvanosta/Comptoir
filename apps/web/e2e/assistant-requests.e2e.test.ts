import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import type { Connector, Json } from "./testing/connector.ts";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";

// The journey of the assistant's requests (docs/decisions.md, Q-503), on the example data: Pâte
// sucrée duplicated from its page, then, through the connector, the development build of
// `comptoir-mcp` on the journey's data folder, "Assistant exemple" asks the deletion of the copy
// (`delete_recipe`) and sends "Tarte amandine exemple" whole (`create_whole_recipe`), six
// components, two of them new articles, and four steps, as in src-tauri/tests/mcp_bulk_tools.rs.
// Neither is written until a person answers it on Activité: the deletion refused, the recipe
// accepted. Every sentence the journey reads is the core's.

const BASE = "Pâte sucrée";
const COPY = "Pâte sucrée (copie)";
const TART = "Tarte amandine exemple";

/** The almond tart as the assistant sends it whole, its ids read through the connector. */
async function theAlmondTart(assistant: Connector): Promise<Json> {
  const article = async (name: string) => ({
    kind: "article",
    id: await assistant.idOf("list_articles", "articles", name),
  });
  const line = (content: Json, value: string) => ({
    content,
    quantity: { value, unit: "gram" },
  });
  const newIngredient = (name: string) => ({ kind: "new_ingredient", name, unit: "gram" });
  return {
    name: TART,
    yield: { value: "8", unit: "piece" },
    yieldNoun: "parts",
    categoryId: await assistant.idOf("list_categories", "categories", "Tartes et flans"),
    lines: [
      line({ kind: "recipe", id: await assistant.idOf("list_recipes", "recipes", BASE) }, "250"),
      line(await article("Beurre doux 82 %"), "100"),
      line(await article("Sucre semoule"), "80"),
      line(await article("Oeufs entiers liquides"), "100"),
      line(newIngredient("Poire au sirop exemple"), "300"),
      line(newIngredient("Amandes effilées exemple"), "30"),
    ],
    steps: [
      { text: "Foncer le cercle.", workingTime: 10 },
      { text: "Monter la crème d'amande.", workingTime: 10 },
      { text: "Garnir et disposer les poires.", workingTime: 5 },
      { text: "Cuire à 170 °C.", appliance: "Four exemple", applianceTime: 35 },
    ],
  };
}

const toValidate = (page: Page) => page.getByRole("list", { name: "À valider", exact: true });
const rowSaying = (page: Page, text: string) =>
  toValidate(page).getByRole("listitem").filter({ hasText: text });
/** The tile of a recipe in the list, by its name, in its category, the last section it shows in. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name.replace(/[()]/gu, "\\$&")} `, "u") }).last();

test("CPT-16.14 AC3 and AC4: Pâte sucrée duplicated from its page, the deletion of the copy and Tarte amandine exemple asked through the connector, the first refused and the second accepted on Activité, the copy stays on Recettes, the tart opens with its 6 components and À valider is gone, every screen accessible and kept", async ({
  page,
  exampleStation,
  assistant,
}) => {
  const base = await assistant.idOf("list_recipes", "recipes", BASE);
  await page.goto(exampleStation.address(`/recettes/${base}`));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(BASE);
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "before-copy-journey" });
  await page.getByRole("button", { name: "Autres actions" }).click();
  await expect(page.getByRole("menu", { name: "Autres actions" })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "menu-journey" });
  await page.getByRole("menuitem", { name: "Dupliquer" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(COPY);
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "copy-journey" });

  const copy = await assistant.idOf("list_recipes", "recipes", COPY);
  await assistant.call("delete_recipe", { id: copy });
  await assistant.call("create_whole_recipe", await theAlmondTart(assistant));

  await page.goto(exampleStation.address("/activite"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Activité");
  await expect(toValidate(page).getByRole("listitem")).toHaveCount(2);
  await expect(rowSaying(page, COPY)).toContainText("demande de supprimer la recette");
  await expect(rowSaying(page, TART)).toContainText("propose de créer la recette");
  await checkAndKeepScreen(page, { screen: "activity", state: "requests-journey" });

  await rowSaying(page, COPY).getByRole("button", { name: "Refuser" }).click();
  await expect(rowSaying(page, COPY)).toHaveCount(0);
  await expect(toValidate(page).getByRole("listitem")).toHaveCount(1);
  await checkAndKeepScreen(page, { screen: "activity", state: "request-refused-journey" });
  await rowSaying(page, TART).getByRole("button", { name: "Valider" }).click();
  await expect(toValidate(page)).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "À valider" })).toHaveCount(0);
  await checkAndKeepScreen(page, { screen: "activity", state: "requests-answered-journey" });

  await page.getByRole("navigation").getByRole("link", { name: "Recettes" }).click();
  await expect(tileOf(page, COPY)).toBeVisible();
  await expect(tileOf(page, TART)).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "requests-answered-journey" });

  await tileOf(page, TART).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART);
  await expect(page.getByRole("heading", { name: /^Composants/u })).toContainText("Composants 6");
  // The lines, without the row that adds one, last.
  await expect(
    page
      .getByRole("list", { name: "Composants" })
      .locator("li.ui-row:not([data-add], [data-sunken])"),
  ).toHaveCount(6);
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "tart-accepted-journey" });

  // AC4: the screenshots written, at the width of the window.
  for (const file of [
    "recipe-editing-before-copy-journey",
    "recipe-editing-menu-journey",
    "recipe-editing-copy-journey",
    "activity-requests-journey",
    "activity-request-refused-journey",
    "activity-requests-answered-journey",
    "recipes-list-requests-answered-journey",
    "recipe-editing-tart-accepted-journey",
  ]) {
    const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}-light-1280.png`);
    expect(widthOfPng(screenshot), `${file}-light-1280.png`).toBe(1280);
  }
});
