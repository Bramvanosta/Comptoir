import { readFile } from "node:fs/promises";
import { widthOfPng } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen, SCREENSHOTS_FOLDER } from "./testing/screen.ts";

// The journeys of Factures (CPT-29.6) on the example data and the shell of the journeys, on the
// set's today, 30 November 2026: its reading of an invoice is a fake that reads every PDF or photo
// as EX-2041 of Laiterie exemple in 400 ms, without the provider. No file leaves the test, and
// Anthropic's API is never asked. Every word of an invoice the journeys read is the core's.

const PHOTO = new URL("../src/testing/photos/fiche-cake.jpg", import.meta.url);

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const rowsOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Factures" }).locator("tbody tr");
const veilOf = (page: Page) => page.locator(".invoices-veil");
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

/** A file dragged from the Finder, by its name, its type and its bytes in base 64. */
type Dragged = { readonly name: string; readonly type: string; readonly base64: string };

/** Drags the files over the window, and drops them when asked, as the Finder does. */
async function dragFiles(
  page: Page,
  files: readonly Dragged[],
  kinds: readonly ("dragenter" | "dragover" | "drop")[],
): Promise<void> {
  await page.evaluate(
    ({ files, kinds }) => {
      const transfer = new DataTransfer();
      for (const { name, type, base64 } of files) {
        const bytes = Uint8Array.from(atob(base64), (letter) => letter.charCodeAt(0));
        transfer.items.add(new File([bytes], name, { type }));
      }
      for (const kind of kinds) {
        document.body.dispatchEvent(
          new DragEvent(kind, { dataTransfer: transfer, bubbles: true, cancelable: true }),
        );
      }
    },
    { files, kinds },
  );
}

test("CPT-29.6 AC1: Factures chosen under Achats opens at its path, current without a count, Novembre, 6 factures and the ten invoices of the set, EX-2033 first", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/fournisseurs"));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Fournisseurs");
  await subEntry(page, "Factures").click();

  await expect(page).toHaveURL(/\/achats\/factures$/u);
  await expect(subEntry(page, "Factures")).toHaveAttribute("aria-current", "page");
  await expect(subEntry(page, "Factures")).toHaveText("Factures");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Factures");
  await expect(toolbarOf(page)).toContainText("Novembre, 6 factures");
  await expect(rowsOf(page)).toHaveCount(10);
  await expect(rowsOf(page).first()).toContainText("EX-2033");
  await expect(rowsOf(page).first()).toContainText("Laiterie exemple");
  await expect(rowsOf(page).first()).toContainText("Enregistrée");
  await checkAndKeepScreen(page, { screen: "invoices", state: "journey" });
});

test("CPT-29.6 AC4: a PDF and a photo dragged over Factures show the veil, dropped they are read as EX-2041 to review, the sidebar counting 2; a text dropped is refused with the sentence of the core, nothing added", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/factures"));
  await expect(rowsOf(page)).toHaveCount(10);

  const files: readonly Dragged[] = [
    {
      name: "facture-exemple.pdf",
      type: "application/pdf",
      base64: Buffer.from("%PDF-1.4\n% une facture exemple\n").toString("base64"),
    },
    {
      name: "IMG_0412.jpg",
      type: "image/jpeg",
      base64: (await readFile(PHOTO)).toString("base64"),
    },
  ];
  await dragFiles(page, files, ["dragenter", "dragover"]);
  await expect(veilOf(page)).toContainText("Dépose pour lire 2 factures");
  await expect(veilOf(page)).toContainText("PDF ou photo");
  await expect(veilOf(page)).toContainText("Elles partent chez Anthropic pour être lues");
  await checkAndKeepScreen(page, { screen: "invoices", state: "journey-drop" });

  await dragFiles(page, files, ["drop"]);
  await expect(veilOf(page)).toHaveCount(0);
  await expect(rowsOf(page)).toHaveCount(12);
  for (const index of [0, 1]) {
    await expect(rowsOf(page).nth(index)).toContainText("À relire, 1 ligne à relier");
    await expect(rowsOf(page).nth(index)).toContainText("EX-2041");
  }
  await expect(toolbarOf(page)).toContainText("Novembre, 8 factures, 2 à relire");
  await expect(subEntry(page, "Factures")).toHaveText("Factures2");
  await checkAndKeepScreen(page, { screen: "invoices", state: "journey-read" });

  const text: readonly Dragged[] = [
    {
      name: "notes-exemple.txt",
      type: "text/plain",
      base64: Buffer.from("un texte exemple").toString("base64"),
    },
  ];
  await dragFiles(page, text, ["dragenter", "dragover", "drop"]);
  const refusal = mainOf(page).locator(".ui-callout");
  await expect(refusal).toContainText("notes-exemple.txt");
  await expect(refusal).toContainText(
    "Ce fichier ne peut pas être lu comme une facture\u202f: ce n'est ni un PDF ni une photo en JPEG, PNG, HEIC ou WebP.",
  );
  await expect(rowsOf(page)).toHaveCount(12);
});

