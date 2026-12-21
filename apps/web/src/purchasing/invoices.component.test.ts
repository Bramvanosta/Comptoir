import type { Locator, Page } from "@playwright/test";
import {
  answerCommand,
  answerCommandOnceReleased,
  callsHandedBackTo,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import {
  answerTheInvoices,
  answerTheList,
  GIVEN_IDS,
  INVOICES_OF_PRIMEUR,
  INVOICES_OF_THE_EXAMPLE,
  INVOICES_WITHOUT_VAT,
  PATHS_CHOSEN,
  PRIMEUR_ID,
  sidebarCounting,
  TWO_GIVEN,
  TWO_READ,
  WAITING_AND_FAILED,
} from "../testing/invoices-of-the-example.ts";
import { scrollingBeyondTheColumns } from "../testing/geometry.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set: the invoices as the core lists them on the set's
// today, 30 November 2026 (CPT-29.13), and the files of EX-2041 given and read; the core is the
// test's, in the stage. No file leaves the test.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const tableOf = (page: Page) => mainOf(page).getByRole("table", { name: "Factures" });
const rowsOf = (page: Page) => tableOf(page).locator("tbody tr");
const readButton = (page: Page) => mainOf(page).getByRole("button", { name: "Lire une facture" });
const veilOf = (page: Page) => page.locator(".invoices-veil");
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

/** The text of each cell of a row, in the order of the columns, its spaces made plain. */
async function cellsOf(row: Locator): Promise<string[]> {
  return await row.evaluate((element) =>
    [...element.querySelectorAll("td")].map((cell) =>
      (cell.textContent ?? "").replaceAll(" ", " ").trim(),
    ),
  );
}

/** Opens Factures on the list given, the ten invoices of the set unless the test gives another. */
async function openTheInvoices(
  page: Page,
  state: string,
  answer = INVOICES_OF_THE_EXAMPLE,
): Promise<void> {
  answerTheInvoices(page, answer);
  await openScreen(page, { screen: Screen.Invoices, state });
  await expect(rowsOf(page)).toHaveCount(answer.invoices.length);
}

/** The database changed, as the window is told by the core. */
async function dataChanged(page: Page): Promise<void> {
  await page.evaluate(() => window.dispatchEvent(new Event("comptoir:data-changed")));
}

/** Two files of the example, a PDF and a photo, by their names and their bytes. */
const DROPPED = [
  {
    name: "facture-laiterie-EX-2041.pdf",
    text: "%PDF-1.4 facture exemple",
    type: "application/pdf",
  },
  { name: "IMG_0412.HEIC", text: "photo exemple", type: "image/heic" },
] as const;

/** A text dropped, neither a PDF nor an image. */
const TEXT = [{ name: "notes-exemple.txt", text: "un texte exemple", type: "text/plain" }] as const;

/** The sentence of the core for a file that is neither a PDF nor an image. */
const REFUSED_TEXT =
  "Ce fichier ne peut pas être lu comme une facture\u202f: ce n'est ni un PDF ni une photo en JPEG, PNG, HEIC ou WebP.";

/** The bytes of a file in base 64, as the window sends a file dropped. */
const base64Of = (text: string) => Buffer.from(text).toString("base64");

/**
 * Drags the files over the window, as a drag from the Finder enters and hovers it, then drops them
 * when asked: the events carry a transfer the page builds. Answers whether the window took each
 * event, its default prevented.
 */
async function dragFiles(
  page: Page,
  files: readonly { readonly name: string; readonly text: string; readonly type: string }[],
  kinds: readonly ("dragenter" | "dragover" | "drop")[],
): Promise<boolean[]> {
  return await page.evaluate(
    ({ files, kinds }) => {
      const transfer = new DataTransfer();
      for (const { name, text, type } of files) {
        transfer.items.add(new File([text], name, { type }));
      }
      return kinds.map(
        (kind) =>
          !document.body.dispatchEvent(
            new DragEvent(kind, { dataTransfer: transfer, bubbles: true, cancelable: true }),
          ),
      );
    },
    { files, kinds },
  );
}

test("CPT-29.6 AC1: Factures under Achats opens at its path, current in the sidebar without a count, with the toolbar Factures and Novembre, 6 factures", async ({
  page,
}) => {
  await openTheInvoices(page, "list");

  await expect(page).toHaveURL(/\/achats\/factures$/u);
  await expect(subEntry(page, "Factures")).toHaveAttribute("aria-current", "page");
  // After Fournisseurs and before Rapport, without a count: none is to read or to review.
  await expect(page.getByRole("navigation").getByRole("link")).toContainText([
    "Articles15",
    "Fournisseurs6",
    /^Factures$/u,
    "Rapport",
  ]);
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Factures");
  await expect(toolbarOf(page)).toContainText("Novembre, 6 factures");
  await expect(
    mainOf(page).getByRole("button", { name: "Factures de tous les fournisseurs" }),
  ).toHaveText("Tous les fournisseurs");
  await expect(mainOf(page).getByRole("searchbox", { name: "Chercher une facture" })).toHaveValue(
    "",
  );
  await expect(readButton(page)).toBeVisible();
  await keepScreen(page);
});

test("CPT-29.6 AC2: the table has ten rows, the latest first, EX-2033 recorded and muted; Primeur exemple keeps PR-0898 alone, and a row pressed goes to the path of its invoice", async ({
  page,
}) => {
  await openTheInvoices(page, "rows");

  await expect(tableOf(page)).toContainText("FactureDateLignesMontant HTÉtat");
  const rows = rowsOf(page);
  await expect(rows).toHaveCount(10);
  expect(await cellsOf(rows.first())).toEqual([
    "EX-2033Laiterie exemple",
    "17 nov. 2026",
    "3",
    "122,50 €",
    "Enregistrée",
  ]);
  await expect(rows.first().locator(".ui-cell-text").last()).toHaveAttribute("data-muted", "");
  await expect(rows.locator(".ui-row-text > b")).toHaveText([
    "EX-2033",
    "PR-0898",
    "EX-2026",
    "EM-1201",
    "GR-55102",
    "MX-7702",
    "GR-54870",
    "CH-331",
    "EX-2012",
    "EX-2001",
  ]);

  answerCommand(page, {
    command: "listInvoices",
    arguments: [{ supplierId: PRIMEUR_ID, search: "" }],
    answer: INVOICES_OF_PRIMEUR,
  });
  await mainOf(page).getByRole("button", { name: "Factures de tous les fournisseurs" }).click();
  await expect(page.getByRole("menuitemradio")).toHaveText([
    /Tous les fournisseurs$/u,
    "Chocolatier exemple",
    "Emballages exemple",
    "Grossiste exemple",
    "Laiterie exemple",
    "Minoterie exemple",
    "Primeur exemple",
  ]);
  await page.getByRole("menuitemradio", { name: "Primeur exemple" }).click();
  await expect(rows).toHaveCount(1);
  expect(await cellsOf(rows.first())).toEqual([
    "PR-0898Primeur exemple",
    "17 nov. 2026",
    "2",
    "38,00 €",
    "Enregistrée",
  ]);
  await expect(
    mainOf(page).getByRole("button", { name: "Factures de Primeur exemple" }),
  ).toHaveText("Primeur exemple");
  await checkScreen(page);

  await rows.first().click();
  await expect(page).toHaveURL(/\/achats\/factures\/a0000000-0000-4000-8000-000000000010$/u);
});

test("CPT-29.6 AC3: Lire une facture reads the two files chosen in the open panel, Lecture en cours first after the spinner, then À relire, 1 ligne à relier flagged in the warning tone, the sidebar counting 2; a file waiting for the network says Attend le réseau with Réessayer", async ({
  page,
}) => {
  await openTheInvoices(page, "reading");
  answerCommand(page, { command: "chooseInvoiceFiles", arguments: [], answer: [...PATHS_CHOSEN] });
  const read = answerCommand(page, {
    command: "readInvoiceFiles",
    arguments: [PATHS_CHOSEN.map((path) => ({ kind: "path" as const, path }))],
    answer: [...GIVEN_IDS],
  });
  answerTheList(page, TWO_GIVEN);
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("2") });

  await readButton(page).click();

  const rows = rowsOf(page);
  await expect(rows).toHaveCount(12);
  expect(read).toHaveLength(1);
  expect(await cellsOf(rows.nth(0))).toEqual([
    "facture-laiterie-EX-2041.pdfPas encore lue",
    "30 nov. 2026",
    "",
    "",
    "Lecture en cours",
  ]);
  expect(await cellsOf(rows.nth(1))).toEqual([
    "Photo du 30 nov.Pas encore lue",
    "30 nov. 2026",
    "",
    "",
    "Lecture en cours",
  ]);
  // The spinner of the kit turns before the core's words while the reading is under way, slowly
  // for a person who asks for less motion (Recette 0.3.0-rc.1, CPT-12).
  const spinner = rows.nth(0).locator(".invoices-reading-spinner");
  await expect(spinner).toBeVisible();
  const turn = () => spinner.evaluate((element) => getComputedStyle(element).animationDuration);
  expect(await turn()).toBe("0.8s");
  await page.emulateMedia({ reducedMotion: "reduce" });
  expect(await turn()).toBe("3s");
  await page.emulateMedia({ reducedMotion: "no-preference" });
  await expect(toolbarOf(page)).toContainText("Novembre, 8 factures");
  await expect(subEntry(page, "Factures")).toHaveText("Factures2");
  await checkScreen(page);

  answerTheList(page, TWO_READ);
  await dataChanged(page);
  await expect(rows.nth(0).locator(".ui-rate")).toHaveText("À relire, 1 ligne à relier");
  for (const index of [0, 1]) {
    await expect(rows.nth(index).locator(".ui-rate")).toHaveAttribute("data-tone", "warn");
    await expect(rows.nth(index)).toHaveAttribute("data-flagged", "");
    expect(await cellsOf(rows.nth(index))).toEqual([
      "EX-2041Laiterie exemple",
      "28 nov. 2026",
      "4",
      "126,10 €",
      "À relire, 1 ligne à relier",
    ]);
  }
  await expect(rows.nth(2)).not.toHaveAttribute("data-flagged");
  await expect(toolbarOf(page)).toContainText("Novembre, 8 factures, 2 à relire");
  await expect(subEntry(page, "Factures")).toHaveText("Factures2");
  await checkScreen(page);

  answerTheList(page, WAITING_AND_FAILED);
  const retried = answerCommand(page, {
    command: "retryInvoiceReading",
    arguments: [GIVEN_IDS[1]],
    answer: null,
  });
  await dataChanged(page);
  const waiting = rows.nth(0);
  await expect(waiting.locator(".ui-rate")).toHaveText("Attend le réseau");
  await expect(waiting.locator(".ui-rate")).toHaveAttribute("data-tone", "warn");
  const failed = rows.nth(1);
  await expect(failed.locator(".ui-rate")).toHaveText("Aucun prix dans ce fichier.");
  await expect(failed.locator(".ui-rate")).toHaveAttribute("data-tone", "bad");
  await expect(failed).toContainText("Choisis un autre fichier.");
  await expect(failed.getByRole("button")).toHaveCount(0);
  await keepScreen(page);

  // Réessayer pressed from the keyboard asks the reading again, and opens no invoice.
  await waiting.getByRole("button", { name: "Réessayer la lecture de Photo du 30 nov." }).focus();
  await page.keyboard.press("Enter");
  await expect.poll(() => retried.length).toBe(1);
  await expect(page).toHaveURL(/\/achats\/factures$/u);
});

