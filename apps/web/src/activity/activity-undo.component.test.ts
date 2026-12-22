import type { Page } from "@playwright/test";
import type {
  JournalActors,
  RecipeOfAnUndo,
  ShownJournalChange,
  ShownJournalPage,
  ShownRequests,
  ShownWriteToUndo,
  Sidebar,
} from "../api/bindings.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  failCommand,
} from "../testing/command-answers.ts";
import { boxOf, scrollingBeyondTheColumns } from "../testing/geometry.ts";
import {
  anAssistantActor,
  aPersonActor,
  aShownChange,
  THIS_STATION,
} from "../testing/journal-change-builder.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional pastry shop of the example data: "Assistant exemple" added a price
// of 9,70 € from 30 November 2026 to Beurre doux 82 % at Laiterie exemple, over its 9,40 €, and
// "Ce poste" changed the Crème citron of the tart twice. Every word and figure of a change, of its
// sheet and of its banner is given as `read_write_to_undo` writes it
// (`src-tauri/tests/undo_operations.rs` asserts the same texts on the core's side, the times and
// the costs of the recipes aside, which are examples here): the page writes none of them.
const NARROW = " ";
const NBSP = " ";
const euros = (figure: string) => `${figure}${NBSP}€`;
const ASSISTANT = anAssistantActor("Assistant exemple");
const THIS_PERSON = aPersonActor(THIS_STATION, "Ce poste");

const change = (number: number) =>
  aShownChange().withId(`00000000-0000-4000-8000-00000000f${String(number).padStart(3, "0")}`);

const BUTTER = change(1)
  .by(ASSISTANT)
  .at("14:12")
  .saying("purchasePrice", "created", { article: "Beurre doux 82 %", supplier: "Laiterie exemple" })
  .withDetail(`Laiterie exemple${NARROW}: ${euros("9,70")}, à partir du 30 nov. 2026.`)
  .build();
const FINANCIER = change(2)
  .by(ASSISTANT)
  .at("14:10")
  .saying("recipe", "created", { name: "Financier noisette" })
  .withDetail(`Rendement${NARROW}: 24 financiers. 8 composants, 5 étapes.`)
  .build();
const TART = change(3)
  .by(THIS_PERSON)
  .at("11:32")
  .saying("component", "changed", {
    recipe: "Tartelette citron meringuée",
    component: "Crème citron",
  })
  .withDetail(`Crème citron${NARROW}: 550 g devient 600 g.`)
  .build();
const TART_AGAIN = change(4)
  .by(THIS_PERSON)
  .at("15:02")
  .saying("component", "changed", {
    recipe: "Tartelette citron meringuée",
    component: "Crème citron",
  })
  .withDetail(`Crème citron${NARROW}: 600 g devient 650 g.`)
  .build();
// The undo of the butter's price by this station, then the undo of that undo.
const UNDO = change(5)
  .by(THIS_PERSON)
  .at("14:31")
  .saying("purchasePrice", "deleted", {
    article: "Beurre doux 82 %",
    supplier: "Laiterie exemple",
  })
  .withDetail(`Laiterie exemple${NARROW}: ${euros("9,70")}, à partir du 30 nov. 2026.`)
  .undoing(BUTTER.write)
  .build();
const RESTORE = change(6)
  .by(THIS_PERSON)
  .at("14:33")
  .saying("purchasePrice", "created", {
    article: "Beurre doux 82 %",
    supplier: "Laiterie exemple",
  })
  .withDetail(`Laiterie exemple${NARROW}: ${euros("9,70")}, à partir du 30 nov. 2026.`)
  .undoing(UNDO.write)
  .build();
const undoneBy = (undone: ShownJournalChange, by: ShownJournalChange): ShownJournalChange => ({
  ...undone,
  undoneBy: by.write,
});

/** The six recipes the butter's price changes, each its cost per unit with it and without it. */
const RECIPES: readonly RecipeOfAnUndo[] = [
  ["Tartelette citron meringuée", "par pièce", "3,76", "3,74"],
  ["Financier noisette", "par pièce", "0,72", "0,71"],
  ["Pâte sucrée", "par kg", "4,67", "4,61"],
  ["Crème citron", "par kg", "10,31", "10,25"],
  ["Cookie chocolat noisette", "par pièce", "0,64", "0,63"],
  ["Paris-brest individuel", "par pièce", "1,92", "1,90"],
].map(([name, detail, now, after], at) => ({
  recipeId: `00000000-0000-4000-8000-0000000b000${String(at)}`,
  name: name ?? "",
  detail: detail ?? null,
  now: euros(now ?? ""),
  after: euros(after ?? ""),
}));

