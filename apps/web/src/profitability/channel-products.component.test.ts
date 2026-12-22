import type { Locator, Page } from "@playwright/test";
import type { ProductsSoldOnChannel, SoldProduct } from "../api/bindings.ts";
import {
  FLAN_STOPPED,
  LIM,
  MARCHE_WITHOUT_FLAN,
  ON_COMMANDE,
  PACKAGING_CHOICES,
  PACKAGING_CHOICES_NONE,
  REFUSED_0,
  REFUSED_TEXT,
  SALE_AT_6_60,
  SALE_AT_10,
  SALE_BACK_TO_THE_CHANNELS,
  SALE_OF_THE_LEMONADE,
  SALE_WITHOUT_PACKAGING,
  SELL_REFUSED_0,
  TART_AT_6_60,
  TART_AT_10,
  TART_WITHOUT_PACKAGING,
  VAT_CHOICES,
  VAT_CHOICES_AT_10,
  WITH_THE_LEMONADE,
} from "../testing/channel-sales-of-the-example.ts";
import {
  answerTheChannelsScreen,
  COMMANDE,
  MARCHE,
  ON_MARCHE,
} from "../testing/channels-of-the-mockup.ts";
import { answerCommand, callsHandedBackTo, failCommand } from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART } from "../testing/counted-parts.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { withoutPointerEvents } from "../testing/without-pointer-events.ts";

// Examples, on the fictional example data set: Commande with the lemonade taken off, as the mockup
// `Rentabilite-canal-article` draws it, and Marché, as the core answers them on the set's today;
// the core is the test's, in the stage.

const TART: SoldProduct = { kind: "recipe", id: "60000000-0000-4000-8000-000000000005" };
const FLAN: SoldProduct = { kind: "recipe", id: "60000000-0000-4000-8000-000000000006" };
const LEMONADE: SoldProduct = { kind: "article", id: "20000000-0000-4000-8000-000000000012" };
const TART_NAME = "Tartelette citron meringuée";
const SELL = "Vendre une recette ou un article revendu sur ce canal";

/** The green of a rate at its target or above, `--good` of the light appearance. */
const GOOD = "rgb(25, 112, 77)";

const mainOf = (page: Page) => page.getByRole("main");
const rowsOf = (page: Page, channel: string) =>
  mainOf(page)
    .getByRole("table", { name: `Produits vendus sur ${channel}` })
    .locator("tbody tr");
const rowOf = (page: Page, channel: string, name: string) =>
  rowsOf(page, channel).filter({ hasText: name });
const priceOf = (page: Page, name: string) =>
  mainOf(page).getByRole("textbox", { name: `Prix de ${name}`, exact: true });
const vatOf = (page: Page, name: string) =>
  mainOf(page).getByRole("button", { name: new RegExp(`^TVA de ${name}`, "u") });
const packagingOf = (page: Page, name: string) =>
  mainOf(page).getByRole("button", { name: new RegExp(`^Emballage de ${name}`, "u") });
const choice = (page: Page, name: RegExp) => page.getByRole("menuitemradio", { name });
const meta = (page: Page) =>
  mainOf(page)
    .locator(".ui-section")
    .filter({ has: page.locator(".ui-section-title", { hasText: "Produits vendus sur ce canal" }) })
    .locator(".ui-section-meta");
const popover = (page: Page) => page.getByRole("dialog", { name: "Vendre sur Commande" });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** The text of each cell of a row, the price the value of its field, as the table draws them. */
async function cellsOf(rows: Locator): Promise<string[][]> {
  return await rows.evaluateAll((elements) =>
    elements.map((row) =>
      [...row.querySelectorAll("td")].map((cell) => {
        const input = cell.querySelector("input");
        const text = input === null ? (cell.textContent ?? "") : input.value;
        return text.replaceAll(" ", " ").trim();
      }),
    ),
  );
}

