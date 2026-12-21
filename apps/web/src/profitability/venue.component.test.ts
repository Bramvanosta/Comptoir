import type { Page } from "@playwright/test";
import type { ShownWorkSettings, ShownWorkshopHourlyCost } from "../api/bindings.ts";
import { answerCommand, failToReachCommand } from "../testing/command-answers.ts";
import { scrollingBeyondTheColumns } from "../testing/geometry.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  answerTheVenueScreen,
  RATE_OF_NOVEMBER,
  RATE_OF_SEPTEMBER,
  THE_CHARGES,
  THE_VENUE,
  THE_WORK,
  THE_WORKSHOP,
} from "../testing/venue-of-the-mockup.ts";

// Examples, on the fictional venue of the mockups `Etablissement-charges` and `Etablissement-vide`
// on 1 December 2026: the core is the test's, in the stage. The settings of the venue are given in
// Réglages (acceptance of 0.3.0-rc.2, CPT-35); the page sums them up.

const NBSP = " ";

const mainOf = (page: Page) => page.getByRole("main");
const headOf = (page: Page) =>
  mainOf(page).getByRole("region", { name: "Coût horaire de l'atelier" });
const summaryOf = (page: Page) => headOf(page).locator(".venue-summary-line");
const comingOf = (page: Page) => headOf(page).locator(".venue-summary-coming");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Charge fixe" });

const WORKSHOP_SAID =
  "1 035 € de charges fixes par mois ÷ 115 h de production. Chaque recette en porte sa part pour son temps de travail.";
const HOURS_MISSING = "Saisis les heures de production pour calculer le coût horaire de l'atelier.";
const RATE_MISSING =
  "Saisis un taux horaire cible pour compter le travail dans le coût complet des recettes.";

/** The hourly cost of the workshop without production hours, as the core answers it. */
const WITHOUT_HOURS: ShownWorkshopHourlyCost = {
  ...THE_WORKSHOP,
  perHour: null,
  productionHoursPerMonth: null,
  explanation: null,
  missing: HOURS_MISSING,
};

test("CPT-35: on the example data of 1 December 2026, Établissement shows the hourly cost of the workshop in its head, the settings in one line and « Modifier dans les Réglages », then the charges beside the first one selected", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "default" });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Établissement");
  await expect(main).toContainText("7 charges fixes, 1 035 € par mois");
  await expect(main.getByRole("button", { name: "Nouvelle charge" })).toBeVisible();
  const head = headOf(page);
  await expect(head.locator(".venue-cost-day")).toHaveText("au 1er déc. 2026");
  await expect(head.locator(".ui-figure")).toHaveText(`9,00${NBSP}€ de l'heure`);
  await expect(head.locator(".venue-cost-said")).toHaveText(WORKSHOP_SAID);
  await expect(summaryOf(page)).toHaveText(
    `20,00${NBSP}€ de l'heure, 115 h par mois, assujettie à la TVA`,
  );
  await expect(summaryOf(page)).not.toHaveAttribute("data-missing");
  await expect(comingOf(page)).toHaveCount(0);
  await expect(head.getByRole("button", { name: "Modifier dans les Réglages" })).toBeVisible();
  // No field of a setting is left on the page.
  await expect(main.getByRole("combobox")).toHaveCount(0);
  await expect(main.getByRole("radiogroup", { name: "TVA" })).toHaveCount(0);
  await expect(main.getByRole("button", { name: "Changer à partir d'une date" })).toHaveCount(0);
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Abonnements");
  await keepScreen(page);
});

test("CPT-35: a rate to come is said in one sentence under the summary", async ({ page }) => {
  const withJanuary: ShownWorkSettings = {
    ...THE_WORK,
    targetHourlyRate: {
      ...THE_WORK.targetHourlyRate,
      values: [
        {
          id: "00000000-0000-4000-8000-000000009303",
          date: "2027-01-01",
          amount: `22,00${NBSP}€`,
          value: "22,00",
          label: `22,00${NBSP}€ de l'heure`,
          held: "à partir du 1er janv. 2027",
          standing: "waiting",
        },
        { ...RATE_OF_NOVEMBER, held: "du 1er nov. au 31 déc." },
        RATE_OF_SEPTEMBER,
      ],
    },
  };
  answerTheVenueScreen(page, { work: withJanuary });
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "rate-coming" });

  await expect(comingOf(page)).toHaveText(
    `Le taux horaire passe à 22,00${NBSP}€ à partir du 1er janv. 2027.`,
  );
  await keepScreen(page);
});

