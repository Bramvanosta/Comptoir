import type { Locator, Page } from "@playwright/test";
import { generatePath } from "react-router";
import type {
  CountedParts,
  SaleCreation,
  ShownChannelsOfARecipe,
  ShownSale,
  SoldProduct,
} from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { answerCommand, answerCommandOnceReleased } from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART, COUNTING_NO_LABOUR } from "../testing/counted-parts.ts";
import { fullCostOfTheTartWithoutAKwhPrice, written } from "../testing/full-costs-of-the-mockup.ts";
import {
  EVENT_AT_7_50,
  EVENT_AT_7_50_BOXED,
  ON_THE_FOUR,
  ON_THE_TEA_ROOM_ALONE,
  ORDER_AT_5_50,
  ORDER_AT_6_60,
  ORDER_AT_6_60_PREVIEW,
  PACKAGING_ON_EVENT,
  PACKAGING_ON_ORDER,
  SOLD_ON_EVENT,
  STOPPING_ORDER,
  VAT_ON_EVENT,
  VAT_ON_ORDER,
  WITHOUT_KWH,
  WITHOUT_LABOUR,
  WITHOUT_VAT,
} from "../testing/recipe-channels-of-the-example.ts";
import { answerTheRecipePage, type RecipePageHeld } from "../testing/recipe-page-answered.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { TART_ID, THE_TART_PRICED } from "../testing/tart-of-the-mockup.ts";

// Examples, on the fictional tart of the mockups Recette-edition and on the channels of the example
// data set as the core answers them (CPT-14.7).

const ORDER_ID = "97000000-0000-4000-8000-000000000002";
const EVENT_ID = "97000000-0000-4000-8000-000000000004";
const BOX = "20000000-0000-4000-8000-000000000008";
const TART: SoldProduct = { kind: "recipe", id: TART_ID };
const TART_NAME = "Tartelette citron meringuée";
const PATH_OF_THE_TART = generatePath(Path.Recipe, { id: TART_ID });

/** The green of a rate at its target or above, `--good` of the light appearance. */
const GOOD = "rgb(25, 112, 77)";

const cards = (page: Page) =>
  page.getByRole("list", { name: "Canaux de la recette" }).getByRole("listitem");
const card = (page: Page, name: string) => cards(page).filter({ hasText: name });
const marginOf = (on: Locator) => on.locator(".ui-channel-margin");
const linesOf = (on: Locator) => on.locator(".ui-line");
const subtitle = (page: Page) => page.locator(".ui-toolbar-title > p");
const heading = (page: Page) => page.getByRole("heading", { level: 2, name: /^Par canal/u });
const sheet = (page: Page, name: string) =>
  page.getByRole("dialog", { name: `Vendre sur ${name}` });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const unsoldLine = (page: Page) => page.locator(".recipe-channels-unsold");
const shownAt = (page: Page) => page.locator(".recipe-channels-at");
const previous = (page: Page) => page.getByRole("button", { name: "Canaux précédents" });
const next = (page: Page) => page.getByRole("button", { name: "Canaux suivants" });
const names = (page: Page) => cards(page).locator(".ui-channel-open");

/** The opacity of a control dimmed, `.ui-button[data-disabled]`. */
const DIMMED = "0.45";

/** Answers the channels of the tart, read with the channels whose sale waits for its banner. */
function answerTheChannels(
  page: Page,
  channels: ShownChannelsOfARecipe,
  stoppingOn: readonly string[] = [],
  countedParts: CountedParts = COUNTING_EVERY_PART,
): void {
  answerCommand(page, {
    command: "readChannelsOfRecipe",
    arguments: [TART_ID, [...stoppingOn], countedParts],
    answer: channels,
  });
}

/** Answers the margin the core reads from the sale given on the channel given. */
function answerTheMargin(
  page: Page,
  channelId: string,
  sale: SaleCreation,
  margin: typeof EVENT_AT_7_50,
): void {
  answerCommand(page, {
    command: "readMarginOfASale",
    arguments: [channelId, sale, COUNTING_EVERY_PART],
    answer: margin,
  });
}

/** The sale of the tart on a channel, as the core answers a write of it. */
function saleOn(channels: ShownChannelsOfARecipe, channelId: string): ShownSale {
  const sale = channels.channels.find((channel) => channel.channelId === channelId)?.sale;
  if (sale === undefined || sale === null) {
    throw new Error(`The tart is not sold on ${channelId}.`);
  }
  return sale;
}

