import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journey of the drinks on the example data, at the set's today (CPT-14.14): "Boissons"
// chosen in the sidebar, its table of the cups, then the page of the tea with its channel cards.
// Every figure and sentence the journey reads is the core's.

/** A figure or a sentence of the core, its spaces before a unit or a sign written as it writes them. */
const written = (text: string): RegExp =>
  new RegExp(`^${text.replaceAll(" ", "\\s").replaceAll("(", "\\(").replaceAll(")", "\\)")}$`, "u");

const navigation = (page: Page) => page.getByRole("navigation", { name: "Navigation" });
const mainOf = (page: Page) => page.getByRole("main");
const cupsOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Ce qu'il y a dans une tasse" });
const channelCards = (page: Page) =>
  page.getByRole("list", { name: "Canaux de la recette" }).getByRole("listitem");
const cardOf = (page: Page, name: string) => channelCards(page).filter({ hasText: name });
const lineOf = (card: Locator, label: string) =>
  card.locator(".ui-line").filter({ hasText: label });

test("CPT-14.14 AC2, AC4: Boissons chosen shows the four cups and their table; the tea's page shows the gobelet of Marché and the channel's flat amount on its card, as for any recipe", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address());
  await navigation(page)
    .getByRole("link", { name: /^Boissons ?\d*$/u })
    .click();

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Boissons");
  await expect(mainOf(page).getByText("4 recettes d'une tasse", { exact: true })).toBeVisible();
  await expect(cupsOf(page).locator("tbody tr")).toHaveCount(4);
  const tea = cupsOf(page).locator("tbody tr").filter({ hasText: "Thé vert sencha" });
  await expect(tea.locator(".ui-cell-figure")).toHaveText(written("83,9 %"));
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "journey-drinks" });

  await mainOf(page)
    .getByRole("link", { name: /^Thé vert sencha/u })
    .click();
  const market = cardOf(page, "Marché");
  // The gobelet, under the label of the packaging of every card (CPT-14.7).
  await expect(lineOf(market, "Emballage")).toHaveText(written("Emballage0,12 €"));
  await expect(lineOf(market, "Forfait du canal")).toHaveText(written("Forfait du canal0,15 €"));
  await expect(lineOf(market, "Coût complet")).toHaveText(written("Coût complet0,93 €"));
  await expect(market.locator(".ui-channel-rate-value")).toHaveText(written("70,8 %"));
  const teaRoom = cardOf(page, "Salon de thé");
  await expect(lineOf(teaRoom, "Forfait du canal")).toHaveText("Forfait du canalaucun");
  await expect(teaRoom.locator(".ui-channel-rate-value")).toHaveText(written("83,9 %"));
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-cup" });
});
