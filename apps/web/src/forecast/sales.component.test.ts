import type { Page } from "@playwright/test";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { answerTheForecast } from "../testing/forecast-of-the-example.ts";
import {
  CALENDAR,
  GOUTERS,
  ON_THE_SALON,
  SALES,
  SALON,
  SPREAD_OF_2026,
  WINTER_AT_14,
  WINTER_BELOW_ZERO,
} from "../testing/sales-of-the-forecast.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: Ventes on the fictional example data of M4, its venue made not subject to VAT, as the
// core answers it on the set's today (src/testing/sales-of-the-forecast.ts).

const mainOf = (page: Page) => page.getByRole("main");
const salesOf = (page: Page) => mainOf(page).getByRole("list", { name: "Ce que tu penses vendre" });
const rowOf = (page: Page, name: string) =>
  salesOf(page).getByRole("listitem").filter({ hasText: name });
const inspectorOf = (page: Page, name: string) => page.getByRole("region", { name });

/** The salon's basket as the core holds it, given back with its winter visitors as typed. */
function salonWithWinter(typed: string) {
  if (SALON.way.kind !== "visitors_and_basket") {
    throw new Error("The salon is forecast by its visitors.");
  }
  return {
    way: {
      kind: "visitors_and_basket" as const,
      visitorsInWinter: typed,
      visitorsInSummer: SALON.way.visitorsInSummer,
      basket: SALON.way.basket.map(({ id, product, quantity }) => ({ id, product, quantity })),
    },
  };
}

test("CPT-27.11 AC1 AC5: Ventes says its turnover over 2027, the four sales with their badges, the salon selected with its visitors, its basket, its average and where it comes from", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, { screen: Screen.ForecastSales, state: "visitors" });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Ventes");
  await expect(main).toContainText("54 614 € prévus sur 2027");
  const rows = salesOf(page).getByRole("listitem");
  await expect(rows).toHaveCount(SALES.sales.length + 1);
  for (const [at, sale] of SALES.sales.entries()) {
    const row = rows.nth(at);
    await expect(row).toContainText(sale.name);
    await expect(row).toContainText(sale.subtitle);
    await expect(row.locator(".ui-tag")).toHaveText(sale.tag);
    await expect(row.locator(".ui-tag")).toHaveAttribute("data-tone", "outline");
    await expect(row).toContainText(sale.turnover);
  }
  await expect(rows.last()).toHaveText("Ajouter une vente");
  await expect(rowOf(page, "Salon de thé").getByRole("button")).toHaveAttribute(
    "aria-current",
    "true",
  );

  const inspector = inspectorOf(page, "Salon de thé");
  await expect(inspector).toContainText("Fréquentation × panier moyen");
  await expect(inspector.getByRole("textbox", { name: "Hiver" })).toHaveValue("12");
  await expect(inspector.getByRole("textbox", { name: "Été" })).toHaveValue("18");
  await expect(inspector).toContainText("3 762 clients sur les 251 jours ouverts de l'année.");
  await expect(inspector.locator(".ui-line-label")).toHaveText([
    "1 Thé vert sencha" + "coût 0,18 €",
    "0,5 Tartelette citron meringuée" + "coût 0,42 €",
    "Panier moyen" + "coût 0,60 €, 4 min de travail",
  ]);
  await expect(inspector.locator(".ui-line-value")).toHaveText(["4,50 €", "3,45 €", "7,95 €"]);
  await expect(inspector.getByRole("button", { name: "Changer le panier" })).toBeVisible();
  await expect(inspector.getByRole("button", { name: "Source : Sondage" })).toBeVisible();
  await expect(inspector.getByRole("textbox", { name: "Note" })).toHaveValue(SALON.note ?? "");
  await expect(main).not.toContainText("hors taxes");
  await keepScreen(page);
});

