import type { Page } from "@playwright/test";
import type {
  ByMarketShown,
  GatheringShown,
  ProductLineGiven,
  ShownForecastSale,
} from "../api/bindings.ts";
import { answerCommand } from "../testing/command-answers.ts";
import { answerTheForecast } from "../testing/forecast-of-the-example.ts";
import {
  BRUNCH,
  BRUNCH_JULY_3,
  CAFE_ADDED,
  CAFE_TAKEN_OUT,
  MARCHE,
  MARCHE_AS_ONE_AMOUNT,
  MARCHE_AT_400,
  MARCHE_BY_ITS_PIECES,
  ON_THE_MARKET,
  RECIPES,
} from "../testing/sales-of-the-forecast.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  nameTheScreen,
  openScreen,
  Screen,
  test,
} from "../testing/stage.ts";

// Examples: the market and the brunch of Ventes on the fictional example data of M4, its venue
// made not subject to VAT, as the core answers them on the set's today
// (src/testing/sales-of-the-forecast.ts).

const NBSP = " ";
const MINUS = `−${NBSP}`;
const EVERY_PART = { labour: true, energy: true, workshop: true };
const EVERY_RECIPE = { search: "", toLookAt: false, categoryId: null };
const CAFE_CREME = { kind: "recipe", id: "60000000-0000-4000-8000-000000000012" } as const;

const mainOf = (page: Page) => page.getByRole("main");
const rowOf = (page: Page, name: string) =>
  mainOf(page)
    .getByRole("list", { name: "Ce que tu penses vendre" })
    .getByRole("listitem")
    .filter({ hasText: name });
const inspectorOf = (page: Page, name: string) => page.getByRole("region", { name });

/** The market's way, by market. */
function marketOf(sale: ShownForecastSale): ByMarketShown {
  if (sale.way.kind !== "by_market") {
    throw new Error(`${sale.name} is not forecast by market.`);
  }
  return sale.way;
}

/** The brunch's way, a gathering. */
function gatheringOf(sale: ShownForecastSale): GatheringShown {
  if (sale.way.kind !== "gathering") {
    throw new Error(`${sale.name} is not a gathering.`);
  }
  return sale.way;
}

/** The market as the core holds it, given back with the pieces given. */
function marketWith(pieces: ProductLineGiven[]) {
  const way = marketOf(MARCHE);
  return {
    way: {
      kind: "by_market" as const,
      pieces,
      oneAmount: null,
      placement: way.placement,
      markets: [...way.markets],
    },
  };
}

/** The four products of the market, with their lines, as the core holds them. */
const FOUR_PRODUCTS: ProductLineGiven[] = marketOf(MARCHE).pieces.map(
  ({ id, product, quantity }) => ({ id, product, quantity }),
);

/** Ventes on the base, the market selected with the products of its channel. */
async function onTheMarket(page: Page, state: string): Promise<void> {
  answerTheForecast(page);
  answerCommand(page, {
    command: "readForecastSale",
    arguments: [MARCHE.id, null],
    answer: MARCHE,
  });
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [MARCHE.channelId, EVERY_PART],
    answer: ON_THE_MARKET,
  });
  await openScreen(page, { screen: Screen.ForecastSales, state });
  await rowOf(page, "Marché du samedi").getByRole("button").click();
}