// The spending of Fournisseurs (CPT-29.9) on the same set: its ten invoices recorded from
// September to November.

test("CPT-29.9 AC1: Fournisseurs on the example data says 6 fournisseurs, 561,30 € d'achats en novembre with Novembre chosen, Achats de novembre hors taxes, d'après 6 factures lues, and Laiterie exemple first, as the core reads its invoices", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/fournisseurs"));

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Fournisseurs");
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 561,30 € d'achats en novembre");
  const month = toolbarOf(page)
    .getByRole("group", { name: "Période" })
    .getByRole("button", { name: /^Mois/u });
  await expect(month).toHaveText("Novembre");
  await expect(month).toHaveAttribute("data-checked", "");
  const section = mainOf(page).locator(".ui-section");
  await expect(section.locator(".ui-section-title")).toHaveText("Achats de novembre");
  await expect(section.locator(".ui-section-meta")).toHaveText(
    "hors taxes, d'après 6 factures lues",
  );
  const rows = page.getByRole("list", { name: "Fournisseurs" }).getByRole("button");
  await expect(rows).toHaveCount(6);
  await expect(rows.first()).toContainText("Laiterie exemple");
  await expect(rows.first()).toHaveAttribute("aria-current", "true");
  await expect(page.getByRole("region", { name: "Fournisseur choisi" })).toContainText(
    "2 factures, 55,3 % des achats du mois.",
  );
  await checkAndKeepScreen(page, { screen: "suppliers", state: "spending-journey" });
});

// The screen of an invoice read (CPT-29.7), on EX-2041 as the shell of the journeys reads any PDF.

const BUTTER_ID = "20000000-0000-4000-8000-000000000002";
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de la facture" });
const linesOf = (page: Page) =>
  mainOf(page).getByRole("list", { name: "Lignes" }).getByRole("listitem");
const lineOf = (page: Page, title: string) => linesOf(page).filter({ hasText: title });
const recordButton = (page: Page, name: string) =>
  toolbarOf(page).getByRole("button", { name, exact: true });

/** Drops a PDF on Factures, waits for its reading, EX-2041 to review, and opens it. */
async function openEx2041(page: Page, address: string): Promise<void> {
  await page.goto(address);
  await expect(rowsOf(page)).toHaveCount(10);
  const pdf: readonly Dragged[] = [
    {
      name: "facture-exemple.pdf",
      type: "application/pdf",
      base64: Buffer.from("%PDF-1.4\n% une facture exemple\n").toString("base64"),
    },
  ];
  await dragFiles(page, pdf, ["dragenter", "dragover", "drop"]);
  await expect(rowsOf(page).first()).toContainText("À relire, 1 ligne à relier");
  await rowsOf(page).first().click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Facture EX-2041");
  await expect(linesOf(page)).toHaveCount(4);
}