test("CPT-29.6 AC4: two files dragged over the screen show the veil, its count, PDF ou photo and what leaves the Mac, without a cost; dropped, they are read", async ({
  page,
}) => {
  await openTheInvoices(page, "drop");
  await dragFiles(page, DROPPED, ["dragenter", "dragover"]);

  await expect(veilOf(page)).toBeVisible();
  await expect(veilOf(page).locator("p")).toHaveText([
    "Dépose pour lire 2 factures",
    "PDF ou photo",
    "Elles partent chez Anthropic pour être lues, avec les noms de tes articles et de tes fournisseurs.",
  ]);
  await expect(veilOf(page)).not.toContainText("centime");
  await keepScreen(page);

  const read = answerCommand(page, {
    command: "readInvoiceFiles",
    arguments: [
      DROPPED.map(({ name, text }) => ({ kind: "bytes" as const, base64: base64Of(text), name })),
    ],
    answer: [...GIVEN_IDS],
  });
  answerTheList(page, TWO_GIVEN);
  await dragFiles(page, DROPPED, ["drop"]);

  await expect(veilOf(page)).toHaveCount(0);
  await expect(rowsOf(page)).toHaveCount(12);
  await expect(rowsOf(page).first()).toContainText("Lecture en cours");
  expect(read).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-29.6 AC4: one file dragged says la facture, and a file neither a PDF nor an image is refused with the sentence of the core, nothing added", async ({
  page,
}) => {
  await openTheInvoices(page, "refused");
  await dragFiles(page, TEXT, ["dragenter", "dragover"]);
  await expect(veilOf(page).locator("p").first()).toHaveText("Dépose pour lire la facture");
  await expect(veilOf(page)).toContainText("Elle part chez Anthropic pour être lue");

  failCommand(page, {
    command: "readInvoiceFiles",
    arguments: [
      TEXT.map(({ name, text }) => ({ kind: "bytes" as const, base64: base64Of(text), name })),
    ],
    refusal: {
      kind: "file_unreadable",
      message: REFUSED_TEXT,
      data: { name: "notes-exemple.txt" },
    },
  });
  await dragFiles(page, TEXT, ["drop"]);

  const refusal = mainOf(page).locator(".ui-callout");
  await expect(refusal).toContainText("notes-exemple.txt");
  await expect(refusal).toContainText(REFUSED_TEXT);
  await expect(rowsOf(page)).toHaveCount(10);
  expect(await callsHandedBackTo(page, "read_invoice_files")).toBe(1);
  await checkScreen(page);
});

