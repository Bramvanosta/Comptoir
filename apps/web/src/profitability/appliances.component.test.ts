import type { Locator, Page } from "@playwright/test";
import type { AppliancesOnTheirPage } from "../api/bindings.ts";
import {
  APPLIANCES,
  answerTheAppliancesScreen,
  applianceOf,
  DECK_OVEN,
  EXAMPLE_STEP,
  OVEN,
  onItsPage,
  sidebarCounting,
  THE_APPLIANCES,
} from "../testing/appliances-of-the-example.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data of M2 read on 1 December 2026, the day of the mockups
// `Appareils` and `Rentabilite-appareil-relier`: the core is the test's, in the stage.

const NBSP = " ";

const mainOf = (page: Page) => page.getByRole("main");
const contentOf = (page: Page) => mainOf(page).locator(".ui-content");
const inspectorOf = (page: Page) =>
  page.getByRole("region", { name: "Prix du kWh et énergie d'une étape" });
const appliancesOf = (page: Page) => contentOf(page).getByRole("list", { name: "Appareils" });
const rowOf = (page: Page, name: string): Locator =>
  appliancesOf(page)
    .getByRole("listitem")
    .filter({ has: page.locator(".ui-row-text > b", { hasText: new RegExp(`^${name}$`, "u") }) });
const newApplianceOf = (page: Page) =>
  contentOf(page).getByRole("form", { name: "Nouvel appareil" });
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

test("CPT-11.6 AC1: on the example data of 1 December 2026, Appareils shows the name without an appliance with its step, the appliances, the form of a new one and the inspector as the core reads them, in the layout of the mockup", async ({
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
  await expect(names).toContainText(
    "Une étape nomme son appareil librement. Un nom qui ne correspond à aucun appareil rend la recette incomplète jusqu'à ce qu'il soit relié ou créé.",
  );

  await expect(sectionNamed(page, "Appareils").locator(".ui-section-meta")).toHaveText(
    "la puissance de la plaque signalétique",
  );
  const rows = appliancesOf(page).locator(".ui-row:not([data-sunken])");
  await expect(rows.locator(".ui-row-text")).toHaveText(
    APPLIANCES.map(({ appliance, usesShown }) => `${appliance.name}${usesShown}`),
  );
  await expect(rows.locator(".ui-rate")).toHaveText(
    APPLIANCES.map(({ appliance }) => appliance.power),
  );
  await expect(rows.locator(".appliance-utilisation")).toHaveText(
    APPLIANCES.map(({ appliance }) => appliance.utilisation),
  );
  await expect(
    rowOf(page, OVEN.name).getByRole("img", { name: `Utilisation 60${NBSP}%` }),
  ).toBeVisible();
  await expect(rowOf(page, OVEN.name).locator(".ui-margin-bar rect")).toHaveAttribute(
    "width",
    "60",
  );
  await expect(
    rowOf(page, OVEN.name).getByRole("button", { name: "Actions de Four ventilé" }),
  ).toBeVisible();
  const form = newApplianceOf(page);
  await expect(form.getByRole("textbox", { name: "Nouvel appareil" })).toHaveAttribute(
    "placeholder",
    "Nom",
  );
  await expect(form.getByRole("textbox", { name: "Puissance" })).toHaveAttribute(
    "placeholder",
    "kW",
  );
  await expect(form.getByRole("textbox", { name: "Utilisation" })).toHaveValue(`100${NBSP}%`);
  await expect(form.getByRole("button", { name: "Ajouter" })).toBeVisible();

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText([
    "Prix du kWh",
    "Comment se compte l'énergie d'une étape",
  ]);
  await expect(inspector).toContainText("depuis le 1er août 2026");
  await expect(inspector.locator(".ui-figure")).toHaveText(`0,25${NBSP}€ le kWh, hors taxes`);
  await expect(inspector.getByRole("textbox", { name: "À partir du" })).toHaveValue(
    "1er déc. 2026",
  );
  await expect(inspector.getByRole("textbox", { name: "Nouveau prix" })).toHaveAttribute(
    "placeholder",
    `0,00${NBSP}€`,
  );
  await expect(inspector.getByRole("button", { name: "Enregistrer" })).toBeVisible();
  await expect(inspector).toContainText(
    "Puissance × durée de l'étape × utilisation × prix du kWh.",
  );
  await expect(inspector.getByRole("note")).toHaveText(EXAMPLE_STEP);
  await expect(sidebarEntry(page, "Appareils")).toHaveText("Appareils4");
  await keepScreen(page);
});

test("CPT-11.6 AC1: without a name left nor a price of the kWh, the section on top is absent and the inspector says the price missing, with no computation", async ({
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
  const inspector = inspectorOf(page);
  await expect(inspector).toContainText("Saisis le prix du kWh pour compter l'énergie des étapes.");
  await expect(inspector.locator(".ui-figure")).toHaveCount(0);
  await expect(inspector.getByRole("note")).toHaveCount(0);
  await expect(inspector.getByRole("textbox", { name: "Nouveau prix" })).toBeVisible();
  await keepScreen(page);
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
        shown.appliance.id === OVEN.id ? onItsPage(OVEN, "Sert dans 6 recettes") : shown,
      ),
    }),
  });
  await menu.getByRole("menuitem", { name: /^Four ventilé/u }).click();

  await expect(names).toHaveCount(0);
  expect(linked).toHaveLength(1);
  await expect(rowOf(page, OVEN.name)).toContainText("Sert dans 6 recettes");
  await checkScreen(page);
});