test("CPT-29.7 AC2: the mascarpone of EX-2041 searched says Aucun article de ce nom.; a name used is said on Nom; created as Mascarpone 40 %, an ingredient in grams in pots of 500 g, it says créé and 6,80 € / kg, the button Enregistrer 2 prix", async ({
  page,
  exampleStation,
}) => {
  await openEx2041(page, exampleStation.address("/achats/factures"));
  await lineOf(page, "MASCARPONE 500G").getByRole("button").first().click();
  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { name: "Ligne 3" })).toBeVisible();

  await inspector.getByRole("searchbox", { name: "Chercher un autre article" }).fill("mascarpone");
  await expect(inspector).toContainText("Aucun article de ce nom.");
  const name = inspector.getByRole("textbox", { name: "Nom de l'article" });
  await name.fill("Beurre doux 82 %");
  await inspector.getByRole("radio", { name: "Ingrédient" }).click();
  await inspector.getByRole("radio", { name: "Grammes" }).click();
  await inspector.getByRole("textbox", { name: "Format" }).fill("500");
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  await expect(name).toHaveAccessibleDescription(/Ce nom est déjà celui d'un autre article\./);
  await checkAndKeepScreen(page, { screen: "invoice", state: "journey-line-unknown" });

  await name.fill("Mascarpone 40 %");
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  const created = lineOf(page, "Mascarpone 40 %");
  await expect(created).toContainText("créé");
  await expect(created).toContainText("6,80 € / kg");
  await expect(created).toContainText("4 pots");
  await expect(recordButton(page, "Enregistrer 2 prix")).toBeEnabled();
  await checkAndKeepScreen(page, { screen: "invoice", state: "journey-created" });
});

test("CPT-2 of the acceptance of 0.3.0-rc.1: the mascarpone of EX-2041 opens Ou le créer filled from its reading, each value marked, its first offer at 6,80 € / kg; its name changed, it is created as Mascarpone 40 % in its pot of 500 g", async ({
  page,
  exampleStation,
}) => {
  await openEx2041(page, exampleStation.address("/achats/factures"));
  await lineOf(page, "MASCARPONE 500G").getByRole("button").first().click();
  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { name: "Ligne 3" })).toBeVisible();

  await expect(inspector).toContainText("Interprété par l'IA depuis la ligne, à relire");
  const name = inspector.getByRole("textbox", { name: "Nom de l'article" });
  await expect(name).toHaveValue("Mascarpone");
  await expect(inspector.getByRole("radio", { name: "Ingrédient" })).toBeChecked();
  await expect(inspector.getByRole("radio", { name: "Grammes" })).toBeChecked();
  await expect(inspector.getByRole("textbox", { name: "Format" })).toHaveValue("500");
  await expect(inspector.getByRole("textbox", { name: "Contenant" })).toHaveValue("pot");
  const marks = inspector.locator(".ui-label .draft-interpreted");
  await expect(marks).toHaveCount(5);
  await expect(inspector).toContainText("Première offre, chez Laiterie exemple");
  await expect(inspector).toContainText("pot de 500 g");
  await expect(inspector).toContainText("6,80 € / kg");
  await checkAndKeepScreen(page, { screen: "invoice", state: "journey-line-proposed" });

  await name.fill("Mascarpone 40 %");
  await expect(marks).toHaveCount(4);
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  const created = lineOf(page, "Mascarpone 40 %");
  await expect(created).toContainText("créé");
  await expect(created).toContainText("« MASCARPONE 500G », pot de 500 g");
  await expect(created).toContainText("6,80 € / kg");
});

