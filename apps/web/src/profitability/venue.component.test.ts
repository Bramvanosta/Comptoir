import type { Locator, Page } from "@playwright/test";
import type { ShownHours, ShownVenue, ShownWorkSettings } from "../api/bindings.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { scrollingBeyondTheColumns } from "../testing/geometry.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  answerTheVenueScreen,
  HOURS_EXPLAINED,
  HOURS_OF_SEPTEMBER,
  LISBON,
  THE_VENUE,
  THE_WORK,
  VENUE_NAME,
} from "../testing/venue-of-the-mockup.ts";

// Examples, on the fictional venue of the mockup `Etablissement` on 1 December 2026: the core is
// the test's, in the stage.

const mainOf = (page: Page) => page.getByRole("main");
const nameField = (page: Page) => mainOf(page).getByRole("textbox", { name: "Nom" });
const zoneSelect = (page: Page) => mainOf(page).getByRole("combobox", { name: "Fuseau horaire" });
const vatChoice = (page: Page, name: string) =>
  mainOf(page).getByRole("radiogroup", { name: "TVA" }).getByRole("radio", { name });

/** The panel of a section of the content, by its title. */
const sectionOf = (page: Page, title: string): Locator =>
  mainOf(page)
    .locator(".ui-section")
    // By its title as drawn: the page under a sheet is hidden from assistive technology.
    .filter({ has: page.locator(".ui-section-title", { hasText: new RegExp(`^${title}$`, "u") }) });

test("CPT-12.4 AC1: on the example data of 1 December 2026, Établissement shows its toolbar, the venue, the work and the production hours as the mockup draws them", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "default" });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Établissement");
  await expect(main).toContainText("Ce que coûtent une heure de travail et une heure d'atelier");
  await expect(main.locator(".ui-content").getByRole("heading", { level: 2 })).toHaveText([
    "L'établissement",
    "Le travail",
    "Les heures de production",
  ]);
  await expect(nameField(page)).toHaveValue(VENUE_NAME);
  await expect(zoneSelect(page)).toHaveText("Europe/Paris, heure de Paris");
  await expect(zoneSelect(page)).toHaveAccessibleDescription(
    "Il dit quel jour on est : un prix daté de demain attend minuit pour compter.",
  );
  await expect(vatChoice(page, "Assujettie à la TVA")).toHaveAttribute("aria-checked", "true");
  await expect(vatChoice(page, "Sans TVA")).toHaveAttribute("aria-checked", "false");

  const work = sectionOf(page, "Le travail");
  await expect(work.locator(".ui-figure")).toHaveText("20,00 € de l'heure");
  await expect(work.locator(".ui-line")).toHaveText([
    "20,00 € de l'heuredepuis le 1er nov. 2026",
    "18,00 € de l'heuredu 1er sept. au 31 oct.",
  ]);
  await expect(work).toContainText(
    "Ce que vaut une heure de ton travail. Ce n'est pas un salaire : c'est ce que chaque minute de travail d'une étape coûte à la recette.",
  );
  const hours = sectionOf(page, "Les heures de production");
  await expect(hours.locator(".ui-figure")).toHaveText("115 h par mois en moyenne");
  await expect(hours.getByRole("note")).toHaveText(HOURS_EXPLAINED);
  await expect(hours.locator(".ui-line")).toHaveText([
    "30 h par semaine, 46 semaines par andepuis le 1er sept. 2026",
  ]);
  for (const section of [work, hours]) {
    await expect(
      section.getByRole("button", { name: "Changer à partir d'une date" }),
    ).toBeVisible();
  }
  await keepScreen(page);
});

test("CPT-12.4 AC1: a setting never given shows the core's sentence in place of its figure, and its button", async ({
  page,
}) => {
  const RATE_MISSING =
    "Saisis un taux horaire cible pour compter le travail dans le coût complet des recettes.";
  const HOURS_MISSING =
    "Saisis les heures de production pour calculer le coût horaire de l'atelier.";
  answerTheVenueScreen(page, {
    venue: { ...THE_VENUE, name: null },
    work: {
      ...THE_WORK,
      targetHourlyRate: { amount: null, missing: RATE_MISSING, values: [] },
      productionHours: { perMonth: null, explanation: null, missing: HOURS_MISSING, values: [] },
    },
  });
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "not-given" });

  await expect(nameField(page)).toHaveValue("");
  await expect(nameField(page)).toHaveAttribute("placeholder", "Le nom de ton établissement");
  for (const [title, missing] of [
    ["Le travail", RATE_MISSING],
    ["Les heures de production", HOURS_MISSING],
  ] as const) {
    const section = sectionOf(page, title);
    await expect(section).toContainText(missing);
    await expect(section.locator(".ui-figure")).toHaveCount(0);
    await expect(section.locator(".ui-line")).toHaveCount(0);
    await expect(
      section.getByRole("button", { name: "Changer à partir d'une date" }),
    ).toBeVisible();
  }
  await keepScreen(page);
});

