import type { Page } from "@playwright/test";
import type { ForecastExported, ShownForecastExport } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { THREE_YEARS } from "../testing/cash-of-the-forecast.ts";
import { answerCommand } from "../testing/command-answers.ts";
import {
  CHOSEN_AS_IT_OPENS,
  DOSSIER_AS_IT_OPENS,
  EXPORT,
  EXPORT_INCOMPLETE,
} from "../testing/export-of-the-forecast.ts";
import { answerTheForecast, STARTED } from "../testing/forecast-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { THE_VENUE } from "../testing/venue-of-the-mockup.ts";

// Examples: "Exporter le prévisionnel" on Sur 3 ans of the fictional example data of M4, its venue
// made not subject to VAT, as the core answers it on the set's today
// (src/testing/export-of-the-forecast.ts).

const mainOf = (page: Page) => page.getByRole("main");
const sheetOf = (page: Page) => page.getByRole("dialog", { name: "Exporter le prévisionnel" });
const checksOf = (page: Page, part: string) =>
  sheetOf(page).getByRole("group", { name: part }).getByRole("checkbox");

const WRITTEN: ForecastExported = {
  outcome: "written",
  file: "/Exemple/Prévisionnel 2027, Pâtisserie exemple.xlsx",
};

/** Sur 3 ans as the core answers it, and the sheet of the export as given. */
function answerTheExport(page: Page, shown: ShownForecastExport): void {
  answerTheForecast(page);
  answerCommand(page, {
    command: "readForecastThreeYears",
    arguments: [null],
    answer: THREE_YEARS,
  });
  answerCommand(page, { command: "readForecastExport", arguments: [], answer: shown });
  answerCommand(page, { command: "readVenue", arguments: [], answer: THE_VENUE });
}

async function openTheSheet(page: Page, state: string): Promise<void> {
  await openScreen(page, { screen: Screen.Forecast, state, path: Path.ForecastThreeYears });
  await mainOf(page).getByRole("button", { name: "Exporter", exact: true }).click();
  await expect(sheetOf(page)).toBeVisible();
  await expect(checksOf(page, "Les parties")).toHaveCount(EXPORT.parts.length);
}

test("CPT-27.15 AC1 AC5: Exporter opens Exporter le prévisionnel, the workbook its format, every part checked but the full costs, the base and both scenarios checked; Exporter sends them and the sheet closes once the workbook is written", async ({
  page,
}) => {
  answerTheExport(page, EXPORT);
  await openTheSheet(page, "export");

  const sheet = sheetOf(page);
  await expect(sheet).toContainText(
    "Un classeur Excel, une feuille par partie, pour ton comptable.",
  );
  await expect(sheet.getByRole("radiogroup", { name: "Format" }).getByRole("radio")).toHaveText([
    "Classeur Excel",
    "Dossier PDF",
  ]);
  await expect(sheet.getByRole("radio", { name: "Classeur Excel" })).toBeChecked();
  const parts = sheet.locator(".forecast-export-check");
  await expect(parts.locator("b")).toHaveText([
    ...EXPORT.parts.map(({ label }) => label),
    ...EXPORT.scenarios.map(({ name }) => name),
  ]);
  for (const [at, part] of EXPORT.parts.entries()) {
    await (part.checked
      ? expect(checksOf(page, "Les parties").nth(at)).toBeChecked()
      : expect(checksOf(page, "Les parties").nth(at)).not.toBeChecked());
  }
  await expect(checksOf(page, "Les scénarios")).toHaveCount(3);
  for (const at of [0, 1, 2]) {
    await expect(checksOf(page, "Les scénarios").nth(at)).toBeChecked();
  }
  await expect(sheet.getByRole("button")).toHaveText(["Annuler", "Exporter…"]);
  await keepScreen(page);

  const sent = answerCommand(page, {
    command: "exportForecastWorkbook",
    arguments: [CHOSEN_AS_IT_OPENS],
    answer: WRITTEN,
  });
  await sheet.getByRole("button", { name: "Exporter…" }).click();
  await expect(sheetOf(page)).toBeHidden();
  expect(sent).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.15 AC1 AC5: the parts and the scenarios checked are those sent; the save dialog cancelled, the sheet stays; with no part checked, Exporter is unavailable", async ({
  page,
}) => {
  answerTheExport(page, EXPORT);
  await openTheSheet(page, "export-chosen");

  const sheet = sheetOf(page);
  await sheet.getByRole("checkbox", { name: /^Prêts/u }).uncheck();
  await sheet.getByRole("checkbox", { name: /^Coûts complets des recettes/u }).check();
  await sheet.getByRole("checkbox", { name: "Ambitieux" }).uncheck();
  const sent = answerCommand(page, {
    command: "exportForecastWorkbook",
    arguments: [
      {
        parts: [
          "summary",
          "assumptions",
          "income_statement",
          "cash_plan",
          "financing_plan",
          "break_even",
          "investments",
          "full_costs",
        ],
        scenarios: [null, "db000000-0000-4000-8000-000000000001"],
      },
    ],
    answer: { outcome: "cancelled" },
  });
  await sheet.getByRole("button", { name: "Exporter…" }).click();
  await expect.poll(() => sent.length).toBe(1);
  await expect(sheet).toBeVisible();
  await expect(sheet.getByRole("button", { name: "Exporter…" })).toBeEnabled();
  await checkScreen(page);

  for (const part of await checksOf(page, "Les parties").all()) {
    await part.uncheck();
  }
  await expect(sheet.getByRole("button", { name: "Exporter…" })).toBeDisabled();
  await sheet.getByRole("button", { name: "Annuler" }).click();
  await expect(sheetOf(page)).toBeHidden();
  await expect(mainOf(page).getByRole("button", { name: "Exporter", exact: true })).toBeFocused();
  await checkScreen(page);
});