test("CPT-29.7 AC4: EX-2041 at 130,00 € says the lines 3,90 € under it; its line to link keeps the button unavailable; its butter corrected to 9,50 says 9,50 €; its mascarpone left, the button records it and Articles opens on the butter", async ({
  page,
  exampleStation,
}) => {
  await openEx2041(page, exampleStation.address("/achats/factures"));

  const amount = mainOf(page).getByRole("textbox", { name: "Montant HT" });
  await amount.fill("130,00");
  await amount.press("Enter");
  const checked = mainOf(page).locator(".invoice-total small");
  await expect(checked).toHaveText("3,90 € de moins que le montant de la facture");
  await expect(checked).toHaveAttribute("data-tone", "bad");

  const unavailable = recordButton(page, "Enregistrer 1 prix");
  await expect(unavailable).toBeDisabled();
  await expect(unavailable).toHaveAttribute("title", "1 ligne à relier avant d'enregistrer.");

  await lineOf(page, "Beurre doux 82 %").getByRole("button").first().click();
  const unitPrice = inspectorOf(page).getByRole("textbox", { name: "Prix unitaire HT" });
  await expect(unitPrice).toHaveValue("9,60");
  await unitPrice.fill("9,50");
  await unitPrice.press("Enter");
  await expect(lineOf(page, "Beurre doux 82 %").locator(".ui-change-after")).toHaveText("9,50 €");
  await checkAndKeepScreen(page, { screen: "invoice", state: "journey-corrected" });

  await lineOf(page, "MASCARPONE 500G").getByRole("button").first().click();
  await inspectorOf(page).getByRole("button", { name: "Laisser la ligne" }).click();
  await expect(linesOf(page).filter({ hasText: "laissée" })).toHaveCount(2);
  const record = recordButton(page, "Enregistrer 1 prix");
  await expect(record).toBeEnabled();
  await record.click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER_ID}$`, "u"));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Articles");
});

// The prices recorded on the articles (CPT-29.8): Articles after EX-2041 recorded, its banner and
// its undo, on the core of the journeys.

const articlesOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Articles" }).locator("tbody tr");
const articleRow = (page: Page, name: string) => articlesOf(page).filter({ hasText: name });
const bannerOf = (page: Page) => page.locator(".pending-removal .ui-banner");

test("CPT-29.8 AC1 and AC3: EX-2041 recorded with its mascarpone created opens Articles on the butter at 9,60 € from 28 November with its invoice, the mascarpone new, the banner saying 2 prix enregistrés; Annuler brings the butter back to 9,40 €, the mascarpone gone, EX-2041 to review with its mascarpone still to create", async ({
  page,
  exampleStation,
}) => {
  await openEx2041(page, exampleStation.address("/achats/factures"));
  await lineOf(page, "MASCARPONE 500G").getByRole("button").first().click();
  const inspector = inspectorOf(page);
  await inspector.getByRole("textbox", { name: "Nom de l'article" }).fill("Mascarpone 40 %");
  await inspector.getByRole("radio", { name: "Ingrédient" }).click();
  await inspector.getByRole("radio", { name: "Grammes" }).click();
  await inspector.getByRole("textbox", { name: "Format" }).fill("500");
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  await expect(lineOf(page, "Mascarpone 40 %")).toContainText("créé");

  await recordButton(page, "Enregistrer 2 prix").click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER_ID}$`, "u"));
  await expect(bannerOf(page)).toContainText("2 prix enregistrés depuis la facture EX-2041");
  const butter = articleRow(page, "Beurre doux 82 %");
  await expect(butter).toHaveAttribute("aria-current", "true");
  await expect(butter).toContainText("9,60 €");
  await expect(butter).toContainText("/ kg");
  await expect(butter).toContainText("depuis le 28 nov., facture EX-2041");
  const mascarpone = articleRow(page, "Mascarpone 40 %");
  await expect(mascarpone).toContainText("Ingrédient, nouveau");
  await expect(mascarpone).toContainText("Laiterie exemple");
  await expect(mascarpone).toContainText("pot de 500 g");
  await expect(mascarpone).toContainText("6,80 €");
  await checkAndKeepScreen(page, { screen: "articles", state: "journey-prices-recorded" });

  await bannerOf(page).getByRole("button", { name: "Annuler" }).click();

  await expect(butter).toContainText("9,40 €");
  await expect(butter).toContainText("depuis le 12 nov.");
  await expect(mascarpone).toHaveCount(0);
  const prices = page.getByRole("region", { name: "Prix de l'offre retenue" });
  await expect(prices.locator(".ui-figure > b")).toContainText("9,40");
  await expect(page.getByRole("region", { name: "D'où vient ce prix" })).toContainText(
    "Facture EX-2026",
  );
  await checkAndKeepScreen(page, { screen: "articles", state: "journey-recording-undone" });
  await subEntry(page, "Factures").click();
  const ex2041 = rowsOf(page).filter({ hasText: "EX-2041" });
  await expect(ex2041).toContainText("À relire");
  await ex2041.click();
  await expect(lineOf(page, "Mascarpone 40 %")).toContainText("créé");
});