test("CPT-11.6 AC2: « Four à sole » created with 9 kW from Créer cet appareil: the form holds its name, the section on top is gone and the new appliance counts the entremets", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "create-named" });
  const form = newApplianceOf(page);

  await namesWithoutOf(page).getByRole("button", { name: "Créer cet appareil" }).click();
  await expect(form.getByRole("textbox", { name: "Nouvel appareil" })).toHaveValue("Four à sole");
  await expect(form.getByRole("textbox", { name: "Puissance" })).toBeFocused();
  await form.getByRole("textbox", { name: "Puissance" }).fill("9 kW");
  const deckOven = applianceOf("00000000-0000-4000-8000-000000011605", "Four à sole", "9", "100");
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
      appliances: [
        ...APPLIANCES.slice(0, 2),
        onItsPage(deckOven, "Sert dans 1 recette"),
        ...APPLIANCES.slice(2),
      ],
    }),
  });
  await form.getByRole("button", { name: "Ajouter" }).click();

  await expect(namesWithoutOf(page)).toHaveCount(0);
  expect(created).toHaveLength(1);
  await expect(rowOf(page, "Four à sole")).toContainText("Sert dans 1 recette");
  await expect(form.getByRole("textbox", { name: "Nouvel appareil" })).toHaveValue("");
  await expect(sidebarEntry(page, "Appareils")).toHaveText("Appareils5");
  await checkScreen(page);
});

test("CPT-11.6 AC3: the oven's utilisation changed to 50 % from Modifier… is kept and its row shows it; 120 % is refused on its field and nothing changes", async ({
  page,
}) => {
  const reads = answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "edited" });

  await rowOf(page, OVEN.name).getByRole("button", { name: "Actions de Four ventilé" }).click();
  await page.getByRole("menuitem", { name: "Modifier l'appareil…" }).click();
  const editing = appliancesOf(page).getByRole("form", { name: "Modification de Four ventilé" });
  await expect(editing.getByRole("textbox", { name: "Nom" })).toBeFocused();
  await expect(editing.getByRole("textbox", { name: "Nom" })).toHaveValue(OVEN.name);
  await expect(editing.getByRole("textbox", { name: "Puissance" })).toHaveValue(OVEN.power);
  const utilisation = editing.getByRole("textbox", { name: "Utilisation" });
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
  await editing.getByRole("button", { name: "Enregistrer" }).click();
  await expect(utilisation).toHaveAccessibleDescription(
    "Écris une utilisation au-dessus de 0 et de 100 % au plus, comme 60 %.",
  );
  await expect(utilisation).toBeFocused();
  expect(refused).toHaveLength(1);
  const readsBefore = reads.length;
  await keepScreen(page);

  const halved = applianceOf(OVEN.id, OVEN.name, "6", "50");
  const changed = answerCommand(page, {
    command: "changeAppliance",
    arguments: [OVEN.id, { utilisation: "50 %" }],
    answer: halved,
  });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: pageWith({
      appliances: APPLIANCES.map((shown) =>
        shown.appliance.id === OVEN.id ? onItsPage(halved, shown.usesShown) : shown,
      ),
    }),
  });
  expect(reads).toHaveLength(readsBefore);
  await utilisation.fill("50 %");
  await editing.getByRole("button", { name: "Enregistrer" }).click();

  await expect(editing).toHaveCount(0);
  expect(changed).toHaveLength(1);
  await expect(rowOf(page, OVEN.name).locator(".appliance-utilisation")).toHaveText(`50${NBSP}%`);
  await expect(rowOf(page, OVEN.name).locator(".ui-margin-bar rect")).toHaveAttribute(
    "width",
    "50",
  );
  await expect(
    rowOf(page, OVEN.name).getByRole("button", { name: "Actions de Four ventilé" }),
  ).toBeFocused();
  await checkScreen(page);
});