/** What each row of the answer of the core holds, as the table draws its cells. */
function cellsAnswered(sold: ProductsSoldOnChannel): string[][] {
  const plain = (text: string) => text.replaceAll(" ", " ");
  return sold.products.map(({ name, subtitleShown, packagingNamed, margin, ...cells }) =>
    [
      `${name}${subtitleShown}`,
      margin.priceShown,
      ...(sold.subjectToVat ? [margin.vatRateShown ?? ""] : []),
      packagingNamed === null ? margin.packagingShown : `${packagingNamed}${margin.packagingShown}`,
      margin.fullCostShown,
      cells.marginCellShown ?? "",
      cells.rateCellShown,
    ].map(plain),
  );
}

/** Opens Canaux on Commande, as the station keeps it, with its four products. */
async function openCommande(page: Page, state: string): Promise<void> {
  answerTheChannelsScreen(page, {
    preferences: {
      countedParts: { labour: true, energy: true, workshop: true },
      channelId: COMMANDE.id,
    },
    sold: ON_COMMANDE,
  });
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state });
  await expect(rowsOf(page, "Commande")).toHaveCount(4);
}

/** Answers the reading again of the products of Commande with what the core answers then. */
function answerCommandAgain(page: Page, sold: ProductsSoldOnChannel): void {
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [COMMANDE.id, COUNTING_EVERY_PART],
    answer: sold,
  });
}

test("CPT-13.10 AC1: 6,60 € typed in the price of the tart on Commande and Return give the figures the core answers, its rate in green, and the tart leaves the top of the table", async ({
  page,
}) => {
  await openCommande(page, "price-changed");
  await expect(rowsOf(page, "Commande").nth(2)).toContainText(TART_NAME);
  await expect(rowOf(page, "Commande", TART_NAME)).toHaveAttribute("data-flagged", "");
  const changes = answerCommand(page, {
    command: "changeSellingPrice",
    arguments: [COMMANDE.id, TART, { price: "6,60 €" }],
    answer: SALE_AT_6_60,
  });
  answerCommandAgain(page, TART_AT_6_60);

  await priceOf(page, TART_NAME).fill("6,60 €");
  await priceOf(page, TART_NAME).press("Enter");

  await expect.poll(() => changes.length).toBe(1);
  const rows = rowsOf(page, "Commande");
  await expect(rows.last()).toContainText(TART_NAME);
  expect(await cellsOf(rows)).toEqual(cellsAnswered(TART_AT_6_60));
  const tart = rowOf(page, "Commande", TART_NAME);
  await expect(tart).not.toHaveAttribute("data-flagged", "");
  await expect(tart.locator(".ui-cell-figure")).toHaveText("35,7 %");
  await expect(tart.locator(".ui-cell-figure")).toHaveCSS("color", GOOD);
  await expect(priceOf(page, TART_NAME)).toHaveValue("6,60 €");
  await checkScreen(page);
});

test("CPT-13.10 AC2: 10 % chosen in the pop-up of VAT of the tart is kept by the core and its figures follow; 5,5 %, celle du canal, chosen again removes the tart's own rate", async ({
  page,
}) => {
  await openCommande(page, "vat-chosen");
  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [COMMANDE.id, TART],
    answer: VAT_CHOICES,
  });
  const to10 = answerCommand(page, {
    command: "changeProductVatRate",
    arguments: [COMMANDE.id, TART, { vatRate: "10" }],
    answer: SALE_AT_10,
  });
  answerCommandAgain(page, TART_AT_10);

  await vatOf(page, TART_NAME).click();
  await expect(choice(page, /^5,5\s%, celle du canal/u)).toHaveAttribute("aria-checked", "true");
  await choice(page, /^10\s%/u).click();

  await expect.poll(() => to10.length).toBe(1);
  await expect(vatOf(page, TART_NAME)).toHaveText("10 %");
  expect(await cellsOf(rowsOf(page, "Commande"))).toEqual(cellsAnswered(TART_AT_10));
  await expect(rowOf(page, "Commande", TART_NAME).locator(".ui-cell-figure")).toHaveText("19,5 %");

  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [COMMANDE.id, TART],
    answer: VAT_CHOICES_AT_10,
  });
  const back = answerCommand(page, {
    command: "changeProductVatRate",
    arguments: [COMMANDE.id, TART, { vatRate: "" }],
    answer: SALE_BACK_TO_THE_CHANNELS,
  });
  answerCommandAgain(page, ON_COMMANDE);

  await vatOf(page, TART_NAME).click();
  await expect(choice(page, /^10\s%/u)).toHaveAttribute("aria-checked", "true");
  await choice(page, /^5,5\s%, celle du canal/u).click();

  await expect.poll(() => back.length).toBe(1);
  expect(back[0]?.[2]).toEqual({ vatRate: "" });
  await expect(vatOf(page, TART_NAME)).toHaveText("5,5 %");
  expect(await cellsOf(rowsOf(page, "Commande"))).toEqual(cellsAnswered(ON_COMMANDE));
  await checkScreen(page);
});

