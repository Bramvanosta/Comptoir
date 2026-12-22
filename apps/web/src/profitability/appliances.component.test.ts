import type { Locator, Page } from "@playwright/test";
import type { AppliancesOnTheirPage } from "../api/bindings.ts";
import {
  APPLIANCES,
  answerTheAppliancesScreen,
  applianceOf,
  DECK_OVEN,
  MIXER,
  OVEN,
  OVEN_USES,
  onItsPage,
  sidebarCounting,
  THE_APPLIANCES,
} from "../testing/appliances-of-the-example.ts";
import { answerCommand, failCommand, failToReachCommand } from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data of M2 read on 1 December 2026, the day of the mockups
// `Appareils-table`, `Appareils-nouveau`, `Appareils-vide` and `Rentabilite-appareil-relier`: the
// core is the test's, in the stage.

const NBSP = "\u00a0";

const mainOf = (page: Page) => page.getByRole("main");
const contentOf = (page: Page) => mainOf(page).locator(".ui-content");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Appareil" });
/** The price of the kWh summed up in the head of the content. */
const kwhSummaryOf = (page: Page) => contentOf(page).locator(".kwh-summary");
const appliancesOf = (page: Page) => contentOf(page).getByRole("table", { name: "Appareils" });
const rowOf = (page: Page, name: string): Locator =>
  appliancesOf(page)
    .locator("tbody tr")
    .filter({ has: page.locator(".ui-row-text > b", { hasText: new RegExp(`^${name}$`, "u") }) });
const addRowOf = (page: Page) => contentOf(page).locator(".ui-table-add");
const newApplianceOf = (page: Page) =>
  inspectorOf(page).getByRole("form", { name: "Nouvel appareil" });
const fieldOf = (page: Page, label: string) =>
  inspectorOf(page).getByRole("textbox", { name: label, exact: true });
const sectionNamed = (page: Page, title: string): Locator =>
  contentOf(page)
    .locator(".ui-section")
    .filter({ has: page.getByRole("heading", { level: 2, name: title, exact: true }) });
const namesWithoutOf = (page: Page) => sectionNamed(page, "Nommés dans des étapes, sans appareil");
const sidebarEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

/** The screen once a write went through: the deck oven linked or created, the oven changed. */
function pageWith(changed: Partial<AppliancesOnTheirPage>): AppliancesOnTheirPage {
  return { ...THE_APPLIANCES, ...changed };
}

/** The screen with the oven as the core answers it once changed. */
function withTheOven(oven: ReturnType<typeof applianceOf>): AppliancesOnTheirPage {
  return pageWith({
    appliances: APPLIANCES.map((shown) =>
      shown.appliance.id === OVEN.id ? onItsPage(oven, 5, OVEN_USES) : shown,
    ),
  });
}

