import type { Page } from "@playwright/test";
import { Path } from "../routes/paths.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { answerTheForecast, PRUDENT } from "../testing/forecast-of-the-example.ts";
import { CALENDAR } from "../testing/sales-of-the-forecast.ts";
import {
  AMBITIEUX,
  AMBITIEUX_SCENARIO,
  BASE_SCENARIO,
  BASE_WITHOUT_PRUDENT,
  BELOW_ZERO,
  CHOICES,
  GOUTERS_CHANGE,
  NAME_TAKEN,
  PRUDENT_BACK,
  PRUDENT_SCENARIO,
  PRUDENT_WITHOUT_GOUTERS,
  SANS_MARCHE,
  SANS_MARCHE_ID,
  SANS_MARCHE_WITHOUT_MARKET,
  SCENARIOS_PRUDENT_BACK,
  SCENARIOS_WITH_SANS_MARCHE,
  SCENARIOS_WITHOUT_PRUDENT,
  SUMMARY_OF_AMBITIEUX,
} from "../testing/scenarios-of-the-forecast.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: Scénarios on the fictional example data of M4, its venue made not subject to VAT, as
// the core answers it on the set's today (src/testing/scenarios-of-the-forecast.ts).

const NBSP = " ";
const NNBSP = " ";
const MINUS = "−";
const GOUTERS = "Goûters d'entreprise";
const MARKET = "Marché du samedi";

const mainOf = (page: Page) => page.getByRole("main");
const segmentOf = (page: Page, name: string) =>
  mainOf(page).getByRole("radiogroup", { name: "Scénario" }).getByRole("radio", { name });
const changesOf = (page: Page) => mainOf(page).getByRole("list", { name: "Ce qui change" });
const comparisonOf = (page: Page) => mainOf(page).getByRole("table", { name: "Comparé à la base" });
const cellsOf = (page: Page, label: string) =>
  comparisonOf(page)
    .getByRole("row")
    .filter({ has: page.locator(".ui-row-text b", { hasText: label }) })
    .locator(".forecast-year-figure");
const inspectorOf = (page: Page, name: string) => page.getByRole("region", { name });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const navigationOf = (page: Page) => page.getByRole("navigation", { name: "Navigation" });

/** Scénarios as the core answers it: the base, "Prudent" and "Ambitieux". */
function answerTheScenarios(page: Page): void {
  answerTheForecast(page);
  answerCommand(page, { command: "readBaseScenario", arguments: [], answer: BASE_SCENARIO });
  answerCommand(page, { command: "readScenario", arguments: [PRUDENT], answer: PRUDENT_SCENARIO });
  answerCommand(page, {
    command: "readScenario",
    arguments: [AMBITIEUX],
    answer: AMBITIEUX_SCENARIO,
  });
}

/** Scénarios opened on the base, then "Prudent" chosen in the segmented control. */
async function openPrudent(page: Page, state: string): Promise<void> {
  await openScreen(page, { screen: Screen.Forecast, state, path: Path.ForecastScenarios });
  await expect(segmentOf(page, "Base")).toHaveAttribute("aria-checked", "true");
  await segmentOf(page, "Prudent").click();
  await expect(segmentOf(page, "Prudent")).toHaveAttribute("aria-checked", "true");
  await expect(changesOf(page).locator(".ui-row-text b")).toHaveText([
    "Toutes les ventes",
    GOUTERS,
  ]);
}

