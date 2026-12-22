import type { Page } from "@playwright/test";
import { Path } from "../routes/paths.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { answerTheForecast } from "../testing/forecast-of-the-example.ts";
import {
  DEPRECIATION_REFUSED,
  FOUR_ADDED,
  INVESTMENTS,
  INVESTMENTS_WITH_VAT,
  KEPT_REFUSED,
  MACHINE,
  MACHINE_IN_MOBILIER,
  MACHINE_IN_VAISSELLE,
  MACHINE_KEPT_3000,
  MACHINE_NOT_DEPRECIATED,
  MACHINE_WITH_VAT,
  PEINTURE,
  PEINTURE_WITH_VAT,
  SUMMARY_NOT_DEPRECIATED,
  VITRINE,
  VITRINE_BACK,
  VITRINE_DELETED,
} from "../testing/investments-of-the-forecast.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  nameTheScreen,
  openScreen,
  Screen,
  test,
} from "../testing/stage.ts";

// Examples: Investissements on the fictional example data of M4, its venue made not subject to VAT
// but where said, as the core answers it on the set's today (src/testing/investments-of-the-forecast.ts).

const NBSP = " ";
const NNBSP = " ";
const TABLE = "Ce que tu achètes";
const MACHINE_NAME = "Machine à café, d'occasion";

const mainOf = (page: Page) => page.getByRole("main");
const tableOf = (page: Page) => mainOf(page).getByRole("table", { name: TABLE });
const rowOf = (page: Page, title: string) =>
  tableOf(page)
    .getByRole("row")
    .filter({ has: page.locator(".ui-row-text b", { hasText: title }) });
const inspectorOf = (page: Page, name: string) => page.getByRole("region", { name });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** Investissements as the core answers it: the investments and the inspectors of the first and of the machine. */
function answerTheInvestments(page: Page): void {
  answerTheForecast(page);
  answerCommand(page, { command: "listInvestments", arguments: [null], answer: INVESTMENTS });
  answerCommand(page, {
    command: "readInvestment",
    arguments: [PEINTURE.id, null],
    answer: PEINTURE,
  });
  answerCommand(page, {
    command: "readInvestment",
    arguments: [MACHINE.id, null],
    answer: MACHINE,
  });
}

/** The machine selected, as `Previsionnel-investissements` draws it. */
async function selectTheMachine(page: Page): Promise<void> {
  await expect(rowOf(page, "Peinture et électricité")).toHaveAttribute("aria-current", "true");
  await rowOf(page, MACHINE_NAME).click();
  await expect(rowOf(page, MACHINE_NAME)).toHaveAttribute("aria-current", "true");
  await expect(
    inspectorOf(page, MACHINE_NAME).getByRole("textbox", { name: "Retenu" }),
  ).toHaveValue(`2${NNBSP}400,00`);
}

test("CPT-27.13 AC1 AC5: Investissements says 12 500 € kept between 7 250 € and 20 800 €, the nine investments as the core answers them, the dry display case in the warn tone, and the coffee machine selected says 480 € a year", async ({
  page,
}) => {
  answerTheInvestments(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "investments",
    path: Path.ForecastInvestments,
  });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Investissements");
  await expect(main).toContainText(
    `12${NNBSP}500${NBSP}€ retenus, entre 7${NNBSP}250${NBSP}€ et 20${NNBSP}800${NBSP}€`,
  );
  await expect(main).toContainText("Ce que tu achètes9 postes, 1 à estimer");
  await expect(tableOf(page).getByRole("columnheader")).toHaveText([
    "Poste",
    "Fourchette",
    "Retenu",
    "Amorti",
  ]);
  await expect(tableOf(page).locator(".ui-row-text b")).toHaveText(
    INVESTMENTS.rows.map(({ title }) => title),
  );
  const dryCase = rowOf(page, "Vitrine sèche");
  await expect(dryCase).toContainText("Matériel, à estimer");
  await expect(dryCase).toContainText(`150 à 600${NBSP}€`);
  await expect(dryCase.locator(".forecast-charge-value")).toHaveText(`400${NBSP}€`);
  await expect(dryCase.locator(".forecast-charge-value")).toHaveAttribute("data-tone", "warn");
  await expect(rowOf(page, "Peinture et électricité")).toContainText("10 ans");

  await selectTheMachine(page);
  const machine = inspectorOf(page, MACHINE_NAME);
  await expect(machine).toContainText("Matériel");
  await expect(machine.getByRole("textbox", { name: "Basse" })).toHaveValue(`1${NNBSP}500,00`);
  await expect(machine.getByRole("textbox", { name: "Haute" })).toHaveValue(`4${NNBSP}500,00`);
  await expect(machine.getByRole("button", { name: `Source${NNBSP}: Devis` })).toBeVisible();
  await expect(machine.getByRole("textbox", { name: "Sur" })).toHaveValue("5");
  await expect(machine.getByRole("status", { name: "Par an" })).toHaveText(`480${NBSP}€`);
  await expect(machine).toContainText("Compté dans le résultat, pas dans la trésorerie.");
  await expect(machine.getByRole("textbox", { name: "Note" })).toHaveValue(
    "Moulin intégré, devis exemple du 12 nov.",
  );
  await expect(main).not.toContainText("hors taxes");
  // As the mockup draws it, the amount kept of the machine focused.
  await machine.getByRole("textbox", { name: "Retenu" }).focus();
  await keepScreen(page);
});

