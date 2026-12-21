import type { Locator, Page } from "@playwright/test";
import type { PurchasePrice, PurchasePriceAddition, Ratio } from "../api/bindings.ts";
import { anArticle } from "../testing/article-builder.ts";
import { type ArticleHeld, answerTheArticle } from "../testing/article-page-answered.ts";
import {
  OF_THE_MOCKUP as ARTICLES_OF_THE_MOCKUP,
  BUTTER_ROW,
  listing,
  MOCKUP_COUNTS,
  openTheArticles,
} from "../testing/articles-of-the-mockup.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import {
  aChange,
  aPrice,
  aShownPrice,
  PRICES_OF_THE_MOCKUP,
  SHOWN_PRICES_OF_THE_MOCKUP,
  standing,
  thePricesOfAnOffer,
} from "../testing/offer-prices-builder.ts";
import {
  ONE_PRICE,
  THIRTY_PRICES,
  THREE_PRICES,
  TWO_PRICES,
} from "../testing/price-histories-of-the-mockup.ts";
import { aShownOffer } from "../testing/shown-offer-builder.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional butter of the mockup (m1.html, view 6, the panel of the prices): the
// core is the test's, in the stage.
const BUTTER = anArticle().build();
// The preferred offer of the mockup, the plaque of the dairy at 9,40 € from 12 November 2026.
const DAIRY = aShownOffer().build();
// The prices of the mockup as the core holds them, which its writes answer, and as it writes them.
const { ofNovember, ofOctober, ofSeptember } = PRICES_OF_THE_MOCKUP;
const SHOWN = SHOWN_PRICES_OF_THE_MOCKUP;
// The identifier the core gives a price it adds.
const NEW_PRICE = "00000000-0000-4000-8000-0000000007c9";
// The price of October corrected to 9,20 €, as the core writes it.
const OCTOBER_CORRECTED = {
  ...SHOWN.ofOctober,
  amount: "9,20\u00a0€",
  value: "9,20",
  shown: "9,20\u00a0€",
  drawnShown: 92_000,
};
// A price of 9,60 € saved today, 30 November, current, as the core writes it.
const OF_TODAY_SHOWN = aShownPrice(
  NEW_PRICE,
  "current",
  ["9,60\u00a0€", "9,60"],
  ["30 nov. 2026", "30 nov."],
  [20_787, 96_000],
  { change: aChange("more", "+0,20\u00a0€", "+2,1\u00a0%") },
);
const OF_THE_MOCKUP: ArticleHeld = {
  article: BUTTER,
  offers: [DAIRY],
  prices: thePricesOfAnOffer().build(),
};

/** The page of the butter at its path, in the desktop window. */
function openThePage(page: Page, state: string): Promise<void> {
  return openScreen(page, {
    screen: Screen.ArticlePrices,
    state,
    path: `/achats/articles/${BUTTER.id}`,
  });
}

async function openThePrices(page: Page, state: string, held: ArticleHeld) {
  const reads = answerTheArticle(page, held);
  await openThePage(page, state);
  return reads;
}

const panel = (page: Page) => page.getByRole("region", { name: "Prix de l'offre retenue" });
const curve = (page: Page) =>
  page.getByRole("figure", { name: "Courbe des prix de l'offre retenue" });

/** The points of the curve that open their price, from the left: their place and their standing. */
async function pointsOf(page: Page) {
  return curve(page)
    .locator("foreignObject")
    .evaluateAll((targets) =>
      targets.map((target) => ({
        x: Number(target.getAttribute("x")) + Number(target.getAttribute("width")) / 2,
        y: Number(target.getAttribute("y")) + Number(target.getAttribute("height")) / 2,
        standing: target.querySelector("[data-tone]")?.getAttribute("data-tone") ?? null,
      })),
    );
}

/** The texts the drawing of the curve shows: its amounts, then the days its axis marks. */
async function textsOf(page: Page) {
  const drawing = curve(page).locator("svg.ui-price-chart");
  return {
    current: await drawing.locator(".ui-price-chart-current").textContent(),
    extremes: await drawing.locator(".ui-price-chart-extreme").allTextContents(),
    days: await drawing.locator(".ui-price-chart-day").allTextContents(),
  };
}

/** The current price, large: the figure of the unit price, its amount. */
const currentPrice = (page: Page) => panel(page).locator(".ui-figure > b");

/** The prices the text alternative of the curve lists, in its order. */
const listedPrices = (page: Page): Locator => curve(page).getByRole("listitem");

test("CPT-06.8 AC1, recette rc.5 entry 32: a preferred offer with three dated prices shows the current price, its pack, its change, and a curve of three points labelled at the lowest and the highest", async ({
  page,
}) => {
  await openThePrices(page, "default", OF_THE_MOCKUP);

  await expect(currentPrice(page)).toHaveText("9,40\u00a0€");
  await expect(panel(page).getByText("Laiterie exemple, plaque de 1 kg à 9,40 € HT")).toBeVisible();
  await expect(panel(page).locator(".article-prices-change")).toHaveText(
    "▲ +0,30 € (+3,3 %)depuis le 12 nov., avant 9,10 € / kg",
  );
  await expect(listedPrices(page)).toHaveText([
    "8,95 € le 4 sept. 2026",
    "9,10 € le 2 oct. 2026",
    "9,40 € le 12 nov. 2026, prix actuel",
  ]);
  const points = await pointsOf(page);
  expect(points.map(({ standing }) => standing)).toEqual(["past", "past", "current"]);
  expect(await textsOf(page)).toEqual({
    current: "9,40\u00a0€ max",
    extremes: ["min 8,95\u00a0€"],
    days: ["oct. 2026", "nov."],
  });
  // From the earliest on the left, the dearest highest: the steps of the mockup.
  const places = points.map(({ x }) => x);
  expect(places).toEqual(places.toSorted((left, right) => left - right));
  const [first, second, third] = points;
  expect(third?.y).toBeLessThan(second?.y ?? 0);
  expect(second?.y).toBeLessThan(first?.y ?? 0);
  await keepScreen(page);
});