test("CPT-27.14 AC1 AC5: the base says it changes nothing; Prudent chosen says what it changes, its comparison with the base, − 11 723 € in the bad tone and − 2 026 € in the good one, and its inspector 836 € and 964 € sous l'objectif", async ({
  page,
}) => {
  answerTheScenarios(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "scenario",
    path: Path.ForecastScenarios,
  });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Scénarios");
  await expect(main).toContainText("2 scénarios à côté de la base");
  await expect(main.getByRole("radiogroup", { name: "Scénario" }).getByRole("radio")).toHaveText([
    "Base",
    "Prudent",
    "Ambitieux",
  ]);
  await expect(segmentOf(page, "Base")).toHaveAttribute("aria-checked", "true");
  await expect(main).toContainText("Ce qui changeaucun changement");
  await expect(main).toContainText(BASE_SCENARIO.said);
  await expect(changesOf(page)).toHaveCount(0);
  await expect(comparisonOf(page)).toHaveCount(0);
  await expect(main.getByRole("button", { name: "Actions de Base" })).toHaveCount(0);
  const base = inspectorOf(page, "Base");
  await expect(base).toContainText("Ce qui te restepar mois, base");
  await expect(base.locator(".ui-figure")).toHaveText(`1${NNBSP}517${NBSP}€`);
  await expect(base).toContainText(`283${NBSP}€ sous l'objectif`);
  await expect(base).toContainText(`Au plus bas, fin mars5${NNBSP}754${NBSP}€`);
  await checkScreen(page);

  await segmentOf(page, "Prudent").click();
  await expect(segmentOf(page, "Prudent")).toHaveAttribute("aria-checked", "true");
  await expect(main).toContainText("Ce qui change2 changements");
  const rows = changesOf(page).getByRole("listitem");
  await expect(rows.nth(0)).toContainText("Toutes les ventesclients, volumes, participants");
  await expect(rows.nth(0).locator(".ui-change-before")).toHaveText(`100${NBSP}%`);
  await expect(rows.nth(0).locator(".ui-change-after")).toHaveText(`80${NBSP}%`);
  await expect(rows.nth(0).locator(".ui-change")).toHaveAttribute("data-tone", "bad");
  await expect(rows.nth(1)).toContainText(`${GOUTERS}montant sur l'année`);
  await expect(rows.nth(1).locator(".ui-change-before")).toHaveText(`4${NNBSP}000${NBSP}€`);
  await expect(rows.nth(1).locator(".ui-change-after")).toHaveText(`3${NNBSP}000${NBSP}€`);
  await expect(
    rows.nth(1).getByRole("button", { name: `Retirer le changement${NNBSP}: ${GOUTERS}` }),
  ).toBeVisible();
  await expect(rows.nth(2)).toHaveText("Ajouter un changement");

  await expect(main).toContainText("Comparé à la basela première année");
  await expect(comparisonOf(page).getByRole("columnheader")).toHaveText([
    "Les chiffres",
    "Base",
    "Prudent",
    "Écart",
  ]);
  await expect(comparisonOf(page).locator(".ui-row-text b")).toHaveText(
    PRUDENT_SCENARIO.comparison.rows.map(({ label }) => label),
  );
  const turnover = cellsOf(page, "Chiffre d'affaires");
  await expect(turnover).toHaveText([
    `54${NNBSP}614${NBSP}€`,
    `42${NNBSP}891${NBSP}€`,
    `${MINUS}${NBSP}11${NNBSP}723${NBSP}€`,
  ]);
  await expect(turnover.nth(2)).toHaveAttribute("data-tone", "bad");
  const variable = cellsOf(page, "Coûts variables").nth(2);
  await expect(variable).toHaveText(`${MINUS}${NBSP}2${NNBSP}026${NBSP}€`);
  await expect(variable).toHaveAttribute("data-tone", "good");

  const prudent = inspectorOf(page, "Prudent");
  await expect(prudent).toContainText("Ce qui te restepar mois, prudent");
  await expect(prudent.locator(".ui-figure")).toHaveText(`836${NBSP}€`);
  await expect(prudent.locator(".ui-rate")).toHaveText(`964${NBSP}€ sous l'objectif`);
  await expect(prudent).toContainText("La trésorerieprudent");
  await expect(prudent).toContainText(`Au plus bas, fin décembre281${NBSP}€`);
  await expect(prudent).toContainText(PRUDENT_SCENARIO.inspector.cash.text);
  await keepScreen(page);
});