test("CPT-27.13 AC2 AC5: the machine's depreciation emptied, Par an says nothing and Synthèse's depreciation drops by 480 €; kept typed 3 000, the toolbar says 13 100 € kept; -1 and 0 years refused on their fields", async ({
  page,
}) => {
  answerTheInvestments(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "investments-depreciation",
    path: Path.ForecastInvestments,
  });
  await selectTheMachine(page);
  const machine = inspectorOf(page, MACHINE_NAME);

  const keptRefused = failCommand(page, {
    command: "changeInvestment",
    arguments: [MACHINE.id, { kept: "-1" }],
    refusal: KEPT_REFUSED,
  });
  const kept = machine.getByRole("textbox", { name: "Retenu" });
  await kept.fill("-1");
  await kept.blur();
  await expect(kept).toHaveAccessibleDescription("Écris une valeur de 0 ou plus.");
  await expect(kept).toHaveValue("-1");
  expect(keptRefused).toHaveLength(1);

  const yearsRefused = failCommand(page, {
    command: "changeInvestment",
    arguments: [MACHINE.id, { depreciationYears: 0 }],
    refusal: DEPRECIATION_REFUSED,
  });
  const years = machine.getByRole("textbox", { name: "Sur" });
  await years.fill("0");
  await years.blur();
  await expect(years).toHaveAccessibleDescription(
    "Écris un nombre d'années de 1 ou plus, ou laisse vide.",
  );
  expect(yearsRefused).toHaveLength(1);
  await years.fill("2,5");
  await years.blur();
  await expect(years).toHaveAccessibleDescription("Écris un nombre entier, comme 5.");
  await checkScreen(page);

  const emptied = answerCommand(page, {
    command: "changeInvestment",
    arguments: [MACHINE.id, { depreciationYears: null }],
    answer: MACHINE_NOT_DEPRECIATED,
  });
  await years.fill("");
  await years.blur();
  await expect(machine.getByRole("status", { name: "Par an" })).toHaveText("");
  await expect(rowOf(page, MACHINE_NAME)).toContainText("non amorti");
  expect(emptied).toHaveLength(1);

  const keptAt3000 = answerCommand(page, {
    command: "changeInvestment",
    arguments: [MACHINE.id, { kept: "3000" }],
    answer: MACHINE_KEPT_3000,
  });
  await machine.getByRole("textbox", { name: "Retenu" }).fill("3000");
  await machine.getByRole("textbox", { name: "Retenu" }).blur();
  await expect(mainOf(page)).toContainText(`13${NNBSP}100${NBSP}€ retenus`);
  await expect(rowOf(page, MACHINE_NAME).locator(".forecast-charge-value")).toHaveText(
    `3${NNBSP}000${NBSP}€`,
  );
  expect(keptAt3000).toHaveLength(1);
  await checkScreen(page);

  answerCommand(page, {
    command: "readForecastSummary",
    arguments: [null],
    answer: SUMMARY_NOT_DEPRECIATED,
  });
  await page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link", { name: "Synthèse" })
    .click();
  nameTheScreen(page, { screen: Screen.Forecast, state: "investments-summary" });
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Synthèse 2027");
  // 3 142 € of start, depreciation and interest before, 480 € less once the machine is not
  // depreciated.
  await expect(
    mainOf(page).locator(".ui-line").filter({ hasText: "Démarrage, amortissements, intérêts" }),
  ).toContainText(`−${NBSP}2${NNBSP}662${NBSP}€`);
  await checkScreen(page);
});

