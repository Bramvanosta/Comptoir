import type { Locator, Page } from "@playwright/test";
import type { ShownSpending, ShownSpendingOfSupplier } from "../api/bindings.ts";
import { answerCommand, commandsCalledBy, failCommand } from "../testing/command-answers.ts";
import {
  LAITERIE,
  SUPPLIERS_OF_THE_EXAMPLE,
} from "../testing/purchases-of-suppliers-of-the-example.ts";
import {
  CHOCOLATIER,
  CHOCOLATIER_NOVEMBER,
  LAITERIE_NOVEMBER,
  LAITERIE_NOVEMBER_NOT_SUBJECT_TO_VAT,
  LAITERIE_OCTOBER,
  LAITERIE_THREE_MONTHS,
  NOVEMBER,
  NOVEMBER_NOT_SUBJECT_TO_VAT,
  OCTOBER,
  THREE_MONTHS,
} from "../testing/spending-of-the-example.ts";
import { quantityOf } from "../testing/quantities.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set: Fournisseurs once the station has invoices
// recorded (`M5-depenses`, CPT-29.9), the spending as the core answers it on the set's today,
// 30 November 2026 (CPT-29.15); the core is the test's, in the stage.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const period = (page: Page) => toolbarOf(page).getByRole("group", { name: "Période" });
const monthOf = (page: Page) => period(page).getByRole("button", { name: /^Mois/u });
const sectionOf = (page: Page) => mainOf(page).locator(".ui-section");
const rows = (page: Page) => page.getByRole("list", { name: "Fournisseurs" }).getByRole("button");
const rowOf = (page: Page, name: string) => rows(page).filter({ hasText: name });
const inspector = (page: Page) => page.getByRole("region", { name: "Fournisseur choisi" });
/** A part of the inspector, named by its title and its meta. */
const partOf = (page: Page, title: string) => inspector(page).getByRole("region", { name: title });

/** The text of each line of `Lines`, its label, its detail and its value, its spaces made plain. */
async function linesOf(lines: Locator): Promise<string[]> {
  return await lines
    .locator(".ui-line")
    .evaluateAll((all) =>
      all.map((line) =>
        [...line.querySelectorAll(".ui-line-label, .ui-line-label > small, .ui-line-value")]
          .map((part) =>
            (part.firstChild?.textContent ?? "").replaceAll(" ", " ").replaceAll(" ", " "),
          )
          .join(" | "),
      ),
    );
}

/** A row as the list shows it: its title, its subtitle, its share and its amount. */
async function rowTexts(row: Locator): Promise<string> {
  const parts = await row
    .locator(".ui-row-text > b, .ui-row-text > small, .spending-share, .spending-amount")
    .allTextContents();
  return parts.join(" ").replaceAll(/\s+/gu, " ").trim();
}

/** The suppliers, the sidebar and the spending of the example data, as the core answers them. */
function answerTheExample(
  page: Page,
  spendings: readonly {
    readonly month: string | null;
    readonly period: ShownSpending["period"];
    readonly answer: ShownSpending | null;
  }[] = [
    { month: null, period: "month", answer: NOVEMBER },
    { month: null, period: "three_months", answer: THREE_MONTHS },
    { month: "2026-10", period: "month", answer: OCTOBER },
  ],
  ofSuppliers: readonly {
    readonly supplierId: string;
    readonly month: string | null;
    readonly period: ShownSpending["period"];
    readonly answer: ShownSpendingOfSupplier;
  }[] = [
    { supplierId: LAITERIE, month: null, period: "month", answer: LAITERIE_NOVEMBER },
    { supplierId: LAITERIE, month: null, period: "three_months", answer: LAITERIE_THREE_MONTHS },
    { supplierId: LAITERIE, month: "2026-10", period: "month", answer: LAITERIE_OCTOBER },
    { supplierId: CHOCOLATIER, month: null, period: "month", answer: CHOCOLATIER_NOVEMBER },
  ],
): void {
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: SUPPLIERS_OF_THE_EXAMPLE,
  });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: "Pâtisserie exemple",
      recipes: { toLookAtShown: "0", categories: [] },
      purchasing: { articlesShown: "15", suppliersShown: "6", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
  for (const { month, period: read, answer } of spendings) {
    answerCommand(page, { command: "readSpending", arguments: [month, read], answer });
  }
  for (const { supplierId, month, period: read, answer } of ofSuppliers) {
    answerCommand(page, {
      command: "readSpendingOfSupplier",
      arguments: [supplierId, month, read],
      answer,
    });
  }
}