test("CPT-13.10 AC2: aucun chosen in the pop-up of packaging of the tart is kept by the core and its figures follow", async ({
  page,
}) => {
  await openCommande(page, "packaging-chosen");
  answerCommand(page, {
    command: "listPackagingChoices",
    arguments: [COMMANDE.id, TART],
    answer: PACKAGING_CHOICES,
  });
  const chosen = answerCommand(page, {
    command: "choosePackaging",
    arguments: [COMMANDE.id, TART, { articleId: null }],
    answer: SALE_WITHOUT_PACKAGING,
  });
  answerCommandAgain(page, TART_WITHOUT_PACKAGING);

  await packagingOf(page, TART_NAME).click();
  await expect(choice(page, /^Boîte à tartelette/u)).toHaveAttribute("aria-checked", "true");
  await expect(choice(page, /^Sachet kraft/u)).toHaveAttribute("aria-checked", "false");
  answerCommand(page, {
    command: "listPackagingChoices",
    arguments: [COMMANDE.id, TART],
    answer: PACKAGING_CHOICES_NONE,
  });
  await choice(page, /^aucun/u).click();

  await expect.poll(() => chosen.length).toBe(1);
  await expect(packagingOf(page, TART_NAME)).toHaveText("aucun");
  expect(await cellsOf(rowsOf(page, "Commande"))).toEqual(cellsAnswered(TART_WITHOUT_PACKAGING));
  await expect(rowOf(page, "Commande", TART_NAME).locator(".ui-cell-figure")).toHaveText("28,2 %");
  await checkScreen(page);
});

test("CPT-13.10 AC3: lim typed in the row under the table proposes the lemonade, which opens the popover of the mockup; 3,50 € and Vendre sur Commande put it in the table with the core's figures", async ({
  page,
}) => {
  await openCommande(page, "sell-an-article");
  answerCommand(page, {
    command: "listProductsToSell",
    arguments: [COMMANDE.id, "lim", COUNTING_EVERY_PART],
    answer: LIM,
  });
  // The choices of VAT of the venue, the channel's first, as for every product not sold there.
  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [COMMANDE.id, LEMONADE],
    answer: VAT_CHOICES,
  });

  await mainOf(page).getByRole("button", { name: SELL }).click();
  const search = mainOf(page).getByRole("combobox", { name: SELL });
  await expect(search).toBeFocused();
  await search.fill("lim");
  await page.getByRole("option", { name: /^Limonade 33 cl/u }).click();

  const form = popover(page);
  await expect(form).toBeVisible();
  await expect(form).toContainText("Vendre sur Commande");
  await expect(form).toContainText("Limonade 33 cl");
  await expect(form).toContainText("Revendu tel quel, 1,10 € la pièce");
  await expect(form.getByRole("combobox", { name: "TVA" })).toContainText("5,5 %, celle du canal");
  await expect(form).toContainText("son prix d'achat, sans main d'oeuvre ni atelier");
  await expect(form).toContainText("1,10 €");
  await expect(form.getByRole("button", { name: "Annuler" })).toBeVisible();
  const price = form.getByRole("textbox", { name: "Prix de vente TTC" });
  await price.fill("3,50 €");
  await expect(price).toBeFocused();
  await keepScreen(page);

  const sales = answerCommand(page, {
    command: "sellProduct",
    arguments: [COMMANDE.id, { product: LEMONADE, price: "3,50 €", vatRate: "", packaging: [] }],
    answer: SALE_OF_THE_LEMONADE,
  });
  answerCommandAgain(page, WITH_THE_LEMONADE);
  await form.getByRole("button", { name: "Vendre sur Commande" }).click();

  await expect.poll(() => sales.length).toBe(1);
  await expect(popover(page)).toHaveCount(0);
  const rows = rowsOf(page, "Commande");
  await expect(rows).toHaveCount(5);
  expect(await cellsOf(rows)).toEqual(cellsAnswered(WITH_THE_LEMONADE));
  await expect(meta(page)).toHaveText("5, dont 3 à regarder");
  await expect(mainOf(page).getByRole("button", { name: SELL })).toBeFocused();
  await checkScreen(page);
});

