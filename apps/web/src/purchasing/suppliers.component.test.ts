import type { Locator, Page } from "@playwright/test";
import type { ShownSupplier } from "../api/bindings.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { quantityOf } from "../testing/quantities.ts";
import { isWiderThanTheWindow, ONE_LONG_WORD, textBoxOf } from "../testing/long-word.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { aSupplier } from "../testing/supplier-builder.ts";

// Examples, on the fictional suppliers of the mockup (m1.html, view 7): the core is the test's, in
// the stage.
const MESSAGE = "An example of a message.";
const supplier = (number: number) =>
  aSupplier().withId(`00000000-0000-4000-8000-0000000007f${number}`);

// The suppliers of the mockup, with a grocer whose name starts with an accent, which the core lists
// in the order of French, before the wholesaler.
const WHOLESALER = supplier(1)
  .named("Grossiste exemple")
  .noted("Livraison le mardi et le vendredi")
  .offering(4)
  .build();
const DAIRY = supplier(2)
  .named("Laiterie exemple")
  .noted("Minimum de commande : 60 €\nCommande avant midi la veille")
  .build();
const MILL = supplier(3).named("Minoterie exemple").build();
const GREENGROCER = supplier(4).named("Primeur exemple").noted("Au marché, le jeudi").build();
const CHOCOLATIER = supplier(5).named("Chocolatier exemple").build();
const PACKAGING = supplier(6).named("Emballages exemple").build();
const GROCER = supplier(7).named("Épicerie exemple").offering(0).build();
const OF_THE_MOCKUP = [CHOCOLATIER, PACKAGING, GROCER, WHOLESALER, DAIRY, MILL, GREENGROCER];

async function openTheSuppliers(
  page: Page,
  state: string,
  suppliers: readonly ShownSupplier[] = OF_THE_MOCKUP,
  path: string = Screen.SuppliersList.path,
): Promise<void> {
  listing(page, suppliers);
  await openScreen(page, { screen: Screen.SuppliersList, state, path });
}

/** What the core answers when it lists these suppliers: they, and their number written. */
const answerOf = (suppliers: readonly ShownSupplier[]) => ({
  suppliers: [...suppliers],
  countShown: `${suppliers.length} ${suppliers.length >= 2 ? "fournisseurs" : "fournisseur"}`,
});

/**
 * Answers the list of the suppliers with these, from now on, and the counts of the sidebar with
 * their number, beside fifteen articles.
 */
function listing(page: Page, suppliers: readonly ShownSupplier[]): void {
  answerCommand(page, { command: "listSuppliers", arguments: [], answer: answerOf(suppliers) });
  answerTheSidebar(page, String(suppliers.length));
}

/**
 * Answers the counts of the sidebar from now on: none under Recettes, these under Achats; and no
 * spending, the station having no invoice recorded, so that Fournisseurs shows as it did before.
 */
function answerTheSidebar(page: Page, suppliersShown: string): void {
  answerCommand(page, { command: "readSpending", arguments: [null, "month"], answer: null });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: { toLookAtShown: "0", categories: [] },
      purchasing: { articlesShown: "15", suppliersShown, invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
}

/** Holds the list of the suppliers, these, until the test releases it, from now on. */
const listingOnceReleased = (page: Page, suppliers: readonly ShownSupplier[]) => {
  answerTheSidebar(page, String(suppliers.length));
  return answerCommandOnceReleased(page, {
    command: "listSuppliers",
    arguments: [],
    answer: answerOf(suppliers),
  });
};

const list = (page: Page) => page.getByRole("list", { name: "Fournisseurs" });
const lineOf = (page: Page, name: string) =>
  list(page).getByRole("button").filter({ hasText: name });
// Read by their element, so that the list hidden under the sheet is read too.
const names = (page: Page) => page.locator('ul[aria-label="Fournisseurs"] .ui-row-text > b');
/** The note of a supplier in its row, as the page draws it: its lines apart by a line break. */
const noteOf = (page: Page, name: string) => lineOf(page, name).locator(".ui-row-text > small");
const inspector = (page: Page) => page.getByRole("region", { name: "Fournisseur choisi" });
/** A sub-entry of Achats in the sidebar, named by its label and its count. */
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });
/** Expects a note to show the lines given, each on a line of its own. */
async function expectLinesOf(note: Locator, shownLines: readonly string[]): Promise<void> {
  await expect(note).toHaveJSProperty("textContent", shownLines.join("\n"));
  await expect(note).toHaveCSS("white-space", "pre-line");
}
const panelOf = (page: Page, name: string) =>
  inspector(page).getByRole("heading", { level: 2, name });
