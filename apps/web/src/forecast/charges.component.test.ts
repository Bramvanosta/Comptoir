import type { Page } from "@playwright/test";
import { Path } from "../routes/paths.ts";
import {
  ASSURANCES,
  ASSURANCES_BACK,
  ASSURANCES_DELETED,
  CHARGES,
  CHARGES_ON_THE_RESULT,
  CHARGES_RATE_22,
  CHARGES_WITH_VAT,
  KEPT_REFUSED,
  LOYER,
  LOYER_CHANGED_AGAIN,
  LOYER_WITH_VAT,
  LOYER_WITHOUT_CHANGE,
  RENFORT,
  STARTED_ON_THE_RESULT,
  STARTED_RATE_22,
  STARTED_WITH_VAT,
  SUMMARY_ON_THE_RESULT,
} from "../testing/charges-of-the-forecast.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { answerTheForecast } from "../testing/forecast-of-the-example.ts";
import { BRUNCH, CALENDAR, RECIPES, SALES } from "../testing/sales-of-the-forecast.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  nameTheScreen,
  openScreen,
  Screen,
  test,
} from "../testing/stage.ts";

// Examples: Charges on the fictional example data of M4, its venue made not subject to VAT but
// where said, as the core answers it on the set's today (src/testing/charges-of-the-forecast.ts).

const NBSP = "\u00a0";
const NNBSP = "\u202f";

const EVERY_PART = { labour: true, energy: true, workshop: true };
const EVERY_RECIPE = { search: "", toLookAt: false, categoryId: null };

const mainOf = (page: Page) => page.getByRole("main");
const tableOf = (page: Page, name: string) => mainOf(page).getByRole("table", { name });
const rowOf = (page: Page, table: string, title: string) =>
  tableOf(page, table)
    .getByRole("row")
    .filter({ has: page.locator(".ui-row-text b", { hasText: title }) });
const inspectorOf = (page: Page, name: string) => page.getByRole("region", { name });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** Charges as the core answers it: its charges, its calendar, its settings and the rent's inspector. */
function answerTheCharges(page: Page): void {
  answerTheForecast(page);
  answerCommand(page, { command: "listForecastCharges", arguments: [null], answer: CHARGES });
  answerCommand(page, { command: "readCalendar", arguments: [null], answer: CALENDAR });
  answerCommand(page, {
    command: "readForecastCharge",
    arguments: [LOYER.id, null],
    answer: LOYER,
  });
}

test("CPT-27.28 AC1 AC5: Charges says 16 665 € a year start aside, the five charges of each month as the core answers them, the electricity in the warn tone, and the rent selected", async ({
  page,
}) => {
  answerTheCharges(page);
  await openScreen(page, { screen: Screen.Forecast, state: "charges", path: Path.ForecastCharges });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Charges");
  await expect(main).toContainText(`16${NNBSP}665${NBSP}€ par an, hors démarrage`);
  await expect(main).toContainText("Chaque moiscelles de l'établissement");
  const titles = tableOf(page, "Chaque mois").locator(".ui-row-text b");
  await expect(titles).toHaveText(CHARGES.eachMonth.rows.map(({ title }) => title));
  await expect(tableOf(page, "Chaque mois").getByRole("columnheader")).toHaveText([
    "Charge",
    "Fourchette",
    "Retenu",
    "Note",
  ]);
  const electricity = rowOf(page, "Chaque mois", "Électricité et eau");
  await expect(electricity).toContainText("120 à 240");
  await expect(electricity.locator(".forecast-charge-value")).toHaveText(`180${NBSP}€`);
  await expect(electricity.locator(".forecast-charge-value")).toHaveAttribute("data-tone", "warn");
  await expect(electricity).toContainText("D'après un local voisin");
  const rent = rowOf(page, "Chaque mois", "Loyer");
  await expect(rent).toHaveAttribute("aria-current", "true");
  await expect(rent).toContainText(`contrat, 450${NBSP}€ dès janv. 2029`);
  for (const part of ["eachYear", "you", "staff", "sharesOfSales", "start"] as const) {
    const section = CHARGES[part];
    await expect(tableOf(page, section.title).locator(".ui-row-text b")).toHaveText(
      section.rows.map(({ title }) => title),
    );
  }
  await expect(inspectorOf(page, "Loyer")).toContainText("Charge de chaque mois");
  await expect(main).not.toContainText("hors taxes");
  // As the mockup draws it, the amount kept of the rent focused.
  await inspectorOf(page, "Loyer").getByRole("textbox", { name: "Retenu" }).focus();
  await keepScreen(page);
});