test("CPT-13.10 AC4: 0 € and a text the core cannot read, sent from the table, are refused on the price's field and nothing changes", async ({
  page,
}) => {
  await openCommande(page, "price-refused");
  failCommand(page, {
    command: "changeSellingPrice",
    arguments: [COMMANDE.id, TART, { price: "0 €" }],
    refusal: REFUSED_0,
  });
  failCommand(page, {
    command: "changeSellingPrice",
    arguments: [COMMANDE.id, TART, { price: "six euros" }],
    refusal: REFUSED_TEXT,
  });
  const price = priceOf(page, TART_NAME);

  await price.fill("0 €");
  await price.press("Enter");
  await expect(price).toHaveAttribute("aria-invalid", "true");
  await expect(price).toHaveAccessibleDescription("Écris un prix au-dessus de 0,00 €.");

  await price.fill("six euros");
  await price.press("Enter");
  await expect(price).toHaveAccessibleDescription("Écris un prix en euros, comme 3,50 €.");
  await expect(price).toHaveValue("six euros");
  expect(await callsHandedBackTo(page, "read_products_sold_on_channel")).toBe(1);

  await price.press("Escape");
  await expect(price).toHaveValue("5,50 €");
  await expect(price).not.toHaveAttribute("aria-invalid", "true");
  expect(await cellsOf(rowsOf(page, "Commande"))).toEqual(cellsAnswered(ON_COMMANDE));
  await checkScreen(page);
});

test("CPT-13.10 AC4: 0 € sent from the popover is refused on its field and nothing is sold", async ({
  page,
}) => {
  await openCommande(page, "sale-refused");
  answerCommand(page, {
    command: "listProductsToSell",
    arguments: [COMMANDE.id, "lim", COUNTING_EVERY_PART],
    answer: LIM,
  });
  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [COMMANDE.id, LEMONADE],
    answer: VAT_CHOICES,
  });
  failCommand(page, {
    command: "sellProduct",
    arguments: [COMMANDE.id, { product: LEMONADE, price: "0 €", vatRate: "", packaging: [] }],
    refusal: SELL_REFUSED_0,
  });

  await mainOf(page).getByRole("button", { name: SELL }).click();
  await mainOf(page).getByRole("combobox", { name: SELL }).fill("lim");
  await page.getByRole("option", { name: /^Limonade 33 cl/u }).click();
  const form = popover(page);
  const price = form.getByRole("textbox", { name: "Prix de vente TTC" });
  await expect(form.getByRole("combobox", { name: "TVA" })).toContainText("celle du canal");
  await price.fill("0 €");
  await form.getByRole("button", { name: "Vendre sur Commande" }).click();

  await expect(price).toHaveAttribute("aria-invalid", "true");
  await expect(price).toHaveAccessibleDescription("Écris un prix au-dessus de 0,00 €.");
  await expect(price).toBeFocused();
  await expect(form).toBeVisible();
  await expect(rowsOf(page, "Commande")).toHaveCount(4);
  expect(await callsHandedBackTo(page, "read_products_sold_on_channel")).toBe(1);
  await checkScreen(page);
});