const nameField = (page: Page) => page.getByRole("textbox", { name: "Nom du fournisseur" });
const noteField = (page: Page) => page.getByRole("textbox", { name: "Note du fournisseur" });
const sheet = (page: Page) => page.getByRole("dialog", { name: "Nouveau fournisseur" });
const dialog = (page: Page) => page.getByRole("alertdialog");
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

test("CPT-06.6 AC1 and CPT-25.22 AC1: each supplier shows its badge, its name, its note on its lines and the number of its offers, in the order of the names in French, the first in the inspector, as in the mockup", async ({
  page,
}) => {
  await openTheSuppliers(page, "default");

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Fournisseurs");
  await expect(page.getByText("7 fournisseurs")).toBeVisible();
  await expect(subEntry(page, "Fournisseurs")).toHaveAttribute("aria-current", "page");
  await expect(subEntry(page, "Fournisseurs")).toContainText("7");
  await expect(subEntry(page, "Articles")).toContainText("15");
  await expect(page.getByRole("link", { name: "Achats" })).not.toHaveAttribute("aria-current");
  await expect(
    page.getByRole("button", { name: "Nouveau fournisseur" }).locator("svg"),
  ).toHaveCount(1);
  const badges = await list(page)
    .locator(".ui-badge")
    .evaluateAll((all) => all.map((badge) => badge.getAttribute("data-colour")));
  expect(badges).toEqual(OF_THE_MOCKUP.map(() => "slate"));
  await expect(names(page)).toHaveText([
    "Chocolatier exemple",
    "Emballages exemple",
    "Épicerie exemple",
    "Grossiste exemple",
    "Laiterie exemple",
    "Minoterie exemple",
    "Primeur exemple",
  ]);
  await expect(noteOf(page, "Grossiste exemple")).toHaveText("Livraison le mardi et le vendredi");
  await expect(lineOf(page, "Grossiste exemple").getByText("4 offres")).toBeVisible();
  await expect(lineOf(page, "Épicerie exemple").getByText("0 offre")).toBeVisible();
  await expect(lineOf(page, "Minoterie exemple").getByText("1 offre")).toBeVisible();
  await expect(noteOf(page, "Minoterie exemple")).toHaveText("Sans note");
  // A note of two lines keeps them.
  await expectLinesOf(noteOf(page, "Laiterie exemple"), [
    "Minimum de commande : 60 €",
    "Commande avant midi la veille",
  ]);
  // The first supplier is selected, in the inspector beside the list: its header, then "Le
  // fournisseur", what is bought from it left for the supplier report.
  await expect(lineOf(page, "Chocolatier exemple")).toHaveAttribute("aria-current", "true");
  await expect(panelOf(page, "Chocolatier exemple")).toBeVisible();
  await expect(inspector(page).getByRole("heading", { level: 3 })).toHaveText(["Le fournisseur"]);
  await expect(inspector(page).getByText("Sans note")).toBeVisible();
  await expect(nameField(page)).toHaveValue("Chocolatier exemple");
  await expect(page.getByRole("button", { name: "Enregistrer" })).toHaveCount(0);
  await keepScreen(page);
});

test("CPT-06.6 AC1: a supplier chosen in the list opens in the panel beside it, its note on its lines", async ({
  page,
}) => {
  await openTheSuppliers(page, "selected");

  await lineOf(page, "Laiterie exemple").click();

  await expect(lineOf(page, "Laiterie exemple")).toHaveAttribute("aria-current", "true");
  await expect(lineOf(page, "Chocolatier exemple")).not.toHaveAttribute("aria-current");
  await expect(panelOf(page, "Laiterie exemple")).toBeVisible();
  await expect(nameField(page)).toHaveValue("Laiterie exemple");
  await expect(noteField(page)).toHaveValue(
    "Minimum de commande : 60 €\nCommande avant midi la veille",
  );
  await keepScreen(page);
});