test("CPT-06.8 AC1: the current price is the one the core says, not the latest: a price dated tomorrow waits, listed and drawn as such", async ({
  page,
}) => {
  const ofTomorrow = aShownPrice(
    "00000000-0000-4000-8000-0000000007c4",
    "waiting",
    ["9,60\u00a0€", "9,60"],
    ["1 déc. 2026", "1 déc."],
    [20_788, 96_000],
    { change: aChange("more", "+0,20\u00a0€", "+2,1\u00a0%") },
  );
  await openThePrices(page, "waiting", {
    ...OF_THE_MOCKUP,
    prices: thePricesOfAnOffer()
      .listing([SHOWN.ofSeptember, SHOWN.ofOctober, SHOWN.ofNovember, ofTomorrow])
      .build(),
  });

  await expect(currentPrice(page)).toHaveText("9,40\u00a0€");
  await expect(panel(page).getByText("Laiterie exemple, plaque de 1 kg à 9,40 € HT")).toBeVisible();
  await expect(panel(page).getByText("Puis 9,60 € à partir du 1 déc. 2026.")).toBeVisible();
  await expect(listedPrices(page).last()).toHaveText("9,60 € le 1 déc. 2026, en attente");
  expect((await pointsOf(page)).map(({ standing }) => standing)).toEqual([
    "past",
    "past",
    "current",
    "waiting",
  ]);
  await keepScreen(page);
});

test("CPT-06.8 AC1, recette rc.5 entry 32: one price alone draws no curve and says since when it is unchanged", async ({
  page,
}) => {
  await openThePrices(page, "one", {
    ...OF_THE_MOCKUP,
    prices: thePricesOfAnOffer().listing([SHOWN.ofNovember]).build(),
  });

  await expect(panel(page).getByText("Prix inchangé depuis le 12 nov. 2026")).toBeVisible();
  await expect(curve(page)).toHaveCount(0);
});

test("CPT-06.8 AC4: a preferred offer without a price says so, and the form of its card saves its first price", async ({
  page,
}) => {
  await openThePrices(page, "none", {
    ...OF_THE_MOCKUP,
    offers: [aShownOffer().withoutAPrice().build()],
    prices: thePricesOfAnOffer().none().build(),
  });

  await expect(panel(page)).toContainText("Aucun prix pour cette offre pour l'instant.");
  await expect(curve(page)).toHaveCount(0);
  await openThePriceForm(page);
  await expect(dateField(page)).toHaveValue("30 nov. 2026");
  await expect(amountField(page)).toBeVisible();
  await keepScreen(page);

  const first = aPrice(NEW_PRICE, "2026-11-30", 940);
  adding(page, { date: "30 nov. 2026", amount: "9,40" }, first);
  answerThePrices(
    page,
    thePricesOfAnOffer().listing([
      aShownPrice(
        NEW_PRICE,
        "current",
        ["9,40\u00a0€", "9,40"],
        ["30 nov. 2026", "30 nov."],
        [20_787, 94_000],
      ),
    ]),
  );
  await amountField(page).fill("9,40");
  await amountField(page).press("Enter");

  await expect(panel(page).getByText("Prix inchangé depuis le 30 nov. 2026")).toBeVisible();
  await expect(currentPrice(page)).toHaveText("9,40\u00a0€");
});

test("CPT-06.8: when the prices cannot be read, the panel says so and asks again on demand", async ({
  page,
}) => {
  answerTheArticle(page, OF_THE_MOCKUP);
  failCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [DAIRY.id],
    refusal: { kind: "database", message: "An example of a message." },
  });
  await openThePage(page, "failed");

  await expect(panel(page).getByRole("alert")).toHaveText(
    "Les prix de l'offre n'ont pas pu être chargés.",
  );
  answerThePrices(page, thePricesOfAnOffer());
  await panel(page).getByRole("button", { name: "Réessayer" }).click();
  await expect(listedPrices(page)).toHaveCount(3);
});

const MESSAGE = "An example of a message.";
const AMOUNT_REFUSED =
  "Écris un montant de zéro ou plus, avec une virgule avant les centimes, comme 9,40.";
// What the mockup says of an amount written with a point that could separate thousands.
const AMOUNT_AMBIGUOUS = "Une virgule avant les centimes, comme 9,40.";
const UNREACHABLE = "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.";

/**
 * The form of a new price of the plaque, in a popover beside its card (CPT-8 of the acceptances of
 * 0.3.0-rc.1 and 0.3.0-rc.2).
 */
const priceForm = (page: Page) =>
  page.getByRole("form", { name: "Changer le prix de l'offre Laiterie exemple" });
const dateField = (page: Page) => priceForm(page).getByLabel("À partir du", { exact: true });
const amountField = (page: Page) => priceForm(page).getByRole("textbox", { name: "Nouveau prix" });

/**
 * Opens the form of a new price from the menu "…" of the plaque, once the panel read its prices,
 * through which the form of the preferred offer adds a price.
 */
async function openThePriceForm(page: Page): Promise<void> {
  await expect(
    panel(page).locator(".article-prices-since, .article-prices-none").first(),
  ).toBeVisible();
  await page.getByRole("button", { name: "Autres actions, l'offre Laiterie exemple" }).click();
  await page.getByRole("menuitem", { name: "Changer le prix" }).click();
  await expect(amountField(page)).toBeFocused();
}
/** What the inspector says of a change, to assistive technology. */
const said = (page: Page) =>
  page.getByRole("region", { name: "Inspecteur de l'article" }).getByRole("status");
const point = (page: Page, name: string) => curve(page).getByRole("button", { name });
/** What a point opened: its price, to correct or remove. */
const opened = (page: Page, name: string) => page.getByRole("dialog", { name });

/**
 * Answers the offers the inspector reads again once the current price changed, from now on: the
 * plaque of the dairy at this price from this day, as its unit price; returns the reads.
 */