test("CPT-11.6 AC1, CPT-39: on the example data of 1 December 2026, Appareils shows the name without an appliance with its step, the table of the appliances with their icons, the first selected in the inspector, as the core reads them, in the layout of the mockup", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "default" });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Appareils");
  await expect(main).toContainText("4 appareils dont l'énergie se compte à l'étape");
  await expect(main.getByRole("button", { name: "Nouvel appareil" })).toBeVisible();
  await expect(contentOf(page).getByRole("heading", { level: 2 })).toHaveText([
    "Nommés dans des étapes, sans appareil",
    "Appareils",
  ]);
  const names = namesWithoutOf(page);
  await expect(names.locator(".ui-section-meta")).toHaveText("1");
  await expect(names.locator(".appliance-name .ui-row-text")).toHaveText(
    `${DECK_OVEN.nameShown}Étape 3 de Entremets framboise pistache, 35 min`,
  );
  await expect(names.getByRole("button", { name: "Relier à un appareil" })).toBeVisible();
  await expect(names.getByRole("button", { name: "Créer cet appareil" })).toBeVisible();

  await expect(sectionNamed(page, "Appareils").locator(".ui-section-meta")).toHaveText(
    "la puissance de la plaque signalétique",
  );
  const table = appliancesOf(page);
  await expect(table.locator("th")).toHaveText([
    "Appareil",
    "Puissance",
    "Utilisation",
    "Sert dans",
  ]);
  const rows = table.locator("tbody tr");
  await expect(rows.locator(".ui-row-text")).toHaveText(
    APPLIANCES.map(({ appliance }) => appliance.name),
  );
  await expect(rows.locator("td:nth-child(2)")).toHaveText(
    APPLIANCES.map(({ appliance }) => appliance.power),
  );
  await expect(rows.locator(".appliance-utilisation")).toHaveText(
    APPLIANCES.map(({ appliance }) => appliance.utilisation),
  );
  await expect(rows.locator("td:nth-child(4)")).toHaveText([
    "1 recette",
    "aucune recette",
    "5 recettes",
    "2 recettes",
  ]);
  await expect(
    rowOf(page, "Cellule de refroidissement").locator("td:nth-child(4) .ui-cell-text"),
  ).toHaveAttribute("data-muted", "");
  await expect(
    rowOf(page, OVEN.name).getByRole("img", { name: `Utilisation 60${NBSP}%` }),
  ).toBeVisible();
  await expect(rowOf(page, OVEN.name).locator(".ui-margin-bar rect")).toHaveAttribute(
    "width",
    "60",
  );
  await expect(rows.first()).toHaveAttribute("aria-current", "true");
  await expect(addRowOf(page)).toHaveText("Ajouter un appareil");
  await expect(addRowOf(page)).not.toHaveAttribute("data-active");

  const kwh = kwhSummaryOf(page);
  await expect(kwh.locator(".kwh-summary-line")).toHaveText(
    `Prix du kWh : 0,25${NBSP}€, hors taxes`,
  );
  await expect(kwh.locator(".kwh-summary-held")).toHaveText(
    "depuis le 1er août 2026, dans Réglages, Établissement",
  );

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText(MIXER.name);
  await expect(inspector.locator(".venue-inspector-subtitle")).toHaveText(
    `0,8${NBSP}kW à 100${NBSP}%, sert dans 1 recette`,
  );
  await expect(inspector.getByRole("button", { name: "Icône : Batteur électrique" })).toBeVisible();
  await expect(fieldOf(page, "Nom")).toHaveValue(MIXER.name);
  await expect(fieldOf(page, "Puissance")).toHaveValue(MIXER.power);
  await expect(fieldOf(page, "Utilisation")).toHaveValue(MIXER.utilisation);
  await expect(fieldOf(page, "Utilisation")).toHaveAccessibleDescription(
    "La part du temps où il tire sa pleine puissance.",
  );
  await expect(inspector.getByRole("note")).toHaveText(
    `Une heure de marche : 0,8${NBSP}kW × 100${NBSP}% = 0,8${NBSP}kWh, soit 0,20${NBSP}€ à 0,25${NBSP}€ le kWh. Chaque étape qui le nomme en paie sa durée.`,
  );
  await expect(inspector.getByRole("heading", { level: 3 })).toHaveText([
    "L'appareil",
    "Sert dans1 recette, par fournée",
  ]);
  await expect(inspector.locator(".ui-line")).toHaveText([
    `Paris-brest individuel8 min, 0,03${NBSP}€`,
  ]);
  await expect(inspector.getByRole("button", { name: "Supprimer l'appareil" })).toBeVisible();
  await expect(sidebarEntry(page, "Appareils")).toHaveText("Appareils4");
  await keepScreen(page);
});

