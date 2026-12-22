import type { Page } from "@playwright/test";
import { answerCommand } from "../testing/command-answers.ts";
import { answerTheForecast } from "../testing/forecast-of-the-example.ts";
import {
  CHANNELS,
  FETES_ADDED,
  GOUTER_ADDED,
  MARCHE,
  MARCHE_BACK,
  MARCHE_DELETED,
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

// Examples: "Ajouter une vente" on the fictional example data of M4, its venue made not subject to
// VAT, as the core answers it on the set's today (src/testing/sales-of-the-forecast.ts): a goûter
// for children, the market deleted and brought back, then the orders of the holidays, whose cost
// leaves a price out (CPT-27.9).

const EVERY_PART = { labour: true, energy: true, workshop: true };
const EVERY_RECIPE = { search: "", toLookAt: false, categoryId: null };
const SALON_DE_THE = "97000000-0000-4000-8000-000000000001";
const COMMANDE = "97000000-0000-4000-8000-000000000002";
const FORMULE_BRUNCH = "60000000-0000-4000-8000-000000000015";

const mainOf = (page: Page) => page.getByRole("main");
const rowsOf = (page: Page) =>
  mainOf(page).getByRole("list", { name: "Ce que tu penses vendre" }).getByRole("listitem");
const rowOf = (page: Page, name: string) => rowsOf(page).filter({ hasText: name });
const sheetOf = (page: Page) => page.getByRole("dialog", { name: "Ajouter une vente" });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** What the sheet reads as it opens: the channels and the recipes a formula may be. */
function answerTheChoices(page: Page): void {
  answerCommand(page, { command: "listChannels", arguments: [], answer: CHANNELS });
  answerCommand(page, {
    command: "listRecipes",
    arguments: [EVERY_RECIPE, null, EVERY_PART],
    answer: RECIPES,
  });
}

test("CPT-27.11 AC4 AC5: Ajouter une vente adds Goûter des enfants as a Rendez-vous on the salon, listed and selected; the market deleted from its menu comes back from its banner; Commandes de fêtes says Coût incomplet", async ({
  page,
}) => {
  answerTheForecast(page);
  answerTheChoices(page);
  await openScreen(page, { screen: Screen.ForecastSales, state: "new" });

  await rowsOf(page).last().getByRole("button", { name: "Ajouter une vente" }).click();
  const sheet = sheetOf(page);
  await expect(sheet).toContainText("Elle se prévoit comme elle se vend.");
  await expect(sheet.getByRole("textbox", { name: "Nom" })).toBeFocused();
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Goûter des enfants");
  await expect(sheet.getByRole("button", { name: "Canal : Salon de thé" })).toBeVisible();
  const ways = sheet.getByRole("radiogroup", { name: "Comment elle se prévoit" });
  await expect(ways.getByRole("radio")).toHaveText([
    "Fréquentation × panier" + "des clients par jour, un panier type",
    "Par marché" + "produit par produit, ou un montant par marché",
    "Rendez-vous" + "des dates, des participants, un prix",
    "Montant sur l'année" + "réparti par mois",
  ]);
  await ways.getByRole("radio", { name: /^Rendez-vous/u }).click();
  await expect(ways.getByRole("radio", { name: /^Rendez-vous/u })).toBeChecked();
  await sheet.getByRole("button", { name: /^Formule :/u }).click();
  await page.getByRole("menuitemradio", { name: "Formule brunch" }).click();
  await sheet.getByRole("textbox", { name: "Prix par personne" }).fill("8,00");
  await sheet.getByRole("textbox", { name: "Dates par mois" }).fill("2");
  await sheet.getByRole("textbox", { name: "Participants" }).fill("10");
  await keepScreen(page);

  const added = answerCommand(page, {
    command: "addForecastSale",
    arguments: [
      {
        name: "Goûter des enfants",
        channelId: SALON_DE_THE,
        way: {
          kind: "gathering",
          pricePerPerson: "8,00",
          peopleInWinter: "10",
          peopleInSummer: "10",
          formulaId: FORMULE_BRUNCH,
          dates: ["0", "2", "2", "2", "2", "2", "2", "2", "2", "2", "2", "2"],
          hoursPerDate: "0",
          helper: null,
        },
        source: "to_estimate",
        note: null,
        lastYear: null,
      },
    ],
    answer: GOUTER_ADDED,
  });
  answerCommand(page, {
    command: "readForecastSale",
    arguments: [GOUTER_ADDED.sale.id, null],
    answer: GOUTER_ADDED.sale,
  });
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await expect(sheet).toBeHidden();
  expect(added).toHaveLength(1);
  await expect(rowOf(page, "Goûter des enfants")).toContainText("1 760 €");
  await expect(rowOf(page, "Goûter des enfants").getByRole("button")).toHaveAttribute(
    "aria-current",
    "true",
  );
  await expect(page.getByRole("region", { name: "Goûter des enfants" })).toContainText(
    "Rendez-vous, canal Salon de thé",
  );
  await expect(mainOf(page)).toContainText("56 374 € prévus sur 2027");

  // The market, deleted from its menu, then brought back from its banner.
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
  await rowOf(page, "Marché du samedi").getByRole("button").click();
  const market = page.getByRole("region", { name: "Marché du samedi" });
  const deleted = answerCommand(page, {
    command: "deleteForecastSale",
    arguments: [MARCHE.id],
    answer: MARCHE_DELETED,
  });
  answerCommand(page, { command: "listForecastSales", arguments: [null], answer: MARCHE_DELETED });
  await market.getByRole("button", { name: "Actions de Marché du samedi" }).click();
  await page.getByRole("menuitem", { name: "Supprimer" }).click();
  await expect(rowOf(page, "Marché du samedi")).toHaveCount(0);
  await expect(rowsOf(page).first().getByRole("button")).toHaveAttribute("aria-current", "true");
  expect(deleted).toHaveLength(1);
  await expect(banner(page)).toContainText("Vente supprimée : Marché du samedi.");

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "forecast_sale", id: MARCHE.id }],
    answer: null,
  });
  answerCommand(page, { command: "listForecastSales", arguments: [null], answer: MARCHE_BACK });
  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(rowsOf(page)).toHaveText([
    /^Salon de thé/u,
    /^Brunch du dimanche/u,
    /^Goûters d'entreprise/u,
    /^Goûter des enfants/u,
    /^Marché du samedi/u,
    "Ajouter une vente",
  ]);
  expect(undone).toHaveLength(1);

  // The orders of the holidays, an amount over the year whose cost leaves a price out.
  await rowsOf(page).last().getByRole("button", { name: "Ajouter une vente" }).click();
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Commandes de fêtes");
  await sheet.getByRole("button", { name: "Canal : Salon de thé" }).click();
  await page.getByRole("menuitemradio", { name: "Commande" }).click();
  await ways.getByRole("radio", { name: /^Montant sur l'année/u }).click();
  await sheet.getByRole("textbox", { name: "Sur l'année" }).fill("3600");
  const shares = ["0", "4", "6", "14", "14", "8", "4", "2", "4", "6", "8", "30"];
  const months = sheet.locator(".forecast-months").getByRole("textbox");
  for (const [at, share] of shares.entries()) {
    await months.nth(at).fill(share);
  }
  const fetes = answerCommand(page, {
    command: "addForecastSale",
    arguments: [
      {
        name: "Commandes de fêtes",
        channelId: COMMANDE,
        way: {
          kind: "amount_over_the_year",
          amount: "3600",
          shares,
          hoursPer100Euros: "0",
          lastYearShares: null,
        },
        source: "to_estimate",
        note: null,
        lastYear: null,
      },
    ],
    answer: FETES_ADDED,
  });
  answerCommand(page, {
    command: "readForecastSale",
    arguments: [FETES_ADDED.sale.id, null],
    answer: FETES_ADDED.sale,
  });
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await expect(sheet).toBeHidden();
  expect(fetes).toHaveLength(1);
  const tag = rowOf(page, "Commandes de fêtes").locator(".ui-tag");
  await expect(tag).toHaveText("Coût incomplet");
  await expect(tag).toHaveAttribute("data-tone", "warn");

  const inspector = page.getByRole("region", { name: "Commandes de fêtes" });
  await expect(inspector).toContainText("incomplet");
  await expect(inspector.locator(".ui-line-label")).toContainText([
    "Coûts variables",
    "Purée de framboise",
    "Four à sole",
  ]);
  await expect(inspector.getByRole("button", { name: /^Donner un prix/u })).toHaveCount(1);
  nameTheScreen(page, { screen: Screen.ForecastSales, state: "incomplete" });
  await keepScreen(page);
  await checkScreen(page);
});