test("CPT-06.6 AC1: choosing a supplier says which supplier is open, not the opening of the screen", async ({
  page,
}) => {
  await openTheSuppliers(page, "controls");
  const status = page.getByRole("status");
  await expect(status).toHaveText("");

  await lineOf(page, "Laiterie exemple").click();

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText("Laiterie exemple");
  await expect(status).toHaveText("Le fournisseur « Laiterie exemple » est ouvert.");
});

test("CPT-23.17 AC3: in the window, a supplier named and noted by one long word breaks it inside its line, which keeps its width", async ({
  page,
}) => {
  const long = supplier(8).named(ONE_LONG_WORD).noted(ONE_LONG_WORD).build();
  await openTheSuppliers(page, "long-word", [CHOCOLATIER, long]);
  const shortLine = await textBoxOf(lineOf(page, "Chocolatier exemple"));
  const shortName = await textBoxOf(names(page).first());

  for (const text of [names(page).nth(1), noteOf(page, ONE_LONG_WORD)]) {
    const box = await textBoxOf(text);
    expect(box.overflows).toBe(false);
    expect(box.height).toBeGreaterThan(shortName.height);
  }
  const line = await textBoxOf(lineOf(page, ONE_LONG_WORD));
  expect(line.overflows).toBe(false);
  expect(line.width).toBe(shortLine.width);
  expect(await isWiderThanTheWindow(page)).toBe(false);
});

test("CPT-25.20 and CPT-25.22: Articles and Fournisseurs are the sub-entries of Achats in the sidebar, with their counts, the screen shown current, and the back button comes back", async ({
  page,
}) => {
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: {
      articles: [],
      count: 0,
      countShown: "0 article",
      keptShown: "0 article",
      withoutPriceShown: null,
      toCompleteShown: null,
      daysOldOfEveryPrice: [],
    },
  });
  await openTheSuppliers(page, "sub-entries");
  await expect(subEntry(page, "Fournisseurs")).toHaveAttribute("aria-current", "page");
  await expect(subEntry(page, "Fournisseurs")).toHaveText(`Fournisseurs${OF_THE_MOCKUP.length}`);
  await expect(subEntry(page, "Articles")).toHaveText("Articles15");

  await subEntry(page, "Articles").click();
  await expect(page).toHaveURL(/\/achats$/u);
  await expect(page.getByText("Pas encore d'article")).toBeVisible();
  await expect(subEntry(page, "Articles")).toHaveAttribute("aria-current", "page");

  await page.goBack();
  await expect(page).toHaveURL(/\/achats\/fournisseurs$/u);
  await expect(subEntry(page, "Fournisseurs")).toHaveAttribute("aria-current", "page");
});

test("CPT-06.6 AC2 and CPT-25.22 AC2: a supplier created in the sheet with a name and a note is listed in its place and selected, its row focused", async ({
  page,
}) => {
  await openTheSuppliers(page, "new");
  const created = supplier(8).named("Fromagerie exemple").noted("Le lundi").offering(0).build();
  const sent = answerCommand(page, {
    command: "createSupplier",
    // Sent as typed: the core trims it.
    arguments: [{ name: " Fromagerie exemple ", note: "Le lundi" }],
    answer: { id: created.id, name: created.name, note: created.note },
  });
  // The core lists it in its place once it is created.
  listing(page, [CHOCOLATIER, PACKAGING, GROCER, created, WHOLESALER, DAIRY, MILL, GREENGROCER]);

  await page.getByRole("button", { name: "Nouveau fournisseur" }).click();
  const name = sheet(page).getByRole("textbox", { name: "Nom", exact: true });
  await expect(name).toBeFocused();
  const note = sheet(page).getByRole("textbox", { name: "Note", exact: true });
  await expect(note).toHaveAttribute("placeholder", "Facultative");
  await name.fill("Fromagerie exemple");
  await keepScreen(page);
  await name.fill(" Fromagerie exemple ");
  await note.fill("Le lundi");
  await sheet(page).getByRole("button", { name: "Créer le fournisseur" }).click();

  await expect(sheet(page)).toHaveCount(0);
  await expect(lineOf(page, "Fromagerie exemple")).toBeFocused();
  await expect(lineOf(page, "Fromagerie exemple")).toHaveAttribute("aria-current", "true");
  await expect(names(page).nth(3)).toHaveText("Fromagerie exemple");
  await expect(panelOf(page, "Fromagerie exemple")).toBeVisible();
  await expect(page.getByText("8 fournisseurs")).toBeVisible();
  await expect(page.getByRole("status")).toHaveText(
    "Le fournisseur « Fromagerie exemple » est créé.",
  );
  expect(sent).toHaveLength(1);
});