async function openTheTart(
  page: Page,
  state: string,
  channels: ShownChannelsOfARecipe = ON_THE_FOUR,
  held: RecipePageHeld = THE_TART_PRICED,
): Promise<void> {
  answerTheRecipePage(page, held);
  answerTheChannels(page, channels);
  await openScreen(page, { screen: Screen.RecipeChannels, state, path: PATH_OF_THE_TART });
  const sold = channels.channels.filter(({ margin }) => margin !== null).length;
  await expect(cards(page)).toHaveCount(Math.min(sold, 2));
}

/** Scrolls the content so that "Par canal" stands near the top, as the mockups draw it. */
async function scrollToTheChannels(page: Page): Promise<void> {
  await heading(page).evaluate((title) => {
    let scrolled = title.parentElement;
    while (scrolled !== null && scrolled.scrollHeight <= scrolled.clientHeight) {
      scrolled = scrolled.parentElement;
    }
    if (scrolled !== null) {
      const above = title.getBoundingClientRect().top - scrolled.getBoundingClientRect().top;
      scrolled.scrollTop += above - 86;
    }
  });
}

test("CPT-14.7 AC1, CPT-43: the tart shows its channels under its components, Salon de thé in green at its target, Commande and Marché in red with the price that would reach it, Événement named on the line under the cards", async ({
  page,
}) => {
  await openTheTart(page, "default");

  await expect(subtitle(page)).toContainText("vendue sur 3 canaux");
  await expect(heading(page)).toHaveText(
    written("Par canal prix saisis TTC, marge et taux de marque hors taxes"),
  );
  // Between the components and the steps.
  await expect(
    page
      .locator(".recipe-page > section")
      .evaluateAll((sections) => sections.map((section) => section.className)),
  ).resolves.toEqual(["component-lines", "recipe-channels", "recipe-steps"]);

  const teaRoom = card(page, "Salon de thé");
  await expect(teaRoom).toContainText(written("Objectif 40 %"));
  await expect(teaRoom.locator(".ui-channel-price")).toHaveText(written("Prix de vente TTC6,90 €"));
  await expect(linesOf(teaRoom)).toHaveText([
    written("TVA10 %"),
    written("Prix hors taxes6,27 €"),
    written("Coût de la recette3,74 €"),
    "Emballageaucun",
    "Forfait du canalaucun",
    written("Coût complet3,74 €"),
  ]);
  await expect(marginOf(teaRoom)).toHaveAttribute("data-tone", "good");
  await expect(marginOf(teaRoom).locator(".ui-channel-rate-value")).toHaveText(written("40,3 %"));
  await expect(marginOf(teaRoom).locator(".ui-channel-rate-value")).toHaveCSS("color", GOOD);
  await expect(marginOf(teaRoom)).toContainText(written("Marge2,53 €"));
  await expect(marginOf(teaRoom).locator(".ui-channel-note")).toHaveText(
    written("À l'objectif de 40 % dès 6,87 € TTC."),
  );
  await expect(marginOf(teaRoom).getByRole("img")).toHaveAccessibleName(
    written("Taux de marque 40,3 %, objectif 40 %"),
  );

  const order = card(page, "Commande");
  await expect(marginOf(order)).toHaveAttribute("data-tone", "bad");
  await expect(marginOf(order).locator(".ui-channel-rate-value")).toHaveText(written("22,8 %"));
  await expect(marginOf(order).locator(".ui-channel-note")).toHaveText(
    written("Il faudrait 6,54 € TTC pour atteindre 35 %."),
  );
  const event = unsoldLine(page);
  await expect(event).toContainText("Pas vendue en Événement.");
  await expect(event.getByRole("button", { name: "Lui donner un prix" })).toBeVisible();
  await keepScreen(page);

  await next(page).click();
  const market = card(page, "Marché");
  await expect(marginOf(market)).toHaveAttribute("data-tone", "bad");
  await expect(marginOf(market).locator(".ui-channel-rate-value")).toHaveText(written("11,9 %"));
  await expect(marginOf(market).locator(".ui-channel-note")).toHaveText(
    written("Il faudrait 6,78 € TTC pour atteindre 35 %."),
  );
  await expect(linesOf(market).filter({ hasText: "Forfait du canal" })).toHaveText(
    written("Forfait du canal0,15 €"),
  );
});

