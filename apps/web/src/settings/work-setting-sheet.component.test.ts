import type { Locator, Page } from "@playwright/test";
import type { ShownRate, ShownWorkSettings } from "../api/bindings.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  answerTheVenuePane,
  RATE_OF_NOVEMBER,
  RATE_OF_SEPTEMBER,
  THE_WORK,
} from "../testing/venue-of-the-mockup.ts";

// Examples, on the fictional venue of the mockups `Rentabilite-taux-date` and
// `Reglages-etablissement` on 1 December 2026: the core is the test's, in the stage. The sheets
// open from the pane Établissement of Réglages (acceptance of 0.3.0-rc.2, CPT-35).

/** Réglages opened on its pane Établissement, the core answering what it reads. */
async function openTheVenuePane(page: Page, state: string): Promise<void> {
  answerTheVenuePane(page);
  await openScreen(page, { screen: Screen.SettingsVenue, state, path: "/reglages?onglet=venue" });
}

const sectionOf = (page: Page, title: string): Locator =>
  page
    .getByRole("main")
    .locator(".settings-section")
    // By its label as drawn: the pane under a sheet is hidden from assistive technology.
    .filter({ has: page.locator(".settings-label", { hasText: new RegExp(`^${title}$`, "u") }) });

/** The value of today at the end of the row of a setting. */
const todayOf = (section: Locator) => section.locator(".venue-today");
/** The lines of the history under a setting. */
const historyOf = (section: Locator) => section.locator(".venue-history-line");

const rateSheet = (page: Page) =>
  page.getByRole("dialog", { name: "Changer le taux horaire cible" });

/** Opens the sheet of the target hourly rate from "Le travail". */
async function openTheRateSheet(page: Page): Promise<Locator> {
  await sectionOf(page, "Le travail")
    .getByRole("button", { name: "Changer à partir d'une date" })
    .click();
  const sheet = rateSheet(page);
  await expect(sheet).toBeVisible();
  return sheet;
}

/** The rate of January 2027, waiting for its day, at an amount. */
function rateOfJanuary(amount: string): ShownRate {
  return {
    id: "00000000-0000-4000-8000-000000009303",
    date: "2027-01-01",
    amount: `${amount} €`,
    value: amount,
    label: `${amount} € de l'heure`,
    held: "à partir du 1er janv. 2027",
    standing: "waiting",
  };
}

/** The settings once a rate of January 2027 is set: the rate of November held until 31 December. */
function withJanuary(amount: string): ShownWorkSettings {
  return {
    ...THE_WORK,
    targetHourlyRate: {
      ...THE_WORK.targetHourlyRate,
      values: [
        rateOfJanuary(amount),
        { ...RATE_OF_NOVEMBER, held: "du 1er nov. au 31 déc." },
        RATE_OF_SEPTEMBER,
      ],
    },
  };
}

test("CPT-12.4 AC3: 21,00 € saved from 1er janv. 2027 closes the sheet, the figure keeps today's 20,00 € and the history gains its line; a line corrected then removed is followed by the figure and the history", async ({
  page,
}) => {
  await openTheVenuePane(page, "rate-from-a-date");
  const work = sectionOf(page, "Le travail");

  const sheet = await openTheRateSheet(page);
  await expect(sheet).toHaveAccessibleDescription("Les jours d'avant gardent leur taux.");
  const date = sheet.getByRole("textbox", { name: "À partir du" });
  const amount = sheet.getByRole("textbox", { name: "Taux horaire" });
  await expect(amount).toBeFocused();
  await expect(date).toHaveValue("1er déc. 2026");
  await expect(amount).toHaveValue("20,00 €");
  await expect(sheet.locator(".ui-line")).toHaveText([
    "20,00 € de l'heuredepuis le 1er nov. 2026",
    "18,00 € de l'heuredu 1er sept. au 31 oct.",
  ]);
  await date.fill("1er janv. 2027");
  await amount.fill("21,00 €");
  await amount.focus();
  await keepScreen(page);

  const set = answerCommand(page, {
    command: "setTargetHourlyRate",
    arguments: [{ date: "1er janv. 2027", amount: "21,00 €" }],
    answer: withJanuary("21,00"),
  });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  expect(set).toHaveLength(1);
  await expect(todayOf(work)).toHaveText("20,00 € de l'heure");
  // The value to come is marked.
  await expect(historyOf(work)).toHaveText([
    "21,00 € de l'heureà venirà partir du 1er janv. 2027",
    "20,00 € de l'heuredu 1er nov. au 31 déc.",
    "18,00 € de l'heuredu 1er sept. au 31 oct.",
  ]);
  await checkScreen(page);

  const reopened = await openTheRateSheet(page);
  const corrected = answerCommand(page, {
    command: "correctTargetHourlyRate",
    arguments: [rateOfJanuary("21,00").id, { amount: "22,00 €" }],
    answer: withJanuary("22,00"),
  });
  await reopened.getByRole("button", { name: "Corriger 21,00 € de l'heure" }).click();
  const correction = reopened.getByRole("form", { name: "Correction de 21,00 € de l'heure" });
  const corrective = correction.getByRole("textbox", { name: "Taux horaire" });
  await expect(corrective).toBeFocused();
  await expect(corrective).toHaveValue("21,00 €");
  await corrective.fill("22,00 €");
  await correction.getByRole("button", { name: "Corriger" }).click();

  expect(corrected).toHaveLength(1);
  await expect(reopened.locator(".ui-line").first()).toHaveText(
    "22,00 € de l'heureà partir du 1er janv. 2027",
  );
  await expect(historyOf(work).first()).toHaveText(
    "22,00 € de l'heureà venirà partir du 1er janv. 2027",
  );
  await checkScreen(page);

  const removed = answerCommand(page, {
    command: "removeTargetHourlyRate",
    arguments: [rateOfJanuary("22,00").id],
    answer: THE_WORK,
  });
  await reopened.getByRole("button", { name: "Retirer 22,00 € de l'heure" }).click();

  expect(removed).toHaveLength(1);
  await expect(reopened.locator(".ui-line")).toHaveText([
    "20,00 € de l'heuredepuis le 1er nov. 2026",
    "18,00 € de l'heuredu 1er sept. au 31 oct.",
  ]);
  await expect(todayOf(work)).toHaveText("20,00 € de l'heure");
  await expect(historyOf(work)).toHaveCount(2);
  await checkScreen(page);

  await reopened.getByRole("button", { name: "Annuler" }).click();
  await expect(reopened).toHaveCount(0);
  await expect(work.getByRole("button", { name: "Changer à partir d'une date" })).toBeFocused();
});