function offersFollowing(page: Page, amount: string, since: string) {
  return answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: {
      offers: [aShownOffer().pricedAt(amount).unitPricedAt(`${amount} / kg`, since).build()],
      variants: [],
      canBeCompared: false,
      todayShown: "30 nov. 2026",
    },
  });
}

/** Answers the prices the panel reads again after a change, from now on; returns the reads. */
function answerThePrices(page: Page, prices: ReturnType<typeof thePricesOfAnOffer>) {
  return answerCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [DAIRY.id],
    answer: prices.build(),
  });
}

/** An amount as the core answers it: an exact number in lowest terms. */
const ratio = (numerator: string, denominator: string): Ratio => ({ numerator, denominator });

/** Answers the addition of this price to the preferred offer, from now on; returns the calls. */
const adding = (page: Page, addition: PurchasePriceAddition, added: PurchasePrice) =>
  answerCommand(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, addition],
    answer: added,
  });

/** Answers the correction of a price to the amount typed, from now on; returns the calls. */
const correcting = (page: Page, typed: string, corrected: PurchasePrice) =>
  answerCommand(page, {
    command: "correctPurchasePrice",
    arguments: [corrected.id, { amount: typed }],
    answer: corrected,
  });

test("CPT-06.8 AC2: a date and an amount saved with the form become the current price, on the curve, and the offers follow", async ({
  page,
}) => {
  await openThePrices(page, "saved", OF_THE_MOCKUP);
  const offersRead = offersFollowing(page, "9,60\u00a0€", "30 nov. 2026");
  const ofToday = aPrice(NEW_PRICE, "2026-11-30", 960);
  const added = adding(page, { date: "30 nov. 2026", amount: " 9,60 " }, ofToday);
  answerThePrices(
    page,
    thePricesOfAnOffer().listing([
      SHOWN.ofSeptember,
      SHOWN.ofOctober,
      standing(SHOWN.ofNovember, "past"),
      OF_TODAY_SHOWN,
    ]),
  );

  await openThePriceForm(page);
  // Today at the venue, as the core answered it, is the day by default.
  await expect(dateField(page)).toHaveValue("30 nov. 2026");
  await amountField(page).fill(" 9,60 ");
  await priceForm(page).getByRole("button", { name: "Enregistrer" }).click();

  await expect(currentPrice(page)).toHaveText("9,60\u00a0€");
  await expect(panel(page).getByText("Laiterie exemple, plaque de 1 kg à 9,60 € HT")).toBeVisible();
  await expect(listedPrices(page).last()).toHaveText("9,60 € le 30 nov. 2026, prix actuel");
  await expect(said(page)).toHaveText("Le prix de 9,60 € du 30 nov. 2026 est enregistré.");
  // Saved, the form closes, the focus on the card of the offer.
  await expect(priceForm(page)).toHaveCount(0);
  await expect(page.locator(".offer-card").filter({ hasText: "Laiterie exemple" })).toBeFocused();
  expect(added).toHaveLength(1);
  // The current price changed: the line of the offer and its unit price are read again.
  expect(offersRead).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-23.6: a day and an amount left empty are sent as typed, and the core's refusals said as missing", async ({
  page,
}) => {
  await openThePrices(page, "missing", OF_THE_MOCKUP);
  const noDay = failCommand(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, { date: "", amount: "9,50" }],
    refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "date", reason: "empty" } },
  });
  const noAmount = failCommand(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, { date: "2026-11-30", amount: " " }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "amount", reason: "empty" },
    },
  });

  await openThePriceForm(page);
  await dateField(page).fill("");
  await amountField(page).fill("9,50");
  await amountField(page).press("Enter");
  await expect(dateField(page)).toHaveAccessibleDescription(
    "Choisis le jour à partir duquel le prix compte.",
  );
  await expect(dateField(page)).toBeFocused();
  expect(noDay).toHaveLength(1);

  await dateField(page).fill("2026-11-30");
  await amountField(page).fill(" ");
  await amountField(page).press("Enter");
  await expect(amountField(page)).toHaveAccessibleDescription(
    "Écris le montant du prix, comme 9,40.",
  );
  expect(noAmount).toHaveLength(1);
});

test("CPT-06.8 AC2: a date that already has a price is said beside the date, and so is a date the core refuses", async ({
  page,
}) => {
  await openThePrices(page, "date-refused", OF_THE_MOCKUP);
  failCommand(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, { date: "2026-11-12", amount: "9,50" }],
    refusal: {
      kind: "date_already_priced",
      message: MESSAGE,
      data: { date: "2026-11-12", day: "12 nov. 2026" },
    },
  });

  await openThePriceForm(page);
  await dateField(page).fill("2026-11-12");
  await amountField(page).fill("9,50");
  await amountField(page).press("Enter");

  await expect(dateField(page)).toHaveAccessibleDescription(
    "Le 12 nov. 2026 a déjà un prix\u202f: corrige-le depuis son point sur la courbe.",
  );
  await expect(dateField(page)).toBeFocused();
  await keepScreen(page);

  failCommand(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, { date: "2026-12-05", amount: "9,50" }],
    refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "date" } },
  });
  await dateField(page).fill("2026-12-05");
  await amountField(page).press("Enter");

  await expect(dateField(page)).toHaveAccessibleDescription(
    "Choisis un jour entre le 1 janv. 2000 et demain\u202f: un prix s'enregistre le jour où il compte, ou la veille.",
  );
  await expect(listedPrices(page)).toHaveCount(3);
});

test("CPT-25.12 AC3: the day of a price is a text field holding today written in French, sent as typed, and a day the core does not read is said beside it", async ({
  page,
}) => {
  await openThePrices(page, "date-typed", OF_THE_MOCKUP);

  await openThePriceForm(page);
  await expect(dateField(page)).toHaveAttribute("type", "text");
  await expect(dateField(page)).toHaveValue("30 nov. 2026");
  await keepScreen(page);

  failCommand(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, { date: "31 nov.", amount: "9,50" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "date", reason: "not_a_day" },
    },
  });
  await dateField(page).fill("31 nov.");
  await amountField(page).fill("9,50");
  await amountField(page).press("Enter");

  await expect(dateField(page)).toHaveAccessibleDescription(
    "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
  );
  await expect(dateField(page)).toBeFocused();
  await expect(listedPrices(page)).toHaveCount(3);
});