async function openTheSpending(page: Page, state: string): Promise<void> {
  await openScreen(page, { screen: Screen.Suppliers, state });
  await expect(rows(page)).toHaveCount(6);
  await expect(partOf(page, "Par mois")).toBeVisible();
}

test("CPT-29.9 AC1: Fournisseurs says 6 fournisseurs, 561,30 € d'achats en novembre with Novembre chosen, and Achats de novembre hors taxes, d'après 6 factures lues, as in M5-depenses", async ({
  page,
}) => {
  answerTheExample(page);
  await openTheSpending(page, "spending");

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Fournisseurs");
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 561,30 € d'achats en novembre");
  await expect(monthOf(page)).toHaveText("Novembre");
  await expect(monthOf(page)).toHaveAccessibleName("Mois : Novembre");
  await expect(monthOf(page)).toHaveAttribute("data-checked", "");
  await expect(period(page).getByRole("radio")).toHaveText(["3 mois", "12 mois"]);
  await expect(period(page).getByRole("radio", { checked: true })).toHaveCount(0);
  await expect(monthOf(page)).toHaveAttribute("aria-current", "true");
  await expect(period(page).getByRole("radiogroup")).not.toHaveAttribute("aria-label");
  await expect(toolbarOf(page).getByRole("button", { name: "Nouveau fournisseur" })).toBeVisible();
  await expect(sectionOf(page).locator(".ui-section-title")).toHaveText("Achats de novembre");
  await expect(sectionOf(page).locator(".ui-section-meta")).toHaveText(
    "hors taxes, d'après 6 factures lues",
  );
  await keepScreen(page);
});

test("CPT-29.9 AC2: Laiterie exemple comes first, selected, its bar at 55,3 %, Chocolatier exemple last muted with aucune facture, and the total 561,30 €", async ({
  page,
}) => {
  answerTheExample(page);
  await openTheSpending(page, "rows");

  const laiterie = rowOf(page, "Laiterie exemple");
  const chocolatier = rowOf(page, "Chocolatier exemple");
  await expect(rows(page).locator(".ui-row-text > b")).toHaveText([
    "Laiterie exemple",
    "Grossiste exemple",
    "Minoterie exemple",
    "Primeur exemple",
    "Emballages exemple",
    "Chocolatier exemple",
  ]);
  await expect(laiterie).toHaveAttribute("aria-current", "true");
  expect(await rowTexts(laiterie)).toBe("Laiterie exemple 2 factures 55,3 % 310,50 €");
  await expect(laiterie.getByRole("img")).toHaveAccessibleName("Part des achats : 55,3 %");
  await expect(laiterie.locator(".ui-margin-bar rect")).toHaveAttribute("width", "55.32");
  await expect(laiterie.locator(".ui-margin-bar")).toHaveAttribute("viewBox", "0 0 100 6");
  expect(await rowTexts(chocolatier)).toBe("Chocolatier exemple aucune facture");
  await expect(chocolatier.locator(".ui-margin-bar")).toHaveCount(0);
  const muted = await chocolatier
    .locator(".spending-muted")
    .evaluate((title) => getComputedStyle(title).color);
  const plain = await laiterie
    .locator(".ui-row-text > b")
    .evaluate((title) => getComputedStyle(title).color);
  expect(muted).not.toBe(plain);
  expect(await linesOf(sectionOf(page).locator(".spending-total"))).toEqual(["Total | 561,30 €"]);
  await checkScreen(page);
});

