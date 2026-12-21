import type { Page } from "@playwright/test";
import type { AppearanceSetting, LastExportShown } from "../api/bindings.ts";
import { answerCommand, failCommand, failToReachCommand } from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { answerTheVenuePane } from "../testing/venue-of-the-mockup.ts";

// Examples: the folder of the data of a fictional station, and its last export, as the core
// writes them.
const FOLDER = "~/Library/Application Support/com.exemple.comptoir";
const LAST_EXPORT: LastExportShown = {
  dayShown: "1 déc. 2026",
  file: "/Users/exemple/Documents/Comptoir 2026-12-01.comptoir",
  fileName: "Comptoir 2026-12-01.comptoir",
};
const AUTOMATIC: AppearanceSetting = { chosen: "automatic", choosable: true };

const toolbar = (page: Page) => page.getByRole("tablist", { name: "Réglages" });
const tab = (page: Page, name: string) => toolbar(page).getByRole("tab", { name });
const appearance = (page: Page, name: string) =>
  page.getByRole("radiogroup", { name: "Apparence" }).getByRole("radio", { name });

/** Opens the window on its pane Général, the core answering the appearance. */
async function openOnGeneral(
  page: Page,
  state: string,
  read: AppearanceSetting = AUTOMATIC,
  screen: Screen = Screen.SettingsGeneral,
): Promise<void> {
  answerCommand(page, { command: "readAppearance", arguments: [], answer: read });
  await openScreen(page, { screen, state });
}

/** Answers the reads of the pane Données. */
function answerTheData(page: Page, lastExport: LastExportShown | null): void {
  answerCommand(page, { command: "readDataFolder", arguments: [], answer: FOLDER });
  answerCommand(page, { command: "readLastExport", arguments: [], answer: lastExport });
}

/** Opens the window, then its pane Données. */
async function openOnData(
  page: Page,
  lastExport: LastExportShown | null,
  state: string,
): Promise<void> {
  answerTheData(page, lastExport);
  await openOnGeneral(page, state, AUTOMATIC, Screen.SettingsData);
  await tab(page, "Données").click();
  await expect(page.getByText(FOLDER)).toBeVisible();
}

