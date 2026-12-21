import type { Page } from "@playwright/test";
import type { UpdatesShown } from "../api/bindings.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  answerTheWindow,
  failToReachCommand,
  WindowCommand,
} from "../testing/command-answers.ts";
import { answerTheRecipes } from "../testing/recipes-answered.ts";
import { OF_THE_MOCKUP } from "../testing/recipes-of-the-mockup.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { UPDATES_EVENT } from "../updates/updates-read.ts";

// Examples: a fictional release of Comptoir and its notes in French, as the core writes them.
const NOTES = [
  "Imprimer la fiche technique d'une recette.",
  "Chercher un article par le nom de son fournisseur.",
  "Le prix d'une offre à la pièce s'arrondit au centime.",
];
const UP_TO_DATE: UpdatesShown = {
  running: "0.1.0",
  automatic: true,
  checked: "aujourd'hui à 09:00",
  status: { state: "up_to_date" },
};
const AVAILABLE: UpdatesShown = {
  running: "0.1.0-rc.2",
  automatic: true,
  checked: "aujourd'hui à 09:00",
  status: { state: "available", version: "0.1.0", notes: NOTES, ready: true },
};
const NOT_CHECKED: UpdatesShown = {
  running: "0.1.0",
  automatic: true,
  checked: null,
  status: { state: "not_checked" },
};

const toolbar = (page: Page) => page.getByRole("tablist", { name: "Réglages" });
const automatic = (page: Page) => page.getByRole("switch", { name: "Rechercher automatiquement" });
const updateCard = (page: Page) => page.getByRole("region", { name: "Comptoir 0.1.0 est prêt" });

/** Opens the window Réglages, then its pane Mises à jour, the core answering `shown`. */
async function openTheUpdates(page: Page, shown: UpdatesShown, state: string): Promise<void> {
  answerCommand(page, {
    command: "readAppearance",
    arguments: [],
    answer: { chosen: "automatic", choosable: true },
  });
  answerCommand(page, { command: "readUpdates", arguments: [], answer: shown });
  await openScreen(page, { screen: Screen.SettingsUpdates, state });
  await toolbar(page).getByRole("tab", { name: "Mises à jour" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Mises à jour");
}

/**
 * Opens the window of the notes, the core answering `shown`; returns the sizes the page set the
 * window to, as the IPC carries them.
 */
async function openTheNotes(
  page: Page,
  shown: UpdatesShown,
  state: string,
): Promise<readonly unknown[]> {
  const sized = answerTheWindow(page, WindowCommand.SetSize);
  answerCommand(page, { command: "readUpdates", arguments: [], answer: shown });
  await openScreen(page, { screen: Screen.UpdateNotes, state });
  return sized;
}

/**
 * The size the page last set the window to, in points, as the IPC of Tauri's window plugin takes it:
 * `{ Logical: { width, height } }`.
 */
function lastSize(sized: readonly unknown[]): { width: number; height: number } | undefined {
  const last = sized.at(-1);
  if (typeof last !== "object" || last === null || !("value" in last)) {
    return undefined;
  }
  const { value } = last;
  if (typeof value !== "object" || value === null || !("Logical" in value)) {
    return undefined;
  }
  const size = value.Logical;
  if (typeof size !== "object" || size === null || !("width" in size) || !("height" in size)) {
    return undefined;
  }
  const { width, height } = size;
  return typeof width === "number" && typeof height === "number" ? { width, height } : undefined;
}

test("CPT-25.29 AC3: the pane says the version, that it is up to date and when it was checked, and Rechercher automatiquement", async ({
  page,
}) => {
  await openTheUpdates(page, UP_TO_DATE, "default");

  await expect(toolbar(page).getByRole("tab")).toHaveText([
    "Général",
    "Établissement",
    "Données",
    "Assistant",
    "Mises à jour",
  ]);
  await expect(page.getByText("Comptoir 0.1.0", { exact: true })).toBeVisible();
  await expect(page.getByText("À jour, vérifié aujourd'hui à 09:00")).toBeVisible();
  await expect(page.getByRole("button", { name: "Rechercher maintenant" })).toBeVisible();
  await expect(automatic(page)).toHaveAttribute("aria-checked", "true");
  await expect(page.getByText("Une fois par jour, au démarrage")).toBeVisible();
  await keepScreen(page);
});

test("CPT-25.29 AC3: Rechercher maintenant runs the check, and the pane says its outcome and its time", async ({
  page,
}) => {
  await openTheUpdates(page, NOT_CHECKED, "check-now");
  await expect(page.getByText("Pas encore vérifié")).toBeVisible();

  const checked = answerCommandOnceReleased(page, {
    command: "checkForUpdates",
    arguments: [],
    answer: { ...AVAILABLE, checked: "aujourd'hui à 14:05" },
  });
  await page.getByRole("button", { name: "Rechercher maintenant" }).click();
  await expect(page.getByRole("button", { name: "Recherche en cours" })).toBeVisible();
  checked.release();

  await expect(page.getByText("Comptoir 0.1.0 est disponible")).toBeVisible();
  await expect(page.getByText("Tu as la 0.1.0-rc.2, vérifié aujourd'hui à 14:05")).toBeVisible();
  await checkScreen(page);
});

test("CPT-25.29 AC3: an update found shows with its notes and installs on Installer et redémarrer", async ({
  page,
}) => {
  await openTheUpdates(page, AVAILABLE, "available");

  await expect(page.getByText("Comptoir 0.1.0 est disponible")).toBeVisible();
  await expect(page.getByText("Tu as la 0.1.0-rc.2, vérifié aujourd'hui à 09:00")).toBeVisible();
  await expect(page.getByRole("heading", { level: 2, name: "Nouveautés" })).toBeVisible();
  for (const note of NOTES) {
    await expect(page.getByText(note)).toBeVisible();
  }
  await keepScreen(page);

  const installed = answerCommand(page, {
    command: "restartToUpdate",
    arguments: [],
    answer: null,
  });
  await page.getByRole("button", { name: "Installer et redémarrer" }).click();
  await expect.poll(() => installed.length).toBe(1);
});

test("CPT-25.29 AC3: a check that failed says why and when it was tried", async ({ page }) => {
  await openTheUpdates(
    page,
    {
      ...UP_TO_DATE,
      status: { state: "failed", reason: "Les mises à jour n'ont pas pu être lues." },
    },
    "failed",
  );
  await expect(
    page.getByText(
      "Les mises à jour n'ont pas pu être lues. Dernière recherche aujourd'hui à 09:00.",
    ),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: "Rechercher maintenant" })).toBeVisible();
  await checkScreen(page);
});

