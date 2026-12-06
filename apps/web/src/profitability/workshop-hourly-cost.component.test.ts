import type { Page } from "@playwright/test";
import type { ShownWorkSettings, ShownWorkshopHourlyCost } from "../api/bindings.ts";
import { answerCommand } from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  answerTheVenueScreen,
  HOURS_OF_SEPTEMBER,
  THE_CHARGES,
  THE_WORK,
  THE_WORKSHOP,
} from "../testing/venue-of-the-mockup.ts";

// Examples, on the fictional venue of the mockup `Etablissement` on 1 December 2026: the core is
// the test's, in the stage.

const inspectorOf = (page: Page) =>
  page.getByRole("region", { name: "Coût de l'atelier et charges fixes" });

/** The section of the workshop in the inspector, by its title. */
const workshopOf = (page: Page) =>
  inspectorOf(page)
    .locator(".venue-inspector-section")
    .filter({ has: page.getByRole("heading", { name: "Coût horaire de l'atelier" }) });

const HOURS_MISSING = "Saisis les heures de production pour calculer le coût horaire de l'atelier.";

/** The hourly cost of the workshop without production hours, as the core answers it. */
const WITHOUT_HOURS: ShownWorkshopHourlyCost = {
  ...THE_WORKSHOP,
  perHour: null,
  productionHoursPerMonth: null,
  explanation: null,
  missing: HOURS_MISSING,
};

test("CPT-12.9 AC1: on the example data of 1 December 2026, the inspector of Établissement shows the hourly cost of the workshop, 9,00 € an hour, and how the core makes it, beside the fixed charges", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "inspector" });

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText([
    "Coût horaire de l'atelier",
    "Charges fixes",
  ]);
  const workshop = workshopOf(page);
  await expect(workshop.locator(".ui-section-meta")).toHaveText("au 1er déc. 2026");
  await expect(workshop.locator(".ui-figure")).toHaveText("9,00 € de l'heure");
  await expect(workshop.locator(".venue-inspector-text")).toHaveText(
    "1 035 € de charges fixes par mois ÷ 115 h de production. Chaque recette en porte sa part pour son temps de travail.",
  );
  await keepScreen(page);
});

test("CPT-12.9 AC5: without production hours, the workshop says which setting is missing in place of its figure, and shows the cost once the hours set answer it", async ({
  page,
}) => {
  const withoutHours: ShownWorkSettings = {
    ...THE_WORK,
    productionHours: {
      perMonth: null,
      explanation: null,
      missing: HOURS_MISSING,
      values: [],
    },
    workshopHourlyCost: WITHOUT_HOURS,
  };
  answerTheVenueScreen(page, {
    work: withoutHours,
    charges: { ...THE_CHARGES, workshopHourlyCost: WITHOUT_HOURS },
  });
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "workshop-missing" });

  const workshop = workshopOf(page);
  await expect(workshop.locator(".ui-section-meta")).toHaveText("au 1er déc. 2026");
  await expect(workshop.locator(".venue-inspector-text")).toHaveText(HOURS_MISSING);
  await expect(workshop.locator(".ui-figure")).toHaveCount(0);
  await keepScreen(page);

  // The hours set from today answer the work with the cost of the workshop they give.
  const set = answerCommand(page, {
    command: "setProductionHours",
    arguments: [{ date: "1er déc. 2026", hoursPerWeek: "30", weeksPerYear: "46" }],
    answer: {
      ...THE_WORK,
      productionHours: { ...THE_WORK.productionHours, values: [{ ...HOURS_OF_SEPTEMBER }] },
    },
  });
  await page
    .getByRole("main")
    .locator(".ui-section")
    .filter({ has: page.locator(".ui-section-title", { hasText: /^Les heures de production$/u }) })
    .getByRole("button", { name: "Changer à partir d'une date" })
    .click();
  const sheet = page.getByRole("dialog", { name: "Changer les heures de production" });
  await sheet.getByRole("textbox", { name: "Heures par semaine" }).fill("30");
  await sheet.getByRole("textbox", { name: "Semaines par an" }).fill("46");
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  expect(set).toHaveLength(1);
  await expect(workshop.locator(".ui-figure")).toHaveText("9,00 € de l'heure");
  await expect(workshop.locator(".venue-inspector-text")).toHaveText(
    "1 035 € de charges fixes par mois ÷ 115 h de production. Chaque recette en porte sa part pour son temps de travail.",
  );
  await checkScreen(page);
});