test("CPT-12.4 AC2: the name, the time zone and the VAT changed are each sent, and the screen opened again holds them", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "changed" });
  const renamed: ShownVenue = { ...THE_VENUE, name: "Salon exemple" };
  const moved: ShownVenue = { ...renamed, timeZone: LISBON.name, timeZoneShown: LISBON.shown };
  const exempt: ShownVenue = { ...moved, subjectToVat: false };
  const renaming = answerCommand(page, {
    command: "changeVenue",
    arguments: [{ name: "Salon exemple" }],
    answer: renamed,
  });
  const moving = answerCommand(page, {
    command: "changeVenue",
    arguments: [{ timeZone: LISBON.name }],
    answer: moved,
  });
  const exempting = answerCommand(page, {
    command: "changeVenue",
    arguments: [{ subjectToVat: false }],
    answer: exempt,
  });

  await nameField(page).fill("Salon exemple");
  await nameField(page).press("Enter");
  await expect.poll(() => renaming.length).toBe(1);
  await zoneSelect(page).click();
  await page.getByRole("option", { name: LISBON.shown }).click();
  await expect(zoneSelect(page)).toHaveText(LISBON.shown);
  await vatChoice(page, "Sans TVA").click();
  await expect(vatChoice(page, "Sans TVA")).toHaveAttribute("aria-checked", "true");
  // Left, the name the core holds is not sent again.
  await nameField(page).blur();
  expect([renaming.length, moving.length, exempting.length]).toEqual([1, 1, 1]);
  await checkScreen(page);

  answerTheVenueScreen(page, { venue: exempt });
  await page.reload();
  await expect(nameField(page)).toHaveValue("Salon exemple");
  await expect(zoneSelect(page)).toHaveText(LISBON.shown);
  await expect(vatChoice(page, "Sans TVA")).toHaveAttribute("aria-checked", "true");
  await keepScreen(page);
});

test("CPT-12.4 AC2: a name the core refuses shows its message on the field, and the venue keeps its name", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "name-refused" });
  const refused = failCommand(page, {
    command: "changeVenue",
    arguments: [{ name: "" }],
    refusal: {
      kind: "invalid_input",
      message: "The name of a venue is not empty.",
      data: { field: "name", reason: "empty" },
    },
  });

  await nameField(page).fill("");
  await nameField(page).press("Tab");

  await expect(nameField(page)).toHaveAttribute("aria-invalid", "true");
  await expect(nameField(page)).toHaveAccessibleDescription("Écris le nom de l'établissement.");
  expect(refused).toHaveLength(1);
  // The sidebar keeps the name the core holds.
  await expect(page.getByRole("navigation").getByText(VENUE_NAME, { exact: true })).toBeVisible();
  await keepScreen(page);
});

test("CPT-12.4 AC4: production hours of 32 hours a week and 46 weeks saved from today show what the core answers in the figure and its history", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "hours-from-today" });
  const ofToday: ShownHours = {
    id: "00000000-0000-4000-8000-000000009402",
    date: "2026-12-01",
    hoursPerWeek: "32",
    weeksPerYear: "46",
    label: "32 h par semaine, 46 semaines par an",
    held: "depuis le 1er déc. 2026",
    standing: "current",
  };
  const answered: ShownWorkSettings = {
    ...THE_WORK,
    productionHours: {
      perMonth: "122,667 h",
      explanation:
        "32 h par semaine × 46 semaines travaillées ÷ 12 mois. Les semaines de fermeture ne produisent rien, mais le loyer court quand même : elles comptent dans le coût de l'atelier.",
      missing: null,
      values: [
        ofToday,
        { ...HOURS_OF_SEPTEMBER, held: "du 1er sept. au 30 nov.", standing: "past" },
      ],
    },
  };
  const set = answerCommand(page, {
    command: "setProductionHours",
    arguments: [{ date: "1er déc. 2026", hoursPerWeek: "32", weeksPerYear: "46" }],
    answer: answered,
  });
  const hours = sectionOf(page, "Les heures de production");

  await hours.getByRole("button", { name: "Changer à partir d'une date" }).click();
  const sheet = page.getByRole("dialog", { name: "Changer les heures de production" });
  await expect(sheet.getByRole("textbox", { name: "À partir du" })).toHaveValue("1er déc. 2026");
  const perWeek = sheet.getByRole("textbox", { name: "Heures par semaine" });
  await expect(perWeek).toBeFocused();
  await expect(perWeek).toHaveValue("30");
  await expect(sheet.getByRole("textbox", { name: "Semaines par an" })).toHaveValue("46");
  await perWeek.fill("32");
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  expect(set).toHaveLength(1);
  await expect(hours.locator(".ui-figure")).toHaveText("122,667 h par mois en moyenne");
  await expect(hours.locator(".ui-line")).toHaveText([
    "32 h par semaine, 46 semaines par andepuis le 1er déc. 2026",
    "30 h par semaine, 46 semaines par andu 1er sept. au 30 nov.",
  ]);
  await keepScreen(page);
});

test("CPT-32: the content and the inspector each scroll on their own under the toolbar, and neither the window nor the column that holds both scrolls", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "columns" });
  await expect(nameField(page)).toHaveValue(VENUE_NAME);

  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
});