test("CPT-06.8 AC2 and CPT-23.6 AC4: an amount written 1.250, which could be a thousand or a decimal, is sent as typed and the core's refusal said beside its field", async ({
  page,
}) => {
  await openThePrices(page, "amount-refused", OF_THE_MOCKUP);
  await openThePriceForm(page);

  for (const [typed, reason, sentence] of [
    ["1.250", "ambiguous", AMOUNT_AMBIGUOUS],
    ["-2", "below_zero", AMOUNT_REFUSED],
    ["neuf", "not_a_number", AMOUNT_REFUSED],
  ] as const) {
    const refused = failCommand(page, {
      command: "addPurchasePrice",
      arguments: [DAIRY.id, { date: "30 nov. 2026", amount: typed }],
      refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "amount", reason } },
    });
    await amountField(page).fill(typed);
    await amountField(page).press("Enter");

    await expect(amountField(page)).toHaveAccessibleDescription(sentence);
    expect(refused).toHaveLength(1);
  }
});

test("CPT-06.8 AC3: a point opened with the keyboard corrects the amount of its price, and the curve follows; the offers stay as they are", async ({
  page,
}) => {
  const offerReads = await openThePrices(page, "corrected", OF_THE_MOCKUP);
  const corrected = { ...ofOctober, amount: ratio("46", "5") };
  const sent = correcting(page, "9,20", corrected);
  answerThePrices(
    page,
    thePricesOfAnOffer().listing([SHOWN.ofSeptember, OCTOBER_CORRECTED, SHOWN.ofNovember]),
  );
  const readsBefore = offerReads.length;

  await point(page, "9,10 € le 2 oct. 2026").focus();
  await page.keyboard.press("Enter");
  const october = opened(page, "9,10 € le 2 oct. 2026");
  const amount = october.getByRole("textbox", { name: "Montant HT" });
  await expect(amount).toBeFocused();
  await expect(amount).toHaveValue("9,10");
  await checkScreen(page);
  await amount.fill("9,20");
  await october.getByRole("button", { name: "Enregistrer" }).click();

  await expect(listedPrices(page).nth(1)).toHaveText("9,20 € le 2 oct. 2026");
  await expect(said(page)).toHaveText("Le prix du 2 oct. 2026 est maintenant de 9,20 €.");
  // Kept, the price closes, the focus back on its point.
  await expect(october).toHaveCount(0);
  await expect(point(page, "9,20 € le 2 oct. 2026")).toBeFocused();
  await keepScreen(page);
  expect(sent).toHaveLength(1);
  expect(offerReads.length).toBe(readsBefore);
});

test("CPT-06.8 AC3: an amount the core refuses is said beside the amount of the point, and so is why it was not kept", async ({
  page,
}) => {
  await openThePrices(page, "correction-refused", OF_THE_MOCKUP);
  const amount = opened(page, "8,95 € le 4 sept. 2026").getByRole("textbox");
  await point(page, "8,95 € le 4 sept. 2026").click();
  // Each step is said in a sentence other than the one before it, so that what is checked is the
  // answer to that step and not what the field still said: a refusal stays said while the next
  // amount is under way.
  const toNine = [ofSeptember.id, { amount: "9,00" }] as const;
  const sentFirst = failCommand(page, {
    command: "correctPurchasePrice",
    arguments: [...toNine],
    refusal: { kind: "database", message: MESSAGE },
  });
  await amount.fill("9,00");
  await amount.press("Enter");
  await expect(amount).toHaveAccessibleDescription(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );

  // Sent as typed, and refused by the core as ambiguous.
  const sentAmbiguous = failCommand(page, {
    command: "correctPurchasePrice",
    arguments: [ofSeptember.id, { amount: "1.250" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "amount", reason: "ambiguous" },
    },
  });
  await amount.fill("1.250");
  await amount.press("Enter");
  await expect(amount).toHaveAccessibleDescription(AMOUNT_AMBIGUOUS);
  expect(sentFirst).toHaveLength(1);
  expect(sentAmbiguous).toHaveLength(1);

  failToReachCommand(page, { command: "correctPurchasePrice", arguments: [...toNine] });
  await amount.fill("9,00");
  await amount.press("Enter");
  await expect(amount).toHaveAccessibleDescription(UNREACHABLE);

  failCommand(page, {
    command: "correctPurchasePrice",
    arguments: [...toNine],
    refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "amount" } },
  });
  await amount.press("Enter");
  await expect(amount).toHaveAccessibleDescription(AMOUNT_REFUSED);
});

test("CPT-06.8 AC3: a price corrected after it was removed elsewhere leaves the curve, which says it no longer exists", async ({
  page,
}) => {
  await openThePrices(page, "correction-gone", OF_THE_MOCKUP);
  failCommand(page, {
    command: "correctPurchasePrice",
    arguments: [ofOctober.id, { amount: "9,20" }],
    refusal: { kind: "unknown_purchase_price", message: MESSAGE },
  });
  answerThePrices(page, thePricesOfAnOffer().listing([SHOWN.ofSeptember, SHOWN.ofNovember]));

  await point(page, "9,10 € le 2 oct. 2026").click();
  const amount = opened(page, "9,10 € le 2 oct. 2026").getByRole("textbox");
  await amount.fill("9,20");
  await amount.press("Enter");

  // Two prices left: no curve, the price before the current one said beside its change.
  await expect(curve(page)).toHaveCount(0);
  await expect(panel(page).getByRole("button", { name: "avant 8,95 € / kg" })).toBeVisible();
  await expect(said(page)).toHaveText(
    "Le prix du 2 oct. 2026 n'existe plus\u202f: il a été supprimé entre-temps.",
  );
  await expect(page.getByRole("heading", { name: "Prix de l'offre retenue" })).toBeFocused();
});

