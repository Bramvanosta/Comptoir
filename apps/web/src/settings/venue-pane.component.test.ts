import type { Locator, Page } from "@playwright/test";
import type {
  ShownHours,
  ShownKwhPrice,
  ShownRate,
  ShownVenue,
  ShownWorkSettings,
} from "../api/bindings.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  nameTheScreen,
  openScreen,
  Screen,
  test,
} from "../testing/stage.ts";
import {
  answerTheVenuePane,
  HOURS_EXPLAINED,
  HOURS_OF_SEPTEMBER,
  LISBON,
  RATE_OF_NOVEMBER,
  RATE_OF_SEPTEMBER,
  THE_KWH,
  THE_VENUE,
  THE_WORK,
  VENUE_NAME,
} from "../testing/venue-of-the-mockup.ts";

// Examples, on the fictional venue of the mockup `Reglages-etablissement` on 1 December 2026: the
// core is the test's, in the stage. The settings of the venue moved from Établissement and
// Appareils to this pane (acceptance of 0.3.0-rc.2, CPT-35).

const NBSP = " ";

const mainOf = (page: Page) => page.getByRole("main");
const tab = (page: Page, name: string) =>
  page.getByRole("tablist", { name: "Réglages" }).getByRole("tab", { name });
const nameField = (page: Page) => mainOf(page).getByRole("textbox", { name: "Nom" });
const zoneSelect = (page: Page) => mainOf(page).getByRole("combobox", { name: "Fuseau horaire" });
const vatChoice = (page: Page, name: string) =>
  mainOf(page).getByRole("radiogroup", { name: "TVA" }).getByRole("radio", { name });

/** A section of the pane, by its label as drawn: the pane under a sheet is hidden from assistive technology. */
const sectionOf = (page: Page, title: string): Locator =>
  mainOf(page)
    .locator(".settings-section")
    .filter({ has: page.locator(".settings-label", { hasText: new RegExp(`^${title}$`, "u") }) });

/** The value of today at the end of the row of a setting. */
const todayOf = (section: Locator) => section.locator(".venue-today");
/** The lines of the history under a setting. */
const historyOf = (section: Locator) => section.locator(".venue-history-line");

/** The rate of January 2027 of the mockup, 22,00 € an hour, waiting for its day. */
const RATE_OF_JANUARY: ShownRate = {
  id: "00000000-0000-4000-8000-000000009303",
  date: "2027-01-01",
  amount: `22,00${NBSP}€`,
  value: "22,00",
  label: `22,00${NBSP}€ de l'heure`,
  held: "à partir du 1er janv. 2027",
  standing: "waiting",
};

/** The work of the mockup, the rate of January 2027 to come. */
const WITH_JANUARY: ShownWorkSettings = {
  ...THE_WORK,
  targetHourlyRate: {
    ...THE_WORK.targetHourlyRate,
    values: [
      RATE_OF_JANUARY,
      { ...RATE_OF_NOVEMBER, held: "depuis le 1er nov. 2026" },
      RATE_OF_SEPTEMBER,
    ],
  },
};

/** Réglages opened on its pane Établissement, the core answering what it reads. */
async function openTheVenuePane(
  page: Page,
  state: string,
  answers: Parameters<typeof answerTheVenuePane>[1] = {},
): Promise<void> {
  answerTheVenuePane(page, answers);
  await openScreen(page, { screen: Screen.SettingsVenue, state, path: "/reglages?onglet=venue" });
}