test("CPT-27.28 AC2 AC5: the rent's inspector gives 400, 400, 400 and Contrat, its change of janv. 2029 at 450 €; removed with its trash button, then added again with Ajouter un changement; -1 kept is refused on its field", async ({
  page,
}) => {
  answerTheCharges(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "charges-change",
    path: Path.ForecastCharges,
  });

  const rent = inspectorOf(page, "Loyer");
  for (const name of ["Basse", "Haute", "Retenu"]) {
    await expect(rent.getByRole("textbox", { name })).toHaveValue("400,00");
  }
  await expect(rent.getByRole("button", { name: `Source${NNBSP}: Contrat` })).toBeVisible();
  await expect(rent.getByRole("textbox", { name: "À partir de" })).toHaveValue("janv. 2029");
  await expect(rent.getByRole("textbox", { name: "Montant" })).toHaveValue("450,00");
  await expect(rent).toContainText(`400${NBSP}€ jusque-là.`);

  const removed = answerCommand(page, {
    command: "removeChargeChange",
    arguments: [LOYER.id, "d6000000-0000-4000-8000-000000000001"],
    answer: LOYER_WITHOUT_CHANGE,
  });
  await rent.getByRole("button", { name: "Retirer le changement de janv. 2029" }).click();
  await expect(rowOf(page, "Chaque mois", "Loyer").locator(".ui-row-text small")).toHaveText(
    "contrat",
  );
  await expect(rent.getByRole("textbox", { name: "À partir de" })).toHaveCount(0);
  expect(removed).toHaveLength(1);

  const added = answerCommand(page, {
    command: "addChargeChange",
    arguments: [LOYER.id, { from: "2029-01", amount: "450" }],
    answer: LOYER_CHANGED_AGAIN,
  });
  await rent.getByRole("button", { name: "Ajouter un changement" }).click();
  await rent.getByRole("button", { name: `À partir de${NNBSP}: janv. 2028` }).click();
  await checkScreen(page);
  await page.getByRole("menu").getByRole("menuitemradio", { name: "janv. 2029" }).click();
  await rent.getByRole("textbox", { name: "Montant" }).fill("450");
  await rent.getByRole("textbox", { name: "Montant" }).blur();
  await expect(rowOf(page, "Chaque mois", "Loyer").locator(".ui-row-text small")).toHaveText(
    `contrat, 450${NBSP}€ dès janv. 2029`,
  );
  await expect(rent.getByRole("textbox", { name: "À partir de" })).toHaveValue("janv. 2029");
  expect(added).toHaveLength(1);

  const refused = failCommand(page, {
    command: "changeForecastCharge",
    arguments: [
      LOYER.id,
      { kind: { kind: "each_month", low: "400,00", kept: "-1", high: "400,00" } },
    ],
    refusal: KEPT_REFUSED,
  });
  const kept = rent.getByRole("textbox", { name: "Retenu" });
  await kept.fill("-1");
  await kept.blur();
  await expect(kept).toHaveAccessibleDescription("Écris une valeur de 0 ou plus.");
  await expect(kept).toHaveValue("-1");
  expect(refused).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-27.28 AC3 AC5: Toi says 13 %, the pay drawn from February 2027 and 115 h; the rate typed 22 and its base the result, Synthèse says 19 737 € left in the year", async ({
  page,
}) => {
  answerTheCharges(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "charges-you",
    path: `${Path.ForecastCharges}?partie=toi`,
  });

  const you = tableOf(page, "Toi");
  await expect(rowOf(page, "Toi", "Cotisations")).toContainText(`13${NBSP}%`);
  await expect(rowOf(page, "Toi", "Cotisations")).toHaveAttribute("aria-current", "true");
  await expect(rowOf(page, "Toi", "Rémunération visée")).toContainText(
    "net par mois, prélevée dès février 2027",
  );
  await expect(rowOf(page, "Toi", "Rémunération visée")).toContainText(`1${NNBSP}800${NBSP}€`);
  await expect(rowOf(page, "Toi", "Ton temps")).toContainText("115 h");
  await expect(you).toBeInViewport();
  const inspector = inspectorOf(page, "Toi");
  const rate = inspector.getByRole("textbox", { name: "Taux" });
  await expect(rate).toHaveValue("13");
  await expect(inspector.getByRole("textbox", { name: "Net par mois" })).toHaveValue(
    `1${NNBSP}800,00`,
  );

  const toTheRate = answerCommand(page, {
    command: "changeForecast",
    arguments: [{ contributionRate: "22" }],
    answer: STARTED_RATE_22,
  });
  answerCommand(page, {
    command: "listForecastCharges",
    arguments: [null],
    answer: CHARGES_RATE_22,
  });
  answerCommand(page, { command: "readForecast", arguments: [null], answer: STARTED_RATE_22 });
  await rate.fill("22");
  await rate.blur();
  await expect(rowOf(page, "Toi", "Cotisations")).toContainText(`22${NBSP}%`);
  expect(toTheRate).toHaveLength(1);

  const onTheResult = answerCommand(page, {
    command: "changeForecast",
    arguments: [{ contributionBase: "result" }],
    answer: STARTED_ON_THE_RESULT,
  });
  answerCommand(page, {
    command: "listForecastCharges",
    arguments: [null],
    answer: CHARGES_ON_THE_RESULT,
  });
  answerCommand(page, {
    command: "readForecast",
    arguments: [null],
    answer: STARTED_ON_THE_RESULT,
  });
  await inspector.getByRole("button", { name: `Sur${NNBSP}: Le chiffre d'affaires` }).click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "Le résultat" }).click();
  await expect(rowOf(page, "Toi", "Cotisations")).toContainText("sur le résultat");
  expect(onTheResult).toHaveLength(1);
  await keepScreen(page);

  answerCommand(page, {
    command: "readForecastSummary",
    arguments: [null],
    answer: SUMMARY_ON_THE_RESULT,
  });
  await page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link", { name: "Synthèse" })
    .click();
  nameTheScreen(page, { screen: Screen.Forecast, state: "charges-summary" });
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Synthèse 2027");
  await expect(mainOf(page)).toContainText(`1${NNBSP}645${NBSP}€ par mois en moyenne`);
  await expect(mainOf(page)).toContainText(`19${NNBSP}737${NBSP}€`);
  await checkScreen(page);
});