test("CPT-14.7 AC2, CPT-43: Lui donner un prix on Événement, 7,50 € and the box show the core's margin in the sheet, and Vendre sur Événement brings its card into view with the focus, the subtitle saying four channels", async ({
  page,
}) => {
  await openTheTart(page, "give-a-price");
  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [EVENT_ID, TART],
    answer: VAT_ON_EVENT,
  });
  answerCommand(page, {
    command: "listPackagingChoices",
    arguments: [EVENT_ID, TART],
    answer: PACKAGING_ON_EVENT,
  });
  const unpacked: SaleCreation = { product: TART, price: "7,50 €", vatRate: "", packaging: [] };
  const boxed: SaleCreation = {
    ...unpacked,
    packaging: [{ articleId: BOX, quantityPerPiece: "1" }],
  };
  answerTheMargin(page, EVENT_ID, unpacked, EVENT_AT_7_50);
  answerTheMargin(page, EVENT_ID, boxed, EVENT_AT_7_50_BOXED);

  await scrollToTheChannels(page);
  await unsoldLine(page).getByRole("button", { name: "Lui donner un prix" }).click();
  const form = sheet(page, "Événement");
  await expect(form).toBeVisible();
  await expect(form).toContainText(written("Tartelette citron meringuée, objectif 40 %"));
  const price = form.getByRole("textbox", { name: "Prix de vente TTC" });
  await expect(price).toBeFocused();
  await expect(form.getByRole("combobox", { name: "TVA" })).toContainText(
    written("10 %, celle du canal"),
  );
  await price.fill("7,50 €");
  await form.getByRole("combobox", { name: "Emballage" }).click();
  await page.getByRole("option", { name: "Boîte à tartelette" }).click();
  await expect(form.getByRole("textbox", { name: "Par pièce" })).toHaveValue("1");

  await expect(linesOf(form)).toHaveText([
    written("Prix hors taxes6,82 €"),
    written("Coût de la recette3,74 €"),
    written("Emballage0,28 € la pièce0,28 €"),
    "Forfait du canalaucun",
    written("Coût complet4,02 €"),
    written("Marge2,79 €"),
    written("Taux de marqueobjectif 40 %41,0 %"),
  ]);
  await expect(linesOf(form).last().locator(".ui-line-value")).toHaveCSS("color", GOOD);
  await price.focus();
  await keepScreen(page);

  const sales = answerCommand(page, {
    command: "sellProduct",
    arguments: [EVENT_ID, boxed],
    answer: saleOn(SOLD_ON_EVENT, EVENT_ID),
  });
  answerTheChannels(page, SOLD_ON_EVENT);
  await form.getByRole("button", { name: "Vendre sur Événement" }).click();

  await expect(form).toBeHidden();
  expect(sales).toHaveLength(1);
  const event = card(page, "Événement");
  await expect(event.locator(".ui-channel-price")).toHaveText(written("Prix de vente TTC7,50 €"));
  await expect(event.getByRole("button", { name: "Changer la vente sur Événement" })).toBeFocused();
  await expect(names(page)).toHaveText(["Marché", "Événement"]);
  await expect(shownAt(page)).toHaveText("3 et 4 sur 4");
  await expect(unsoldLine(page)).toHaveCount(0);
  await expect(marginOf(event).locator(".ui-channel-rate-value")).toHaveText(written("41,0 %"));
  await expect(subtitle(page)).toContainText("vendue sur 4 canaux");
});

test("CPT-14.7 AC2: Vendre sur Événement pressed before the core answered the choices of the sale waits for them, busy, then sells what the sheet holds", async ({
  page,
}) => {
  await openTheTart(page, "give-a-price-before-the-choices");
  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [EVENT_ID, TART],
    answer: VAT_ON_EVENT,
  });
  const packaging = answerCommandOnceReleased(page, {
    command: "listPackagingChoices",
    arguments: [EVENT_ID, TART],
    answer: PACKAGING_ON_EVENT,
  });
  const unpacked: SaleCreation = { product: TART, price: "7,50 €", vatRate: "", packaging: [] };
  answerTheMargin(page, EVENT_ID, unpacked, EVENT_AT_7_50);
  const sales = answerCommand(page, {
    command: "sellProduct",
    arguments: [EVENT_ID, unpacked],
    answer: saleOn(SOLD_ON_EVENT, EVENT_ID),
  });

  await unsoldLine(page).getByRole("button", { name: "Lui donner un prix" }).click();
  const form = sheet(page, "Événement");
  await form.getByRole("textbox", { name: "Prix de vente TTC" }).fill("7,50 €");
  await expect.poll(() => packaging.received.length).toBe(1);
  await form.getByRole("button", { name: "Vendre sur Événement" }).click();

  await expect(form.getByRole("button", { name: "Enregistrement" })).toHaveAttribute(
    "aria-busy",
    "true",
  );
  expect(sales).toHaveLength(0);
  answerTheChannels(page, SOLD_ON_EVENT);
  packaging.release();

  await expect(form).toBeHidden();
  expect(sales).toHaveLength(1);
  await expect(card(page, "Événement").locator(".ui-channel-price")).toHaveText(
    written("Prix de vente TTC7,50 €"),
  );
});