test("CPT-39: a row chosen, or reached with the arrows, shows its appliance in the inspector: the oven, its hour and the five recipes it serves in, each its time and its energy per batch", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "oven" });

  await rowOf(page, OVEN.name).click();

  const inspector = inspectorOf(page);
  await expect(rowOf(page, OVEN.name)).toHaveAttribute("aria-current", "true");
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText(OVEN.name);
  await expect(inspector.locator(".venue-inspector-subtitle")).toHaveText(
    `6${NBSP}kW à 60${NBSP}%, sert dans 5 recettes`,
  );
  await expect(inspector.getByRole("button", { name: "Icône : Four" })).toBeVisible();
  await expect(inspector.getByRole("note")).toHaveText(
    `Une heure de marche : 6${NBSP}kW × 60${NBSP}% = 3,6${NBSP}kWh, soit 0,90${NBSP}€ à 0,25${NBSP}€ le kWh. Chaque étape qui le nomme en paie sa durée.`,
  );
  await expect(inspector.locator(".ui-line")).toHaveText(
    OVEN_USES.map(({ name, said }) => `${name}${said}`),
  );
  await expect(inspector.locator(".venue-inspector-heading small")).toHaveText(
    "5 recettes, par fournée",
  );
  await keepScreen(page);

  // The chiller serves in no recipe: no section of its recipes.
  await page.keyboard.press("ArrowUp");
  await expect(rowOf(page, "Cellule de refroidissement")).toBeFocused();
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText(
    "Cellule de refroidissement",
  );
  await expect(inspector.getByRole("heading", { level: 3 })).toHaveText(["L'appareil"]);
  await expect(inspector.locator(".venue-inspector-subtitle")).toHaveText(
    `1,2${NBSP}kW à 100${NBSP}%, ne sert dans aucune recette`,
  );
});

test("CPT-11.6 AC1, CPT-35: without a name left nor a price of the kWh, the section on top is absent and the head says the price left to give in Réglages", async ({
  page,
}) => {
  answerTheAppliancesScreen(
    page,
    pageWith({
      namesWithoutAnAppliance: [],
      namesCountShown: "0",
      kwhPrice: null,
      exampleStep: null,
    }),
  );
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "without-price" });

  await expect(contentOf(page).getByRole("heading", { level: 2 })).toHaveText(["Appareils"]);
  const kwh = kwhSummaryOf(page);
  await expect(kwh.locator(".kwh-summary-line")).toHaveText(
    "Prix du kWh à donner, dans Réglages, Établissement",
  );
  await expect(kwh.locator(".kwh-summary-line")).toHaveAttribute("data-missing", "");
  await expect(kwh.locator(".kwh-summary-held")).toHaveText(
    "Sans lui, l'énergie des étapes n'est pas comptée.",
  );
  await keepScreen(page);
});

test("CPT-39: without an appliance, the empty state takes the place of the table, without an inspector, and its Ajouter un appareil opens the new appliance", async ({
  page,
}) => {
  answerTheAppliancesScreen(
    page,
    pageWith({
      subtitle: "Les appareils dont l'énergie se compte à l'étape",
      namesWithoutAnAppliance: [],
      namesCountShown: "0",
      appliances: [],
      exampleStep: null,
    }),
  );
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "empty" });

  const section = sectionNamed(page, "Appareils");
  await expect(appliancesOf(page)).toHaveCount(0);
  await expect(section.locator(".ui-section-meta")).toHaveCount(0);
  await expect(section).toContainText("Pas encore d'appareil");
  await expect(section).toContainText(
    "Le four, la plaque, le batteur : ce qui tire de l'électricité le temps d'une étape. Chaque recette en paie l'énergie : puissance × durée de l'étape × utilisation × prix du kWh.",
  );
  await expect(inspectorOf(page)).toHaveCount(0);
  await keepScreen(page);

  await section.getByRole("button", { name: "Ajouter un appareil" }).click();
  await expect(newApplianceOf(page)).toBeVisible();
  await expect(fieldOf(page, "Nom")).toBeFocused();
});