const priceObject = (before: string, after: string): ShownWriteToUndo["objects"][number] => ({
  icon: null,
  said: "purchasePrice",
  action: "created",
  namesShown: { ...BUTTER.namesShown },
  values: [
    {
      label: "Prix",
      title: "Prix",
      detail: "Laiterie exemple",
      before: euros(before),
      after: euros(after),
      whole: null,
    },
  ],
});

const BUTTER_READ: ShownWriteToUndo = {
  write: BUTTER.write,
  undoes: null,
  icon: "beurre",
  title: "Beurre doux 82 %",
  subtitle: "Ajouté par Assistant exemple aujourd'hui à 14:12",
  undoneShown: "Changement de Assistant exemple annulé",
  objects: [priceObject("9,40", "9,70")],
  notUndone: null,
  said: `Le prix de ${euros("9,70")} du 30 nov. est retiré : ${euros("9,40")} redevient le prix actuel de Beurre doux 82 %. 6 recettes changent de coût.`,
  recipesShown: "6 recettes",
  recipes: [...RECIPES],
};
const UNDO_READ: ShownWriteToUndo = {
  ...BUTTER_READ,
  write: UNDO.write,
  undoes: BUTTER.write,
  subtitle: "Annulé par ce poste aujourd'hui à 14:31",
  undoneShown: "Changement de ce poste annulé",
  objects: [{ ...priceObject("9,70", "9,40"), action: "deleted" }],
  said: `Le prix de ${euros("9,70")} du 30 nov. revient : il redevient le prix actuel de Beurre doux 82 %. 6 recettes changent de coût.`,
  recipes: RECIPES.map((recipe) => ({ ...recipe, now: recipe.after, after: recipe.now })),
};
const TART_READ: ShownWriteToUndo = {
  write: TART.write,
  undoes: null,
  icon: "tartelette",
  title: "Tartelette citron meringuée",
  subtitle: "Modifiée par ce poste aujourd'hui à 11:32",
  undoneShown: "Changement de ce poste annulé",
  objects: [
    {
      icon: "citron",
      said: "component",
      action: "changed",
      namesShown: { ...TART.namesShown },
      values: [
        {
          label: "Quantité",
          title: "Crème citron",
          detail: "quantité",
          before: "550 g",
          after: "600 g",
          whole: null,
        },
      ],
    },
  ],
  notUndone: {
    reason: "changed_since",
    said: "Crème citron a changé depuis, à 15:02. Annule d'abord ce changement-là.",
  },
  said: null,
  recipesShown: "1 recette",
  recipes: [
    {
      recipeId: "00000000-0000-4000-8000-0000000b0000",
      name: "Tartelette citron meringuée",
      detail: null,
      now: null,
      after: null,
    },
  ],
};

// The request of the mockups waiting above the journal: six prices of Grossiste exemple.
const PRICES_ID = "00000000-0000-4000-8000-0000000d0002";
const ONE_WAITING: ShownRequests = {
  countShown: "1 demande à valider",
  waitingShown: "1",
  requests: [
    {
      id: PRICES_ID,
      state: "waiting",
      asks: "supplierPrices",
      actor: ASSISTANT,
      verbShown: "propose de changer 6 prix de",
      objectShown: "Grossiste exemple",
      detailShown:
        "Sucre semoule, oeufs entiers liquides, poudre d'amande et 3 autres, à partir du 1er déc. Demandé à 15:52.",
      time: "15:52",
      askedAt: "2026-12-02T15:52:00.000Z",
    },
  ],
};

const today = (changes: readonly ShownJournalChange[]): ShownJournalPage => ({
  days: [{ headingShown: "Aujourd'hui", continued: false, changes: [...changes] }],
  next: null,
  addedShown: null,
});

const ACTORS: JournalActors = {
  actors: [
    { actor: ASSISTANT, countShown: "2", hue: "blue" },
    { actor: THIS_PERSON, countShown: "1", hue: "slate" },
  ],
  countShown: "3",
};