test("CPT-29.9 AC3: Laiterie exemple's inspector holds its note, its figure and its sentence, its three months and Sur 3 mois, what is bought there most, and its menu, whose Renommer opens the sheet of its name", async ({
  page,
}) => {
  answerTheExample(page);
  await openTheSpending(page, "inspector");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText("Laiterie exemple");
  await expect(inspector(page)).toContainText("Minimum de commande : 60 €");
  const figure = partOf(page, "Achats de novembre");
  await expect(figure.locator(".ui-figure")).toHaveText("310,50 € hors taxes");
  await expect(figure).toContainText("2 factures, 55,3 % des achats du mois.");
  expect(await linesOf(partOf(page, "Par mois"))).toEqual([
    "Novembre | 310,50 €",
    "Octobre | 182,00 €",
    "Septembre | 179,00 €",
    "Sur 3 mois | 671,50 €",
  ]);
  const boughtMost = partOf(page, "Ce qui s'y achète le plus");
  await expect(boughtMost.getByRole("heading")).toHaveText("Ce qui s'y achète le plus novembre");
  expect(await linesOf(boughtMost)).toEqual([
    "Beurre doux 82 % | 30 plaques | 282,00 €",
    "Lait entier | 24 briques | 24,00 €",
    "Le reste | PARTICIPATION LIVRAISON | 4,50 €",
  ]);

  await inspector(page).getByRole("button", { name: "Actions de Laiterie exemple" }).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Renommer",
    "Modifier la note",
    "Supprimer",
  ]);
  await page.getByRole("menuitem", { name: "Renommer" }).click();

  const sheet = page.getByRole("dialog", { name: "Renommer Laiterie exemple" });
  await expect(sheet.getByRole("textbox", { name: "Nom" })).toHaveValue("Laiterie exemple");
  await keepScreen(page);
  answerCommand(page, {
    command: "changeSupplier",
    arguments: [LAITERIE, { name: "Laiterie du val exemple" }],
    answer: { id: LAITERIE, name: "Laiterie du val exemple", note: "Minimum de commande : 60 €" },
  });
  // The core lists it under its new name once it is renamed.
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: {
      ...SUPPLIERS_OF_THE_EXAMPLE,
      suppliers: SUPPLIERS_OF_THE_EXAMPLE.suppliers.map((supplier) =>
        supplier.id === LAITERIE ? { ...supplier, name: "Laiterie du val exemple" } : supplier,
      ),
    },
  });
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Laiterie du val exemple");
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Laiterie du val exemple",
  );
  expect(commandsCalledBy(page)).toContain("change_supplier");
  await checkScreen(page);
});

test("CPT-29.9 AC3: Modifier la note opens the sheet of the note, and Supprimer, for a supplier with offers, says why it is kept", async ({
  page,
}) => {
  answerTheExample(page);
  await openTheSpending(page, "menu");
  const actions = inspector(page).getByRole("button", { name: "Actions de Laiterie exemple" });

  await actions.click();
  await page.getByRole("menuitem", { name: "Modifier la note" }).click();
  const sheet = page.getByRole("dialog", { name: "Note de Laiterie exemple" });
  const note = sheet.getByRole("textbox", { name: "Note" });
  await expect(note).toHaveValue("Minimum de commande : 60 €");
  // A note of several lines keeps them: the field is a text area.
  expect(await note.evaluate((field) => field.tagName)).toBe("TEXTAREA");
  await checkScreen(page);
  await sheet.getByRole("button", { name: "Annuler" }).click();
  await expect(sheet).toHaveCount(0);
  await expect(actions).toBeFocused();

  failCommand(page, {
    command: "deleteSupplier",
    arguments: [LAITERIE],
    refusal: {
      kind: "supplier_in_use",
      message: "An example of a message.",
      data: {
        offers: [
          {
            offerId: "10000000-0000-4000-8000-0000000007b1",
            articleId: "10000000-0000-4000-8000-0000000007a1",
            articleName: "Beurre doux 82 %",
            pack: "plaque, 1 kg",
            packSize: quantityOf(1, "kilogram"),
            packName: "plaque",
            packShown: "plaque de 1 kg",
          },
        ],
        offersShown: "1 offre",
        removalShown: "Supprime-la d'abord depuis la page de son article",
      },
    },
  });
  await actions.click();
  await page.getByRole("menuitem", { name: "Supprimer" }).click();

  const refused = page.getByRole("alertdialog", {
    name: "Laiterie exemple ne peut pas être supprimé",
  });
  await expect(refused).toContainText(
    "Ce fournisseur ne peut pas être supprimé tant qu'il a 1 offre. Supprime-la d'abord depuis la page de son article\u202f:",
  );
  await expect(refused.getByRole("link")).toHaveText(["Beurre doux 82 %, plaque de 1 kg"]);
  await checkScreen(page);
  await refused.getByRole("button", { name: "OK" }).click();
  await expect(refused).toHaveCount(0);
  await expect(rowOf(page, "Laiterie exemple")).toBeVisible();
  await expect(actions).toBeFocused();
});