test("CPT-29.6 AC4: a file dropped while the list loads, or once it could not, is not taken and nothing is read; once the list shows, a drop is taken", async ({
  page,
}) => {
  answerTheInvoices(page);
  const held = answerCommandOnceReleased(page, {
    command: "listInvoices",
    arguments: [{ supplierId: null, search: "" }],
    answer: INVOICES_OF_THE_EXAMPLE,
  });
  await openScreen(page, { screen: Screen.Invoices, state: "loading", showsNothingYet: true });
  await mainOf(page).getByRole("heading", { level: 1 }).waitFor();

  expect(await dragFiles(page, DROPPED, ["dragenter", "dragover", "drop"])).toEqual([
    false,
    false,
    false,
  ]);
  await expect(veilOf(page)).toHaveCount(0);

  held.release();
  await expect(rowsOf(page)).toHaveCount(10);
  expect(await dragFiles(page, DROPPED, ["dragenter", "dragover"])).toEqual([false, true]);
  await expect(veilOf(page)).toBeVisible();
  // Nothing was given to read: a call of `read_invoice_files` would fail the test unanswered.
  expect(await callsHandedBackTo(page, "read_invoice_files")).toBe(0);
  await checkScreen(page);
});

test("CPT-29.6 AC4: a file dropped on the failure of the list is not taken", async ({ page }) => {
  answerTheInvoices(page);
  failToReachCommand(page, {
    command: "listInvoices",
    arguments: [{ supplierId: null, search: "" }],
  });
  await openScreen(page, { screen: Screen.Invoices, state: "failed" });
  await expect(mainOf(page).getByRole("alert")).toHaveText(
    "Les factures n'ont pas pu être chargées.",
  );

  expect(await dragFiles(page, DROPPED, ["dragenter", "dragover", "drop"])).toEqual([
    false,
    false,
    false,
  ]);
  await expect(veilOf(page)).toHaveCount(0);
  expect(await callsHandedBackTo(page, "read_invoice_files")).toBe(0);
});