test("CPT-12.4 AC5: a rate of 0, 170 hours a week and a day 31 nov. are each said on their field, the sheet stays open and nothing is written", async ({
  page,
}) => {
  await openTheVenuePane(page, "refused");
  const work = sectionOf(page, "Le travail");

  const zero = failCommand(page, {
    command: "setTargetHourlyRate",
    arguments: [{ date: "1er déc. 2026", amount: "0" }],
    refusal: {
      kind: "invalid_input",
      message: "The target hourly rate is above zero, such as 20,00 € an hour.",
      data: { field: "amount", reason: "not_above_zero" },
    },
  });
  const sheet = await openTheRateSheet(page);
  const amount = sheet.getByRole("textbox", { name: "Taux horaire" });
  await amount.fill("0");
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(amount).toHaveAccessibleDescription(
    "Écris un taux au-dessus de zéro, comme 20,00 €.",
  );
  await expect(amount).toHaveAttribute("aria-invalid", "true");
  await expect(amount).toBeFocused();
  expect(zero).toHaveLength(1);

  const noDay = failCommand(page, {
    command: "setTargetHourlyRate",
    arguments: [{ date: "31 nov.", amount: "21" }],
    refusal: {
      kind: "invalid_input",
      message: "The day 31 nov. is not in the calendar.",
      data: { field: "date", reason: "not_a_day" },
    },
  });
  const date = sheet.getByRole("textbox", { name: "À partir du" });
  await date.fill("31 nov.");
  await amount.fill("21");
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(date).toHaveAccessibleDescription(
    "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
  );
  await expect(date).toBeFocused();
  await expect(amount).not.toHaveAttribute("aria-invalid");
  expect(noDay).toHaveLength(1);
  await expect(sheet).toBeVisible();
  await keepScreen(page);
  await sheet.getByRole("button", { name: "Annuler" }).click();

  const tooMany = failCommand(page, {
    command: "setProductionHours",
    arguments: [{ date: "1er déc. 2026", hoursPerWeek: "170", weeksPerYear: "46" }],
    refusal: {
      kind: "invalid_input",
      message:
        "The production hours are above zero and 168 at most per week, the hours a week has, such as 30 h.",
      data: { field: "hoursPerWeek", reason: "out_of_range" },
    },
  });
  await sectionOf(page, "Les heures de production")
    .getByRole("button", { name: "Changer à partir d'une date" })
    .click();
  const hoursSheet = page.getByRole("dialog", { name: "Changer les heures de production" });
  const perWeek = hoursSheet.getByRole("textbox", { name: "Heures par semaine" });
  await perWeek.fill("170");
  await hoursSheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(perWeek).toHaveAccessibleDescription(
    "Écris des heures au-dessus de zéro, 168 au plus, comme 30.",
  );
  await expect(perWeek).toBeFocused();
  expect(tooMany).toHaveLength(1);
  await expect(hoursSheet).toBeVisible();
  // Nothing written: the figures stay those the core read.
  await expect(todayOf(work)).toHaveText("20,00 € de l'heure");
  await expect(todayOf(sectionOf(page, "Les heures de production"))).toHaveText("115 h par mois");
  await checkScreen(page);
});