test("CPT-35: Réglages opened on Établissement shows its tab between Général and Données, the name, the time zone and the VAT, then the work, the hours and the energy, each its value of today and its history, the value to come marked", async ({
  page,
}) => {
  await openTheVenuePane(page, "default", { work: WITH_JANUARY });

  await expect(page.getByRole("tablist", { name: "Réglages" }).getByRole("tab")).toHaveText([
    "Général",
    "Établissement",
    "Données",
    "Assistant",
    "Mises à jour",
  ]);
  await expect(tab(page, "Établissement")).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Établissement");
  await expect(mainOf(page).getByRole("heading", { level: 2 })).toHaveText([
    "Le travail",
    "Les heures de production",
    "L'énergie",
  ]);
  await expect(nameField(page)).toHaveValue(VENUE_NAME);
  await expect(mainOf(page)).toContainText(
    "Dans la barre latérale et en tête des fiches imprimées.",
  );
  await expect(zoneSelect(page)).toHaveText("Europe/Paris, heure de Paris");
  await expect(mainOf(page)).toContainText(
    "Il dit quel jour on est : un prix daté de demain attend minuit pour compter.",
  );
  await expect(vatChoice(page, "Assujettie à la TVA")).toHaveAttribute("aria-checked", "true");
  await expect(vatChoice(page, "Sans TVA")).toHaveAttribute("aria-checked", "false");

  const work = sectionOf(page, "Le travail");
  await expect(todayOf(work)).toHaveText(`20,00${NBSP}€ de l'heure`);
  await expect(work).toContainText(
    "Ce que vaut une heure de ton travail : chaque minute d'une étape le coûte à la recette.",
  );
  await expect(historyOf(work)).toHaveText([
    `22,00${NBSP}€ de l'heureà venirà partir du 1er janv. 2027`,
    `20,00${NBSP}€ de l'heuredepuis le 1er nov. 2026`,
    `18,00${NBSP}€ de l'heuredu 1er sept. au 31 oct.`,
  ]);
  const hours = sectionOf(page, "Les heures de production");
  await expect(todayOf(hours)).toHaveText("115 h par mois");
  await expect(hours).toContainText(HOURS_EXPLAINED);
  await expect(historyOf(hours)).toHaveText([
    "30 h par semaine, 46 semaines par andepuis le 1er sept. 2026",
  ]);
  const energy = sectionOf(page, "L'énergie");
  await expect(todayOf(energy)).toHaveText(`0,25${NBSP}€ le kWh`);
  await expect(energy).toContainText(
    "Hors taxes, celui de ton contrat. L'énergie de chaque étape le compte.",
  );
  await expect(historyOf(energy)).toHaveText([
    `0,25${NBSP}€ le kWhdepuis le 1er août 2026`,
    `0,22${NBSP}€ le kWhdu 1er janv. au 31 juil.`,
  ]);
  for (const section of [work, hours, energy]) {
    await expect(
      section.getByRole("button", { name: "Changer à partir d'une date" }),
    ).toBeVisible();
  }
  await keepScreen(page);
});

test("CPT-35: Réglages open shows Établissement when the main window asks for it", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readAppearance",
    arguments: [],
    answer: { chosen: "automatic", choosable: true },
  });
  answerTheVenuePane(page);
  await openScreen(page, { screen: Screen.SettingsVenue, state: "asked" });
  await expect(tab(page, "Général")).toHaveAttribute("aria-selected", "true");

  // What the core sends into the window already open when « Modifier dans les Réglages » is pressed.
  await page.evaluate(() =>
    window.dispatchEvent(new CustomEvent("comptoir:settings-pane", { detail: "venue" })),
  );

  await expect(tab(page, "Établissement")).toHaveAttribute("aria-selected", "true");
  await expect(nameField(page)).toHaveValue(VENUE_NAME);
  await checkScreen(page);
});

test("CPT-12.4 AC1, CPT-35: a setting never given shows the core's sentence in place of its value, and its button", async ({
  page,
}) => {
  const RATE_MISSING =
    "Saisis un taux horaire cible pour compter le travail dans le coût complet des recettes.";
  const HOURS_MISSING =
    "Saisis les heures de production pour calculer le coût horaire de l'atelier.";
  const noKwh: ShownKwhPrice = { day: "2026-12-01", amount: null, values: [] };
  await openTheVenuePane(page, "not-given", {
    venue: { ...THE_VENUE, name: null },
    work: {
      ...THE_WORK,
      targetHourlyRate: { amount: null, missing: RATE_MISSING, values: [] },
      productionHours: { perMonth: null, explanation: null, missing: HOURS_MISSING, values: [] },
    },
    kwh: noKwh,
  });

  await expect(nameField(page)).toHaveValue("");
  await expect(nameField(page)).toHaveAttribute("placeholder", "Le nom de ton établissement");
  for (const [title, missing] of [
    ["Le travail", RATE_MISSING],
    ["Les heures de production", HOURS_MISSING],
    ["L'énergie", "Saisis le prix du kWh pour compter l'énergie des étapes."],
  ] as const) {
    const section = sectionOf(page, title);
    await expect(section).toContainText(missing);
    await expect(todayOf(section)).toHaveCount(0);
    await expect(historyOf(section)).toHaveCount(0);
    await expect(
      section.getByRole("button", { name: "Changer à partir d'une date" }),
    ).toBeVisible();
  }
  await keepScreen(page);
});

test("CPT-12.4 AC2: the name, the time zone and the VAT changed are each sent, and the pane opened again holds them", async ({
  page,
}) => {
  await openTheVenuePane(page, "changed");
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

  answerTheVenuePane(page, { venue: exempt });
  await page.reload();
  await expect(nameField(page)).toHaveValue("Salon exemple");
  await expect(zoneSelect(page)).toHaveText(LISBON.shown);
  await expect(vatChoice(page, "Sans TVA")).toHaveAttribute("aria-checked", "true");
  await keepScreen(page);
});