test("CPT-13.10 AC5: the flan's price emptied on Marché stops its sale at once behind the banner; Annuler has the core give it back from the journal, unchanged, the focus on its price", async ({
  page,
}) => {
  answerTheChannelsScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "undo" });
  const rows = rowsOf(page, "Marché");
  await expect(rows).toHaveCount(5);
  const before = await cellsOf(rows);
  const stopped = answerCommand(page, {
    command: "stopSelling",
    arguments: [MARCHE.id, FLAN],
    answer: FLAN_STOPPED,
  });
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [MARCHE.id, COUNTING_EVERY_PART],
    answer: MARCHE_WITHOUT_FLAN,
  });
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "sale", id: FLAN_STOPPED.id }],
    answer: null,
  });

  await priceOf(page, "Flan vanille").fill("");
  await priceOf(page, "Flan vanille").press("Enter");

  await expect(rows).toHaveCount(4);
  await expect(rowOf(page, "Marché", "Flan vanille")).toHaveCount(0);
  await expect(banner(page)).toContainText("Retiré de Marché : Flan vanille.");
  await expect(banner(page).getByRole("button", { name: "Annuler" })).toBeVisible();
  await expect(banner(page).getByRole("button", { name: "Fermer" })).toBeVisible();
  await expect.poll(() => stopped.length).toBe(1);
  // The count is the core's, read again once it stopped the sale.
  await expect(meta(page)).toHaveText("4, dont 1 sous l'objectif");
  await keepScreen(page);

  // The core gives the sale back: the products read again hold it as before.
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [MARCHE.id, COUNTING_EVERY_PART],
    answer: ON_MARCHE,
  });
  await banner(page).getByRole("button", { name: "Annuler" }).click();

  await expect(rows).toHaveCount(5);
  expect(await cellsOf(rows)).toEqual(before);
  await expect(priceOf(page, "Flan vanille")).toBeFocused();
  await expect(banner(page)).toHaveCount(0);
  expect(undone).toHaveLength(1);
});

test("CPT-13.10 AC5: Fermer on the banner of the flan stops its sale on Marché, and the products are read again", async ({
  page,
}) => {
  answerTheChannelsScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "sale-stopped" });
  const stopped = answerCommand(page, {
    command: "stopSelling",
    arguments: [MARCHE.id, FLAN],
    answer: FLAN_STOPPED,
  });
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [MARCHE.id, COUNTING_EVERY_PART],
    answer: MARCHE_WITHOUT_FLAN,
  });

  await priceOf(page, "Flan vanille").fill("");
  await priceOf(page, "Flan vanille").press("Enter");
  await banner(page).getByRole("button", { name: "Fermer" }).click();

  await expect.poll(() => stopped.length).toBe(1);
  await expect(meta(page)).toHaveText("4, dont 1 sous l'objectif");
  const rows = rowsOf(page, "Marché");
  await expect(rows).toHaveCount(4);
  expect(await cellsOf(rows)).toEqual(cellsAnswered(MARCHE_WITHOUT_FLAN));
  await expect(mainOf(page).getByRole("button", { name: SELL })).toBeFocused();
  await checkScreen(page);
});

test("High Sierra: without pointer events, the mouse over the VAT and the packaging of the tart reads their choices before the pop-up opens", async ({
  page,
}) => {
  await withoutPointerEvents(page);
  await openCommande(page, "vat-chosen");
  const vatRates = answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [COMMANDE.id, TART],
    answer: VAT_CHOICES,
  });
  const packaging = answerCommand(page, {
    command: "listPackagingChoices",
    arguments: [COMMANDE.id, TART],
    answer: PACKAGING_CHOICES,
  });

  await vatOf(page, TART_NAME).hover();
  await expect.poll(() => vatRates.length).toBe(1);
  await packagingOf(page, TART_NAME).hover();
  await expect.poll(() => packaging.length).toBe(1);
});