test("CPT-14.7 AC3: Commande changed to 6,60 € gives the margin and the rate the core answers, the rate in green at 35,7 %", async ({
  page,
}) => {
  await openTheTart(page, "price-changed");
  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [ORDER_ID, TART],
    answer: VAT_ON_ORDER,
  });
  answerCommand(page, {
    command: "listPackagingChoices",
    arguments: [ORDER_ID, TART],
    answer: PACKAGING_ON_ORDER,
  });
  const asSold: SaleCreation = {
    product: TART,
    price: "5,50\u00a0€",
    vatRate: "",
    packaging: [{ articleId: BOX, quantityPerPiece: "1" }],
  };
  answerTheMargin(page, ORDER_ID, asSold, ORDER_AT_5_50);
  answerTheMargin(page, ORDER_ID, { ...asSold, price: "6,60 €" }, ORDER_AT_6_60_PREVIEW);

  await card(page, "Commande")
    .getByRole("button", { name: "Changer la vente sur Commande" })
    .click();
  const form = sheet(page, "Commande");
  const price = form.getByRole("textbox", { name: "Prix de vente TTC" });
  await expect(price).toHaveValue("5,50\u00a0€");
  await expect(form.getByRole("combobox", { name: "Emballage" })).toContainText(
    "Boîte à tartelette",
  );
  await expect(linesOf(form).filter({ hasText: "Taux de marque" })).toContainText(
    written("22,8 %"),
  );
  await price.fill("6,60 €");
  await expect(linesOf(form).filter({ hasText: "Taux de marque" })).toContainText(
    written("35,7 %"),
  );

  const changes = answerCommand(page, {
    command: "changeSellingPrice",
    arguments: [ORDER_ID, TART, { price: "6,60 €" }],
    answer: saleOn(ORDER_AT_6_60, ORDER_ID),
  });
  answerTheChannels(page, ORDER_AT_6_60);
  await form.getByRole("button", { name: "Enregistrer" }).click();

  await expect(form).toBeHidden();
  expect(changes).toHaveLength(1);
  const order = card(page, "Commande");
  await expect(order.locator(".ui-channel-price")).toHaveText(written("Prix de vente TTC6,60 €"));
  await expect(marginOf(order)).toContainText(written("Marge2,23 €"));
  await expect(marginOf(order)).toHaveAttribute("data-tone", "good");
  await expect(marginOf(order).locator(".ui-channel-rate-value")).toHaveText(written("35,7 %"));
  await expect(marginOf(order).locator(".ui-channel-rate-value")).toHaveCSS("color", GOOD);
});

test("CPT-14.7 AC3: at a venue not subject to VAT, no card has the lines TVA nor Prix hors taxes", async ({
  page,
}) => {
  await openTheTart(page, "without-vat", WITHOUT_VAT);

  await expect(cards(page).locator(".ui-channel-price").first()).toHaveText(
    written("Prix de vente6,90 €"),
  );
  await expect(linesOf(cards(page)).filter({ hasText: /^TVA/u })).toHaveCount(0);
  await expect(linesOf(cards(page)).filter({ hasText: /^Prix hors taxes/u })).toHaveCount(0);
  await expect(heading(page)).toHaveText("Par canal prix saisis, marge et taux de marque");
});