test("CPT-12.4 AC2: a name the core refuses shows its message on the field", async ({ page }) => {
  await openTheVenuePane(page, "name-refused");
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
  await keepScreen(page);
});

test("CPT-12.4 AC4: production hours of 32 hours a week and 46 weeks saved from today show what the core answers in the value of today and its history", async ({
  page,
}) => {
  await openTheVenuePane(page, "hours-from-today");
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
  await expect(todayOf(hours)).toHaveText("122,667 h par mois");
  await expect(historyOf(hours)).toHaveText([
    "32 h par semaine, 46 semaines par andepuis le 1er déc. 2026",
    "30 h par semaine, 46 semaines par andu 1er sept. au 30 nov.",
  ]);
  await keepScreen(page);
});

test("CPT-11.6 AC5, CPT-35: a price of the kWh saved from today in L'énergie changes its value and its history; a day the core cannot read is refused on its field", async ({
  page,
}) => {
  await openTheVenuePane(page, "kwh-price");
  const energy = sectionOf(page, "L'énergie");
  await energy.getByRole("button", { name: "Changer à partir d'une date" }).click();
  const sheet = page.getByRole("dialog", { name: "Changer le prix du kWh" });
  const from = sheet.getByRole("textbox", { name: "À partir du" });
  const price = sheet.getByRole("textbox", { name: "Prix du kWh" });
  await expect(price).toBeFocused();
  await expect(price).toHaveValue(`0,25${NBSP}€`);

  const unread = failCommand(page, {
    command: "setKwhPrice",
    arguments: [{ date: "31 févr. 2026", amount: "0,27 €" }],
    refusal: {
      kind: "invalid_input",
      message: "date: not_a_day",
      data: { field: "date", reason: "not_a_day" },
    },
  });
  await from.fill("31 févr. 2026");
  await price.fill("0,27 €");
  await sheet.getByRole("button", { name: "Enregistrer" }).click();
  await expect(from).toHaveAccessibleDescription(
    "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
  );
  await expect(from).toBeFocused();
  expect(unread).toHaveLength(1);
  await keepScreen(page);

  const [current, ...before] = THE_KWH.values;
  const saved = answerCommand(page, {
    command: "setKwhPrice",
    arguments: [{ date: "1er déc. 2026", amount: "0,27 €" }],
    answer: {
      day: "2026-12-01",
      amount: `0,27${NBSP}€`,
      values: [
        {
          id: "00000000-0000-4000-8000-000000011703",
          date: "2026-12-01",
          amount: `0,27${NBSP}€`,
          value: "0,27",
          held: "depuis le 1er déc. 2026",
          standing: "current",
        },
        ...(current === undefined
          ? []
          : [{ ...current, held: "du 1er août au 30 nov.", standing: "past" as const }]),
        ...before,
      ],
    },
  });
  await from.fill("1er déc. 2026");
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  expect(saved).toHaveLength(1);
  await expect(todayOf(energy)).toHaveText(`0,27${NBSP}€ le kWh`);
  await expect(historyOf(energy)).toHaveText([
    `0,27${NBSP}€ le kWhdepuis le 1er déc. 2026`,
    `0,25${NBSP}€ le kWhdu 1er août au 30 nov.`,
    `0,22${NBSP}€ le kWhdu 1er janv. au 31 juil.`,
  ]);
  await checkScreen(page);
});

/** The venue of the mockup with another logo or colour, as the core answers it once changed. */
function venueWith(
  logo: string,
  name: string,
  colour: string,
  colourName: string,
  hex: string,
): ShownVenue {
  return {
    ...THE_VENUE,
    logo,
    colour,
    mark: { icon: logo, letter: null, colour, hex, said: `Logo : ${name}, sur ${colourName}` },
  };
}

const logoOf = (page: Page, said: string) => mainOf(page).getByRole("img", { name: said });
const logoPopover = (page: Page) => page.getByRole("dialog", { name: "Logo et couleur" });
const colourChoice = (page: Page, name: string) =>
  logoPopover(page).getByRole("group", { name: "Couleur" }).getByRole("button", { name });