test("CPT-06.6 AC2, CPT-25.22 AC4: with no supplier, the empty state is as in the mockup, and the first supplier is created from it by its name alone", async ({
  page,
}) => {
  await openTheSuppliers(page, "empty", []);
  const created = supplier(8).named("Fromagerie exemple").offering(0).build();
  const sent = answerCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "Fromagerie exemple", note: "" }],
    answer: { id: created.id, name: created.name, note: null },
  });
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Pas encore de fournisseur");
  await expect(page.getByText("Son nom, et une note si tu veux.")).toBeVisible();
  await expect(page.getByText("Aucun fournisseur", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "Nouveau fournisseur" })).toHaveCount(2);
  // A count of none is not shown.
  await expect(subEntry(page, "Fournisseurs")).toHaveText("Fournisseurs");
  await keepScreen(page);
  listing(page, [created]);

  await page.getByRole("button", { name: "Nouveau fournisseur" }).last().click();
  await sheet(page).getByRole("textbox", { name: "Nom", exact: true }).fill("Fromagerie exemple");
  await sheet(page).getByRole("textbox", { name: "Nom", exact: true }).press("Enter");

  await expect(lineOf(page, "Fromagerie exemple")).toHaveAttribute("aria-current", "true");
  await expect(page.getByText("1 fournisseur", { exact: true })).toBeVisible();
  expect(sent).toHaveLength(1);
});

test("CPT-06.6 AC2 and CPT-23.6 AC4: an empty name the core refuses is said on the field; so is a name another supplier has", async ({
  page,
}) => {
  await openTheSuppliers(page, "creation-refused");
  const emptied = failCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "", note: "" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "name", reason: "empty" },
    },
  });
  const sent = failCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "grossiste EXEMPLE", note: "" }],
    refusal: {
      kind: "supplier_name_already_used",
      message: MESSAGE,
      data: { supplier: { id: WHOLESALER.id, name: WHOLESALER.name } },
    },
  });
  await page.getByRole("button", { name: "Nouveau fournisseur" }).click();
  const name = sheet(page).getByRole("textbox", { name: "Nom", exact: true });

  await page.getByRole("button", { name: "Créer le fournisseur" }).click();
  await expect(name).toHaveAccessibleDescription("Écris le nom du fournisseur.");
  expect(emptied).toHaveLength(1);
  expect(sent).toHaveLength(0);

  await name.fill("grossiste EXEMPLE");
  await page.getByRole("button", { name: "Créer le fournisseur" }).click();
  await expect(name).toHaveAccessibleDescription(
    "Ce nom est déjà celui du fournisseur « Grossiste exemple ».",
  );
  await expect(name).toBeFocused();
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
  expect(sent).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-06.18: a note the core refuses is said on the note, which takes the focus, from the field the refusal names", async ({
  page,
}) => {
  await openTheSuppliers(page, "note-refused");
  failCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "Fromagerie exemple", note: "Le lundi" }],
    refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "note" } },
  });
  await page.getByRole("button", { name: "Nouveau fournisseur" }).click();

  await sheet(page).getByRole("textbox", { name: "Nom", exact: true }).fill("Fromagerie exemple");
  const note = sheet(page).getByRole("textbox", { name: "Note", exact: true });
  await note.fill("Le lundi");
  await page.getByRole("button", { name: "Créer le fournisseur" }).click();

  await expect(note).toHaveAccessibleDescription(
    "Écris une note de 2000 caractères au plus, sans tabulation.",
  );
  await expect(note).toBeFocused();
});

test("CPT-06.6 AC3: a name changed is sent, and the list shows it in its place", async ({
  page,
}) => {
  await openTheSuppliers(page, "name");
  const sent = answerCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { name: "Torréfacteur exemple" }],
    answer: { id: CHOCOLATIER.id, name: "Torréfacteur exemple", note: null },
  });
  // The core lists it in its new place once it is renamed.
  const renamed = { ...CHOCOLATIER, name: "Torréfacteur exemple" };
  listing(page, [PACKAGING, GROCER, WHOLESALER, DAIRY, MILL, GREENGROCER, renamed]);

  await nameField(page).fill("Torréfacteur exemple");
  await nameField(page).press("Enter");

  await expect(names(page).last()).toHaveText("Torréfacteur exemple");
  await expect(panelOf(page, "Torréfacteur exemple")).toBeVisible();
  await expect(lineOf(page, "Torréfacteur exemple")).toHaveAttribute("aria-current", "true");
  expect(sent).toHaveLength(1);
});