test("CPT-27.11 AC2: the salon's winter visitors typed 14 and left are written, the row and the toolbar say the core's new turnover; -1 is refused on the field and nothing is written", async ({
  page,
}) => {
  answerTheForecast(page);
  await openScreen(page, { screen: Screen.ForecastSales, state: "winter" });

  const changed = answerCommand(page, {
    command: "changeForecastSale",
    arguments: [SALON.id, salonWithWinter("14")],
    answer: WINTER_AT_14,
  });
  const inspector = inspectorOf(page, "Salon de thé");
  const winter = inspector.getByRole("textbox", { name: "Hiver" });
  await winter.fill("14");
  await winter.blur();

  await expect(rowOf(page, "Salon de thé")).toContainText("31 911 €");
  await expect(mainOf(page)).toContainText("56 617 € prévus sur 2027");
  await expect(inspector).toContainText("4 014 clients sur les 251 jours ouverts de l'année.");
  expect(changed).toHaveLength(1);

  const refused = failCommand(page, {
    command: "changeForecastSale",
    arguments: [SALON.id, salonWithWinter("-1")],
    refusal: WINTER_BELOW_ZERO,
  });
  await winter.fill("-1");
  await winter.blur();
  await expect(inspector.getByRole("textbox", { name: "Hiver" })).toHaveAccessibleDescription(
    "Écris une valeur de 0 ou plus.",
  );
  await expect(winter).toHaveValue("-1");
  await expect(rowOf(page, "Salon de thé")).toContainText("31 911 €");
  expect(refused).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.11 AC3 AC5: the goûters give their amount of 2027 and that of 2026 pour mémoire, their twelve shares and their cost; Reprendre 2026 gives them the spread of 2026", async ({
  page,
}) => {
  answerTheForecast(page);
  answerCommand(page, {
    command: "readForecastSale",
    arguments: [GOUTERS.id, null],
    answer: GOUTERS,
  });
  await openScreen(page, { screen: Screen.ForecastSales, state: "amount" });

  await rowOf(page, "Goûters d'entreprise").getByRole("button").click();
  const inspector = inspectorOf(page, "Goûters d'entreprise");
  await expect(inspector).toContainText("Montant sur l'année, canal Salon de thé");
  await expect(inspector.getByRole("textbox", { name: "2027" })).toHaveValue("4 000,00");
  await expect(inspector.getByRole("textbox", { name: "2026, pour mémoire" })).toHaveValue(
    "3 800,00",
  );
  const months = inspector.locator(".forecast-months").getByRole("textbox");
  await expect(months).toHaveCount(12);
  for (const [at, month] of CALENDAR.months.entries()) {
    await expect(months.nth(at)).toHaveAccessibleName(month.label);
  }
  await expect(inspector).toContainText("total 100 %");
  const costs = inspector.locator(".ui-line");
  await expect(costs.locator(".ui-line-label")).toHaveText([
    "Coûts variables" + "d'après les produits du canal Salon de thé",
    "Travail" + "pour 100 € vendus",
  ]);
  await expect(costs.locator(".ui-line-value")).toHaveText(["13 %", "1 h"]);
  await keepScreen(page);

  const taken = answerCommand(page, {
    command: "takeLastYearSpread",
    arguments: [GOUTERS.id],
    answer: SPREAD_OF_2026,
  });
  await inspector.getByRole("button", { name: "Reprendre 2026" }).click();
  const shares = ["0", "4", "4", "5", "8", "10", "15", "13", "12", "9", "8", "12"];
  for (const [at, share] of shares.entries()) {
    await expect(months.nth(at)).toHaveValue(share);
  }
  expect(taken).toEqual([[GOUTERS.id]]);
  await checkScreen(page);
});

test("CPT-27.11 AC5: Changer le panier opens the products of the salon, the tea and the tart with their quantities; Renommer opens the name of the sale", async ({
  page,
}) => {
  answerTheForecast(page);
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [SALON.channelId, { labour: true, energy: true, workshop: true }],
    answer: ON_THE_SALON,
  });
  await openScreen(page, { screen: Screen.ForecastSales, state: "basket" });

  const inspector = inspectorOf(page, "Salon de thé");
  await inspector.getByRole("button", { name: "Changer le panier" }).click();
  const basket = page.getByRole("dialog", { name: "Le panier type de Salon de thé" });
  const products = basket.getByRole("list", { name: "Produits du canal" }).getByRole("listitem");
  await expect(products).toHaveCount(ON_THE_SALON.products.length);
  await expect(basket.getByRole("textbox", { name: "Quantité de Thé vert sencha" })).toHaveValue(
    "1",
  );
  await expect(
    basket.getByRole("textbox", { name: "Quantité de Tartelette citron meringuée" }),
  ).toHaveValue("0,5");
  await expect(basket.getByRole("textbox", { name: "Quantité de Café crème" })).toHaveValue("");
  await checkScreen(page);
  await basket.getByRole("button", { name: "Annuler" }).click();
  await expect(basket).toBeHidden();

  await inspector.getByRole("button", { name: "Actions de Salon de thé" }).click();
  await page.getByRole("menuitem", { name: "Renommer" }).click();
  const rename = page.getByRole("dialog", { name: "Renommer Salon de thé" });
  await expect(rename.getByRole("textbox", { name: "Nom" })).toHaveValue("Salon de thé");
  await checkScreen(page);
  await rename.getByRole("button", { name: "Annuler" }).click();
  await expect(rename).toBeHidden();
  await checkScreen(page);
});