test("CPT-27.14 AC2 AC5: the trash button of Goûters d'entreprise removes the change at once and the comparison follows; the banner's Annuler brings it back", async ({
  page,
}) => {
  answerTheScenarios(page);
  await openPrudent(page, "scenario-change-removed");

  const removed = answerCommand(page, {
    command: "removeScenarioChange",
    arguments: [PRUDENT, GOUTERS_CHANGE],
    answer: PRUDENT_WITHOUT_GOUTERS,
  });
  answerCommand(page, {
    command: "readScenario",
    arguments: [PRUDENT],
    answer: PRUDENT_WITHOUT_GOUTERS,
  });
  await changesOf(page)
    .getByRole("button", { name: `Retirer le changement${NNBSP}: ${GOUTERS}` })
    .click();
  await expect(changesOf(page).locator(".ui-row-text b")).toHaveText(["Toutes les ventes"]);
  await expect(mainOf(page)).toContainText("Ce qui change1 changement");
  await expect(cellsOf(page, "Chiffre d'affaires").nth(1)).toHaveText(`43${NNBSP}691${NBSP}€`);
  await expect(inspectorOf(page, "Prudent").locator(".ui-figure")).toHaveText(`883${NBSP}€`);
  await expect(banner(page)).toContainText(`Changement retiré${NNBSP}: ${GOUTERS}.`);
  expect(removed).toHaveLength(1);
  await checkScreen(page);

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "forecast_scenario_change", id: GOUTERS_CHANGE }],
    answer: null,
  });
  answerCommand(page, { command: "readScenario", arguments: [PRUDENT], answer: PRUDENT_SCENARIO });
  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(changesOf(page).locator(".ui-row-text b")).toHaveText([
    "Toutes les ventes",
    GOUTERS,
  ]);
  await expect(cellsOf(page, "Chiffre d'affaires").nth(1)).toHaveText(`42${NNBSP}891${NBSP}€`);
  expect(undone).toHaveLength(1);
});