test("CPT-27.27 AC1 AC5: the market says Par marché aux prix du canal Marché, product by product, its four products with their pieces and the price of a piece, its sales, its cost and its placement, and its markets of each month", async ({
  page,
}) => {
  await onTheMarket(page, "market");

  const inspector = inspectorOf(page, "Marché du samedi");
  await expect(inspector).toContainText("Par marché, canal Marché");
  await expect(inspector).toContainText("aux prix du canal Marché");
  const how = inspector.getByRole("radiogroup", { name: "Comment" });
  await expect(how.getByRole("radio", { name: "Produit par produit" })).toBeChecked();
  await expect(how.getByRole("radio", { name: "Montant par marché" })).not.toBeChecked();
  const pieces = inspector.locator(".forecast-market-pieces");
  for (const [name, count, price] of [
    ["Tartelette citron meringuée", "24", "5,00"],
    ["Financier noisette", "40", "1,60"],
    ["Thé vert sencha", "30", "3,50"],
    ["Limonade 33 cl", "20", "3,00"],
  ] as const) {
    await expect(pieces.getByRole("textbox", { name: `Pièces de ${name}` })).toHaveValue(count);
    await expect(pieces).toContainText(name);
    await expect(pieces).toContainText(`${price}${NBSP}€`);
  }
  await expect(inspector.getByRole("button", { name: "Ajouter un produit" })).toBeVisible();
  const lines = inspector.locator(".forecast-market-lines .ui-line");
  await expect(lines.locator(".ui-line-label")).toHaveText([
    "Ventes" + "114 pièces",
    "Coût des recettes",
    "Emplacement" + "frais du canal Marché",
  ]);
  await expect(lines.locator(".ui-line-value")).toHaveText([
    `349,00${NBSP}€`,
    `${MINUS}69,34${NBSP}€`,
    `${MINUS}30,00${NBSP}€`,
  ]);
  await expect(inspector).toContainText("Marchéspar mois");
  const markets = inspector.locator(".forecast-months").getByRole("textbox");
  await expect(markets).toHaveCount(12);
  for (const [at, count] of [
    "0",
    "4",
    "4",
    "4",
    "4",
    "4",
    "4",
    "4",
    "4",
    "4",
    "4",
    "4",
  ].entries()) {
    await expect(markets.nth(at)).toHaveValue(count);
  }
  await keepScreen(page);
});

test("CPT-27.27 AC2 AC5: Montant par marché gives the market 349,00 € a market at 25 % of variable costs, those of the channel; Produit par produit gives its four products back as they were", async ({
  page,
}) => {
  await onTheMarket(page, "market-amount");

  const inspector = inspectorOf(page, "Marché du samedi");
  const how = inspector.getByRole("radiogroup", { name: "Comment" });
  const switched = answerCommand(page, {
    command: "switchForecastMarket",
    arguments: [MARCHE.id, "one_amount"],
    answer: MARCHE_AS_ONE_AMOUNT,
  });
  await how.getByRole("radio", { name: "Montant par marché" }).click();

  await expect(how.getByRole("radio", { name: "Montant par marché" })).toBeChecked();
  await expect(inspector).toContainText("ce que rapporte le stand");
  await expect(inspector.getByRole("textbox", { name: "Montant par marché" })).toHaveValue(
    "349,00",
  );
  const rate = inspector.getByRole("textbox", { name: "Coûts variables" });
  await expect(rate).toHaveValue("25");
  await expect(rate).toHaveAccessibleDescription("ceux du canal");
  const lines = inspector.locator(".forecast-market-lines .ui-line");
  await expect(lines.locator(".ui-line-label")).toHaveText([
    "Ventes",
    "Coûts variables" + `25${NBSP}%`,
    "Emplacement" + "frais du canal Marché",
  ]);
  await expect(lines.locator(".ui-line-value")).toHaveText([
    `349,00${NBSP}€`,
    `${MINUS}86,44${NBSP}€`,
    `${MINUS}30,00${NBSP}€`,
  ]);
  await expect(rowOf(page, "Marché du samedi")).toContainText(
    `4 par mois, 349,00${NBSP}€ par marché`,
  );
  await expect(inspector.locator(".forecast-market-pieces")).toHaveCount(0);
  expect(switched).toEqual([[MARCHE.id, "one_amount"]]);
  await keepScreen(page);

  const back = answerCommand(page, {
    command: "switchForecastMarket",
    arguments: [MARCHE.id, "product_by_product"],
    answer: MARCHE_BY_ITS_PIECES,
  });
  await how.getByRole("radio", { name: "Produit par produit" }).click();
  for (const [name, count] of [
    ["Tartelette citron meringuée", "24"],
    ["Financier noisette", "40"],
    ["Thé vert sencha", "30"],
    ["Limonade 33 cl", "20"],
  ] as const) {
    await expect(inspector.getByRole("textbox", { name: `Pièces de ${name}` })).toHaveValue(count);
  }
  await expect(rowOf(page, "Marché du samedi")).toContainText("4 par mois, 114 pièces par marché");
  expect(back).toEqual([[MARCHE.id, "product_by_product"]]);
  await checkScreen(page);
});