test("CPT-29.6 AC3: a failure of the core that is no refusal of a file says Les fichiers n'ont pas pu être lus.", async ({
  page,
}) => {
  await openTheInvoices(page, "not-read");
  failCommand(page, {
    command: "readInvoiceFiles",
    arguments: [
      DROPPED.map(({ name, text }) => ({ kind: "bytes" as const, base64: base64Of(text), name })),
    ],
    refusal: { kind: "database", message: "database is locked" },
  });
  await dragFiles(page, DROPPED, ["dragenter", "dragover", "drop"]);

  const refusal = mainOf(page).locator(".ui-callout");
  await expect(refusal).toHaveText("Les fichiers n'ont pas pu être lus.");
  await expect(rowsOf(page)).toHaveCount(10);
});

test("CPT-29.6 AC3: while an invoice is read, the list is read again a second after its last answer, by the timer alone, and no longer once none is", async ({
  page,
}) => {
  // The page loads with its time flowing, which the checks of the stage need, on a list where no
  // invoice is read: no timer waits. The clock then stands still, and the files given are listed
  // once the database changed: the timer starts from that answer, and runs only when the test runs
  // it, however long the stage took.
  await page.clock.install();
  await openTheInvoices(page, "read-by-the-timer");
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
  answerTheList(page, TWO_GIVEN);
  await dataChanged(page);
  const rows = rowsOf(page);
  await expect(rows.nth(0)).toContainText("Lecture en cours");

  answerTheList(page, TWO_READ);
  await page.clock.runFor(500);
  await expect(rows.nth(0)).toContainText("Lecture en cours");
  await page.clock.runFor(600);
  await expect(rows.nth(0).locator(".ui-rate")).toHaveText("À relire, 1 ligne à relier");

  const read = await callsHandedBackTo(page, "list_invoices");
  await page.clock.runFor(5000);
  expect(await callsHandedBackTo(page, "list_invoices")).toBe(read);
});