test("CPT-27.14 AC3 AC5: Nouveau scénario named Sans marché is created and chosen with nothing changed; the market's markets set to 0 a month are listed and the comparison follows; a name taken and a value below zero are refused", async ({
  page,
}) => {
  answerTheScenarios(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "scenario-new",
    path: Path.ForecastScenarios,
  });
  await expect(segmentOf(page, "Base")).toHaveAttribute("aria-checked", "true");

  await mainOf(page).getByRole("button", { name: "Nouveau scénario" }).click();
  const creation = page.getByRole("dialog", { name: "Nouveau scénario" });
  await expect(creation.getByRole("textbox", { name: "Nom" })).toBeFocused();
  await expect(creation.getByRole("button")).toHaveText(["Annuler", "Créer"]);
  const taken = failCommand(page, {
    command: "createScenario",
    arguments: ["Prudent"],
    refusal: NAME_TAKEN,
  });
  await creation.getByRole("textbox", { name: "Nom" }).fill("Prudent");
  await creation.getByRole("button", { name: "Créer" }).click();
  await expect(creation).toContainText("Ce nom est déjà pris.");
  expect(taken).toHaveLength(1);
  await checkScreen(page);

  const created = answerCommand(page, {
    command: "createScenario",
    arguments: ["Sans marché"],
    answer: SANS_MARCHE,
  });
  answerCommand(page, {
    command: "listScenarios",
    arguments: [],
    answer: SCENARIOS_WITH_SANS_MARCHE,
  });
  answerCommand(page, {
    command: "readScenario",
    arguments: [SANS_MARCHE_ID],
    answer: SANS_MARCHE,
  });
  await creation.getByRole("textbox", { name: "Nom" }).fill("Sans marché");
  await creation.getByRole("button", { name: "Créer" }).click();
  await expect(creation).toHaveCount(0);
  await expect(segmentOf(page, "Sans marché")).toHaveAttribute("aria-checked", "true");
  await expect(mainOf(page)).toContainText("3 scénarios à côté de la base");
  await expect(mainOf(page)).toContainText("Ce qui changeaucun changement");
  await expect(changesOf(page).getByRole("listitem")).toHaveText(["Ajouter un changement"]);
  for (const label of SANS_MARCHE.comparison.rows.map((row) => row.label)) {
    await expect(cellsOf(page, label).nth(2)).toHaveText("aucun");
  }
  expect(created).toHaveLength(1);

  answerCommand(page, { command: "listScenarioChoices", arguments: [], answer: CHOICES });
  answerCommand(page, { command: "readCalendar", arguments: [null], answer: CALENDAR });
  await changesOf(page).getByRole("button", { name: "Ajouter un changement" }).click();
  const sheet = page.getByRole("dialog", { name: "Ajouter un changement" });
  await expect(
    sheet.getByRole("button", { name: `Ce qui change${NNBSP}: Toutes les ventes` }),
  ).toBeVisible();
  await expect(sheet.getByRole("textbox", { name: "Nouvelle valeur" })).toBeVisible();
  await expect(sheet).toContainText(`Dans la base${NNBSP}: 100${NBSP}%`);
  const belowZero = failCommand(page, {
    command: "addScenarioChange",
    arguments: [SANS_MARCHE_ID, { of: "every_sale", percentage: "-10" }],
    refusal: BELOW_ZERO,
  });
  await sheet.getByRole("textbox", { name: "Nouvelle valeur" }).fill("-10");
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await expect(sheet).toContainText("Écris une valeur de 0 ou plus.");
  expect(belowZero).toHaveLength(1);
  await checkScreen(page);

  await sheet.getByRole("button", { name: /^Ce qui change/u }).click();
  // The subject chosen is checked, its mark before its title.
  await expect(page.getByRole("menu").getByRole("menuitemradio")).toHaveText(
    CHOICES.subjects.map(({ title }, at) => (at === 0 ? new RegExp(`${title}$`, "u") : title)),
  );
  await checkScreen(page);
  await page.getByRole("menu").getByRole("menuitemradio", { name: MARKET }).click();
  await expect(sheet).not.toContainText("Écris une valeur de 0 ou plus.");
  await sheet.getByRole("button", { name: /^Valeur/u }).click();
  await page.getByRole("menu").getByRole("menuitemradio", { name: "marchés sur l'année" }).click();
  await expect(sheet).toContainText(`Dans la base${NNBSP}: 44 sur l'année`);
  const added = answerCommand(page, {
    command: "addScenarioChange",
    arguments: [
      SANS_MARCHE_ID,
      {
        of: "sale",
        saleId: "d2000000-0000-4000-8000-000000000002",
        value: { of: "markets", months: CALENDAR.months.map(() => "0") },
      },
    ],
    answer: SANS_MARCHE_WITHOUT_MARKET,
  });
  answerCommand(page, {
    command: "readScenario",
    arguments: [SANS_MARCHE_ID],
    answer: SANS_MARCHE_WITHOUT_MARKET,
  });
  await sheet.getByRole("textbox", { name: "Par mois ouvert" }).fill("0");
  await keepScreen(page);
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await expect(sheet).toHaveCount(0);
  const market = changesOf(page).getByRole("listitem").nth(0);
  await expect(market).toContainText(`${MARKET}marchés sur l'année`);
  await expect(market.locator(".ui-change-before")).toHaveText("44");
  await expect(market.locator(".ui-change-after")).toHaveText("0");
  await expect(mainOf(page)).toContainText("Ce qui change1 changement");
  await expect(cellsOf(page, "Chiffre d'affaires").nth(2)).toHaveText(
    `${MINUS}${NBSP}15${NNBSP}356${NBSP}€`,
  );
  expect(added).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.14 AC4 AC5: Ambitieux chosen here is the Scénario of Synthèse with its figures; Prudent deleted from its menu comes back with its changes by the banner's Annuler", async ({
  page,
}) => {
  answerTheScenarios(page);
  answerCommand(page, {
    command: "readForecastSummary",
    arguments: [AMBITIEUX],
    answer: SUMMARY_OF_AMBITIEUX,
  });
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "scenario-deleted",
    path: Path.ForecastScenarios,
  });

  await segmentOf(page, "Ambitieux").click();
  await expect(inspectorOf(page, "Ambitieux")).toContainText("par mois, ambitieux");
  await navigationOf(page)
    .locator(".ui-sidebar-sub-entries")
    .getByRole("link")
    .filter({ hasText: "Synthèse" })
    .click();
  await expect(mainOf(page)).toContainText(SUMMARY_OF_AMBITIEUX.toolbar.subtitle);
  await expect(mainOf(page).getByRole("button", { name: /^Scénario/u })).toHaveAccessibleName(
    `Scénario${NNBSP}: Ambitieux`,
  );
  await expect(page.getByRole("region", { name: "Ce qui te reste" })).toContainText(
    SUMMARY_OF_AMBITIEUX.whatIsLeft.value,
  );

  await navigationOf(page)
    .locator(".ui-sidebar-sub-entries")
    .getByRole("link")
    .filter({ hasText: "Scénarios" })
    .click();
  await expect(segmentOf(page, "Ambitieux")).toHaveAttribute("aria-checked", "true");
  await segmentOf(page, "Prudent").click();
  await expect(changesOf(page).locator(".ui-row-text b")).toHaveText([
    "Toutes les ventes",
    GOUTERS,
  ]);

  await mainOf(page).getByRole("button", { name: "Actions de Prudent" }).click();
  await expect(page.getByRole("menu").getByRole("menuitem")).toHaveText(["Renommer", "Supprimer"]);
  await checkScreen(page);
  await page.getByRole("menuitem", { name: "Renommer" }).click();
  const renaming = page.getByRole("dialog", { name: "Renommer Prudent" });
  await expect(renaming.getByRole("textbox", { name: "Nom" })).toHaveValue("Prudent");
  await checkScreen(page);
  await renaming.getByRole("button", { name: "Annuler" }).click();
  await expect(renaming).toHaveCount(0);

  const deleted = answerCommand(page, {
    command: "deleteScenario",
    arguments: [PRUDENT],
    answer: SCENARIOS_WITHOUT_PRUDENT,
  });
  answerCommand(page, {
    command: "listScenarios",
    arguments: [],
    answer: SCENARIOS_WITHOUT_PRUDENT,
  });
  answerCommand(page, {
    command: "readBaseScenario",
    arguments: [],
    answer: BASE_WITHOUT_PRUDENT,
  });
  await mainOf(page).getByRole("button", { name: "Actions de Prudent" }).click();
  await page.getByRole("menuitem", { name: "Supprimer" }).click();
  await expect(
    mainOf(page).getByRole("radiogroup", { name: "Scénario" }).getByRole("radio"),
  ).toHaveText(["Base", "Ambitieux"]);
  await expect(segmentOf(page, "Base")).toHaveAttribute("aria-checked", "true");
  await expect(mainOf(page)).toContainText("1 scénario à côté de la base");
  await expect(banner(page)).toContainText(`Scénario supprimé${NNBSP}: Prudent.`);
  expect(deleted).toHaveLength(1);
  await keepScreen(page);

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "forecast_scenario", id: PRUDENT }],
    answer: null,
  });
  answerCommand(page, {
    command: "listScenarios",
    arguments: [],
    answer: SCENARIOS_PRUDENT_BACK,
  });
  answerCommand(page, { command: "readScenario", arguments: [PRUDENT], answer: PRUDENT_BACK });
  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(
    mainOf(page).getByRole("radiogroup", { name: "Scénario" }).getByRole("radio"),
  ).toHaveText(["Base", "Ambitieux", "Prudent"]);
  await expect(segmentOf(page, "Prudent")).toHaveAttribute("aria-checked", "true");
  await expect(changesOf(page).locator(".ui-row-text b")).toHaveText([
    "Toutes les ventes",
    GOUTERS,
  ]);
  expect(undone).toHaveLength(1);
});