test("CPT-06.6 AC3: a note changed while the change of the name is under way stays, though the name's answer, read before, carries the old note", async ({
  page,
}) => {
  await openTheSuppliers(page, "changes-in-flight");
  const renamed = answerCommandOnceReleased(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { name: "Torréfacteur exemple" }],
    answer: { id: CHOCOLATIER.id, name: "Torréfacteur exemple", note: null },
  });
  await nameField(page).fill("Torréfacteur exemple");
  await nameField(page).press("Enter");
  await expect.poll(() => renamed.received.length).toBe(1);
  // The core answers the note, the name's answer still held back.
  answerCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { note: "Le lundi" }],
    answer: { id: CHOCOLATIER.id, name: "Torréfacteur exemple", note: "Le lundi" },
  });
  await noteField(page).fill("Le lundi");
  await noteField(page).press("Control+Enter");
  await expect(noteOf(page, "Chocolatier exemple")).toHaveText("Le lundi");
  // The core lists the suppliers again once the name is answered, with both changes.
  const changed = { ...CHOCOLATIER, name: "Torréfacteur exemple", note: "Le lundi" };
  listing(page, [PACKAGING, GROCER, WHOLESALER, DAIRY, MILL, GREENGROCER, changed]);

  renamed.release();

  await expect(noteOf(page, "Torréfacteur exemple")).toHaveText("Le lundi");
  await expect(noteField(page)).toHaveValue("Le lundi");
  await expect(nameField(page)).toHaveValue("Torréfacteur exemple");
});

test("CPT-23.4: the line of a supplier created takes the focus once the core has listed it in its place, not before", async ({
  page,
}) => {
  await openTheSuppliers(page, "creation-focus");
  const created = supplier(8).named("Fromagerie exemple").offering(0).build();
  answerCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "Fromagerie exemple", note: "" }],
    answer: { id: created.id, name: created.name, note: null },
  });
  const read = listingOnceReleased(page, [
    CHOCOLATIER,
    PACKAGING,
    GROCER,
    created,
    WHOLESALER,
    DAIRY,
    MILL,
    GREENGROCER,
  ]);
  await page.getByRole("button", { name: "Nouveau fournisseur" }).click();
  await sheet(page).getByRole("textbox", { name: "Nom", exact: true }).fill("Fromagerie exemple");
  await page.getByRole("button", { name: "Créer le fournisseur" }).click();
  await expect.poll(() => read.received.length).toBe(1);

  // Drawn at once, at the end, while the core lists the suppliers again: not focused yet.
  await expect(names(page).last()).toHaveText("Fromagerie exemple");
  await expect(lineOf(page, "Fromagerie exemple")).not.toBeFocused();
  read.release();
  await read.handedBack();

  await expect(names(page).nth(3)).toHaveText("Fromagerie exemple");
  await expect(lineOf(page, "Fromagerie exemple")).toBeFocused();
  await expect(lineOf(page, "Fromagerie exemple").getByText("0 offre")).toBeVisible();
});

test("CPT-23.4: a note changed while the core lists the suppliers again stays, the list then read again", async ({
  page,
}) => {
  await openTheSuppliers(page, "change-while-read");
  answerCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { name: "Torréfacteur exemple" }],
    answer: { id: CHOCOLATIER.id, name: "Torréfacteur exemple", note: null },
  });
  // The read the name asks for, read before the note is changed.
  const renamed = { ...CHOCOLATIER, name: "Torréfacteur exemple" };
  const read = listingOnceReleased(page, [
    PACKAGING,
    GROCER,
    WHOLESALER,
    DAIRY,
    MILL,
    GREENGROCER,
    renamed,
  ]);
  await nameField(page).fill("Torréfacteur exemple");
  await nameField(page).press("Enter");
  await expect.poll(() => read.received.length).toBe(1);

  answerCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { note: "Le lundi" }],
    answer: { id: CHOCOLATIER.id, name: "Torréfacteur exemple", note: "Le lundi" },
  });
  const changed = { ...renamed, note: "Le lundi" };
  listing(page, [PACKAGING, GROCER, WHOLESALER, DAIRY, MILL, GREENGROCER, changed]);
  await noteField(page).fill("Le lundi");
  await noteField(page).press("Control+Enter");
  await expect(noteOf(page, "Torréfacteur exemple")).toHaveText("Le lundi");
  read.release();
  await read.handedBack();

  await expect(names(page).last()).toHaveText("Torréfacteur exemple");
  await expect(noteOf(page, "Torréfacteur exemple")).toHaveText("Le lundi");
  await expect(noteField(page)).toHaveValue("Le lundi");
});

