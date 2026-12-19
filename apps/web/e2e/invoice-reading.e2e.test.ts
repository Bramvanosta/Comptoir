import { readFile } from "node:fs/promises";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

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