test("CPT-14.7 AC4, CPT-43: a price emptied and saved takes the tart off Commande at once behind the banner, Commande named on the line under the cards and one channel less; Annuler has the core give its price, its VAT and its packaging back from the journal", async ({
  page,
}) => {
  await openTheTart(page, "taken-off");
  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [ORDER_ID, TART],
    answer: VAT_ON_ORDER,
  });
  answerCommand(page, {
    command: "listPackagingChoices",
    arguments: [ORDER_ID, TART],
    answer: PACKAGING_ON_ORDER,
  });
  answerTheMargin(
    page,
    ORDER_ID,
    {
      product: TART,
      price: "5,50\u00a0€",
      vatRate: "",
      packaging: [{ articleId: BOX, quantityPerPiece: "1" }],
    },
    ORDER_AT_5_50,
  );
  const stopped = answerCommand(page, {
    command: "stopSelling",
    arguments: [ORDER_ID, TART],
    answer: saleOn(ON_THE_FOUR, ORDER_ID),
  });
  answerTheChannels(page, STOPPING_ORDER, [ORDER_ID]);
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "sale", id: saleOn(ON_THE_FOUR, ORDER_ID).id }],
    answer: null,
  });

  await card(page, "Commande")
    .getByRole("button", { name: "Changer la vente sur Commande" })
    .click();
  const form = sheet(page, "Commande");
  await form.getByRole("textbox", { name: "Prix de vente TTC" }).fill("");
  await form.getByRole("button", { name: "Enregistrer" }).click();

  await expect(form).toBeHidden();
  await expect(banner(page)).toContainText(`Retiré de Commande : ${TART_NAME}.`);
  const order = card(page, "Commande");
  await expect(order).toHaveCount(0);
  await expect(names(page)).toHaveText(["Salon de thé", "Marché"]);
  await expect(unsoldLine(page)).toContainText("Pas vendue en Commande et Événement.");
  await expect(shownAt(page)).toHaveCount(0);
  await expect(subtitle(page)).toContainText("vendue sur 2 canaux");
  await expect.poll(() => stopped.length).toBe(1);
  await keepScreen(page);

  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(order.locator(".ui-channel-price")).toHaveText(written("Prix de vente TTC5,50 €"));
  await expect(linesOf(order).filter({ hasText: /^TVA|^Emballage/u })).toHaveText([
    written("TVA5,5 %"),
    written("Emballage0,28 €"),
  ]);
  await expect(subtitle(page)).toContainText("vendue sur 3 canaux");
  expect(stopped).toHaveLength(1);
  expect(undone).toHaveLength(1);
});

test("CPT-14.7 AC5: at a venue without a price of the kWh the costs are at least, the margins and the rates in amber, each saying its margin is at most", async ({
  page,
}) => {
  await openTheTart(page, "incomplete", WITHOUT_KWH, {
    ...THE_TART_PRICED,
    fullCost: fullCostOfTheTartWithoutAKwhPrice(TART_ID),
  });

  await expect(subtitle(page)).toContainText("coût incomplet");
  await expect(heading(page)).toHaveText("Par canal marges au plus, le coût est incomplet");
  const teaRoom = card(page, "Salon de thé");
  await expect(linesOf(teaRoom).filter({ hasText: "Coût complet" })).toHaveText(
    written("Coût completau moins 3,70 €"),
  );
  for (const name of ["Salon de thé", "Commande", "Marché"]) {
    if (name === "Marché") {
      await next(page).click();
    }
    const margin = marginOf(card(page, name));
    await expect(margin).toHaveAttribute("data-tone", "warn");
    await expect(margin.locator(".ui-channel-note")).toHaveText(
      "Marge au plus : le coût est incomplet.",
    );
  }
  await previous(page).click();
  await scrollToTheChannels(page);
  await keepScreen(page);
});

test("CPT-14.7, CPT-14.8, rc.2 counted parts: with labour left out the cards show the costs and the margins without it, the section saying the prices typed alone", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readStationPreferences",
    arguments: [],
    answer: { countedParts: COUNTING_NO_LABOUR, channelId: null },
  });
  answerTheChannels(page, WITHOUT_LABOUR, [], COUNTING_NO_LABOUR);
  await openTheTart(page, "without-labour", WITHOUT_LABOUR);

  await expect(heading(page)).toHaveText(
    "Par canal prix saisis TTC, marge et taux de marque hors taxes",
  );
  const teaRoom = card(page, "Salon de thé");
  await expect(linesOf(teaRoom).filter({ hasText: "Coût complet" })).toHaveText(
    written("Coût complet1,74 €"),
  );
  await expect(marginOf(teaRoom)).toContainText(written("Marge4,53 €"));
  await expect(marginOf(teaRoom).locator(".ui-channel-rate-value")).toHaveText(written("72,2 %"));
  await scrollToTheChannels(page);
  await keepScreen(page);
});