const SIDEBAR: Sidebar = {
  venueName: "Pâtisserie exemple",
  recipes: { toLookAtShown: "0", categories: [] },
  purchasing: { articlesShown: "17", suppliersShown: "4", invoicesShown: "0" },
  profitability: { channelsShown: "2", appliancesShown: "2" },
  activity: { requestsShown: "1" },
  forecast: null,
};

const answerTheChanges = (page: Page, changes: readonly ShownJournalChange[]) =>
  answerCommand(page, { command: "listChanges", arguments: [{}], answer: today(changes) });
const answerTheWrite = (page: Page, answer: ShownWriteToUndo) =>
  answerCommand(page, { command: "readWriteToUndo", arguments: [answer.write], answer });
const answerTheUndo = (page: Page, write: string, undo: string) =>
  answerCommand(page, { command: "undoWrite", arguments: [write], answer: { write: undo } });

/** Activité with the changes given, the request of the mockups waiting. */
async function openWith(
  page: Page,
  state: string,
  changes: readonly ShownJournalChange[],
): Promise<void> {
  answerCommand(page, { command: "listActors", arguments: [], answer: ACTORS });
  answerCommand(page, { command: "listRequests", arguments: [{}], answer: ONE_WAITING });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: SIDEBAR });
  answerTheChanges(page, changes);
  await openScreen(page, { screen: Screen.Activity, state });
}

const dayLines = (page: Page) =>
  page.getByRole("list", { name: "Aujourd'hui", exact: true }).getByRole("listitem");
const lineOf = (page: Page, text: string) => dayLines(page).filter({ hasText: text });
const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur du changement" });
const sheet = (page: Page) => page.getByRole("alertdialog", { name: "Annuler ce changement ?" });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Rétablir" });
const butterLine = (page: Page) => lineOf(page, "a ajouté un prix à Beurre doux 82 %");

/** Opens the change of a line in the inspector. */
async function select(page: Page, text: string): Promise<void> {
  await lineOf(page, text).getByRole("button").click();
}

/** The rows of "Le changement", each its title, its detail, its value before and after. */
const rowsOfTheChange = (page: Page) =>
  inspector(page)
    .getByRole("list", { name: "Le changement" })
    .getByRole("listitem")
    .evaluateAll((rows) =>
      rows.map((row) =>
        [
          row.querySelector(".ui-row-text > b")?.textContent,
          row.querySelector(".ui-row-text > small")?.textContent,
          row.querySelector(".ui-change-before")?.textContent,
          row.querySelector(".ui-change-after")?.textContent,
        ].map((part) => part ?? null),
      ),
    );

/** The lines of "Ce que ça change", each its recipe, its detail, its cost before and after. */
const recipesOfTheChange = (page: Page) =>
  inspector(page)
    .getByRole("region", { name: "Ce que ça change", exact: false })
    .locator(".ui-line")
    .evaluateAll((lines) =>
      lines.map((line) =>
        [
          line.querySelector(".ui-line-label")?.firstChild?.textContent,
          line.querySelector(".ui-line-label small")?.textContent,
          line.querySelector(".ui-line-before")?.textContent,
          line.querySelector(".ui-line-value")?.textContent,
        ].map((part) => part ?? null),
      ),
    );