test("CPT-27.13 AC5: the machine's category is a pop-up of those used, each with its icon, and Nouvelle catégorie", async ({
  page,
}) => {
  answerTheInvestments(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "investments-category",
    path: Path.ForecastInvestments,
  });
  await selectTheMachine(page);
  const machine = inspectorOf(page, MACHINE_NAME);

  await machine.getByRole("button", { name: `Catégorie${NNBSP}: Matériel` }).click();
  await expect(page.getByRole("menu").getByRole("menuitemradio")).toHaveText([
    "Aménagement",
    // The category of the machine, checked.
    /Matériel$/u,
    "Vaisselle",
    "Informatique",
    "Nouvelle catégorie",
  ]);
  await checkScreen(page);
  const toVaisselle = answerCommand(page, {
    command: "changeInvestment",
    arguments: [MACHINE.id, { category: "Vaisselle" }],
    answer: MACHINE_IN_VAISSELLE,
  });
  await page.getByRole("menu").getByRole("menuitemradio", { name: "Vaisselle" }).click();
  await expect(rowOf(page, MACHINE_NAME)).toContainText("Vaisselle, devis");
  expect(toVaisselle).toHaveLength(1);

  const toANewOne = answerCommand(page, {
    command: "changeInvestment",
    arguments: [MACHINE.id, { category: "Mobilier" }],
    answer: MACHINE_IN_MOBILIER,
  });
  await machine.getByRole("button", { name: `Catégorie${NNBSP}: Vaisselle` }).click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "Nouvelle catégorie" }).click();
  await machine.getByRole("textbox", { name: "Nom de la catégorie" }).fill("Mobilier");
  await machine.getByRole("textbox", { name: "Nom de la catégorie" }).blur();
  await expect(rowOf(page, MACHINE_NAME)).toContainText("Mobilier, devis");
  await expect(machine.getByRole("button", { name: `Catégorie${NNBSP}: Mobilier` })).toBeVisible();
  expect(toANewOne).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.13 AC5: Ajouter un investissement adds an oven to Matériel, listed and selected; the dry display case deleted from its menu comes back from the banner's Annuler", async ({
  page,
}) => {
  answerTheInvestments(page);
  answerCommand(page, {
    command: "readInvestment",
    arguments: [VITRINE.id, null],
    answer: VITRINE,
  });
  answerCommand(page, {
    command: "readInvestment",
    arguments: [FOUR_ADDED.investment.id, null],
    answer: FOUR_ADDED.investment,
  });
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "investments-added",
    path: Path.ForecastInvestments,
  });
  await expect(rowOf(page, "Peinture et électricité")).toHaveAttribute("aria-current", "true");

  await mainOf(page).getByRole("button", { name: "Ajouter un investissement" }).click();
  const sheet = page.getByRole("dialog", { name: "Ajouter un investissement" });
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Four exemple");
  await sheet.getByRole("button", { name: `Catégorie${NNBSP}: Aménagement` }).click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "Matériel" }).click();
  await checkScreen(page);
  const added = answerCommand(page, {
    command: "addInvestment",
    arguments: [
      {
        name: "Four exemple",
        category: "Matériel",
        low: "0",
        kept: "0",
        high: "0",
        source: "to_estimate",
        note: null,
        depreciationYears: null,
        vatRate: null,
      },
    ],
    answer: FOUR_ADDED,
  });
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await expect(rowOf(page, "Four exemple")).toHaveAttribute("aria-current", "true");
  await expect(rowOf(page, "Four exemple")).toContainText("non amorti");
  await expect(inspectorOf(page, "Four exemple").getByRole("textbox", { name: "Sur" })).toHaveValue(
    "",
  );
  expect(added).toHaveLength(1);

  await rowOf(page, "Vitrine sèche").click();
  const dryCase = inspectorOf(page, "Vitrine sèche");
  await expect(dryCase.getByRole("textbox", { name: "Retenu" })).toHaveValue("400,00");
  const deleted = answerCommand(page, {
    command: "deleteInvestment",
    arguments: [VITRINE.id],
    answer: VITRINE_DELETED,
  });
  answerCommand(page, { command: "listInvestments", arguments: [null], answer: VITRINE_DELETED });
  await dryCase.getByRole("button", { name: "Actions de Vitrine sèche" }).click();
  await page.getByRole("menuitem", { name: "Supprimer" }).click();
  await expect(rowOf(page, "Vitrine sèche")).toHaveCount(0);
  await expect(rowOf(page, "Peinture et électricité")).toHaveAttribute("aria-current", "true");
  await expect(banner(page)).toContainText(`Investissement supprimé${NNBSP}: Vitrine sèche.`);
  expect(deleted).toHaveLength(1);
  await checkScreen(page);

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "forecast_investment", id: VITRINE.id }],
    answer: null,
  });
  answerCommand(page, { command: "listInvestments", arguments: [null], answer: VITRINE_BACK });
  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(tableOf(page).locator(".ui-row-text b")).toHaveText(
    VITRINE_BACK.rows.map(({ title }) => title),
  );
  await expect(rowOf(page, "Vitrine sèche")).toHaveCount(1);
  expect(undone).toHaveLength(1);
});

test("CPT-27.13 AC5: at the venue subject to VAT, the machine's inspector shows TVA 20", async ({
  page,
}) => {
  answerTheForecast(page);
  answerCommand(page, {
    command: "listInvestments",
    arguments: [null],
    answer: INVESTMENTS_WITH_VAT,
  });
  answerCommand(page, {
    command: "readInvestment",
    arguments: [PEINTURE_WITH_VAT.id, null],
    answer: PEINTURE_WITH_VAT,
  });
  answerCommand(page, {
    command: "readInvestment",
    arguments: [MACHINE_WITH_VAT.id, null],
    answer: MACHINE_WITH_VAT,
  });
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "investments-vat",
    path: Path.ForecastInvestments,
  });

  await rowOf(page, MACHINE_NAME).click();
  await expect(inspectorOf(page, MACHINE_NAME).getByRole("textbox", { name: "TVA" })).toHaveValue(
    "20",
  );
  await checkScreen(page);
});