test("CPT-06.6 AC3: a name another supplier has is refused beside the field, the list unchanged, and Escape puts the name back", async ({
  page,
}) => {
  await openTheSuppliers(page, "name-used");
  failCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { name: "GROSSISTE exemple" }],
    refusal: {
      kind: "supplier_name_already_used",
      message: MESSAGE,
      data: { supplier: { id: WHOLESALER.id, name: WHOLESALER.name } },
    },
  });

  await nameField(page).fill("GROSSISTE exemple");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveAccessibleDescription(
    "Ce nom est déjà celui du fournisseur « Grossiste exemple ».",
  );
  await expect(names(page).first()).toHaveText("Chocolatier exemple");
  await keepScreen(page);
  await nameField(page).press("Escape");
  await expect(nameField(page)).toHaveValue("Chocolatier exemple");
  await expect(nameField(page)).toHaveAccessibleDescription("");
});

test("CPT-06.6 AC3: a note of several lines is typed with Enter, sent with Control and Enter, and the list shows its lines; emptied and sent with Command and Enter, it is removed once", async ({
  page,
}) => {
  await openTheSuppliers(page, "note");
  const noted = "Livraison le mercredi\nCommande la veille";
  const sent = answerCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { note: noted }],
    answer: { id: CHOCOLATIER.id, name: CHOCOLATIER.name, note: noted },
  });

  await noteField(page).click();
  await page.keyboard.type("Livraison le mercredi");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Commande la veille");
  expect(sent).toHaveLength(0);
  await page.keyboard.press("Control+Enter");

  const note = noteOf(page, "Chocolatier exemple");
  await expectLinesOf(note, ["Livraison le mercredi", "Commande la veille"]);
  expect(sent).toHaveLength(1);
  await keepScreen(page);

  const removed = answerCommand(page, {
    command: "changeSupplier",
    // Sent as typed: the core removes a note left blank.
    arguments: [CHOCOLATIER.id, { note: "" }],
    answer: { id: CHOCOLATIER.id, name: CHOCOLATIER.name, note: null },
  });
  await noteField(page).fill("");
  await noteField(page).press("Meta+Enter");
  await expect(note).toHaveText("Sans note");
  // Leaving the field once it is sent sends nothing more.
  await noteField(page).blur();
  expect(removed).toHaveLength(1);
});

test("CPT-06.6 AC4: the deletion of a supplier with offers is refused, and the screen names each offer as the line of its article says it, with the way to its article", async ({
  page,
}) => {
  await openTheSuppliers(page, "in-use");
  await lineOf(page, "Grossiste exemple").click();
  failCommand(page, {
    command: "deleteSupplier",
    arguments: [WHOLESALER.id],
    refusal: {
      kind: "supplier_in_use",
      message: MESSAGE,
      // As the core names them: the pack as Purchasing says it, its size and its name, and the
      // pack written.
      data: {
        offers: [
          {
            offerId: "00000000-0000-4000-8000-0000000007b1",
            articleId: "00000000-0000-4000-8000-0000000007a1",
            articleName: "Beurre doux 82 %",
            pack: "carton, 10 kg",
            packSize: quantityOf(10, "kilogram"),
            packName: "carton",
            packShown: "carton de 10 kg",
          },
          {
            offerId: "00000000-0000-4000-8000-0000000007b2",
            articleId: "00000000-0000-4000-8000-0000000007a2",
            articleName: "Oeufs frais",
            pack: "30 pieces",
            packSize: quantityOf(30, "piece"),
            packName: null,
            packShown: "30 pièces",
          },
        ],
        offersShown: "2 offres",
        removalShown: "Supprime-les d'abord depuis la page de leur article",
      },
    },
  });

  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();
  await expect(dialog(page)).toHaveCount(0);

  const refusal = page.getByRole("alert");
  await expect(refusal).toContainText(
    "Ce fournisseur ne peut pas être supprimé tant qu'il a 2 offres. Supprime-les d'abord depuis la page de leur article",
  );
  await expect(refusal.getByRole("link")).toHaveText([
    "Beurre doux 82 %, carton de 10 kg",
    "Oeufs frais, 30 pièces",
  ]);
  await expect(refusal.getByRole("link").first()).toHaveAttribute(
    "href",
    "/achats/articles/00000000-0000-4000-8000-0000000007a1",
  );
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
  await keepScreen(page);
});