test("CPT-06.8, rc5 entry 30: a removal refused brings the price back, its banner closed, and says why, and prices that cannot be read again are said in the panel", async ({
  page,
}) => {
  await openThePrices(page, "notices", OF_THE_MOCKUP);
  failCommand(page, {
    command: "removePurchasePrice",
    arguments: [ofSeptember.id],
    refusal: { kind: "database", message: MESSAGE },
  });

  await point(page, "8,95 € le 4 sept. 2026").click();
  await opened(page, "8,95 € le 4 sept. 2026")
    .getByRole("button", { name: "Supprimer ce prix" })
    .click();

  await expect(page.getByRole("button", { name: "Annuler", exact: true })).toHaveCount(0);
  await expect(page.getByRole("alert").filter({ hasText: "n'a pas été supprimé" })).toHaveText(
    "Le prix du 4 sept. 2026 n'a pas été supprimé. La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  await expect(listedPrices(page)).toHaveCount(3);

  correcting(page, "9,20", { ...ofOctober, amount: ratio("46", "5") });
  failToReachCommand(page, { command: "listPurchasePricesOfOffer", arguments: [DAIRY.id] });
  await page.keyboard.press("Escape");
  await point(page, "9,10 € le 2 oct. 2026").click();
  const amount = opened(page, "9,10 € le 2 oct. 2026").getByRole("textbox");
  await amount.fill("9,20");
  await amount.press("Enter");

  await expect(panel(page).getByRole("alert")).toHaveText(
    "Les prix n'ont pas pu être relus. Recharge la page.",
  );
});

test("CPT-06.8: the changes are sent one after the other, and a price saved twice in a row is sent once", async ({
  page,
}) => {
  await openThePrices(page, "in-turn", OF_THE_MOCKUP);
  await expect(listedPrices(page)).toHaveCount(3);
  // The calls of the prices, after those the page opened with.
  const openedWith = commandsCalledBy(page).length;
  const calls = () =>
    commandsCalledBy(page)
      .slice(openedWith)
      .filter((command) => command.includes("purchase_price"));
  const ofToday = aPrice(NEW_PRICE, "2026-11-30", 960);
  const added = answerCommandOnceReleased(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, { date: "30 nov. 2026", amount: "9,60" }],
    answer: ofToday,
  });
  const corrected = { ...ofOctober, amount: ratio("46", "5") };
  correcting(page, "9,20", corrected);
  answerThePrices(
    page,
    thePricesOfAnOffer().listing([
      SHOWN.ofSeptember,
      OCTOBER_CORRECTED,
      standing(SHOWN.ofNovember, "past"),
      OF_TODAY_SHOWN,
    ]),
  );

  await openThePriceForm(page);
  await amountField(page).fill("9,60");
  // Two submissions in the same moment, before the button shows that the first is under way.
  await priceForm(page).evaluate((form) => {
    if (form instanceof HTMLFormElement) {
      form.requestSubmit();
      form.requestSubmit();
    }
  });
  // While the price is being saved, a correction waits for its answer.
  await point(page, "9,10 € le 2 oct. 2026").click();
  const amount = opened(page, "9,10 € le 2 oct. 2026").getByRole("textbox");
  await amount.fill("9,20");
  await amount.press("Enter");
  await expect(amount).toHaveValue("9,20");
  expect(calls()).toEqual(["add_purchase_price"]);
  added.release();

  await expect(said(page)).toHaveText("Le prix du 2 oct. 2026 est maintenant de 9,20 €.");
  const prices = "list_purchase_prices_of_offer";
  expect(calls()).toEqual(["add_purchase_price", prices, "correct_purchase_price", prices]);
  expect(added.received).toHaveLength(1);
});

test("CPT-06.8 AC2: an amount of zero is saved, and the day goes back to today, as the core says it, once a price is saved", async ({
  page,
}) => {
  await openThePrices(page, "zero", OF_THE_MOCKUP);
  const free = aPrice(NEW_PRICE, "2026-11-20", 0);
  const added = adding(page, { date: "2026-11-20", amount: "0" }, free);
  answerThePrices(
    page,
    thePricesOfAnOffer()
      .listing([
        SHOWN.ofSeptember,
        SHOWN.ofOctober,
        standing(SHOWN.ofNovember, "past"),
        aShownPrice(
          NEW_PRICE,
          "current",
          ["0,00\u00a0€", "0,00"],
          ["20 nov. 2026", "20 nov."],
          [20_777, 0],
        ),
      ])
      .on("2026-12-01", 20_788, "1 déc. 2026"),
  );

  await openThePriceForm(page);
  await dateField(page).fill("2026-11-20");
  await amountField(page).fill("0");
  await amountField(page).press("Enter");

  await expect(said(page)).toHaveText("Le prix de 0,00 € du 20 nov. 2026 est enregistré.");
  expect(added).toHaveLength(1);
  // The day the core answered with the prices read again, which turned to the next day, once the
  // form is opened again.
  await expect(priceForm(page)).toHaveCount(0);
  await openThePriceForm(page);
  await expect(dateField(page)).toHaveValue("1 déc. 2026");
});