test("CPT-29.9 AC4: 3 mois reads the three months, Octobre chosen from the first way reads October, and the inspector follows", async ({
  page,
}) => {
  answerTheExample(page);
  await openTheSpending(page, "periods");

  await period(page).getByRole("radio", { name: "3 mois" }).click();

  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 1 131,30 € d'achats sur 3 mois");
  await expect(period(page).getByRole("radio", { name: "3 mois" })).toBeChecked();
  await expect(monthOf(page)).toHaveAttribute("data-unchecked", "");
  await expect(monthOf(page)).not.toHaveAttribute("aria-current");
  expect(await rowTexts(rowOf(page, "Laiterie exemple"))).toBe(
    "Laiterie exemple 4 factures 59,4 % 671,50 €",
  );
  await expect(partOf(page, "Achats sur 3 mois")).toContainText(
    "4 factures, 59,4 % des achats sur 3 mois.",
  );
  await keepScreen(page);

  await monthOf(page).click();
  // The month the period ends with is checked, its mark before it.
  await expect(page.getByRole("menuitemradio")).toHaveText([
    /^Septembre$/u,
    /^Octobre$/u,
    /Novembre$/u,
  ]);
  await expect(page.getByRole("menuitemradio", { name: "Novembre" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await checkScreen(page);
  await page.getByRole("menuitemradio", { name: "Octobre" }).click();

  await expect(sectionOf(page).locator(".ui-section-title")).toHaveText("Achats d'octobre");
  await expect(monthOf(page)).toHaveText("Octobre");
  await expect(monthOf(page)).toHaveAttribute("data-checked", "");
  expect(await linesOf(sectionOf(page).locator(".spending-total"))).toEqual(["Total | 391,00 €"]);
  await expect(partOf(page, "Achats d'octobre")).toBeVisible();
  await checkScreen(page);

  // From the keyboard: the menu opens on the month checked, and Enter chooses another.
  answerCommand(page, {
    command: "readSpending",
    arguments: ["2026-11", "month"],
    answer: NOVEMBER,
  });
  answerCommand(page, {
    command: "readSpendingOfSupplier",
    arguments: [LAITERIE, "2026-11", "month"],
    answer: LAITERIE_NOVEMBER,
  });
  await monthOf(page).focus();
  await page.keyboard.press("ArrowDown");
  await expect(page.getByRole("menuitemradio", { name: "Octobre" })).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");

  await expect(sectionOf(page).locator(".ui-section-title")).toHaveText("Achats de novembre");
  await expect(monthOf(page)).toHaveText("Novembre");
  await expect(monthOf(page)).toBeFocused();
});

test("CPT-29.9 AC4: a station without any invoice recorded shows the suppliers as before, without Période", async ({
  page,
}) => {
  answerTheExample(page, [{ month: null, period: "month", answer: null }], []);
  await openScreen(page, { screen: Screen.Suppliers, state: "without-invoices" });

  await expect(rows(page)).toHaveCount(6);
  await expect(rows(page).first()).toContainText("Chocolatier exemple");
  await expect(toolbarOf(page)).toContainText("6 fournisseurs");
  await expect(toolbarOf(page).getByRole("group", { name: "Période" })).toHaveCount(0);
  await expect(inspector(page).getByRole("heading", { level: 3 })).toHaveText("Le fournisseur");
});

test("CPT-29.9 AC2: Chocolatier exemple chosen says in its inspector that it has no invoice and nothing bought in November", async ({
  page,
}) => {
  answerTheExample(page);
  await openTheSpending(page, "without-an-invoice");

  await rowOf(page, "Chocolatier exemple").click();

  await expect(rowOf(page, "Chocolatier exemple")).toHaveAttribute("aria-current", "true");
  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Chocolatier exemple",
  );
  await expect(partOf(page, "Achats de novembre")).toContainText("Aucune facture en novembre.");
  await expect(partOf(page, "Ce qui s'y achète le plus")).toContainText("Aucun achat en novembre.");
  await keepScreen(page);
});

test("CPT-29.9 AC5: at a venue not subject to VAT, no text of the screen says hors taxes", async ({
  page,
}) => {
  answerTheExample(
    page,
    [{ month: null, period: "month", answer: NOVEMBER_NOT_SUBJECT_TO_VAT }],
    [
      {
        supplierId: LAITERIE,
        month: null,
        period: "month",
        answer: LAITERIE_NOVEMBER_NOT_SUBJECT_TO_VAT,
      },
    ],
  );
  await openTheSpending(page, "not-subject-to-vat");

  await expect(page.locator("body")).not.toContainText("hors taxes");
  await expect(sectionOf(page).locator(".ui-section-meta")).toHaveText("d'après 6 factures lues");
  await expect(partOf(page, "Achats de novembre").locator(".ui-figure")).toHaveText("327,58 €");
  await keepScreen(page);
});