test("CPT-11.6 AC2: « Four à sole » linked to Four ventilé from the menu of the appliances with their power: the section on top is gone and the oven counts the entremets among its recipes", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "link" });
  const names = namesWithoutOf(page);

  await names.getByRole("button", { name: "Relier à un appareil" }).click();
  const menu = page.getByRole("menu", { name: "Relier à un appareil" });
  await expect(menu.getByRole("menuitem")).toHaveText(
    APPLIANCES.map(({ appliance }) => `${appliance.name}${appliance.power}`),
  );
  await menu.getByRole("menuitem", { name: /^Four ventilé/u }).hover();
  await keepScreen(page);

  const linked = answerCommand(page, {
    command: "linkNameToAppliance",
    arguments: [{ name: "Four à sole", applianceId: OVEN.id }],
    answer: {
      appliance: OVEN.name,
      steps: [
        {
          recipeId: "00000000-0000-4000-8000-000000011611",
          recipe: "Entremets framboise pistache",
          id: "00000000-0000-4000-8000-000000011612",
          number: "3",
        },
      ],
    },
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: pageWith({
      namesWithoutAnAppliance: [],
      namesCountShown: "0",
      appliances: APPLIANCES.map((shown) =>
        shown.appliance.id === OVEN.id ? onItsPage(OVEN, 6, OVEN_USES) : shown,
      ),
    }),
  });
  await menu.getByRole("menuitem", { name: /^Four ventilé/u }).click();

  await expect(names).toHaveCount(0);
  expect(linked).toHaveLength(1);
  await expect(rowOf(page, OVEN.name)).toContainText("6 recettes");
  await checkScreen(page);
});

test("CPT-11.6 AC2, CPT-39: « Four à sole » created with 9 kW from Créer cet appareil: the new appliance in the inspector holds its name, the power has the focus, the row that adds is drawn as selected; added, the section on top is gone and the new appliance is selected", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "create-named" });

  await namesWithoutOf(page).getByRole("button", { name: "Créer cet appareil" }).click();
  const form = newApplianceOf(page);
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Nouvel appareil");
  await expect(fieldOf(page, "Nom")).toHaveValue("Four à sole");
  await expect(fieldOf(page, "Puissance")).toBeFocused();
  await expect(fieldOf(page, "Puissance")).toHaveAttribute("placeholder", "kW");
  await expect(fieldOf(page, "Puissance")).toHaveAccessibleDescription(
    "Celle de sa plaque signalétique.",
  );
  await expect(fieldOf(page, "Utilisation")).toHaveValue(`100${NBSP}%`);
  await expect(appliancesOf(page).locator('tbody tr[aria-current="true"]')).toHaveCount(0);
  await expect(addRowOf(page)).toHaveAttribute("data-active", "");
  await fieldOf(page, "Puissance").fill("9 kW");
  await keepScreen(page);

  const deckOven = applianceOf(
    "00000000-0000-4000-8000-000000011605",
    "Four à sole",
    "9",
    "100",
    "four",
  );
  const created = answerCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Four à sole", power: "9 kW", utilisation: `100${NBSP}%` }],
    answer: deckOven,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("5") });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: pageWith({
      subtitle: "5 appareils dont l'énergie se compte à l'étape",
      namesWithoutAnAppliance: [],
      namesCountShown: "0",
      appliances: [...APPLIANCES.slice(0, 2), onItsPage(deckOven, 1), ...APPLIANCES.slice(2)],
    }),
  });
  await form.getByRole("button", { name: "Ajouter l'appareil" }).click();

  await expect(namesWithoutOf(page)).toHaveCount(0);
  expect(created).toHaveLength(1);
  await expect(rowOf(page, "Four à sole")).toContainText("1 recette");
  await expect(rowOf(page, "Four à sole")).toHaveAttribute("aria-current", "true");
  await expect(newApplianceOf(page)).toHaveCount(0);
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Four à sole");
  await expect(addRowOf(page)).not.toHaveAttribute("data-active");
  await expect(sidebarEntry(page, "Appareils")).toHaveText("Appareils5");
  await checkScreen(page);
});