/** Activité on the butter selected, then undone through the sheet, the core answering the undo. */
async function undoTheButter(page: Page, state: string): Promise<readonly unknown[]> {
  await openWith(page, state, [BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  await select(page, "Beurre doux 82 %");
  const undone = answerTheUndo(page, BUTTER.write, UNDO.write);
  answerTheChanges(page, [UNDO, undoneBy(BUTTER, UNDO), FINANCIER, TART]);
  answerTheWrite(page, UNDO_READ);
  await inspector(page).getByRole("button", { name: "Annuler ce changement" }).click();
  await sheet(page).getByRole("button", { name: "Annuler le changement" }).click();
  await expect.poll(() => undone.length).toBe(1);
  await expect(dayLines(page).first()).toContainText("Ce poste a annulé un changement de");
  return undone;
}

test("CPT-32: a change selected, the journal and the inspector each scroll on their own under the toolbar, and neither the window nor the column that holds both scrolls", async ({
  page,
}) => {
  const financiers = Array.from({ length: 12 }, (_, at) =>
    change(10 + at)
      .by(ASSISTANT)
      .at("14:10")
      .saying("recipe", "created", { name: "Financier noisette" })
      .withDetail(`Rendement${NARROW}: 24 financiers.`)
      .build(),
  );
  await openWith(page, "columns", [BUTTER, ...financiers]);
  answerTheWrite(page, BUTTER_READ);
  await select(page, "Beurre doux 82 %");
  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText("Beurre doux 82 %");

  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
  const content = page.locator(".ui-content");
  await content.hover();
  await page.mouse.wheel(0, 600);
  await expect.poll(() => content.evaluate((column) => column.scrollTop)).toBeGreaterThan(0);
  await expect(inspector(page).getByRole("heading", { level: 2 })).toBeInViewport();
});

test("CPT-16.13 AC1: the assistant's price of the butter selected, the inspector shows Prix, Laiterie exemple, 9,40 € before and 9,70 € after, Ce que ça change with 6 recipes, and Annuler ce changement", async ({
  page,
}) => {
  await openWith(page, "undo-change", [BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  await expect(inspector(page)).toHaveCount(0);

  await select(page, "Beurre doux 82 %");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText("Beurre doux 82 %");
  await expect(inspector(page)).toContainText("Ajouté par Assistant exemple aujourd'hui à 14:12");
  expect(await rowsOfTheChange(page)).toEqual([
    ["Prix", "Laiterie exemple", euros("9,40"), euros("9,70")],
  ]);
  await expect(
    inspector(page).getByRole("heading", { level: 3, name: "Ce que ça change" }),
  ).toContainText("6 recettes");
  expect(await recipesOfTheChange(page)).toHaveLength(6);
  expect((await recipesOfTheChange(page))[0]).toEqual([
    "Tartelette citron meringuée",
    "par pièce",
    euros("3,74"),
    euros("3,76"),
  ]);
  await expect(inspector(page).getByRole("button")).toHaveText(["Annuler ce changement"]);
  await expect(butterLine(page).getByRole("button")).toHaveAttribute("aria-current", "true");
});

test("CPT-16.13 AC2: Annuler ce changement opens the sheet with the core's sentence, Garder and Annuler le changement, and Garder closes it with nothing sent", async ({
  page,
}) => {
  await openWith(page, "undo-ask", [BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  const undone = answerTheUndo(page, BUTTER.write, UNDO.write);
  await select(page, "Beurre doux 82 %");
  const undo = inspector(page).getByRole("button", { name: "Annuler ce changement" });

  await undo.click();

  await expect(sheet(page)).toContainText(
    `Le prix de ${euros("9,70")} du 30 nov. est retiré : ${euros("9,40")} redevient le prix actuel de Beurre doux 82 %. 6 recettes changent de coût.`,
  );
  await expect(sheet(page).getByRole("button")).toHaveText(["Garder", "Annuler le changement"]);
  await keepScreen(page);

  await sheet(page).getByRole("button", { name: "Garder" }).click();

  await expect(sheet(page)).toHaveCount(0);
  await expect(undo).toBeFocused();
  expect(undone).toHaveLength(0);
});

test("CPT-16.13 AC3: Annuler le changement answered, the day's first line says Ce poste a annulé un changement de Beurre doux 82 %, the assistant's line carries Annulé, the inspector offers Rétablir le changement and the banner Changement de Assistant exemple annulé with Rétablir", async ({
  page,
}) => {
  await undoTheButter(page, "undone");

  await expect(dayLines(page).first()).toContainText(
    "Ce poste a annulé un changement de Beurre doux 82 %",
  );
  await expect(butterLine(page).locator(".ui-tag")).toHaveText("Annulé");
  // The line of the undo is selected, its inspector the undo's, and it has the focus.
  await expect(dayLines(page).first().getByRole("button")).toHaveAttribute("aria-current", "true");
  await expect(inspector(page)).toContainText("Annulé par ce poste aujourd'hui à 14:31");
  await expect(inspector(page).getByRole("button")).toHaveText(["Rétablir le changement"]);
  await expect(banner(page)).toContainText("Changement de Assistant exemple annulé");
  await expect(banner(page).getByRole("button", { name: "Rétablir" })).toBeVisible();
  await expect(banner(page)).toContainText("⇧⌘Z");
  await expect(dayLines(page).first()).toBeFocused();
  await keepScreen(page);
});

/** What the core answers once the undo is undone: the price back, its line selected again. */
function answerTheRestore(page: Page): readonly unknown[] {
  const restored = answerTheUndo(page, UNDO.write, RESTORE.write);
  answerTheChanges(page, [RESTORE, undoneBy(UNDO, RESTORE), BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  return restored;
}

test("CPT-16.13 AC4: Rétablir of the banner answered, the price of 9,70 € is back, its line no longer carries Annulé, selected and focused", async ({
  page,
}) => {
  await undoTheButter(page, "restored-from-the-banner");
  const restored = answerTheRestore(page);

  await banner(page).getByRole("button", { name: "Rétablir" }).click();

  await expect.poll(() => restored.length).toBe(1);
  await expect(butterLine(page).locator(".ui-tag")).toHaveCount(0);
  await expect(inspector(page)).toContainText("Ajouté par Assistant exemple aujourd'hui à 14:12");
  expect(await rowsOfTheChange(page)).toEqual([
    ["Prix", "Laiterie exemple", euros("9,40"), euros("9,70")],
  ]);
  await expect(banner(page)).toHaveCount(0);
  await expect(butterLine(page)).toBeFocused();
});

test("CPT-16.13 AC4: ⇧⌘Z while the banner shows brings the price back, the same, and the focus goes to its line", async ({
  page,
}) => {
  await undoTheButter(page, "restored-by-the-keys");
  const restored = answerTheRestore(page);

  await page.keyboard.press("Meta+Shift+KeyZ");

  await expect.poll(() => restored.length).toBe(1);
  await expect(butterLine(page).locator(".ui-tag")).toHaveCount(0);
  await expect(banner(page)).toHaveCount(0);
  await expect(butterLine(page)).toBeFocused();
  // Pressed again, the banner gone, ⇧⌘Z sends nothing.
  await page.keyboard.press("Meta+Shift+KeyZ");
  await expect(butterLine(page)).toBeFocused();
  expect(restored).toHaveLength(1);
});

test("CPT-16.13: ⇧⌘Z once the banner is closed does nothing", async ({ page }) => {
  await undoTheButter(page, "keys-after-the-banner");
  const restored = answerTheUndo(page, UNDO.write, RESTORE.write);
  await banner(page).getByRole("button", { name: "Fermer" }).click();
  await expect(banner(page)).toHaveCount(0);

  await page.keyboard.press("Meta+Shift+KeyZ");

  await expect(butterLine(page).locator(".ui-tag")).toHaveText("Annulé");
  expect(restored).toHaveLength(0);
});

test("CPT-16.13: ⇧⌘Z typed in Chercher while the banner shows sends nothing, the keys the field's", async ({
  page,
}) => {
  await undoTheButter(page, "keys-in-the-search");
  const restored = answerTheUndo(page, UNDO.write, RESTORE.write);
  await page.getByRole("searchbox", { name: "Chercher" }).focus();

  await page.keyboard.press("Meta+Shift+KeyZ");

  await expect(banner(page)).toBeVisible();
  await expect(page.getByRole("searchbox", { name: "Chercher" })).toBeFocused();
  expect(restored).toHaveLength(0);
});

test("CPT-16.13: ⇧⌘Z while a sheet is open sends nothing, the banner behind it staying", async ({
  page,
}) => {
  await undoTheButter(page, "keys-under-a-sheet");
  const restored = answerTheUndo(page, UNDO.write, RESTORE.write);
  answerTheWrite(page, { ...BUTTER_READ, write: FINANCIER.write });
  await select(page, "a créé la recette Financier noisette");
  await inspector(page).getByRole("button", { name: "Annuler ce changement" }).click();
  await expect(sheet(page)).toBeVisible();

  await page.keyboard.press("Meta+Shift+KeyZ");

  await expect(sheet(page)).toBeVisible();
  // The sheet closed, the banner behind it still offers Rétablir.
  await sheet(page).getByRole("button", { name: "Garder" }).click();
  await expect(banner(page)).toBeVisible();
  expect(restored).toHaveLength(0);
});

test("CPT-16.13: while the core has not answered an undo, Annuler ce changement waits and a second press sends nothing", async ({
  page,
}) => {
  await openWith(page, "undo-held", [BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  await select(page, "Beurre doux 82 %");
  const held = answerCommandOnceReleased(page, {
    command: "undoWrite",
    arguments: [BUTTER.write],
    answer: { write: UNDO.write },
  });
  answerTheChanges(page, [UNDO, undoneBy(BUTTER, UNDO), FINANCIER, TART]);
  answerTheWrite(page, UNDO_READ);
  await inspector(page).getByRole("button", { name: "Annuler ce changement" }).click();
  await sheet(page).getByRole("button", { name: "Annuler le changement" }).click();
  await expect.poll(() => held.received.length).toBe(1);

  const waiting = inspector(page).getByRole("button", { name: "Annulation en cours" });
  await expect(waiting).toHaveAttribute("aria-disabled", "true");
  // Busy, it says it is disabled, which Playwright would wait on: the press is a person's.
  await waiting.click({ force: true });
  await expect(sheet(page)).toHaveCount(0);
  held.release();

  await expect(inspector(page).getByRole("button")).toHaveText(["Rétablir le changement"]);
  await expect(banner(page)).toContainText("Changement de Assistant exemple annulé");
  expect(held.received).toHaveLength(1);
});

test("CPT-16.13: while the core has not answered Rétablir le changement, it waits and a second press sends nothing", async ({
  page,
}) => {
  await undoTheButter(page, "restore-held");
  const held = answerCommandOnceReleased(page, {
    command: "undoWrite",
    arguments: [UNDO.write],
    answer: { write: RESTORE.write },
  });
  answerTheChanges(page, [RESTORE, undoneBy(UNDO, RESTORE), BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);

  await inspector(page).getByRole("button", { name: "Rétablir le changement" }).click();
  await expect.poll(() => held.received.length).toBe(1);

  const waiting = inspector(page).getByRole("button", { name: "Rétablissement en cours" });
  await expect(waiting).toHaveAttribute("aria-disabled", "true");
  // Busy, it says it is disabled, which Playwright would wait on: the press is a person's.
  await waiting.click({ force: true });
  held.release();

  await expect(butterLine(page).locator(".ui-tag")).toHaveCount(0);
  await expect(inspector(page).getByRole("button")).toHaveText(["Annuler ce changement"]);
  expect(held.received).toHaveLength(1);
});

test("CPT-16.13: another change opened while an undo is sent keeps the selection and the focus in its inspector", async ({
  page,
}) => {
  await openWith(page, "undo-then-another", [BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  answerTheWrite(page, { ...BUTTER_READ, write: FINANCIER.write });
  await select(page, "Beurre doux 82 %");
  const held = answerCommandOnceReleased(page, {
    command: "undoWrite",
    arguments: [BUTTER.write],
    answer: { write: UNDO.write },
  });
  answerTheChanges(page, [UNDO, undoneBy(BUTTER, UNDO), FINANCIER, TART]);
  await inspector(page).getByRole("button", { name: "Annuler ce changement" }).click();
  await sheet(page).getByRole("button", { name: "Annuler le changement" }).click();
  await expect.poll(() => held.received.length).toBe(1);
  await select(page, "a créé la recette Financier noisette");
  const undoTheFinancier = inspector(page).getByRole("button", { name: "Annuler ce changement" });
  await undoTheFinancier.focus();

  held.release();

  await expect(dayLines(page).first()).toContainText("Ce poste a annulé un changement de");
  await expect(butterLine(page).locator(".ui-tag")).toHaveText("Annulé");
  await expect(
    lineOf(page, "a créé la recette Financier noisette").getByRole("button"),
  ).toHaveAttribute("aria-current", "true");
  await expect(undoTheFinancier).toBeFocused();
});

test("CPT-16.13: Rétablir le changement while the banner shows its undo goes through the banner, once, which closes, and the focus goes to the line of the price back", async ({
  page,
}) => {
  await undoTheButter(page, "restored-from-the-inspector");
  const restored = answerTheRestore(page);

  await inspector(page).getByRole("button", { name: "Rétablir le changement" }).click();

  await expect.poll(() => restored.length).toBe(1);
  await expect(banner(page)).toHaveCount(0);
  await expect(butterLine(page).locator(".ui-tag")).toHaveCount(0);
  await expect(inspector(page).getByRole("button")).toHaveText(["Annuler ce changement"]);
  await expect(butterLine(page)).toBeFocused();
  expect(restored).toHaveLength(1);
});

test("CPT-16.13: Rétablir le changement of a change Annulé, without a banner, reads its undo and takes it back; a refusal of the core is said in the inspector", async ({
  page,
}) => {
  await openWith(page, "restored-without-a-banner", [
    UNDO,
    undoneBy(BUTTER, UNDO),
    FINANCIER,
    TART,
  ]);
  // The line "Annulé" opens the undo that undid it.
  answerTheWrite(page, UNDO_READ);
  await select(page, "a ajouté un prix à Beurre doux 82 %");
  await expect(inspector(page)).toContainText("Annulé par ce poste aujourd'hui à 14:31");
  const said = "Il a changé depuis. Annule d'abord ce changement-là.";
  failCommand(page, {
    command: "undoWrite",
    arguments: [UNDO.write],
    refusal: {
      kind: "write_not_undone",
      message: "the write changed since",
      data: { reason: "changed_since", said },
    },
  });

  await inspector(page).getByRole("button", { name: "Rétablir le changement" }).click();

  await expect(inspector(page).getByRole("alert")).toHaveText(
    `Le changement n'a pas été rétabli. ${said}`,
  );
  await expect(butterLine(page).locator(".ui-tag")).toHaveText("Annulé");
});

test("CPT-16.13: an undo the core refuses is said under where the banner shows, no banner offers Rétablir, and the change stays", async ({
  page,
}) => {
  await openWith(page, "undo-refused", [BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  await select(page, "Beurre doux 82 %");
  const said = "Ce qu'il touche a été utilisé depuis : il ne s'annule plus.";
  failCommand(page, {
    command: "undoWrite",
    arguments: [BUTTER.write],
    refusal: {
      kind: "write_not_undone",
      message: "refused since",
      data: { reason: "refused_since", said },
    },
  });

  await inspector(page).getByRole("button", { name: "Annuler ce changement" }).click();
  await sheet(page).getByRole("button", { name: "Annuler le changement" }).click();

  await expect(page.locator(".pending-removal-failure")).toHaveText(
    `Le changement n'a pas été annulé. ${said}`,
  );
  await expect(banner(page)).toHaveCount(0);
  await expect(butterLine(page).locator(".ui-tag")).toHaveCount(0);
});

test("CPT-16.13 AC5: the tart's Crème citron changed twice by Ce poste, the first change selected, the inspector shows Ne s'annule plus with the core's sentence and no button to undo", async ({
  page,
}) => {
  await openWith(page, "no-longer-undoable", [TART_AGAIN, BUTTER, TART]);
  answerTheWrite(page, TART_READ);

  await select(page, "Crème citron : 550 g devient 600 g.");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Tartelette citron meringuée",
  );
  expect(await rowsOfTheChange(page)).toEqual([["Crème citron", "quantité", "550 g", "600 g"]]);
  await expect(inspector(page).getByRole("note")).toContainText("Ne s'annule plus");
  await expect(inspector(page).getByRole("note")).toContainText(
    "Crème citron a changé depuis, à 15:02. Annule d'abord ce changement-là.",
  );
  await expect(inspector(page).getByRole("button")).toHaveCount(0);
  await expect(inspector(page).getByText("Ce que ça change")).toHaveCount(0);
  await keepScreen(page);
});

test("CPT-16.13: a change and a request are never both selected: the request opened closes the inspector of the change, and the reverse", async ({
  page,
}) => {
  await openWith(page, "change-then-request", [BUTTER, FINANCIER, TART]);
  answerTheWrite(page, BUTTER_READ);
  answerCommand(page, {
    command: "readRequest",
    arguments: [PRICES_ID],
    answer: {
      id: PRICES_ID,
      state: "waiting",
      asks: "supplierPrices",
      actor: ASSISTANT,
      icon: null,
      title: "6 prix de Grossiste exemple",
      subtitle: "Proposés par Assistant exemple à 15:52, à partir du 1er déc.",
      tags: [],
      sections: [],
      footnote: "Se valide ou se refuse en entier.",
      acceptShown: "Valider les 6 prix",
      notAccepted: null,
      opens: null,
    },
  });
  await select(page, "Beurre doux 82 %");
  await expect(inspector(page)).toHaveCount(1);
  const request = page.getByRole("list", { name: "À valider", exact: true }).getByRole("button", {
    name: "Assistant exemple propose de changer 6 prix de Grossiste exemple",
  });

  await request.click();

  await expect(inspector(page)).toHaveCount(0);
  await expect(page.getByRole("region", { name: "Inspecteur de la demande" })).toHaveCount(1);
  await expect(butterLine(page).getByRole("button")).not.toHaveAttribute("aria-current", "true");

  await select(page, "Beurre doux 82 %");

  await expect(page.getByRole("region", { name: "Inspecteur de la demande" })).toHaveCount(0);
  await expect(inspector(page)).toHaveCount(1);
  await expect(request).not.toHaveAttribute("aria-current", "true");
});

// A component removed from a recipe, and one whose quantity changed, its name longer than the
// room beside its change in the inspector (acceptance of 0.3.0-rc.2, CPT-34).
const COOKIE_NAMES = { recipe: "Cookie chocolat noisette", component: "bicarbonate alimentaire" };
const REMOVAL = change(30)
  .by(THIS_PERSON)
  .at("11:02")
  .saying("component", "deleted", COOKIE_NAMES)
  .withDetail("4 g.")
  .build();
const DOSE = change(31)
  .by(THIS_PERSON)
  .at("11:04")
  .saying("component", "changed", COOKIE_NAMES)
  .withDetail(`bicarbonate alimentaire${NARROW}: 4 g devient 5 g.`)
  .build();
type ValueOfAWrite = ShownWriteToUndo["objects"][number]["values"][number];
const cookieRead = (
  write: ShownJournalChange,
  action: "deleted" | "changed",
  value: ValueOfAWrite,
): ShownWriteToUndo => ({
  ...TART_READ,
  write: write.write,
  icon: null,
  title: "Cookie chocolat noisette",
  subtitle: `${action === "deleted" ? "Retirée" : "Modifiée"} par ce poste aujourd'hui à ${write.time}`,
  objects: [
    { icon: null, said: "component", action, namesShown: { ...write.namesShown }, values: [value] },
  ],
  notUndone: null,
  said: "bicarbonate alimentaire revient dans Cookie chocolat noisette.",
  recipes: TART_READ.recipes.map((recipe) => ({ ...recipe, name: "Cookie chocolat noisette" })),
});
const REMOVAL_READ = cookieRead(REMOVAL, "deleted", {
  label: "Composant",
  title: "bicarbonate alimentaire, 4 g",
  detail: "Retiré",
  before: null,
  after: null,
  whole: "removed",
});
// A name no font fits beside its change in the inspector, so the test holds in the container too.
const LONG_COMPONENT = "bicarbonate alimentaire extra-fin";
const DOSE_READ = cookieRead(DOSE, "changed", {
  label: "Quantité",
  title: LONG_COMPONENT,
  detail: "quantité",
  before: "4 g",
  after: "5 g",
  whole: null,
});

test("CPT-34: a component removed is one row, what it is with its quantity struck through, Retiré under it", async ({
  page,
}) => {
  await openWith(page, "undo-component-removed", [REMOVAL]);
  answerTheWrite(page, REMOVAL_READ);

  await select(page, "Cookie chocolat noisette");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Cookie chocolat noisette",
  );
  expect(await rowsOfTheChange(page)).toEqual([
    ["bicarbonate alimentaire, 4 g", "Retiré", null, null],
  ]);
  await expect(inspector(page).locator(".ui-row-text > b > s")).toHaveText(
    "bicarbonate alimentaire, 4 g",
  );
  await keepScreen(page);
});

test("CPT-34: a name longer than the room beside its change is shown whole, its change under it at the end of the row", async ({
  page,
}) => {
  await openWith(page, "undo-component-changed", [DOSE]);
  answerTheWrite(page, DOSE_READ);

  await select(page, "Cookie chocolat noisette");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Cookie chocolat noisette",
  );
  expect(await rowsOfTheChange(page)).toEqual([[LONG_COMPONENT, "quantité", "4 g", "5 g"]]);
  const row = inspector(page).getByRole("list", { name: "Le changement" }).getByRole("listitem");
  const name = row.locator(".ui-row-text > b");
  expect(await name.evaluate((shown) => shown.scrollWidth <= shown.clientWidth)).toBe(true);
  const [text, value, whole] = await Promise.all([
    boxOf(row.locator(".ui-row-text")),
    boxOf(row.locator(".ui-change")),
    boxOf(row),
  ]);
  expect(value.y).toBeGreaterThanOrEqual(text.y + text.height);
  // At the end of the row, inside its padding of 16.
  expect(Math.round(whole.x + whole.width - (value.x + value.width))).toBe(16);
  await keepScreen(page);
});