test("CPT-06.6 AC4: two offers of one article in the same pack are each named in the refusal, told apart by their identifiers", async ({
  page,
}) => {
  // What React says of the children of a list: a key two of them share.
  const warnings: string[] = [];
  page.on("console", (message) => {
    if (message.text().includes("key")) {
      warnings.push(message.text());
    }
  });
  await openTheSuppliers(page, "in-use-twice");
  const sameSack = (offerId: string) => ({
    offerId,
    articleId: "00000000-0000-4000-8000-0000000007a3",
    articleName: "Farine T55",
    pack: "sac, 25 kg",
    packSize: quantityOf(25, "kilogram"),
    packName: "sac",
    packShown: "sac de 25 kg",
  });
  failCommand(page, {
    command: "deleteSupplier",
    arguments: [CHOCOLATIER.id],
    refusal: {
      kind: "supplier_in_use",
      message: MESSAGE,
      data: {
        offers: [
          sameSack("00000000-0000-4000-8000-0000000007b3"),
          sameSack("00000000-0000-4000-8000-0000000007b4"),
        ],
        offersShown: "2 offres",
        removalShown: "Supprime-les d'abord depuis la page de leur article",
      },
    },
  });

  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();

  await expect(page.getByRole("alert").getByRole("link")).toHaveText([
    "Farine T55, sac de 25 kg",
    "Farine T55, sac de 25 kg",
  ]);
  expect(warnings).toEqual([]);
});

test("CPT-06.6 AC4, rc5 entry 30: a supplier without an offer leaves the list at once behind the banner, without a question, deleted by the core at once; the banner closed sends nothing more", async ({
  page,
}) => {
  await openTheSuppliers(page, "deletion");
  await lineOf(page, "Épicerie exemple").click();
  const deleted = answerCommand(page, {
    command: "deleteSupplier",
    arguments: [GROCER.id],
    answer: null,
  });
  // The core lists the suppliers again once one is deleted, without it.
  listing(
    page,
    OF_THE_MOCKUP.filter((one) => one !== GROCER),
  );

  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();

  await expect(dialog(page)).toHaveCount(0);
  await expect(lineOf(page, "Épicerie exemple")).toHaveCount(0);
  await expect(banner(page)).toContainText("Fournisseur supprimé : Épicerie exemple.");
  await expect(lineOf(page, "Chocolatier exemple")).toBeFocused();
  await expect.poll(() => deleted.length).toBe(1);
  await expect(page.getByText("6 fournisseurs")).toBeVisible();
  await keepScreen(page);

  await page.getByRole("button", { name: "Fermer", exact: true }).click();
  await expect(banner(page)).toHaveCount(0);
  await expect(lineOf(page, "Épicerie exemple")).toHaveCount(0);
  expect(deleted).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("undo_deletion");
});

test("CPT-23.4: a supplier deleted while the core lists the suppliers again stays out of the list, though the read under way answers it", async ({
  page,
}) => {
  await openTheSuppliers(page, "deletion-while-read");
  answerCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { name: "Torréfacteur exemple" }],
    answer: { id: CHOCOLATIER.id, name: "Torréfacteur exemple", note: null },
  });
  const renamed = { ...CHOCOLATIER, name: "Torréfacteur exemple" };
  const read = listingOnceReleased(page, [
    PACKAGING,
    GROCER,
    WHOLESALER,
    DAIRY,
    MILL,
    GREENGROCER,
    renamed,
  ]);
  await nameField(page).fill("Torréfacteur exemple");
  await nameField(page).press("Enter");
  await expect.poll(() => read.received.length).toBe(1);

  answerCommand(page, { command: "deleteSupplier", arguments: [GROCER.id], answer: null });
  listing(page, [PACKAGING, WHOLESALER, DAIRY, MILL, GREENGROCER, renamed]);
  await lineOf(page, "Épicerie exemple").click();
  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();
  await expect(lineOf(page, "Épicerie exemple")).toHaveCount(0);
  read.release();
  await read.handedBack();
  await expect(lineOf(page, "Épicerie exemple")).toHaveCount(0);
  await page.getByRole("button", { name: "Fermer", exact: true }).click();

  await expect(page.getByText("6 fournisseurs")).toBeVisible();
  await expect(names(page).last()).toHaveText("Torréfacteur exemple");
  await expect(lineOf(page, "Épicerie exemple")).toHaveCount(0);
});