test("CPT-27.25 AC4, AC5: the row Logo et couleur shows the cupcake on the plum under the name; Changer opens the searched grid of the catalogue by its groups and the eight colours, a logo and a colour chosen show at once on the row, the popover staying open until Escape", async ({
  page,
}) => {
  await openTheVenuePane(page, "logo");

  await expect(mainOf(page)).toContainText(
    "Logo et couleurEn tête du dossier PDF : sa couverture, un filet sur chaque page et ses graphiques",
  );
  await expect(logoOf(page, "Logo : Cupcake, sur Prune")).toBeVisible();
  await keepScreen(page);

  await mainOf(page).getByRole("button", { name: "Changer", exact: true }).click();
  const popover = logoPopover(page);
  await expect(popover.getByRole("combobox", { name: "Chercher une icône" })).toBeFocused();
  await expect(popover.getByRole("listbox", { name: "Icônes" })).toBeVisible();
  await expect(popover.getByRole("toolbar", { name: "Groupes d'icônes" })).toBeVisible();
  await expect(
    popover
      .getByRole("listbox", { name: "Icônes" })
      .getByRole("option", { name: "Cupcake" })
      .first(),
  ).toHaveAttribute("aria-selected", "true");
  const colours = popover.getByRole("group", { name: "Couleur" }).getByRole("button");
  await expect(colours).toHaveCount(8);
  expect(
    await colours.evaluateAll((buttons) => buttons.map((b) => b.getAttribute("aria-label"))),
  ).toEqual(["Prune", "Framboise", "Brique", "Caramel", "Olive", "Sapin", "Canard", "Marine"]);
  await expect(colourChoice(page, "Prune")).toHaveAttribute("aria-pressed", "true");
  await expect(popover).toContainText(
    "Foncée, pour le blanc du logo ; imprimée en noir et blanc, elle reste un gris foncé.",
  );
  nameTheScreen(page, { screen: Screen.SettingsVenue, state: "logo-choice" });
  await keepScreen(page);

  const withTheCroissant = venueWith("croissant", "Croissant", "plum", "Prune", "#5b2350");
  const relogo = answerCommand(page, {
    command: "changeVenue",
    arguments: [{ logo: "croissant" }],
    answer: withTheCroissant,
  });
  await popover
    .getByRole("listbox", { name: "Icônes" })
    .getByRole("option", { name: "Croissant" })
    .first()
    .click();
  await expect(logoOf(page, "Logo : Croissant, sur Prune")).toBeVisible();
  await expect(popover).toBeVisible();
  expect(relogo).toHaveLength(1);

  const recolour = answerCommand(page, {
    command: "changeVenue",
    arguments: [{ colour: "raspberry" }],
    answer: venueWith("croissant", "Croissant", "raspberry", "Framboise", "#a3294f"),
  });
  await colourChoice(page, "Framboise").click();
  await expect(logoOf(page, "Logo : Croissant, sur Framboise")).toBeVisible();
  await expect(colourChoice(page, "Framboise")).toHaveAttribute("aria-pressed", "true");
  await expect(colourChoice(page, "Prune")).toHaveAttribute("aria-pressed", "false");
  await expect(popover).toBeVisible();
  expect(recolour).toHaveLength(1);
  nameTheScreen(page, { screen: Screen.SettingsVenue, state: "logo-chosen" });
  await keepScreen(page);

  await page.keyboard.press("Escape");
  await expect(popover).toBeHidden();
  await expect(mainOf(page).getByRole("button", { name: "Changer", exact: true })).toBeFocused();
});

test("CPT-27.25 AC4, AC5: a colour the core refuses is said in the popover, the row unchanged", async ({
  page,
}) => {
  await openTheVenuePane(page, "logo-refused");
  const refused = failCommand(page, {
    command: "changeVenue",
    arguments: [{ colour: "navy" }],
    refusal: {
      kind: "invalid_input",
      message: "the colour is none of the set",
      data: { field: "colour" },
    },
  });

  await mainOf(page).getByRole("button", { name: "Changer", exact: true }).click();
  await colourChoice(page, "Marine").click();

  await expect(logoPopover(page).getByRole("alert")).toHaveText(
    "Choisis une des couleurs proposées.",
  );
  await expect(logoOf(page, "Logo : Cupcake, sur Prune")).toBeVisible();
  expect(refused).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-27.25 AC5: a venue with neither logo nor colour shows the first letter of its name on the plum", async ({
  page,
}) => {
  await openTheVenuePane(page, "logo-neither", {
    venue: {
      ...THE_VENUE,
      logo: null,
      colour: null,
      mark: {
        icon: null,
        letter: "P",
        colour: "plum",
        hex: "#5b2350",
        said: "Logo : P, sur Prune",
      },
    },
  });

  await expect(logoOf(page, "Logo : P, sur Prune")).toHaveText("P");
  await mainOf(page).getByRole("button", { name: "Changer", exact: true }).click();
  await expect(
    logoPopover(page).getByRole("listbox", { name: "Icônes" }).locator('[aria-selected="true"]'),
  ).toHaveCount(1);
  await expect(colourChoice(page, "Prune")).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Escape");
  await keepScreen(page);
});
