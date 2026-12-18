import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import {
  ASSISTANT_NAME,
  type Connector,
  objectOf,
  objectsOf,
  textOf,
} from "./testing/connector.ts";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";

// The journey of the assistant's write undone (docs/decisions.md, Q-503), on the example data: the
// preferred offer of the butter, a plaque of 1 kg at Laiterie exemple, costs 9,40 € since
// 12 November 2026. The connector, the development build of `comptoir-mcp` on the journey's data
// folder, adds as "Assistant exemple" a price of 9,70 € from the set's today, 30 November 2026,
// another process on the same database; Activité then lists it first of the day, and undoing it
// there brings 9,40 € back. Every sentence and figure the journey reads is the core's.

const BUTTER = "Beurre doux 82 %";
const SUPPLIER = "Laiterie exemple";

/** The id of the butter and of its offer at Laiterie exemple, read through the connector. */
async function theButter(assistant: Connector): Promise<{ article: string; offer: string }> {
  const article = await assistant.idOf("list_articles", "articles", BUTTER);
  const read = await assistant.call("read_article", { id: article });
  const offer = objectsOf(read, "offers").find(
    (candidate) => textOf(objectOf(candidate, "supplier"), "name") === SUPPLIER,
  );
  return { article, offer: textOf(offer, "id") };
}

const dayLines = (page: Page) =>
  page.getByRole("list", { name: "Aujourd'hui", exact: true }).getByRole("listitem");
const butterLine = (page: Page) =>
  dayLines(page).filter({ hasText: `${ASSISTANT_NAME} a ajouté un prix à ${BUTTER}` });
const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur du changement" });
const sheet = (page: Page) => page.getByRole("alertdialog", { name: "Annuler ce changement ?" });
const prices = (page: Page) => page.getByRole("region", { name: "Prix de l'offre retenue" });

test("CPT-16.14 AC1, AC2 and AC4: a price of 9,70 € added to the butter by Assistant exemple through the connector is the first line of the day on Activité and the butter's current price, and undone there through Annuler ce changement it says Ce poste a annulé un changement de Beurre doux 82 % and 9,40 € is back, every screen accessible and kept", async ({
  page,
  exampleStation,
  assistant,
}) => {
  const butter = await theButter(assistant);
  await assistant.call("add_purchase_price", {
    offerId: butter.offer,
    date: exampleStation.day,
    amount: "9,70",
  });

  // AC1: the assistant's line first of the day, and the butter's current price.
  await page.goto(exampleStation.address("/activite"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Activité");
  await expect(dayLines(page).first()).toContainText(
    `${ASSISTANT_NAME} a ajouté un prix à ${BUTTER}`,
  );
  await checkAndKeepScreen(page, { screen: "activity", state: "assistant-price-journey" });

  await page.goto(exampleStation.address(`/achats/articles/${butter.article}`));
  await expect(page.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(BUTTER);
  await expect(prices(page)).toContainText(SUPPLIER);
  await expect(prices(page)).toContainText(/plaque de 1 kg à 9,70\s€ HT/u);
  await checkAndKeepScreen(page, { screen: "articles", state: "assistant-price-journey" });

  // AC2: the line undone on Activité.
  await page.goto(exampleStation.address("/activite"));
  await butterLine(page).getByRole("button").click();
  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(BUTTER);
  await inspector(page).getByRole("button", { name: "Annuler ce changement" }).click();
  await expect(sheet(page)).toContainText(
    /Le prix de 9,70\s€ du 30 nov\. est retiré : 9,40\s€ redevient le prix actuel de Beurre doux 82 %\./u,
  );
  await checkAndKeepScreen(page, { screen: "activity", state: "undo-journey" });

  await sheet(page).getByRole("button", { name: "Annuler le changement" }).click();
  await expect(dayLines(page).first()).toContainText(
    `Ce poste a annulé un changement de ${BUTTER}`,
  );
  await expect(butterLine(page).locator(".ui-tag")).toHaveText("Annulé");
  await checkAndKeepScreen(page, { screen: "activity", state: "undone-journey" });

  await page.goto(exampleStation.address(`/achats/articles/${butter.article}`));
  await expect(page.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(BUTTER);
  await expect(prices(page)).toContainText(/plaque de 1 kg à 9,40\s€ HT/u);
  await checkAndKeepScreen(page, { screen: "articles", state: "price-undone-journey" });

  // AC4: the screenshots written, at the width of the window.
  for (const file of [
    "activity-assistant-price-journey",
    "articles-assistant-price-journey",
    "activity-undo-journey",
    "activity-undone-journey",
    "articles-price-undone-journey",
  ]) {
    const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}-light-1280.png`);
    expect(widthOfPng(screenshot), `${file}-light-1280.png`).toBe(1280);
  }
});