test("CPT-11.6 AC3, CPT-39: the oven's utilisation changed to 50 % is saved once its field is left and its row shows it; 120 % is refused on its field and nothing changes", async ({
  page,
}) => {
  const reads = answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "edited" });
  await rowOf(page, OVEN.name).click();
  const utilisation = fieldOf(page, "Utilisation");
  await expect(utilisation).toHaveValue(OVEN.utilisation);

  const refused = failCommand(page, {
    command: "changeAppliance",
    arguments: [OVEN.id, { utilisation: "120 %" }],
    refusal: {
      kind: "invalid_input",
      message: "utilisation: out_of_range",
      data: { field: "utilisation", reason: "out_of_range" },
    },
  });
  await utilisation.fill("120 %");
  await fieldOf(page, "Nom").focus();
  await expect(utilisation).toHaveAccessibleDescription(
    /Écris une utilisation au-dessus de 0 et de 100 % au plus, comme 60 %\.$/u,
  );
  await expect(utilisation).toHaveValue("120 %");
  expect(refused).toHaveLength(1);
  const readsBefore = reads.length;
  await keepScreen(page);

  const halved = applianceOf(OVEN.id, OVEN.name, "6", "50", "four");
  const changed = answerCommand(page, {
    command: "changeAppliance",
    arguments: [OVEN.id, { utilisation: "50 %" }],
    answer: halved,
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: withTheOven(halved),
  });
  expect(reads).toHaveLength(readsBefore);
  await utilisation.fill("50 %");
  await utilisation.press("Enter");

  await expect.poll(() => changed.length).toBe(1);
  await expect(rowOf(page, OVEN.name).locator(".appliance-utilisation")).toHaveText(`50${NBSP}%`);
  await expect(rowOf(page, OVEN.name).locator(".ui-margin-bar rect")).toHaveAttribute(
    "width",
    "50",
  );
  await expect(utilisation).toHaveValue(`50${NBSP}%`);
  await expect(inspectorOf(page).locator(".venue-inspector-subtitle")).toHaveText(
    `6${NBSP}kW à 50${NBSP}%, sert dans 5 recettes`,
  );
  // Left as the core holds it, a field sends nothing.
  await fieldOf(page, "Nom").focus();
  await fieldOf(page, "Puissance").focus();
  expect(changed).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-39: the oven renamed once its name is left, and given the kettle's icon from its badge, each written by the core", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "renamed" });
  await rowOf(page, OVEN.name).click();

  const renamedOven = applianceOf(OVEN.id, "Four mixte", "6", "60", "four");
  const renamed = answerCommand(page, {
    command: "renameAppliance",
    arguments: [OVEN.id, { name: "Four mixte" }],
    answer: renamedOven,
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: withTheOven(renamedOven),
  });
  await fieldOf(page, "Nom").fill("Four mixte");
  await fieldOf(page, "Puissance").focus();
  await expect(rowOf(page, "Four mixte")).toHaveAttribute("aria-current", "true");
  expect(renamed).toHaveLength(1);
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Four mixte");

  await inspectorOf(page).getByRole("button", { name: "Icône : Four" }).click();
  const grid = page.getByRole("dialog", { name: "Icône de l'appareil" });
  answerCommand(page, {
    command: "searchIcons",
    arguments: ["bouilloire"],
    answer: { icons: [{ key: "bouilloire", name: "Bouilloire" }] },
  });
  await grid.getByRole("combobox", { name: "Chercher une icône" }).fill("bouilloire");
  const kettle = applianceOf(OVEN.id, "Four mixte", "6", "60", "bouilloire");
  const changed = answerCommand(page, {
    command: "changeAppliance",
    arguments: [OVEN.id, { icon: "bouilloire" }],
    answer: kettle,
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: withTheOven(kettle),
  });
  await grid.getByRole("option", { name: "Bouilloire" }).click();

  await expect(grid).toHaveCount(0);
  expect(changed).toHaveLength(1);
  await expect(inspectorOf(page).getByRole("button", { name: "Icône : Bouilloire" })).toBeVisible();
});