// The journey of an invoice read and recorded (CPT-29.16), one of the journeys of Q-503: the PDF
// of EX-2041 dropped on Factures, read by the double of the shell, opened, its mascarpone created,
// the butter's rise from 9,40 € to 9,60 € read in the inspector, the invoice recorded, the butter's
// price and its source on Articles, the recording undone from the banner and recorded again, the
// tart's cost on its page moved from 3,74 € to 3,75 € a piece, and November's spending on
// Fournisseurs grown by EX-2041's 126,10 €, from 561,30 € to 687,40 €. Every figure and sentence
// the journey reads is the core's.

const TART = "Tartelette citron meringuée";
const entry = (page: Page, name: string) =>
  page.getByRole("navigation").getByRole("link", { name, exact: true });
/** The tile of a recipe in the list, by its name, in its category, the last section it shows in. */
const tileOf = (page: Page, name: string) =>
  page.getByRole("link", { name: new RegExp(`^${name} `, "u") }).last();
/** A figure or a sentence of the core, its spaces before a unit written as it writes them. */
const written = (text: string): RegExp => new RegExp(`^${text.replaceAll(" ", "\\s")}$`, "u");

test("CPT-29.16 AC1 to AC4: the PDF of EX-2041 dropped on Factures is read to review, opened, its mascarpone created and its butter's rise read, then recorded: Articles shows 2 prix enregistrés and the butter at 9,60 € from the invoice, Annuler brings 9,40 € and EX-2041 to review, recorded again 9,60 €, the tart's page 3,75 € par pièce, and Fournisseurs 687,40 € in November, Laiterie exemple 3 factures for 436,60 €, every screen accessible and kept", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/factures"));
  await expect(rowsOf(page)).toHaveCount(10);
  await expect(toolbarOf(page)).toContainText("Novembre, 6 factures");

  // The PDF of EX-2041, fictional bytes the double of the shell reads as the invoice of the set.
  const pdf: readonly Dragged[] = [
    {
      name: "EX-2041.pdf",
      type: "application/pdf",
      base64: Buffer.from("%PDF-1.4\n% la facture exemple EX-2041\n").toString("base64"),
    },
  ];
  await dragFiles(page, pdf, ["dragenter", "dragover"]);
  await expect(veilOf(page)).toContainText("Dépose pour lire la facture");
  await expect(veilOf(page)).toContainText("PDF ou photo");
  await checkAndKeepScreen(page, { screen: "invoices-drop", state: "journey" });
  await dragFiles(page, pdf, ["drop"]);
  await expect(veilOf(page)).toHaveCount(0);
  await expect(rowsOf(page)).toHaveCount(11);
  const ex2041 = rowsOf(page).first();
  await expect(ex2041).toContainText("EX-2041");
  await expect(ex2041).toContainText("Laiterie exemple");
  await expect(ex2041).toContainText("À relire, 1 ligne à relier");
  await expect(subEntry(page, "Factures")).toHaveText("Factures1");

  await ex2041.click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Facture EX-2041");
  await expect(linesOf(page)).toHaveCount(4);
  await expect(lineOf(page, "Beurre doux 82 %").locator(".ui-change-after")).toHaveText("9,60 €");
  await expect(recordButton(page, "Enregistrer 1 prix")).toBeDisabled();
  await checkAndKeepScreen(page, { screen: "invoice-read", state: "journey" });

  await lineOf(page, "MASCARPONE 500G").getByRole("button").first().click();
  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { name: "Ligne 3" })).toBeVisible();
  await inspector.getByRole("textbox", { name: "Nom de l'article" }).fill("Mascarpone 40 %");
  await inspector.getByRole("radio", { name: "Ingrédient" }).click();
  await inspector.getByRole("radio", { name: "Grammes" }).click();
  await inspector.getByRole("textbox", { name: "Format" }).fill("500");
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  await expect(lineOf(page, "Mascarpone 40 %")).toContainText("créé");
  await expect(lineOf(page, "Mascarpone 40 %")).toContainText("6,80 € / kg");

  await lineOf(page, "Beurre doux 82 %").getByRole("button").first().click();
  await expect(
    inspector.getByRole("heading", { name: "Le nouveau prix à partir du 28 nov. 2026" }),
  ).toBeVisible();
  await expect(inspector.locator(".ui-figure")).toHaveText("9,60 € / kg");
  const said = inspector.locator(".ui-line");
  await expect(said.filter({ hasText: "Prix précédent" })).toHaveText(
    "Prix précédentdepuis le 12 nov. 20269,40 €",
  );
  await expect(said.filter({ hasText: "Hausse" })).toHaveText("Hausse2,1 %");
  await expect(said.filter({ hasText: TART })).toHaveText(`${TART}par pièce3,74 €3,75 €`);
  await checkAndKeepScreen(page, { screen: "invoice", state: "price-rise-journey" });

  await recordButton(page, "Enregistrer 2 prix").click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER_ID}$`, "u"));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Articles");
  await expect(bannerOf(page)).toContainText("2 prix enregistrés depuis la facture EX-2041");
  const butter = articleRow(page, "Beurre doux 82 %");
  await expect(butter).toHaveAttribute("aria-current", "true");
  await expect(butter).toContainText("9,60 €");
  await expect(butter).toContainText("depuis le 28 nov., facture EX-2041");
  await expect(articleRow(page, "Mascarpone 40 %")).toContainText("Ingrédient, nouveau");
  await checkAndKeepScreen(page, { screen: "articles-prices-recorded", state: "journey" });

  // Undone from the banner, then recorded again from the invoice back to review.
  await bannerOf(page).getByRole("button", { name: "Annuler" }).click();
  await expect(butter).toContainText("9,40 €");
  await expect(butter).toContainText("depuis le 12 nov.");
  await expect(articleRow(page, "Mascarpone 40 %")).toHaveCount(0);
  await subEntry(page, "Factures").click();
  const toReview = rowsOf(page).filter({ hasText: "EX-2041" });
  await expect(toReview).toContainText("À relire");
  await toReview.click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Facture EX-2041");
  await recordButton(page, "Enregistrer 2 prix").click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER_ID}$`, "u"));
  await expect(bannerOf(page)).toContainText("2 prix enregistrés depuis la facture EX-2041");
  await expect(butter).toContainText("9,60 €");
  await expect(butter).toContainText("depuis le 28 nov., facture EX-2041");

  await entry(page, "Recettes").click();
  await tileOf(page, TART).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART);
  await expect(
    page.getByRole("region", { name: /^Coût de revient( complet)?$/u }).locator(".ui-figure"),
  ).toHaveText(written("3,75 € par pièce"));
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "invoice-recorded-journey" });

  await entry(page, "Achats").click();
  await subEntry(page, "Fournisseurs").click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Fournisseurs");
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 687,40 € d'achats en novembre");
  const laiterie = page
    .getByRole("list", { name: "Fournisseurs" })
    .getByRole("button")
    .filter({ hasText: "Laiterie exemple" });
  await expect(laiterie).toContainText("3 factures");
  await expect(laiterie).toContainText("436,60 €");
  await checkAndKeepScreen(page, { screen: "suppliers", state: "invoice-recorded-journey" });

  for (const file of [
    "invoices-drop-journey",
    "invoice-read-journey",
    "invoice-price-rise-journey",
    "articles-prices-recorded-journey",
    "recipe-editing-invoice-recorded-journey",
    "suppliers-invoice-recorded-journey",
  ]) {
    const screenshot = await readFile(`${SCREENSHOTS_FOLDER}/${file}-light-1280.png`);
    expect(widthOfPng(screenshot), `${file}-light-1280.png`).toBe(1280);
  }
});