test("CPT-27.28 AC4 AC5: the summer help says 17,50 € an hour, 65 h in July and August, 130 h and 2 275 € in the year; the brunch's helper opens Brunch du dimanche on Ventes", async ({
  page,
}) => {
  answerTheCharges(page);
  answerCommand(page, {
    command: "readStaffMember",
    arguments: [RENFORT.id, null],
    answer: RENFORT,
  });
  await openScreen(page, { screen: Screen.Forecast, state: "charges", path: Path.ForecastCharges });

  await rowOf(page, "Le personnel", "Renfort d'été").click();
  nameTheScreen(page, { screen: Screen.Forecast, state: "charges-staff" });
  const help = inspectorOf(page, "Renfort d'été");
  await expect(help).toContainText("Personnel, à l'heure");
  await expect(help).toContainText("Le coûtcotisations comprises");
  await expect(help.getByRole("textbox", { name: "De l'heure" })).toHaveValue("17,50");
  await expect(help.getByRole("button", { name: `Source${NNBSP}: Estimé` })).toBeVisible();
  const hours = help.locator(".forecast-months").getByRole("textbox");
  for (const [at, value] of RENFORT.hours.entries()) {
    await expect(hours.nth(at)).toHaveValue(value);
  }
  await expect(help.getByRole("textbox", { name: "juil" })).toHaveValue("65");
  await expect(help.getByRole("textbox", { name: "août" })).toHaveValue("65");
  await expect(help).toContainText(`Sur l'année130 h2${NNBSP}275${NBSP}€`);
  await expect(rowOf(page, "Le personnel", "Renfort d'été")).toContainText(
    `17,50${NBSP}€ de l'heure`,
  );
  // As the mockup draws it: the page lower, "Toi" on top, the hours of July focused.
  await tableOf(page, "Toi").evaluate((table) =>
    table.closest("section")?.scrollIntoView({ block: "start" }),
  );
  await help.getByRole("textbox", { name: "juil" }).focus();
  await keepScreen(page);

  answerCommand(page, { command: "listForecastSales", arguments: [null], answer: SALES });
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
  await rowOf(page, "Le personnel", "Extra du brunch").click();
  nameTheScreen(page, { screen: Screen.Forecast, state: "charges-helper" });
  await expect(page).toHaveURL(
    /\/previsionnel\/ventes\?vente=d2000000-0000-4000-8000-000000000003$/u,
  );
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Ventes");
  await expect(inspectorOf(page, "Brunch du dimanche")).toContainText(
    "Rendez-vous, canal Salon de thé",
  );
  await checkScreen(page);
});