test("CPT-25.28 AC1: the window shows its panes as the tabs of its toolbar, Général first, the name of the pane shown as its title", async ({
  page,
}) => {
  await openOnGeneral(page, "panes");

  await expect(toolbar(page).getByRole("tab")).toHaveText([
    "Général",
    "Établissement",
    "Données",
    "Assistant",
    "Mises à jour",
  ]);
  await expect(tab(page, "Général")).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Général");
  // The window has no frame of the application: no sidebar.
  await expect(page.getByRole("navigation")).toHaveCount(0);

  answerTheVenuePane(page);
  await page.keyboard.press("Tab");
  await expect(tab(page, "Général")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(tab(page, "Établissement")).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Établissement");
  await checkScreen(page);
});

test("CPT-15: the pane scrolls under the toolbar of its tabs, which stays at the top of the window", async ({
  page,
}) => {
  await openOnGeneral(page, "pane-scrolled");
  const top = async () => (await toolbar(page).boundingBox())?.y;
  const before = await top();

  await page.mouse.move(300, 400);
  await page.mouse.wheel(0, 800);
  await expect
    .poll(() =>
      page.evaluate(() => document.querySelector(".ui-tab-panel:not([hidden])")?.scrollTop ?? 0),
    )
    .toBeGreaterThan(0);
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
  expect(await top()).toBe(before);
  await expect(tab(page, "Général")).toBeInViewport();
  await keepScreen(page);
});

test("CPT-25.28 AC2: Général matches its mockup, the appearance kept chosen, and a choice is applied at once", async ({
  page,
}) => {
  await openOnGeneral(page, "default");

  await expect(appearance(page, "Automatique")).toBeChecked();
  await expect(page.getByRole("radiogroup", { name: "Apparence" }).getByRole("radio")).toHaveCount(
    3,
  );
  await keepScreen(page);

  const chosen = answerCommand(page, {
    command: "chooseAppearance",
    arguments: ["dark"],
    answer: null,
  });
  await page.getByText("Sombre", { exact: true }).click();
  await expect(appearance(page, "Sombre")).toBeChecked();
  expect(chosen).toEqual([["dark"]]);
});

test("CPT-25.28 AC2: a choice that cannot be kept is said, and stays chosen", async ({ page }) => {
  await openOnGeneral(page, "not-kept");
  failCommand(page, {
    command: "chooseAppearance",
    arguments: ["light"],
    refusal: {
      kind: "preference_not_kept",
      message: "Le réglage s'applique, mais n'a pas pu être gardé pour le prochain démarrage.",
    },
  });

  await page.getByText("Clair", { exact: true }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Le réglage s'applique, mais n'a pas pu être gardé pour le prochain démarrage.",
  );
  await expect(appearance(page, "Clair")).toBeChecked();
  await checkScreen(page);
});

const daysField = (page: Page) =>
  page.getByRole("textbox", { name: "Nombre de jours après lequel un prix devient ancien" });

test("Recette rc.5 E: Général says after how many days a price grows old, 90 by default, and keeps a number typed once Return is pressed", async ({
  page,
}) => {
  const kept = answerCommand(page, {
    command: "setOldPriceAfter",
    arguments: ["30"],
    answer: { days: 30 },
  });
  await openOnGeneral(page, "old-price");

  await expect(page.getByText("Un prix devient ancien après", { exact: true })).toBeVisible();
  await expect(daysField(page)).toHaveValue("90");
  await keepScreen(page);
  await daysField(page).fill("30");
  await daysField(page).press("Enter");

  await expect.poll(() => kept.length).toBe(1);
  await expect(daysField(page)).toHaveValue("30");
});

test("Recette rc.5 E: a number of days the core refuses is said beside the field once it is left", async ({
  page,
}) => {
  failCommand(page, {
    command: "setOldPriceAfter",
    arguments: ["0"],
    refusal: {
      kind: "invalid_input",
      message: "The number of days is a whole number from 1 to 3650.",
      data: { field: "days" },
    },
  });
  await openOnGeneral(page, "old-price-refused");

  await daysField(page).fill("0");
  await daysField(page).blur();

  await expect(daysField(page)).toHaveAccessibleDescription(
    "Écris un nombre entier de jours, de 1 à 3650.",
  );
});

const partSwitch = (page: Page, name: string) => page.getByRole("switch", { name });
const labourSwitch = (page: Page) => partSwitch(page, "Main d'oeuvre");

test("rc.2 counted parts: Général says what the costs count, every part on a station that never chose, the material always", async ({
  page,
}) => {
  await openOnGeneral(page, "counted-parts");

  const group = page
    .locator("section")
    .filter({ has: page.getByRole("heading", { name: "Ce que comptent les coûts" }) });
  await expect(group).toBeVisible();
  await expect(group.getByText("Toujours comptée, au prix des offres retenues.")).toBeVisible();
  for (const name of ["Main d'oeuvre", "Énergie", "Part de l'atelier"]) {
    await expect(partSwitch(page, name)).toHaveAttribute("aria-checked", "true");
  }
  await expect(
    group.getByText("Le temps de travail des étapes, au taux horaire cible de l'établissement."),
  ).toBeVisible();
  await expect(
    group.getByText("Ce que consomment les appareils des étapes, au prix du kWh."),
  ).toBeVisible();
  await expect(
    group.getByText(
      "Les charges fixes, portées par le temps de travail au coût horaire de l'atelier.",
    ),
  ).toBeVisible();
  await checkScreen(page);
});

test("rc.2 counted parts: each switch turned off is kept at once with the others as they stand", async ({
  page,
}) => {
  const withoutEnergy = { labour: true, energy: false, workshop: true };
  const materialAndLabour = { labour: true, energy: false, workshop: false };
  const keptWithoutEnergy = answerCommand(page, {
    command: "chooseCountedParts",
    arguments: [withoutEnergy],
    answer: { countedParts: withoutEnergy, channelId: null },
  });
  const keptMaterialAndLabour = answerCommand(page, {
    command: "chooseCountedParts",
    arguments: [materialAndLabour],
    answer: { countedParts: materialAndLabour, channelId: null },
  });
  await openOnGeneral(page, "counted-parts-chosen");

  await partSwitch(page, "Énergie").click();
  await expect.poll(() => keptWithoutEnergy.length).toBe(1);
  await partSwitch(page, "Part de l'atelier").click();

  await expect.poll(() => keptMaterialAndLabour.length).toBe(1);
  await expect(partSwitch(page, "Énergie")).toHaveAttribute("aria-checked", "false");
  await expect(partSwitch(page, "Part de l'atelier")).toHaveAttribute("aria-checked", "false");
  await expect(labourSwitch(page)).toHaveAttribute("aria-checked", "true");
});

test("rc.2 counted parts: a choice the shell could not keep puts the switch back and says why", async ({
  page,
}) => {
  failCommand(page, {
    command: "chooseCountedParts",
    arguments: [{ labour: false, energy: true, workshop: true }],
    refusal: {
      kind: "preference_not_kept",
      message: "Le réglage n'a pas pu être gardé.",
    },
  });
  await openOnGeneral(page, "counted-parts-not-kept");

  await labourSwitch(page).click();

  await expect(page.getByRole("alert")).toHaveText("Le réglage n'a pas pu être gardé.");
  await expect(labourSwitch(page)).toHaveAttribute("aria-checked", "true");
});

test("CPT-25.28 AC2: on a Mac whose macOS has no dark appearance, the setting is not offered and says why", async ({
  page,
}) => {
  await openOnGeneral(page, "not-choosable", { chosen: "dark", choosable: false });

  await expect(page.getByRole("radio")).toHaveCount(0);
  await expect(page.getByText("Ce Mac reste en clair", { exact: false })).toBeVisible();
});

test("CPT-25.28 AC2: Données matches its mockup, and each button starts what it says", async ({
  page,
}) => {
  await openOnData(page, LAST_EXPORT, "default");

  await expect(page.getByText("1 déc. 2026, Comptoir 2026-12-01.comptoir")).toBeVisible();
  await expect(page.getByText("Remplace les données de ce poste")).toBeVisible();
  await keepScreen(page);

  const shown = answerCommand(page, { command: "showDataFolder", arguments: [], answer: null });
  const exported = answerCommand(page, { command: "startExport", arguments: [], answer: null });
  const imported = answerCommand(page, { command: "startImport", arguments: [], answer: null });
  await page.getByRole("button", { name: "Afficher dans le Finder" }).click();
  await page.getByRole("button", { name: "Exporter" }).click();
  await page.getByRole("button", { name: "Importer" }).click();

  await expect.poll(() => [shown.length, exported.length, imported.length]).toEqual([1, 1, 1]);
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("CPT-25.28 AC2: the export written shows once the window comes back to the front", async ({
  page,
}) => {
  await openOnData(page, null, "no-export");
  await expect(page.getByText("Aucun export depuis ce poste")).toBeVisible();
  await keepScreen(page);

  answerTheData(page, LAST_EXPORT);
  // What the window gets when the dialogs of the export close and it is in front again.
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));

  await expect(page.getByText("1 déc. 2026, Comptoir 2026-12-01.comptoir")).toBeVisible();
});

test("CPT-25.28 AC2: a folder macOS does not show, or an export that does not start, is said", async ({
  page,
}) => {
  await openOnData(page, LAST_EXPORT, "failures");
  failCommand(page, {
    command: "showDataFolder",
    arguments: [],
    refusal: { kind: "system_refused", message: "macOS n'a pas pu le faire. Réessaie." },
  });
  failToReachCommand(page, { command: "startExport", arguments: [] });

  await page.getByRole("button", { name: "Afficher dans le Finder" }).click();
  await expect(page.getByRole("alert")).toHaveText("macOS n'a pas pu le faire. Réessaie.");
  await page.getByRole("button", { name: "Exporter" }).click();
  await expect(page.getByRole("alert")).toHaveText("Comptoir n'a pas pu répondre à cette demande.");
  await checkScreen(page);
});

test("CPT-25.28 AC2: a pane the core does not answer says so, and asks again", async ({ page }) => {
  failToReachCommand(page, { command: "readAppearance", arguments: [] });
  await openScreen(page, { screen: Screen.SettingsGeneral, state: "not-read" });

  await expect(page.getByRole("alert")).toHaveText("L'apparence n'a pas pu être lue.");
  answerCommand(page, { command: "readAppearance", arguments: [], answer: AUTOMATIC });
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(appearance(page, "Automatique")).toBeChecked();
});