test("CPT-29.6 AC5: at a venue not subject to VAT the column reads Montant, its amounts including VAT, and the screen is accessible", async ({
  page,
}) => {
  await openTheInvoices(page, "without-vat", INVOICES_WITHOUT_VAT);

  await expect(tableOf(page)).toContainText("FactureDateLignesMontantÉtat");
  await expect(tableOf(page)).not.toContainText("Montant HT");
  expect(await cellsOf(rowsOf(page).first())).toEqual([
    "EX-2033Laiterie exemple",
    "17 nov. 2026",
    "3",
    "129,24 €",
    "Enregistrée",
  ]);
  await keepScreen(page);
});

test("CPT-29: a station without an invoice shows the empty state of Factures, whose Lire une facture opens the open panel; a supplier without an invoice says that none is kept", async ({
  page,
}) => {
  const none = { ...INVOICES_OF_THE_EXAMPLE, subtitle: "Novembre, aucune facture", invoices: [] };
  answerTheInvoices(page, none);
  await openScreen(page, { screen: Screen.Invoices, state: "no-invoice" });

  const empty = mainOf(page).locator(".ui-empty");
  await expect(empty.getByRole("heading", { level: 2 })).toHaveText("Pas encore de facture");
  await expect(empty.locator(".ui-empty-text")).toHaveText(
    "Lis une facture en PDF ou en photo, ou dépose-la sur cette fenêtre : ses prix vont sur tes articles.",
  );
  await expect(tableOf(page)).toHaveCount(0);
  await keepScreen(page);

  answerCommand(page, { command: "chooseInvoiceFiles", arguments: [], answer: null });
  await empty.getByRole("button", { name: "Lire une facture" }).click();
  await expect.poll(() => callsHandedBackTo(page, "choose_invoice_files")).toBe(1);

  answerCommand(page, {
    command: "listInvoices",
    arguments: [{ supplierId: PRIMEUR_ID, search: "" }],
    answer: none,
  });
  await mainOf(page).getByRole("button", { name: "Factures de tous les fournisseurs" }).click();
  await page.getByRole("menuitemradio", { name: "Primeur exemple" }).click();
  await expect(mainOf(page).getByText("Aucune facture ne correspond.")).toBeVisible();
  await expect(empty).toHaveCount(0);
  await expect(tableOf(page)).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-32: the invoices scroll in their column under the toolbar, and the window never scrolls", async ({
  page,
}) => {
  await openTheInvoices(page, "columns");

  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
});