test("CPT-06.8 AC3, rc5 entry 30: the current price removed from its point leaves the curve at once behind the banner, without a question, removed by the core at once: the earlier one is current and the offers follow; Annuler has the core bring it back from the journal", async ({
  page,
}) => {
  await openThePrices(page, "removed", OF_THE_MOCKUP);
  const offersRead = offersFollowing(page, "9,10\u00a0€", "2 oct. 2026");
  const removed = answerCommand(page, {
    command: "removePurchasePrice",
    arguments: [ofNovember.id],
    answer: null,
  });
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "purchase_price", id: ofNovember.id }],
    answer: null,
  });
  answerThePrices(
    page,
    thePricesOfAnOffer().listing([SHOWN.ofSeptember, standing(SHOWN.ofOctober, "current")]),
  );

  await point(page, "9,40 € le 12 nov. 2026, prix actuel").click();
  await opened(page, "9,40 € le 12 nov. 2026, prix actuel")
    .getByRole("button", { name: "Supprimer ce prix" })
    .click();

  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(page.getByRole("status").filter({ hasText: "Annuler" })).toContainText(
    "Prix du 12 nov. 2026 supprimé.",
  );
  await expect(page.getByRole("heading", { name: "Prix de l'offre retenue" })).toBeFocused();
  await expect.poll(() => removed.length).toBe(1);
  // Two prices left, the earlier one current as the core says it: no curve.
  await expect(curve(page)).toHaveCount(0);
  await expect(panel(page).locator(".article-prices-change")).toHaveText(
    "▲ +0,15 € (+1,7 %)depuis le 2 oct., avant 8,95 € / kg",
  );
  await expect(currentPrice(page)).toHaveText("9,10\u00a0€");
  expect(offersRead).toHaveLength(1);
  await keepScreen(page);

  answerTheArticle(page, OF_THE_MOCKUP);
  await page.getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(curve(page)).toBeVisible();
  await expect(currentPrice(page)).toHaveText("9,40\u00a0€");
  expect(undone).toHaveLength(1);
  expect(removed).toHaveLength(1);
});

test("CPT-23.12: a point opened closes on Escape, the focus back on the point", async ({
  page,
}) => {
  await openThePrices(page, "point-closed", OF_THE_MOCKUP);
  const november = point(page, "9,40 € le 12 nov. 2026, prix actuel");
  const itsPrice = opened(page, "9,40 € le 12 nov. 2026, prix actuel");

  await november.focus();
  await page.keyboard.press("Enter");
  await expect(itsPrice.getByRole("textbox")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(itsPrice).toBeHidden();
  await expect(november).toBeFocused();
});

// The states of the prices on the screen of the mockup (Prune A, CPT-25.21): its fifteen
// articles, the butter selected with its three prices.

/** Opens Articles at the butter of the mockup, as its screenshots take it. */
async function openTheButterOfTheMockup(page: Page, state: string): Promise<void> {
  listing(page, ARTICLES_OF_THE_MOCKUP, MOCKUP_COUNTS);
  await openTheArticles(page, state, BUTTER_ROW);
}

test("CPT-25.21 AC1: a point of the chart opens its price in a popover, its day as its title, its amount, Supprimer ce prix and Enregistrer, as in the mockup", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "price-corrected");

  await point(page, "9,10 € le 2 oct. 2026").click();
  const october = opened(page, "9,10 € le 2 oct. 2026");
  await expect(october.getByText("Prix du 2 oct. 2026")).toBeVisible();
  const amount = october.getByRole("textbox", { name: "Montant HT" });
  await expect(amount).toBeFocused();
  await expect(amount).toHaveValue("9,10");
  await amount.fill("9,05");
  await expect(october.getByRole("button")).toHaveText(["Supprimer ce prix", "Enregistrer"]);
  await keepScreen(page);
});

test("CPT-25.21 AC1: a price refused is said on its field, as in the mockup", async ({ page }) => {
  await openTheButterOfTheMockup(page, "price-refused");
  const refused = failCommand(page, {
    command: "addPurchasePrice",
    arguments: [DAIRY.id, { date: "3 déc. 2026", amount: "1.234" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "amount", reason: "ambiguous" },
    },
  });

  await openThePriceForm(page);
  await dateField(page).fill("3 déc. 2026");
  await amountField(page).fill("1.234");
  await priceForm(page).getByRole("button", { name: "Enregistrer" }).click();

  await expect(amountField(page)).toHaveAccessibleDescription(AMOUNT_AMBIGUOUS);
  await expect(amountField(page)).toBeFocused();
  expect(refused).toHaveLength(1);
  await keepScreen(page);
});

// The price history of the mockup Bram validated at the acceptance of 0.1.0-rc.5 (entry 32): the
// whole section in the unit of the figure, read on 5 December 2026.

/** The page of the article of a history of the mockup, opened at its prices. */
async function openTheHistory(page: Page, state: string, held: ArticleHeld): Promise<void> {
  answerTheArticle(page, held);
  await openScreen(page, {
    screen: Screen.ArticlePrices,
    state,
    path: `/achats/articles/${held.article.id}`,
  });
}

/** The figure of the current price, a button that opens it. */
const figure = (page: Page) => panel(page).locator(".article-prices-figure");

test("Recette rc.5, entry 32: one price draws no curve, says its offer, its pack and its price, and since when it is unchanged; the figure opens it", async ({
  page,
}) => {
  await openTheHistory(page, "history-one", ONE_PRICE);

  await expect(currentPrice(page)).toHaveText("8,92 €");
  await expect(
    panel(page).getByText("Grossiste exemple, plaquette de 250 g à 2,23 € HT"),
  ).toBeVisible();
  await expect(panel(page).getByText("Prix inchangé depuis le 5 déc. 2026")).toBeVisible();
  await expect(curve(page)).toHaveCount(0);
  await expect(panel(page).getByText("Derniers prix")).toHaveCount(0);
  await keepScreen(page);

  await figure(page).click();
  const itsPrice = opened(page, "2,23 € le 5 déc. 2026, prix actuel");
  await expect(itsPrice.getByRole("textbox", { name: "Montant HT" })).toHaveValue("2,23");
  await expect(itsPrice.getByRole("button")).toHaveText(["Supprimer ce prix", "Enregistrer"]);
});