test("CPT-25.29 AC4: Rechercher automatiquement turned off is kept, and a choice not kept is said", async ({
  page,
}) => {
  await openTheUpdates(page, UP_TO_DATE, "automatic-off");
  const chosen = answerCommand(page, {
    command: "chooseAutomaticUpdateCheck",
    arguments: [false],
    answer: null,
  });

  await automatic(page).click();

  await expect(automatic(page)).toHaveAttribute("aria-checked", "false");
  expect(chosen).toEqual([[false]]);
  await expect(page.getByRole("alert")).toHaveCount(0);

  failToReachCommand(page, { command: "chooseAutomaticUpdateCheck", arguments: [true] });
  await automatic(page).click();
  await expect(page.getByRole("alert")).toHaveText("Comptoir n'a pas pu répondre à cette demande.");
});

test("CPT-25.29 AC3: the pane reads the updates again when the shell says they changed", async ({
  page,
}) => {
  await openTheUpdates(page, NOT_CHECKED, "changed");
  answerCommand(page, { command: "readUpdates", arguments: [], answer: AVAILABLE });

  await page.evaluate((event) => window.dispatchEvent(new Event(event)), UPDATES_EVENT);

  await expect(page.getByText("Comptoir 0.1.0 est disponible")).toBeVisible();
});

test("CPT-25.29 AC2: the card of an update ready sits at the foot of the sidebar, Redémarrer installs and Nouveautés opens the notes", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, {
    command: "readUpdateReady",
    arguments: [],
    answer: { version: "0.1.0" },
  });
  await openScreen(page, { screen: Screen.RecipesList, state: "update-ready" });

  await expect(updateCard(page)).toBeVisible();
  await expect(updateCard(page)).toContainText("Il s'installe quand tu quittes Comptoir.");
  await keepScreen(page);

  const restarted = answerCommand(page, {
    command: "restartToUpdate",
    arguments: [],
    answer: null,
  });
  const opened = answerCommand(page, { command: "openUpdateNotes", arguments: [], answer: null });
  await updateCard(page).getByRole("button", { name: "Redémarrer" }).click();
  await updateCard(page).getByRole("button", { name: "Nouveautés" }).click();
  await expect.poll(() => [restarted.length, opened.length]).toEqual([1, 1]);
});

test("CPT-25.29 AC1: no card while no update is downloaded, and it shows once the shell says one is", async ({
  page,
}) => {
  answerTheRecipes(page, OF_THE_MOCKUP);
  await openScreen(page, { screen: Screen.RecipesList, state: "no-update" });
  await expect(page.getByRole("region", { name: /est prêt/u })).toHaveCount(0);

  answerCommand(page, {
    command: "readUpdateReady",
    arguments: [],
    answer: { version: "0.1.0" },
  });
  await page.evaluate((event) => window.dispatchEvent(new Event(event)), UPDATES_EVENT);
  await expect(updateCard(page)).toBeVisible();
});

test("Recette rc.5: in the smallest window, 1180 by 720 (tauri.conf.json), its list running past its foot, the card of the update stays whole at the foot of the sidebar", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1180, height: 720 });
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, {
    command: "readUpdateReady",
    arguments: [],
    answer: { version: "0.1.0" },
  });
  await openScreen(page, { screen: Screen.RecipesList, state: "update-ready-short" });

  await expect(updateCard(page)).toBeVisible();
  const card = await updateCard(page).boundingBox();
  const sidebar = await page.getByRole("navigation").first().boundingBox();
  // The main column scrolls on its own: the sidebar is as high as the window, its foot in it.
  expect(sidebar?.height).toBe(720);
  expect((card?.y ?? 0) + (card?.height ?? 0)).toBeLessThanOrEqual(720);
  expect(
    await page.evaluate(() => {
      const main = document.querySelector(".ui-main");
      return main === null ? 0 : main.scrollHeight - main.clientHeight;
    }),
  ).toBeGreaterThan(0);
  await keepScreen(page);
});

