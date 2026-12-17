import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journeys of selling on a channel from its page, on the example data at the set's today:
// the lemonade sold on Commande, the flan on Marché. Every figure and sentence the journeys read
// is the core's.

const CHANNELS_PATH = "/rentabilite/canaux";
const ACTIVITY_PATH = "/activite";
const SELL = "Vendre une recette ou un article revendu sur ce canal";

const mainOf = (page: Page) => page.getByRole("main");
const channelsOf = (page: Page) => mainOf(page).getByRole("radiogroup", { name: "Canal" });
const rowsOf = (page: Page, channel: string) =>
  mainOf(page)
    .getByRole("table", { name: `Produits vendus sur ${channel}` })
    .locator("tbody tr");
const rowOf = (page: Page, channel: string, name: string) =>
  rowsOf(page, channel).filter({ hasText: name });
const priceOf = (page: Page, name: string) =>
  mainOf(page).getByRole("textbox", { name: `Prix de ${name}`, exact: true });
/** How many products the channel sells, as the core last counted them above the table. */
const countedOf = (page: Page) =>
  mainOf(page)
    .locator(".ui-section-header")
    .filter({ has: page.getByRole("heading", { name: "Produits vendus sur ce canal" }) })
    .locator(".ui-section-meta");
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** Opens Canaux on a channel, its products read. */
async function openChannel(page: Page, address: string, channel: string): Promise<void> {
  await page.goto(address);
  await channelsOf(page).getByRole("radio", { name: channel }).click();
  await expect(channelsOf(page).getByRole("radio", { name: channel })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await expect(rowsOf(page, channel).first()).toBeVisible();
}

/**
 * Empties the price of a product, which the core stops at once, and closes its banner. The row
 * hides before the core answers: the count above the table, read again once it answered, says the
 * stop is kept, before a journey reloads the page or searches what the channel may still sell.
 */
async function takeOff(page: Page, channel: string, name: string): Promise<void> {
  const left = (await rowsOf(page, channel).count()) - 1;
  await priceOf(page, name).fill("");
  await priceOf(page, name).press("Enter");
  await expect(banner(page)).toContainText(`Retiré de ${channel} : ${name}.`);
  await banner(page).getByRole("button", { name: "Fermer" }).click();
  await expect(rowOf(page, channel, name)).toHaveCount(0);
  await expect(countedOf(page)).toHaveText(new RegExp(`^${left}(,|$)`, "u"));
}

test("CPT-13.10 AC3: lim typed on Commande proposes the lemonade, and 3,50 € sold from its popover puts it in the table with the core's figures", async ({
  page,
  exampleStation,
}) => {
  await openChannel(page, exampleStation.address(CHANNELS_PATH), "Commande");
  // The lemonade taken off Commande first, as the mockup draws the channel.
  await takeOff(page, "Commande", "Limonade 33 cl");
  const count = await rowsOf(page, "Commande").count();

  await mainOf(page).getByRole("button", { name: SELL }).click();
  await mainOf(page).getByRole("combobox", { name: SELL }).fill("lim");
  await page.getByRole("option", { name: /^Limonade 33 cl/u }).click();
  const form = page.getByRole("dialog", { name: "Vendre sur Commande" });
  await expect(form).toContainText("Revendu tel quel");
  await expect(form.getByRole("combobox", { name: "TVA" })).toContainText("celle du canal");
  await form.getByRole("textbox", { name: "Prix de vente TTC" }).fill("3,50 €");
  await checkAndKeepScreen(page, { screen: "profitability-channels", state: "journey-sell" });
  await form.getByRole("button", { name: "Vendre sur Commande" }).click();

  await expect(form).toBeHidden();
  await expect(rowsOf(page, "Commande")).toHaveCount(count + 1);
  const lemonade = rowOf(page, "Commande", "Limonade 33 cl");
  await expect(priceOf(page, "Limonade 33 cl")).toHaveValue(/^3,50\s€$/u);
  await expect(lemonade.locator(".ui-cell-figure")).toHaveText(/^\d+,\d\s%$/u);

  // The sale is the core's: Canaux opened again still holds it.
  await page.reload();
  await expect(priceOf(page, "Limonade 33 cl")).toHaveValue(/^3,50\s€$/u);
});

test("CPT-13.10 AC5: the flan's price emptied on Marché stops its sale at once behind its banner; Annuler brings it back from the journal, Fermer keeps it stopped, which Activité lists", async ({
  page,
  exampleStation,
}) => {
  await openChannel(page, exampleStation.address(CHANNELS_PATH), "Marché");
  await expect(rowsOf(page, "Marché")).toHaveCount(9);
  const flan = priceOf(page, "Flan vanille");
  const price = await flan.inputValue();

  await flan.fill("");
  await flan.press("Enter");
  await expect(rowsOf(page, "Marché")).toHaveCount(8);
  await expect(banner(page)).toContainText("Retiré de Marché : Flan vanille.");
  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(rowsOf(page, "Marché")).toHaveCount(9);
  await expect(priceOf(page, "Flan vanille")).toHaveValue(price);
  // The sale was stopped at once and Annuler gave it back from the journal: the core holds it.
  await page.reload();
  await expect(rowsOf(page, "Marché")).toHaveCount(9);
  await expect(priceOf(page, "Flan vanille")).toHaveValue(price);

  await takeOff(page, "Marché", "Flan vanille");
  await expect(rowsOf(page, "Marché")).toHaveCount(8);
  await page.reload();
  await expect(rowsOf(page, "Marché")).toHaveCount(8);
  await expect(rowOf(page, "Marché", "Flan vanille")).toHaveCount(0);

  // The journal holds both stops, the one Annuler undid and the one Fermer kept.
  await page.goto(exampleStation.address(ACTIVITY_PATH));
  await expect(
    mainOf(page).getByText("a arrêté la vente de Flan vanille sur le canal Marché"),
  ).toHaveCount(2);
});