test("Recette rc.5, entry 32: two prices draw no curve, the change from the one before said in the unit of the figure, a fall in the good tone; the figure and the price before each open theirs", async ({
  page,
}) => {
  await openTheHistory(page, "history-two", TWO_PRICES);

  await expect(currentPrice(page)).toHaveText("4,18 €");
  await expect(
    panel(page).getByText("Laiterie exemple, brique de 50 cl à 2,09 € HT"),
  ).toBeVisible();
  await expect(panel(page).locator(".article-prices-change")).toHaveText(
    "▼ -0,18 € (-4,1 %)depuis le 2 déc., avant 4,36 € / l",
  );
  await expect(panel(page).locator(".article-prices-pill")).toHaveAttribute("data-way", "less");
  await expect(curve(page)).toHaveCount(0);
  await keepScreen(page);

  await panel(page).getByRole("button", { name: "avant 4,36 € / l" }).click();
  await expect(
    opened(page, "2,18 € le 14 sept. 2026").getByRole("textbox", { name: "Montant HT" }),
  ).toHaveValue("2,18");
  await page.keyboard.press("Escape");
  await expect(panel(page).getByRole("button", { name: "avant 4,36 € / l" })).toBeFocused();

  await figure(page).click();
  await expect(opened(page, "2,09 € le 2 déc. 2026, prix actuel").getByRole("textbox")).toHaveValue(
    "2,09",
  );
});

test("Recette rc.5, entry 32: three prices draw a compact curve in the unit of the figure, only the current price, the lowest and the highest labelled, with neither a period nor the last prices", async ({
  page,
}) => {
  await openTheHistory(page, "history-three", THREE_PRICES);

  await expect(panel(page).getByText("Évolution, en € / l HT")).toBeVisible();
  await expect(panel(page).locator(".article-prices-change")).toHaveText(
    "▼ -0,34 € (-7,5 %)depuis le 2 déc., avant 4,52 € / l",
  );
  expect(await textsOf(page)).toEqual({
    current: "4,18 € min",
    extremes: ["max 4,52 €"],
    days: ["oct. 2026", "nov.", "déc."],
  });
  expect((await pointsOf(page)).map(({ standing }) => standing)).toEqual([
    "past",
    "past",
    "current",
  ]);
  await expect(curve(page).locator("svg.ui-price-chart")).toHaveAttribute("height", "124");
  await expect(panel(page).getByRole("radiogroup")).toHaveCount(0);
  await expect(panel(page).getByText("Derniers prix")).toHaveCount(0);
  await keepScreen(page);
});

test("Recette rc.5, entry 32: thirty prices over two years draw the last year, four days at most on the axis, then the last three prices from the latest, each opening its price, and all of them on demand", async ({
  page,
}) => {
  await openTheHistory(page, "history-many", THIRTY_PRICES);

  await expect(panel(page).getByRole("radio", { name: "1 an" })).toBeChecked();
  const { days } = await textsOf(page);
  expect(days.length).toBeLessThanOrEqual(4);
  expect(days[0]).toMatch(/ 2026$/);
  expect(await textsOf(page)).toMatchObject({
    current: "55,30 €",
    extremes: ["max 58,60 €", "min 54,00 €"],
  });
  const last = panel(page).getByRole("list", { name: "Derniers prix" }).getByRole("button");
  await expect(last).toHaveText([
    "2 déc. 202655,30 € / kg+1,30 € (+2,4 %)",
    "19 oct. 202654,00 € / kg-2,20 € (-3,9 %)",
    "24 sept. 202656,20 € / kg-1,20 € (-2,1 %)",
  ]);
  await keepScreen(page);

  await last.nth(1).click();
  await expect(
    opened(page, "27,00 € le 19 oct. 2026").getByRole("textbox", { name: "Montant HT" }),
  ).toHaveValue("27,00");
  await page.keyboard.press("Escape");

  await panel(page).getByRole("button", { name: "Voir tout (30)" }).click();
  await expect(last).toHaveCount(30);
  await expect(panel(page).getByRole("button", { name: "Voir moins" })).toHaveAttribute(
    "aria-expanded",
    "true",
  );
});

test("Recette rc.5, entry 32: the period chosen redraws the curve over six months, one year or every price", async ({
  page,
}) => {
  await openTheHistory(page, "history-period", THIRTY_PRICES);
  const radio = (name: string) => panel(page).getByRole("radio", { name });

  const ofAYear = (await pointsOf(page)).length;
  await radio("Tout").click();
  await expect(radio("Tout")).toBeChecked();
  await expect.poll(async () => (await pointsOf(page)).length).toBe(30);
  await radio("6 mois").click();
  await expect.poll(async () => (await pointsOf(page)).length).toBeLessThan(ofAYear);
  const { days } = await textsOf(page);
  expect(days.length).toBeLessThanOrEqual(4);
  await keepScreen(page);
});

test("Recette rc.5, entry 32: a point under the pointer shows a tooltip with its day and its amount in the unit of the figure, and a click opens its price to correct it", async ({
  page,
}) => {
  await openTheHistory(page, "history-tooltip", THIRTY_PRICES);
  const ofMarch = point(page, "28,00 € le 2 mars 2026");

  await ofMarch.hover();
  await expect(curve(page).locator(".ui-price-chart-tip")).toHaveText(
    "2 mars 2026, 56,00 € / kgCliquer pour corriger",
  );
  await keepScreen(page);

  const ofMarchId = "00000000-0000-4000-8000-000000000020";
  correcting(page, "28,20", aPrice(ofMarchId, "2026-03-02", 2820));
  // The prices read again, March corrected as the core writes it.
  answerThePrices(
    page,
    thePricesOfAnOffer().listing(
      THIRTY_PRICES.prices.prices.map((price) =>
        price.id === ofMarchId ? { ...price, amount: "28,20\u00a0€", value: "28,20" } : price,
      ),
      "30",
    ),
  );
  await ofMarch.click();
  const itsPrice = opened(page, "28,00 € le 2 mars 2026");
  await itsPrice.getByRole("textbox", { name: "Montant HT" }).fill("28,20");
  await itsPrice.getByRole("button", { name: "Enregistrer" }).click();
  await expect(said(page)).toHaveText("Le prix du 2 mars 2026 est maintenant de 28,20 €.");
});