test("Recette 0.3.0-rc.3 CPT-43: the arrows move the cards one at a time, 1 et 2 sur 3 then 2 et 3 sur 3, each dimmed and doing nothing at its end, by the pointer and by the keyboard", async ({
  page,
}) => {
  await openTheTart(page, "carousel-last-page");

  await expect(names(page)).toHaveText(["Salon de thé", "Commande"]);
  await expect(shownAt(page)).toHaveText("1 et 2 sur 3");
  await expect(shownAt(page)).toHaveAttribute("aria-live", "polite");
  await expect(previous(page)).toHaveAttribute("aria-disabled", "true");
  await expect(previous(page)).toHaveCSS("opacity", DIMMED);
  await expect(next(page)).toHaveAttribute("aria-disabled", "false");
  await expect(next(page)).toHaveCSS("opacity", "1");
  // Playwright waits for a control that says it is disabled to be enabled: the press is forced.
  await previous(page).click({ force: true });
  await expect(names(page)).toHaveText(["Salon de thé", "Commande"]);

  await next(page).focus();
  await page.keyboard.press("Enter");
  await expect(names(page)).toHaveText(["Commande", "Marché"]);
  await expect(shownAt(page)).toHaveText("2 et 3 sur 3");
  await expect(next(page)).toHaveAttribute("aria-disabled", "true");
  await expect(next(page)).toHaveCSS("opacity", DIMMED);
  await expect(next(page)).toBeFocused();
  await page.keyboard.press("Space");
  await expect(names(page)).toHaveText(["Commande", "Marché"]);
  await expect(previous(page)).toHaveAttribute("aria-disabled", "false");
  await scrollToTheChannels(page);
  await keepScreen(page);

  await previous(page).click();
  await expect(names(page)).toHaveText(["Salon de thé", "Commande"]);
  await expect(shownAt(page)).toHaveText("1 et 2 sur 3");
});

test("Recette 0.3.0-rc.3 CPT-43: sold on Salon de thé alone, its card keeps half the row with no arrow nor count, the line naming the three other channels, a button for each that names it", async ({
  page,
}) => {
  await openTheTart(page, "sold-on-one", ON_THE_TEA_ROOM_ALONE);

  await expect(names(page)).toHaveText(["Salon de thé"]);
  await expect(shownAt(page)).toHaveCount(0);
  await expect(previous(page)).toHaveCount(0);
  await expect(next(page)).toHaveCount(0);
  const grid = page.getByRole("list", { name: "Canaux de la recette" });
  const [gridBox, cardBox] = await Promise.all([
    grid.boundingBox(),
    card(page, "Salon de thé").boundingBox(),
  ]);
  // Two columns 16 points apart: the card alone takes the first.
  expect(cardBox?.width).toBeCloseTo(((gridBox?.width ?? 0) - 16) / 2, 0);

  const line = unsoldLine(page);
  await expect(line.getByRole("paragraph")).toHaveText(
    "Pas vendue en Commande, Marché et Événement.",
  );
  await expect(line.getByRole("button")).toHaveText([
    "Lui donner un prix en Commande",
    "Lui donner un prix en Marché",
    "Lui donner un prix en Événement",
  ]);
  await scrollToTheChannels(page);
  await keepScreen(page);

  answerCommand(page, {
    command: "listVatRateChoices",
    arguments: [EVENT_ID, TART],
    answer: VAT_ON_EVENT,
  });
  answerCommand(page, {
    command: "listPackagingChoices",
    arguments: [EVENT_ID, TART],
    answer: PACKAGING_ON_EVENT,
  });
  const giveAPrice = line.getByRole("button", { name: "Lui donner un prix en Événement" });
  await giveAPrice.click();
  const form = sheet(page, "Événement");
  await expect(form).toBeVisible();
  await form.getByRole("button", { name: "Annuler" }).click();
  await expect(form).toBeHidden();
  await expect(giveAPrice).toBeFocused();
});

test("Recette 0.3.0-rc.3 CPT-43: one channel not sold, its button says Lui donner un prix, described by the line that names the channel", async ({
  page,
}) => {
  await openTheTart(page, "one-unsold");

  const line = unsoldLine(page);
  await expect(line.getByRole("button")).toHaveCount(1);
  await expect(
    line.getByRole("button", { name: "Lui donner un prix", exact: true }),
  ).toHaveAccessibleDescription("Pas vendue en Événement.");
  await expect(card(page, "Événement")).toHaveCount(0);
});