test("CPT-35: « Modifier dans les Réglages » opens Réglages on Établissement, and a window that does not open is said", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "to-settings" });
  const button = headOf(page).getByRole("button", { name: "Modifier dans les Réglages" });

  const opened = answerCommand(page, {
    command: "openSettings",
    arguments: ["venue"],
    answer: null,
  });
  await button.click();
  await expect.poll(() => opened.length).toBe(1);
  await expect(headOf(page).getByRole("alert")).toHaveCount(0);

  failToReachCommand(page, { command: "openSettings", arguments: ["venue"] });
  await button.click();
  await expect(headOf(page).getByRole("alert")).toHaveText(
    "Réglages n'a pas pu s'ouvrir. Réessaie dans un instant.",
  );
  await checkScreen(page);
});

test("CPT-35: on a new station, the cost says what it misses, the summary says in the warning colour what is left to give, and the empty state takes the place of the table, without an inspector", async ({
  page,
}) => {
  const noWorkshop: ShownWorkshopHourlyCost = {
    ...WITHOUT_HOURS,
    fixedChargesPerMonth: `0${NBSP}€`,
  };
  answerTheVenueScreen(page, {
    venue: { ...THE_VENUE, name: null },
    work: {
      ...THE_WORK,
      targetHourlyRate: { amount: null, missing: RATE_MISSING, values: [] },
      productionHours: { perMonth: null, explanation: null, missing: HOURS_MISSING, values: [] },
      workshopHourlyCost: noWorkshop,
    },
    charges: {
      ...THE_CHARGES,
      totalPerMonth: `0${NBSP}€`,
      totalSaid: `0${NBSP}€ par mois`,
      charges: [],
      workshopHourlyCost: noWorkshop,
    },
  });
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "empty" });

  const main = mainOf(page);
  await expect(main).toContainText("Ce que coûtent une heure de travail et une heure d'atelier");
  await expect(headOf(page).locator(".venue-cost-said")).toHaveText(HOURS_MISSING);
  await expect(headOf(page).locator(".ui-figure")).toHaveCount(0);
  await expect(summaryOf(page)).toHaveText(
    "Taux horaire cible et heures de production à donner, assujettie à la TVA",
  );
  await expect(summaryOf(page)).toHaveAttribute("data-missing", "");
  await expect(main.getByRole("table")).toHaveCount(0);
  await expect(main).toContainText("Pas encore de charge fixe");
  await expect(inspectorOf(page)).toHaveCount(0);
  await keepScreen(page);

  await main.getByRole("button", { name: "Ajouter une charge" }).click();
  await expect(inspectorOf(page).getByRole("form", { name: "Nouvelle charge" })).toBeVisible();
  await checkScreen(page);
});

test("CPT-12.9 AC5, CPT-35: without production hours, the head says which setting is missing in place of the figure", async ({
  page,
}) => {
  answerTheVenueScreen(page, {
    work: {
      ...THE_WORK,
      productionHours: { perMonth: null, explanation: null, missing: HOURS_MISSING, values: [] },
      workshopHourlyCost: WITHOUT_HOURS,
    },
    charges: { ...THE_CHARGES, workshopHourlyCost: WITHOUT_HOURS },
  });
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "workshop-missing" });

  await expect(headOf(page).locator(".venue-cost-day")).toHaveText("au 1er déc. 2026");
  await expect(headOf(page).locator(".venue-cost-said")).toHaveText(HOURS_MISSING);
  await expect(headOf(page).locator(".ui-figure")).toHaveCount(0);
  await expect(summaryOf(page)).toHaveText(
    `20,00${NBSP}€ de l'heure, heures de production à donner, assujettie à la TVA`,
  );
  await expect(summaryOf(page)).toHaveAttribute("data-missing", "");
  await keepScreen(page);
});

test("CPT-32: the content and the inspector each scroll on their own under the toolbar, and neither the window nor the column that holds both scrolls", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "columns" });
  await expect(inspectorOf(page)).toBeVisible();

  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
});