// The price change of an offer from its card, asked by Bram at the acceptance of 0.3.0-rc.1
// (CPT-8): the carton of the wholesaler, another offer of the fictional butter.
const CARTON = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007b2")
  .fromSupplier({ id: "00000000-0000-4000-8000-0000000007f2", name: "Grossiste exemple" })
  .inAPack("carton de 10 kg", "Carton de 10 kg")
  .pricedAt("89,00 €")
  .unitPricedAt("8,90 € / kg", "3 nov. 2026")
  .notPreferred()
  .build();
const cartonCard = (page: Page) => page.locator(".offer-card").filter({ hasText: "Grossiste" });
const cartonForm = (page: Page) =>
  page.getByRole("form", { name: "Changer le prix de l'offre Grossiste exemple" });
const WITH_THE_CARTON: ArticleHeld = { ...OF_THE_MOCKUP, offers: [DAIRY, CARTON] };
// The price of the carton from 3 November, as the core writes it, and one saved today.
const CARTON_PRICE = "00000000-0000-4000-8000-0000000007d1";

test("Acceptance CPT-8: Prix de l'offre retenue keeps its figure and its offer, without the form of a new price, which opens in a popover beside the card of the plaque from Changer le prix of its menu", async ({
  page,
}) => {
  await openThePrices(page, "price-change-in-the-card", WITH_THE_CARTON);

  await expect(currentPrice(page)).toHaveText("9,40 €");
  await expect(panel(page).getByText("Laiterie exemple, plaque de 1 kg à 9,40 € HT")).toBeVisible();
  await expect(panel(page).getByRole("textbox")).toHaveCount(0);
  await expect(panel(page).getByRole("button", { name: "Enregistrer" })).toHaveCount(0);

  await page.getByRole("button", { name: "Autres actions, l'offre Laiterie exemple" }).click();
  await expect(page.getByRole("menuitem").first()).toHaveText("Changer le prix");
  await page.getByRole("menuitem", { name: "Changer le prix" }).click();
  const card = page.locator(".offer-card").filter({ hasText: "Laiterie exemple" });
  const popover = page.getByRole("dialog", { name: "Changer le prix de l'offre Laiterie exemple" });
  await expect(popover.getByRole("form")).toBeVisible();
  await expect(card.getByRole("form")).toHaveCount(0);
  await expect(dateField(page)).toHaveValue("30 nov. 2026");
  await expect(amountField(page)).toBeFocused();
  await expect(priceForm(page).getByRole("button")).toHaveText(["Annuler", "Enregistrer"]);
  await keepScreen(page);

  await priceForm(page).getByRole("button", { name: "Annuler" }).click();
  await expect(popover).toHaveCount(0);
  await expect(card).toBeFocused();
});

test("Acceptance CPT-8, reopened: Escape closes the popover of a new price, the focus back on the card of its offer", async ({
  page,
}) => {
  await openThePrices(page, "price-change-escaped", WITH_THE_CARTON);
  await openThePriceForm(page);

  await page.keyboard.press("Escape");

  await expect(priceForm(page)).toHaveCount(0);
  await expect(page.locator(".offer-card").filter({ hasText: "Laiterie exemple" })).toBeFocused();
});

test("Acceptance CPT-8: Changer le prix of an offer that is not the preferred one saves a price of that offer from its popover, and the offers are read again", async ({
  page,
}) => {
  await openThePrices(page, "price-change-of-another-offer", WITH_THE_CARTON);
  /** Answers the prices of the carton, from now on. */
  const cartonPrices = (prices: ReturnType<typeof thePricesOfAnOffer>) =>
    answerCommand(page, {
      command: "listPurchasePricesOfOffer",
      arguments: [CARTON.id],
      answer: prices.build(),
    });
  cartonPrices(
    thePricesOfAnOffer().listing([
      aShownPrice(
        CARTON_PRICE,
        "current",
        ["89,00 €", "89,00"],
        ["3 nov. 2026", "3 nov."],
        [20_760, 890_000],
      ),
    ]),
  );
  const added = answerCommand(page, {
    command: "addPurchasePrice",
    arguments: [CARTON.id, { date: "30 nov. 2026", amount: "87,50" }],
    answer: { ...aPrice(NEW_PRICE, "2026-11-30", 8750), offerId: CARTON.id },
  });
  const offersRead = answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: {
      offers: [DAIRY, { ...CARTON, currentPrice: "87,50 €" }],
      variants: [],
      canBeCompared: true,
      todayShown: "30 nov. 2026",
    },
  });

  await page.getByRole("button", { name: "Autres actions, l'offre Grossiste exemple" }).click();
  await page.getByRole("menuitem", { name: "Changer le prix" }).click();
  await expect(
    page.getByRole("dialog", { name: "Changer le prix de l'offre Grossiste exemple" }),
  ).toBeVisible();
  await expect(cartonForm(page).getByLabel("À partir du", { exact: true })).toHaveValue(
    "30 nov. 2026",
  );
  cartonPrices(
    thePricesOfAnOffer().listing([
      aShownPrice(
        CARTON_PRICE,
        "past",
        ["89,00 €", "89,00"],
        ["3 nov. 2026", "3 nov."],
        [20_760, 890_000],
      ),
      aShownPrice(
        NEW_PRICE,
        "current",
        ["87,50 €", "87,50"],
        ["30 nov. 2026", "30 nov."],
        [20_787, 875_000],
      ),
    ]),
  );
  await cartonForm(page).getByRole("textbox", { name: "Nouveau prix" }).fill("87,50");
  await cartonForm(page).getByRole("button", { name: "Enregistrer" }).click();

  await expect(said(page)).toHaveText("Le prix de 87,50 € du 30 nov. 2026 est enregistré.");
  await expect(cartonForm(page)).toHaveCount(0);
  await expect(cartonCard(page)).toBeFocused();
  await expect(cartonCard(page)).toContainText("Carton de 10 kg à 87,50 €");
  expect(added).toHaveLength(1);
  expect(offersRead).toHaveLength(1);
  // The price of the preferred offer stays as it was.
  await expect(currentPrice(page)).toHaveText("9,40 €");
});