test("CPT-25.29 AC2: the window of the notes says the version found, the one that runs and the notes of the feed", async ({
  page,
}) => {
  await openTheNotes(page, AVAILABLE, "available");

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Comptoir 0.1.0 est disponible");
  await expect(
    page.getByText("Tu as la version 0.1.0-rc.2. Tes données restent sur ce Mac."),
  ).toBeVisible();
  await expect(page.getByRole("region", { name: "Nouveautés" }).getByRole("listitem")).toHaveText(
    NOTES,
  );
  await keepScreen(page);

  const closed = answerCommand(page, { command: "closeUpdateNotes", arguments: [], answer: null });
  const installed = answerCommand(page, {
    command: "restartToUpdate",
    arguments: [],
    answer: null,
  });
  await page.getByRole("button", { name: "Plus tard" }).click();
  await page.getByRole("button", { name: "Installer et redémarrer" }).click();
  await expect.poll(() => [closed.length, installed.length]).toEqual([1, 1]);
});

test("CPT-18: the window says that Comptoir is up to date as an alert of macOS, the icon beside the text, OK under it on the right, the window as high as they are", async ({
  page,
}) => {
  const sized = await openTheNotes(page, UP_TO_DATE, "up-to-date-alert");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Comptoir est à jour");
  const ok = page.getByRole("button", { name: "OK" });
  await expect(ok).toBeVisible();

  const box = async (selector: string) => {
    const found = await page.locator(selector).boundingBox();
    if (found === null) {
      throw new Error(`${selector} is not shown.`);
    }
    return found;
  };
  const icon = await box(".update-icon");
  const title = await box(".update-window-title");
  const hint = await box(".update-window-hint");
  const button = await box(".update-window-button");
  const said = await box(".update-window-said");
  // The icon on the left, the title and the text beside it, OK under the text at its right end.
  expect(icon.x + icon.width).toBeLessThan(title.x);
  expect(button.y).toBeGreaterThanOrEqual(hint.y + hint.height);
  expect(button.x + button.width).toBeCloseTo(said.x + said.width, 0);
  expect(button.width).toBe(110);
  // The window as high as what it says: the foot of its body, its width kept.
  const body = await box(".update-window-body");
  await expect
    .poll(() => lastSize(sized))
    .toEqual({
      width: 540,
      height: Math.ceil(body.y + body.height),
    });
  expect(Math.ceil(body.y + body.height)).toBeLessThan(200);
  const fitted = lastSize(sized);
  // The stage keeps the window at the size `tauri.conf.json` gives it: the screenshot shows the
  // page above the size it asks.
  await keepScreen(page);

  // What it says grows: the window follows.
  answerCommand(page, { command: "readUpdates", arguments: [], answer: AVAILABLE });
  await page.evaluate((event) => window.dispatchEvent(new Event(event)), UPDATES_EVENT);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Comptoir 0.1.0 est disponible");
  const grown = await box(".update-window-body");
  await expect.poll(() => lastSize(sized)?.height).toBe(Math.ceil(grown.y + grown.height));
  expect(lastSize(sized)?.height).toBeGreaterThan(fitted?.height ?? 0);
});

test("CPT-25.29: from Rechercher les mises à jour, the window says the check, then that Comptoir is up to date or why it failed", async ({
  page,
}) => {
  await openTheNotes(page, { ...NOT_CHECKED, status: { state: "checking" } }, "up-to-date");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recherche des mises à jour");

  answerCommand(page, { command: "readUpdates", arguments: [], answer: UP_TO_DATE });
  await page.evaluate((event) => window.dispatchEvent(new Event(event)), UPDATES_EVENT);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Comptoir est à jour");
  await expect(page.getByText("Tu as la version 0.1.0, la plus récente.")).toBeVisible();
  await keepScreen(page);

  answerCommand(page, {
    command: "readUpdates",
    arguments: [],
    answer: {
      ...UP_TO_DATE,
      status: { state: "failed", reason: "Sa signature n'est pas celle de Comptoir." },
    },
  });
  await page.evaluate((event) => window.dispatchEvent(new Event(event)), UPDATES_EVENT);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "La mise à jour n'a pas pu être installée.",
  );
  await expect(
    page.getByText(
      "Sa signature n'est pas celle de Comptoir. Comptoir et tes données n'ont pas changé.",
    ),
  ).toBeVisible();
  const closed = answerCommand(page, { command: "closeUpdateNotes", arguments: [], answer: null });
  await page.getByRole("button", { name: "OK" }).click();
  await expect.poll(() => closed.length).toBe(1);
});