test("CPT-27.27 AC2: an amount typed alone sends no rate, the core keeping the exact rate its field shows to the unit; the rate's field left as it was writes nothing", async ({
  page,
}) => {
  await onTheMarket(page, "market-amount-typed");

  const inspector = inspectorOf(page, "Marché du samedi");
  answerCommand(page, {
    command: "switchForecastMarket",
    arguments: [MARCHE.id, "one_amount"],
    answer: MARCHE_AS_ONE_AMOUNT,
  });
  await inspector.getByRole("radio", { name: "Montant par marché" }).click();
  const rate = inspector.getByRole("textbox", { name: "Coûts variables" });
  await rate.focus();
  await rate.blur();

  const way = marketOf(MARCHE_AS_ONE_AMOUNT.sale);
  const typed = answerCommand(page, {
    command: "changeForecastSale",
    arguments: [
      MARCHE.id,
      {
        way: {
          kind: "by_market",
          pieces: way.pieces.map(({ id, product, quantity }) => ({ id, product, quantity })),
          oneAmount: { amount: "400", costRate: null },
          placement: way.placement,
          markets: [...way.markets],
        },
      },
    ],
    answer: MARCHE_AT_400,
  });
  const amount = inspector.getByRole("textbox", { name: "Montant par marché" });
  await amount.fill("400");
  await amount.blur();

  const lines = inspector.locator(".forecast-market-lines .ui-line");
  await expect(lines.locator(".ui-line-value")).toHaveText([
    `400,00${NBSP}€`,
    `${MINUS}99,07${NBSP}€`,
    `${MINUS}30,00${NBSP}€`,
  ]);
  await expect(rate).toHaveValue("25");
  expect(typed).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.27 AC3 AC5: Ajouter un produit lists the products of Marché not yet on the stall; 10 cafés crème add ten times their price to Ventes, and 0 takes them out", async ({
  page,
}) => {
  await onTheMarket(page, "market-add");

  const inspector = inspectorOf(page, "Marché du samedi");
  await inspector.getByRole("button", { name: "Ajouter un produit" }).click();
  const menu = page.getByRole("menu", { name: "Ajouter un produit" });
  await expect(menu.getByRole("menuitem")).toHaveText([
    /^Café crème/u,
    /^Chocolat chaud/u,
    /^Cookie chocolat noisette/u,
    /^Flan vanille/u,
    /^Matcha latte/u,
  ]);
  await checkScreen(page);
  await menu.getByRole("menuitem", { name: /^Café crème/u }).click();

  const cafe = inspector.getByRole("textbox", { name: "Pièces de Café crème" });
  await expect(cafe).toBeFocused();
  const added = answerCommand(page, {
    command: "changeForecastSale",
    arguments: [MARCHE.id, marketWith([...FOUR_PRODUCTS, { product: CAFE_CREME, quantity: "10" }])],
    answer: CAFE_ADDED,
  });
  await cafe.fill("10");
  await cafe.blur();

  const lines = inspector.locator(".forecast-market-lines .ui-line");
  await expect(lines.first()).toContainText("124 pièces");
  await expect(lines.first()).toContainText(`379,00${NBSP}€`);
  await expect(rowOf(page, "Marché du samedi")).toContainText("4 par mois, 124 pièces par marché");
  await expect(mainOf(page)).toContainText(`55 934${NBSP}€ prévus sur 2027`);
  expect(added).toHaveLength(1);

  const takenOut = answerCommand(page, {
    command: "changeForecastSale",
    arguments: [MARCHE.id, marketWith(FOUR_PRODUCTS)],
    answer: CAFE_TAKEN_OUT,
  });
  await cafe.fill("0");
  await cafe.blur();
  await expect(inspector.getByRole("textbox", { name: "Pièces de Café crème" })).toHaveCount(0);
  await expect(lines.first()).toContainText(`349,00${NBSP}€`);
  expect(takenOut).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.27 AC4 AC5: the brunch says its price, its people of each season, its formula with what it costs a person and the hours of a date, a date each month but January and its helper; 3 dates in July move the row and the toolbar", async ({
  page,
}) => {
  answerTheForecast(page);
  answerCommand(page, {
    command: "readForecastSale",
    arguments: [BRUNCH.id, null],
    answer: BRUNCH,
  });
  answerCommand(page, {
    command: "listRecipes",
    arguments: [EVERY_RECIPE, null, EVERY_PART],
    answer: RECIPES,
  });
  await openScreen(page, { screen: Screen.ForecastSales, state: "gathering" });
  await rowOf(page, "Brunch du dimanche").getByRole("button").click();

  const inspector = inspectorOf(page, "Brunch du dimanche");
  await expect(inspector).toContainText("Rendez-vous, canal Salon de thé");
  await expect(inspector).toContainText("Chaque datele prix par personne, les participants");
  await expect(inspector.getByRole("textbox", { name: "Prix" })).toHaveValue("25,00");
  await expect(inspector.getByRole("textbox", { name: "Hiver" })).toHaveValue("14");
  await expect(inspector.getByRole("textbox", { name: "Été" })).toHaveValue("26");
  await expect(inspector.getByRole("button", { name: "Formule : Formule brunch" })).toBeVisible();
  await expect(inspector).toContainText(`1,78${NBSP}€ par personne, 6 h de travail par date`);
  await expect(inspector.getByRole("textbox", { name: "Travail par date" })).toHaveValue("6");
  const dates = inspector.locator(".forecast-months").getByRole("textbox");
  for (const [at, count] of [
    "0",
    "1",
    "1",
    "1",
    "1",
    "1",
    "1",
    "1",
    "1",
    "1",
    "1",
    "1",
  ].entries()) {
    await expect(dates.nth(at)).toHaveValue(count);
  }
  await expect(inspector).toContainText("L'extraà chaque date");
  await expect(inspector.getByRole("textbox", { name: "Coût par date" })).toHaveValue("70,00");
  await expect(inspector).toContainText("une personne en salle, 5 h. Compté dans le personnel.");
  await keepScreen(page);

  await inspector.getByRole("button", { name: "Formule : Formule brunch" }).click();
  await expect(page.getByRole("menuitemradio", { name: "Formule brunch" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  nameTheScreen(page, { screen: Screen.ForecastSales, state: "gathering-formula" });
  await checkScreen(page);
  await page.keyboard.press("Escape");

  const way = gatheringOf(BRUNCH);
  const july = answerCommand(page, {
    command: "changeForecastSale",
    arguments: [
      BRUNCH.id,
      {
        way: {
          kind: "gathering",
          pricePerPerson: way.pricePerPerson,
          peopleInWinter: way.peopleInWinter,
          peopleInSummer: way.peopleInSummer,
          formulaId: way.formulaId,
          dates: ["0", "1", "1", "1", "1", "1", "3", "1", "1", "1", "1", "1"],
          hoursPerDate: way.hoursPerDate,
          helper: way.helper,
        },
      },
    ],
    answer: BRUNCH_JULY_3,
  });
  const inJuly = inspector.getByRole("textbox", { name: "juil" });
  await inJuly.fill("3");
  await inJuly.blur();
  await expect(rowOf(page, "Brunch du dimanche")).toContainText(`6 650${NBSP}€`);
  await expect(mainOf(page)).toContainText(`55 914${NBSP}€ prévus sur 2027`);
  await expect(inspector.getByRole("textbox", { name: "juil" })).toHaveValue("3");
  expect(july).toHaveLength(1);
  await checkScreen(page);
});