test("CPT-27.28 AC4 AC5: the insurance deleted from its menu comes back from the banner's Annuler, last of its section", async ({
  page,
}) => {
  answerTheCharges(page);
  answerCommand(page, {
    command: "readForecastCharge",
    arguments: [ASSURANCES.id, null],
    answer: ASSURANCES,
  });
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "charges-deleted",
    path: Path.ForecastCharges,
  });

  await rowOf(page, "Chaque mois", "Assurances").click();
  const insurance = inspectorOf(page, "Assurances");
  await expect(insurance.getByRole("textbox", { name: "Retenu" })).toHaveValue("170,00");
  const deleted = answerCommand(page, {
    command: "deleteForecastCharge",
    arguments: [ASSURANCES.id],
    answer: ASSURANCES_DELETED,
  });
  answerCommand(page, {
    command: "listForecastCharges",
    arguments: [null],
    answer: ASSURANCES_DELETED,
  });
  await insurance.getByRole("button", { name: "Actions de Assurances" }).click();
  await page.getByRole("menuitem", { name: "Supprimer" }).click();
  await expect(rowOf(page, "Chaque mois", "Assurances")).toHaveCount(0);
  await expect(rowOf(page, "Chaque mois", "Loyer")).toHaveAttribute("aria-current", "true");
  await expect(banner(page)).toContainText(`Charge supprimée${NNBSP}: Assurances.`);
  expect(deleted).toHaveLength(1);
  await checkScreen(page);

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "forecast_charge", id: ASSURANCES.id }],
    answer: null,
  });
  answerCommand(page, {
    command: "listForecastCharges",
    arguments: [null],
    answer: ASSURANCES_BACK,
  });
  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(tableOf(page, "Chaque mois").locator(".ui-row-text b")).toHaveText([
    "Loyer",
    "Électricité et eau",
    "Comptable, caisse, banque",
    "Autres charges",
    "Assurances",
  ]);
  expect(undone).toHaveLength(1);
});

test("CPT-27.28 AC4 AC5: at the venue subject to VAT, the rent's inspector shows TVA 20 % and Toi the rate of the purchases and the period of payment", async ({
  page,
}) => {
  answerTheForecast(page);
  answerCommand(page, { command: "readForecast", arguments: [null], answer: STARTED_WITH_VAT });
  answerCommand(page, {
    command: "listForecastCharges",
    arguments: [null],
    answer: CHARGES_WITH_VAT,
  });
  answerCommand(page, { command: "readCalendar", arguments: [null], answer: CALENDAR });
  answerCommand(page, {
    command: "readForecastCharge",
    arguments: [LOYER_WITH_VAT.id, null],
    answer: LOYER_WITH_VAT,
  });
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "charges-vat",
    path: Path.ForecastCharges,
  });

  const vat = inspectorOf(page, "Loyer").getByRole("textbox", { name: "TVA" });
  await expect(vat).toHaveValue("20");
  await expect(rowOf(page, "Toi", "TVA des achats")).toContainText(`5,5${NBSP}%`);
  await expect(rowOf(page, "Toi", "Paiement de la TVA")).toContainText("chaque mois");
  await checkScreen(page);

  await rowOf(page, "Toi", "TVA des achats").click();
  const you = inspectorOf(page, "Toi");
  await expect(you.getByRole("textbox", { name: "TVA des achats" })).toHaveValue("5,5");
  await expect(
    you.getByRole("button", { name: `Paiement de la TVA${NNBSP}: Chaque mois` }),
  ).toBeVisible();
  await expect(rowOf(page, "Toi", "TVA des achats")).toHaveAttribute("aria-current", "true");
  await keepScreen(page);
});