test("CPT-11.6 AC4: Nouvel appareil gives the focus to the form row; an appliance added is listed and the subtitle and the count of the sidebar follow; a name the venue has is refused on its field", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "new" });
  const form = newApplianceOf(page);
  const name = form.getByRole("textbox", { name: "Nouvel appareil" });

  await mainOf(page).getByRole("button", { name: "Nouvel appareil" }).click();
  await expect(name).toBeFocused();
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
  await form.getByRole("textbox", { name: "Puissance" }).fill("6");
  await form.getByRole("textbox", { name: "Utilisation" }).fill("60 %");
  await form.getByRole("button", { name: "Ajouter" }).click();
  await expect(name).toHaveAccessibleDescription("Un autre appareil porte déjà ce nom.");
  await expect(name).toBeFocused();
  expect(taken).toHaveLength(1);
  await keepScreen(page);

  const pastry = applianceOf("00000000-0000-4000-8000-000000011606", "Laminoir", "0,75", "40");
  const created = answerCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Laminoir", power: "0,75", utilisation: "40 %" }],
    answer: pastry,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("5") });
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: pageWith({
      subtitle: "5 appareils dont l'énergie se compte à l'étape",
      appliances: [
        ...APPLIANCES.slice(0, 3),
        onItsPage(pastry, "Ne sert dans aucune recette"),
        ...APPLIANCES.slice(3),
      ],
    }),
  });
  await name.fill("Laminoir");
  await form.getByRole("textbox", { name: "Puissance" }).fill("0,75");
  await form.getByRole("textbox", { name: "Utilisation" }).fill("40 %");
  await form.getByRole("button", { name: "Ajouter" }).click();

  await expect(rowOf(page, "Laminoir")).toContainText("Ne sert dans aucune recette");
  expect(created).toHaveLength(1);
  await expect(mainOf(page)).toContainText("5 appareils dont l'énergie se compte à l'étape");
  await expect(sidebarEntry(page, "Appareils")).toHaveText("Appareils5");
  await expect(name).toHaveValue("");
  await expect(form.getByRole("textbox", { name: "Utilisation" })).toHaveValue(`100${NBSP}%`);
  await checkScreen(page);
});

test("CPT-11.6 AC5: a new price saved from today at the venue changes the figure, its day and the computation; a day the core cannot read is refused on its field", async ({
  page,
}) => {
  answerTheAppliancesScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityAppliances, state: "price" });
  const inspector = inspectorOf(page);
  const from = inspector.getByRole("textbox", { name: "À partir du" });
  const price = inspector.getByRole("textbox", { name: "Nouveau prix" });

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
  await inspector.getByRole("button", { name: "Enregistrer" }).click();
  await expect(from).toHaveAccessibleDescription(
    "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
  );
  await expect(from).toBeFocused();
  expect(unread).toHaveLength(1);
  await keepScreen(page);

  const saved = answerCommand(page, {
    command: "setKwhPrice",
    arguments: [{ date: "1er déc. 2026", amount: "0,27 €" }],
    answer: {
      day: "2026-12-01",
      amount: `0,27${NBSP}€`,
      values: [
        {
          id: "00000000-0000-4000-8000-000000011621",
          date: "2026-12-01",
          amount: `0,27${NBSP}€`,
          value: "0,27",
          held: "depuis le 1er déc. 2026",
          standing: "current",
        },
      ],
    },
  });
  const computed = `Étape 2 de Flan vanille : 6${NBSP}kW × 50 min × 60${NBSP}% × 0,27${NBSP}€ = 0,81${NBSP}€ pour la fournée`;
  answerCommand(page, {
    command: "readAppliancesPage",
    arguments: [],
    answer: pageWith({
      kwhPrice: { amount: `0,27${NBSP}€`, held: "depuis le 1er déc. 2026" },
      exampleStep: computed,
    }),
  });
  await from.fill("1er déc. 2026");
  await inspector.getByRole("button", { name: "Enregistrer" }).click();

  await expect(inspector.locator(".ui-figure")).toHaveText(`0,27${NBSP}€ le kWh, hors taxes`);
  expect(saved).toHaveLength(1);
  await expect(inspector).toContainText("depuis le 1er déc. 2026");
  await expect(inspector.getByRole("note")).toHaveText(computed);
  await expect(price).toHaveValue("");
  await checkScreen(page);
});