test("CPT-11.6 AC4, CPT-39: Nouvel appareil opens the new appliance in the inspector, its name focused; a name the venue has is refused on its field; an appliance added is selected and the subtitle and the count of the sidebar follow; Annuler gives the inspector back", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "new" });

  await mainOf(page).getByRole("button", { name: "Nouvel appareil" }).click();
  const form = newApplianceOf(page);
  const name = fieldOf(page, "Nom");
  await expect(name).toBeFocused();
  await expect(name).toHaveValue("");
  const taken = failCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "four ventilé", power: "6", utilisation: "60 %" }],
    refusal: {
      kind: "appliance_name_already_used",
      message: "Another appliance has the name.",
      data: { field: "name" },
    },
  });
  await name.fill("four ventilé");
  await fieldOf(page, "Puissance").fill("6");
  await fieldOf(page, "Utilisation").fill("60 %");
  await form.getByRole("button", { name: "Ajouter l'appareil" }).click();
  await expect(name).toHaveAccessibleDescription("Un autre appareil porte déjà ce nom.");
  await expect(name).toBeFocused();
  expect(taken).toHaveLength(1);
  await keepScreen(page);

  const rolling = applianceOf("00000000-0000-4000-8000-000000011606", "Laminoir", "0,75", "40");
  const created = answerCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Laminoir", power: "0,75", utilisation: "40 %" }],
    answer: rolling,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("5") });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: pageWith({
      subtitle: "5 appareils dont l'énergie se compte à l'étape",
      appliances: [...APPLIANCES.slice(0, 3), onItsPage(rolling, 0), ...APPLIANCES.slice(3)],
    }),
  });
  await name.fill("Laminoir");
  await fieldOf(page, "Puissance").fill("0,75");
  await fieldOf(page, "Utilisation").fill("40 %");
  await form.getByRole("button", { name: "Ajouter l'appareil" }).click();

  await expect(rowOf(page, "Laminoir")).toHaveAttribute("aria-current", "true");
  expect(created).toHaveLength(1);
  await expect(mainOf(page)).toContainText("5 appareils dont l'énergie se compte à l'étape");
  await expect(sidebarEntry(page, "Appareils")).toHaveText("Appareils5");
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Laminoir");
  await expect(inspectorOf(page).getByRole("button", { name: "Icône : Feu, gaz" })).toBeVisible();

  await addRowOf(page).click();
  await expect(newApplianceOf(page)).toBeVisible();
  await newApplianceOf(page).getByRole("button", { name: "Annuler" }).click();
  await expect(newApplianceOf(page)).toHaveCount(0);
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Laminoir");
  await checkScreen(page);
});

test("CPT-35: the price of the kWh is given in Réglages: « Modifier dans les Réglages » opens them on Établissement, and a window that does not open is said", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "kwh-to-settings" });
  const kwh = kwhSummaryOf(page);

  const opened = answerCommand(page, {
    command: "openSettings",
    arguments: ["venue"],
    answer: null,
  });
  await kwh.getByRole("button", { name: "Modifier dans les Réglages" }).click();
  await expect.poll(() => opened.length).toBe(1);
  await expect(kwh.getByRole("alert")).toHaveCount(0);

  failToReachCommand(page, { command: "openSettings", arguments: ["venue"] });
  await kwh.getByRole("button", { name: "Modifier dans les Réglages" }).click();
  await expect(kwh.getByRole("alert")).toHaveText(
    "Réglages n'a pas pu s'ouvrir. Réessaie dans un instant.",
  );
  await keepScreen(page);
});