test("CPT-27.15 AC4: with Commandes de fêtes added, the sheet says Un coût manque, the workbook saying it in a note of the summary and of each figure it reaches, and names the purée de framboise with Donner un prix", async ({
  page,
}) => {
  answerTheExport(page, EXPORT_INCOMPLETE);
  await openTheSheet(page, "export-incomplete");

  const callout = sheetOf(page).locator(".ui-callout");
  await expect(callout).toContainText("Un coût manque");
  await expect(callout).toContainText(
    "Le classeur le dit en note de la synthèse et de chaque chiffre qu'il touche.",
  );
  await expect(callout.getByRole("button")).toHaveText(["Donner un prix", "Voir la recette"]);
  await expect(callout.getByRole("button", { name: "Donner un prix" })).toHaveAccessibleName(
    /Purée de framboise/u,
  );
  await keepScreen(page);
});

// ---------- the dossier (CPT-27.16) ----------

const DOSSIER_WRITTEN: ForecastExported = {
  outcome: "written",
  file: "/Exemple/Dossier prévisionnel 2027, Pâtisserie exemple.pdf",
};

/** The sheet opened, then its tab "Dossier PDF". */
async function openTheDossier(page: Page, state: string): Promise<void> {
  await openTheSheet(page, state);
  await sheetOf(page).getByRole("radio", { name: "Dossier PDF" }).click();
  await expect(checksOf(page, "Les pages")).toHaveCount(EXPORT.pages.length);
}