test("CPT-06.18: a supplier the core no longer has leaves the list when it is deleted", async ({
  page,
}) => {
  await openTheSuppliers(page, "deletion-unknown");
  await lineOf(page, "Épicerie exemple").click();
  failCommand(page, {
    command: "deleteSupplier",
    arguments: [GROCER.id],
    refusal: { kind: "unknown_supplier", message: MESSAGE },
  });
  listing(
    page,
    OF_THE_MOCKUP.filter((one) => one !== GROCER),
  );

  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();
  await page.getByRole("button", { name: "Fermer", exact: true }).click();

  await expect(lineOf(page, "Épicerie exemple")).toHaveCount(0);
  await expect(page.getByText("6 fournisseurs")).toBeVisible();
});

test("CPT-06.18: a deletion that does not reach the core says so, and the supplier stays listed", async ({
  page,
}) => {
  await openTheSuppliers(page, "deletion-not-reached");
  failToReachCommand(page, { command: "deleteSupplier", arguments: [CHOCOLATIER.id] });

  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
});

test("CPT-06.18: a change the core fails is said beside the field, and the list keeps the name", async ({
  page,
}) => {
  await openTheSuppliers(page, "change-failed");
  failCommand(page, {
    command: "changeSupplier",
    arguments: [CHOCOLATIER.id, { name: "Torréfacteur exemple" }],
    refusal: { kind: "database", message: MESSAGE },
  });

  await nameField(page).fill("Torréfacteur exemple");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveAccessibleDescription(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  await expect(names(page).first()).toHaveText("Chocolatier exemple");
});

test("CPT-06.6 AC4, rc5 entry 30: Annuler on the banner of a supplier removed has the core bring it back from the journal, and the list is read again with it", async ({
  page,
}) => {
  await openTheSuppliers(page, "deletion-cancelled");
  await lineOf(page, "Épicerie exemple").click();
  const deleted = answerCommand(page, {
    command: "deleteSupplier",
    arguments: [GROCER.id],
    answer: null,
  });
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "supplier", id: GROCER.id }],
    answer: null,
  });
  listing(
    page,
    OF_THE_MOCKUP.filter((one) => one !== GROCER),
  );

  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length - 1);
  await expect.poll(() => deleted.length).toBe(1);
  listing(page, OF_THE_MOCKUP);
  await page.getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
  expect(undone).toHaveLength(1);
});

test("rc5 entry 30: a supplier without an offer the core keeps shows again, its banner closed, and why is said where it was", async ({
  page,
}) => {
  await openTheSuppliers(page, "deletion-refused-later");
  await lineOf(page, "Épicerie exemple").click();
  failCommand(page, {
    command: "deleteSupplier",
    arguments: [GROCER.id],
    refusal: { kind: "database", message: MESSAGE },
  });

  await page.getByRole("button", { name: "Supprimer le fournisseur" }).click();

  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByRole("alert").filter({ hasText: "n'a pas été supprimé" })).toHaveText(
    "Le fournisseur « Épicerie exemple » n'a pas été supprimé. La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
});

test("when the core does not give the suppliers, the screen says so and asks again on demand", async ({
  page,
}) => {
  failToReachCommand(page, { command: "listSuppliers", arguments: [] });
  answerCommand(page, { command: "readSpending", arguments: [null, "month"], answer: null });
  await openScreen(page, { screen: Screen.SuppliersList, state: "failed" });

  await expect(page.getByRole("alert")).toHaveText("Les fournisseurs n'ont pas pu être chargés.");

  listing(page, [WHOLESALER]);
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(names(page)).toHaveText(["Grossiste exemple"]);
});