test("CPT-27.16 AC2 AC5: Dossier PDF shows the head of the venue, Ta présentation with its four facts, every page checked; Exporter sends the pages and the scenarios, and the sheet closes once the dossier is written", async ({
  page,
}) => {
  answerTheExport(page, EXPORT);
  await openTheDossier(page, "export-pdf");

  const sheet = sheetOf(page);
  await expect(sheet).toContainText(
    "Un dossier PDF en A4 paysage, pour une banque, une mairie ou un partenaire\u202f: les chiffres et les hypothèses écrites.",
  );
  await expect(sheet.getByRole("radiogroup", { name: "Format" }).getByRole("radio")).toHaveText([
    "Classeur Excel",
    "Dossier PDF",
  ]);
  const head = sheet.getByRole("group", { name: "L'en-tête" });
  await expect(head.getByRole("img", { name: THE_VENUE.mark.said })).toBeVisible();
  await expect(head).toContainText("Pâtisserie exemple");
  await expect(head).toContainText("Le logo et la couleur de ta fiche Établissement");
  await expect(head.getByRole("button", { name: "Changer…" })).toBeVisible();
  const presentation = sheet.getByRole("group", { name: "Ta présentation" });
  await expect(presentation.getByRole("textbox", { name: "Ta présentation" })).toHaveAttribute(
    "placeholder",
    "Ce que tu fais, pour qui, où, et pourquoi ça marchera.",
  );
  await expect(presentation).toContainText("Reprise en page 2 du dossier.");
  await expect(presentation.getByRole("textbox", { name: "Activité" })).toHaveAttribute(
    "placeholder",
    EXPORT.project.activityByDefault,
  );
  await expect(presentation.getByRole("textbox", { name: "Ouverture" })).toHaveAttribute(
    "placeholder",
    "février 2027",
  );
  await expect(presentation.getByRole("textbox", { name: "Lieu" })).toHaveAttribute(
    "placeholder",
    "Où, en quelques mots\u202f: un local, un quartier, un marché",
  );
  await expect(presentation.getByRole("textbox", { name: "Statut" })).toHaveAttribute(
    "placeholder",
    "Ta forme juridique et ton régime",
  );
  await expect(sheet.getByRole("button", { name: "Proposer un texte" })).toHaveCount(0);
  await expect(sheet.getByRole("group", { name: "Les pages" }).locator("b")).toHaveText(
    EXPORT.pages.map(({ label }) => label),
  );
  for (const at of EXPORT.pages.keys()) {
    await expect(checksOf(page, "Les pages").nth(at)).toBeChecked();
  }
  await expect(sheet.getByRole("group", { name: "Les scénarios" })).toHaveCount(0);
  await expect(sheet.getByRole("button")).toHaveText(["Changer…", "Annuler", "Exporter…"]);
  await keepScreen(page);

  const sent = answerCommand(page, {
    command: "exportForecastDossier",
    arguments: [DOSSIER_AS_IT_OPENS],
    answer: DOSSIER_WRITTEN,
  });
  await sheet.getByRole("button", { name: "Exporter…" }).click();
  await expect(sheetOf(page)).toBeHidden();
  expect(sent).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.16 AC2 AC5: the presentation and each fact typed are kept once left, before the dossier is written; the pages checked are those sent; with no page checked, Exporter is unavailable", async ({
  page,
}) => {
  answerTheExport(page, EXPORT);
  await openTheDossier(page, "export-pdf-typed");

  const sheet = sheetOf(page);
  const typed = [
    ["presentation", "Ta présentation", "Un salon de thé de quartier, exemple."],
    ["activity", "Activité", "salon de thé et pâtisserie"],
    ["place", "Lieu", "un local de 40 m² en centre-ville, exemple"],
    ["status", "Statut", "entreprise individuelle, micro-entreprise"],
  ] as const;
  const kept = typed.map(([field, , text]) =>
    answerCommand(page, {
      command: "changeForecast",
      arguments: [{ [field]: text }],
      answer: STARTED,
    }),
  );
  for (const [, label, text] of typed) {
    const field = sheet.getByRole("textbox", { name: label });
    await field.fill(text);
    await field.blur();
  }
  await expect.poll(() => kept.map((one) => one.length)).toEqual([1, 1, 1, 1]);
  await expect(sheet.getByRole("textbox", { name: "Activité" })).toHaveValue(
    "salon de thé et pâtisserie",
  );
  await checkScreen(page);

  await sheet.getByRole("checkbox", { name: /^Le projet/u }).uncheck();
  await sheet.getByRole("checkbox", { name: /^Les charges/u }).uncheck();
  const sent = answerCommand(page, {
    command: "exportForecastDossier",
    arguments: [
      {
        ...DOSSIER_AS_IT_OPENS,
        pages: [
          "cover",
          "sales",
          "assumptions",
          "income_statement",
          "cash_plan",
          "financing",
          "scenarios",
        ],
      },
    ],
    answer: { outcome: "cancelled" },
  });
  await sheet.getByRole("button", { name: "Exporter…" }).click();
  await expect.poll(() => sent.length).toBe(1);
  await expect(sheet).toBeVisible();
  await checkScreen(page);

  for (const check of await checksOf(page, "Les pages").all()) {
    await check.uncheck();
  }
  await expect(sheet.getByRole("button", { name: "Exporter…" })).toBeDisabled();
  await checkScreen(page);
});

test("CPT-27.16 AC4: with Commandes de fêtes added, Dossier PDF says Un coût manque, the dossier saying it in a note of the cover and of each figure it reaches, with Donner un prix", async ({
  page,
}) => {
  answerTheExport(page, EXPORT_INCOMPLETE);
  await openTheDossier(page, "export-pdf-incomplete");

  const callout = sheetOf(page).locator(".ui-callout");
  await expect(callout).toContainText("Un coût manque");
  await expect(callout).toContainText(
    "Le dossier le dit en note de la couverture et de chaque chiffre qu'il touche.",
  );
  await expect(callout.getByRole("button", { name: "Donner un prix" })).toHaveAccessibleName(
    /Purée de framboise/u,
  );
  await expect(sheetOf(page).getByRole("textbox", { name: "Activité" })).toHaveAttribute(
    "placeholder",
    EXPORT_INCOMPLETE.project.activityByDefault,
  );
  await keepScreen(page);
});
