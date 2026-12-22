import type { Locator, Page } from "@playwright/test";
import { generatePath } from "react-router";
import type {
  ProposedArticle,
  ShownInvoiceLineProposal,
  ShownInvoiceRead,
} from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { answerTheArticlesOfTheExample } from "../testing/articles-of-the-example.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  failCommand,
} from "../testing/command-answers.ts";
import {
  answerTheInvoice,
  answerTheInvoiceScreen,
  BUTTER_CHANGE,
  BUTTER_ID,
  EX_2041,
  EX_2041_AMOUNT_CHANGED,
  EX_2041_BUTTER_CORRECTED,
  EX_2041_MASCARPONE_CREATED,
  EX_2041_READ,
  EX_2041_RECORDED,
  EX_2041_RECORDING,
  EX_2041_UNDER_READING,
  LINE,
  NO_ARTICLE,
  PREVIEW_OF_EX_2041,
} from "../testing/invoice-of-the-example.ts";
import {
  answerTheList,
  INVOICES_OF_THE_EXAMPLE,
  SUPPLIERS_OF_THE_EXAMPLE,
} from "../testing/invoices-of-the-example.ts";
import {
  answerTheComparison,
  CARTON,
  CARTON_SELECTED,
} from "../testing/offer-comparison-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set: EX-2041 read on the set's today, 30 November 2026,
// as the core answers it (CPT-29.14, CPT-29.17); the core is the test's, in the stage. Nothing is
// sent to Anthropic, and no file leaves the test.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de la facture" });
const linesOf = (page: Page) =>
  mainOf(page).getByRole("list", { name: "Lignes" }).getByRole("listitem");
const rowOf = (page: Page, title: string) => linesOf(page).filter({ hasText: title });
const totalOf = (page: Page) => mainOf(page).locator(".invoice-total");
const recordButton = (page: Page, name: string) =>
  toolbarOf(page).getByRole("button", { name, exact: true });

/** The text of a node, its spaces that never break made plain. */
const plain = (text: string | null) =>
  (text ?? "").replaceAll(" ", " ").replaceAll(" ", " ").trim();

/** Opens the screen of EX-2041 as the core answers it, read unless the test gives another state. */
async function openTheInvoice(page: Page, state: string, invoice = EX_2041_READ): Promise<void> {
  answerTheInvoiceScreen(page, invoice);
  await openScreen(page, {
    screen: Screen.Invoice,
    state,
    path: generatePath(Path.Invoice, { id: EX_2041 }),
  });
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText(invoice.title);
}

/** Selects the row of a line, what its price changes answered first. */
async function selectLine(page: Page, title: string, line: string): Promise<void> {
  answerCommand(page, {
    command: "readInvoiceLineChange",
    arguments: [EX_2041, line],
    answer: line === LINE.butter ? BUTTER_CHANGE : null,
  });
  await rowOf(page, title).getByRole("button").first().click();
}

/** The first offer of the mascarpone in its pot of 500 g, as the core prices it. */
function answerTheFirstOffer(page: Page, packSize = { value: "500", unit: "gram" as const }): void {
  answerCommand(page, {
    command: "readInvoiceLineFirstOffer",
    arguments: [EX_2041, LINE.mascarpone, { unit: "gram", packSize, packName: "pot" }],
    answer: { packShown: "pot de 500 g", priceShown: "6,80 € / kg" },
  });
}

/** EX-2041 read, its mascarpone proposing as given, over what the set's reading proposes. */
function withTheMascarpone(
  proposal: Partial<ShownInvoiceLineProposal>,
  subtitle?: string,
  proposed = true,
): ShownInvoiceRead {
  return {
    ...EX_2041_READ,
    lines: EX_2041_READ.lines.map((line) =>
      line.id === LINE.mascarpone && line.proposal !== null
        ? {
            ...line,
            ...(subtitle === undefined ? {} : { subtitle }),
            proposed,
            proposal: { ...line.proposal, ...proposal },
          }
        : line,
    ),
  };
}

/** What Lignes says of a reading done that gave no line. */
const NO_LINE = "Aucune ligne n'a été lue sur ce fichier.";

/** The marks of the reading after the labels of "Ou le créer". */
const marksOf = (page: Page) => inspectorOf(page).locator(".ui-label .draft-interpreted");

/** The mascarpone's proposal with the reference of its supplier, every value interpreted. */
const WITH_ITS_NOTE: Partial<ShownInvoiceLineProposal> = {
  note: "Réf. EX-500",
  interpreted: {
    name: true,
    type: true,
    unit: true,
    packSize: true,
    packName: true,
    note: true,
    variant: false,
    brand: false,
    range: false,
    label: false,
  },
};

/** The database changed, as the window is told by the core. */
async function dataChanged(page: Page): Promise<void> {
  await page.evaluate(() => window.dispatchEvent(new Event("comptoir:data-changed")));
}

test("CPT-29.7 AC1: EX-2041 read shows its title, its subtitle, the four fields, its four lines, the total checked, Enregistrer 1 prix, and its file in the inspector", async ({
  page,
}) => {
  await openTheInvoice(page, "read");

  await expect(toolbarOf(page)).toContainText("Laiterie exemple, 28 nov. 2026, 1 ligne à relier");
  await expect(
    mainOf(page).getByRole("button", { name: "Fournisseur, Laiterie exemple" }),
  ).toHaveText("Laiterie exemple");
  await expect(mainOf(page).getByRole("textbox", { name: "Numéro" })).toHaveValue("EX-2041");
  await expect(
    mainOf(page).getByRole("textbox", { name: "Prix valables à partir du" }),
  ).toHaveValue("28 nov. 2026");
  await expect(mainOf(page).getByRole("textbox", { name: "Montant HT" })).toHaveValue("126,10 €");

  await expect(mainOf(page).locator(".ui-section-header").nth(1)).toHaveText(
    "Lignes4, dont 1 hausse",
  );
  await expect(linesOf(page)).toHaveCount(4);
  const butter = rowOf(page, "Beurre doux 82 %");
  expect(plain(await butter.textContent())).toBe(
    "Beurre doux 82 %« BEURRE DX 82% PLQ 1KG », plaque de 1 kg10 plaques9,40 €9,60 €",
  );
  await expect(butter.locator(".ui-change")).toHaveAttribute("data-tone", "bad");
  await expect(rowOf(page, "Lait entier")).toContainText("inchangé, 1,00 €");
  const mascarpone = rowOf(page, "MASCARPONE 500G");
  await expect(mascarpone).toHaveAttribute("data-flagged", "");
  await expect(mascarpone).toContainText("Nouvel article\u202f: Mascarpone");
  await expect(mascarpone).toContainText("4 × 3,40 €");
  await expect(rowOf(page, "Participation livraison")).toContainText("Pas un article");
  await expect(rowOf(page, "Participation livraison")).toContainText("laissée");
  await expect(totalOf(page)).toContainText("Total des lignes");
  await expect(totalOf(page)).toContainText("126,10 €");
  await expect(totalOf(page).locator("small")).toHaveText("égal au montant de la facture");
  await expect(totalOf(page).locator("small")).toHaveAttribute("data-tone", "good");
  await expect(recordButton(page, "Enregistrer 1 prix")).toBeVisible();

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { name: "Le fichier EX-2041.pdf" })).toBeVisible();
  const picture = inspector.getByRole("img", { name: "Page 1 de EX-2041.pdf" });
  await expect(picture).toBeVisible();
  await expect
    .poll(() => picture.evaluate((image: HTMLImageElement) => image.naturalWidth))
    .toBe(420);
  await expect(inspector.locator(".invoice-file-note")).toHaveText(
    "Analysée par l'IA aujourd'hui à 10:15, 1 page",
  );
  await expect(inspector).not.toContainText("Ce qui est parti");
  await expect(inspector).not.toContainText("$");
  await expect(inspector.getByRole("button", { name: "Ouvrir dans Aperçu" })).toBeVisible();
  await keepScreen(page);
});

test("CPT-29.7 AC2: the mascarpone selected, mascarpone searched says Aucun article de ce nom.; created as Mascarpone 40 %, its row says créé and 6,80 € / kg and the button Enregistrer 2 prix; a name already used is said on Nom", async ({
  page,
}) => {
  await openTheInvoice(page, "line-unknown");
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { name: "Ligne 3" })).toBeVisible();
  await expect(inspector.locator(".invoice-label")).toHaveText("MASCARPONE 500G");
  await expect(inspector.getByRole("textbox", { name: "Quantité" })).toHaveValue("4");
  await expect(inspector.getByRole("textbox", { name: "Prix unitaire HT" })).toHaveValue("3,40");
  await expect(inspector.getByRole("textbox", { name: "TVA" })).toHaveValue("5,5");

  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "mascarpone", type: null, without: null }],
    answer: NO_ARTICLE,
  });
  await inspector.getByRole("searchbox", { name: "Chercher un autre article" }).fill("mascarpone");
  await expect(inspector).toContainText("Aucun article de ce nom.");
  await inspector.getByRole("textbox", { name: "Nom de l'article" }).fill("Mascarpone 40 %");
  await inspector.getByRole("radio", { name: "Ingrédient" }).click();
  await inspector.getByRole("radio", { name: "Grammes" }).click();
  await inspector.getByRole("textbox", { name: "Format" }).fill("500");
  await expect(inspector).toContainText("Prix de la première offrepot de 500 g6,80 € / kg");
  await keepScreen(page);

  const article = (name: string) => ({
    name,
    type: "ingredient" as const,
    unit: "gram" as const,
    packSize: { value: "500", unit: "gram" as const },
    packName: "pot",
    note: "",
    variant: "",
    brand: "",
    range: "",
    label: "",
  });
  failCommand(page, {
    command: "createArticleForInvoiceLine",
    arguments: [EX_2041, LINE.mascarpone, article("Beurre doux 82 %")],
    refusal: {
      kind: "article_name_already_used",
      message: 'The name is already used by the article "Beurre doux 82 %".',
      data: {},
    },
  });
  const name = inspector.getByRole("textbox", { name: "Nom de l'article" });
  await name.fill("Beurre doux 82 %");
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  // The core's message is a developer's: the screen says why in its own words.
  await expect(name).toHaveAccessibleDescription(
    "Le produit, sans marque ni taille. Ce nom est déjà celui d'un autre article.",
  );
  await checkScreen(page);

  const created = answerCommand(page, {
    command: "createArticleForInvoiceLine",
    arguments: [EX_2041, LINE.mascarpone, article("Mascarpone 40 %")],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_MASCARPONE_CREATED);
  await name.fill("Mascarpone 40 %");
  await inspector.getByRole("button", { name: "Créer et relier" }).click();

  const row = rowOf(page, "Mascarpone 40 %");
  await expect(row).toContainText("« MASCARPONE 500G », pot de 500 g");
  await expect(row).toContainText("4 pots");
  await expect(row.locator(".ui-tag")).toHaveText("créé");
  await expect(row).toContainText("6,80 € / kg");
  await expect(row).not.toHaveAttribute("data-flagged");
  await expect(recordButton(page, "Enregistrer 2 prix")).toBeEnabled();
  expect(created).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-29.7 AC3: the butter selected shows its new price from 28 nov. 2026, its price before, the rise in the bad tone, the six recipes with the tart, and Grossiste exemple cheaper elsewhere", async ({
  page,
}) => {
  await openTheInvoice(page, "price-rise");
  await selectLine(page, "Beurre doux 82 %", LINE.butter);

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { name: "Beurre doux 82 %" })).toBeVisible();
  await expect(
    inspector.getByRole("heading", { name: "Le nouveau prix à partir du 28 nov. 2026" }),
  ).toBeVisible();
  await expect(inspector.locator(".ui-figure")).toHaveText("9,60 € / kg");
  const lines = inspector.locator(".ui-line");
  await expect(lines.filter({ hasText: "Prix précédent" })).toHaveText(
    "Prix précédentdepuis le 12 nov. 20269,40 €",
  );
  const rise = lines.filter({ hasText: "Hausse" });
  await expect(rise).toHaveText("Hausse2,1 %");
  await expect(rise.locator(".ui-line-value")).toHaveAttribute("data-tone", "bad");
  await expect(
    inspector.getByRole("heading", { name: "Ce que ça change 6 recettes" }),
  ).toBeVisible();
  await expect(lines.filter({ hasText: "Tartelette citron meringuée" })).toHaveText(
    "Tartelette citron meringuéepar pièce3,74 €3,75 €",
  );
  await expect(inspector.locator(".ui-callout")).toContainText(
    "Tartelette citron meringuée passe de 11,9 % à 11,8 % sur Marché",
  );
  const cheaper = inspector
    .getByRole("list", { name: "Moins cher ailleurs" })
    .getByRole("listitem");
  await expect(cheaper).toHaveCount(1);
  await expect(cheaper).toContainText("Grossiste exemple");
  await expect(cheaper).toContainText("8,90 € / kg, carton de 10 kg");
  await keepScreen(page);

  // Voir opens the comparison of the offers of the butter, Grossiste exemple's selected. The
  // comparison asks the core as it opens: it is answered, and the test waits for it, so that the
  // call never lands after the test gave no answer.
  answerTheComparison(page, [{ offerId: CARTON, answer: CARTON_SELECTED }]);
  await cheaper.getByRole("button", { name: "Voir l'offre de Grossiste exemple" }).click();
  await expect(page).toHaveURL(
    new RegExp(
      `/achats/articles/${BUTTER_ID}/comparer\\?offre=30000000-0000-4000-8000-000000000002$`,
      "u",
    ),
  );
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Beurre doux 82 %");
});

test("CPT-29.7 AC4: Montant HT at 130,00 € leaves the lines 3,90 € under it in the bad tone; a line to link keeps the button unavailable, its help saying why; the butter corrected to 9,50 says 9,50 €; every line decided, the button records and opens Articles", async ({
  page,
}) => {
  await openTheInvoice(page, "amount");

  const changed = answerCommand(page, {
    command: "changeInvoice",
    arguments: [EX_2041, { amount: "130,00 €" }],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_AMOUNT_CHANGED);
  const amount = mainOf(page).getByRole("textbox", { name: "Montant HT" });
  await amount.fill("130,00 €");
  await amount.press("Enter");
  await expect(totalOf(page).locator("small")).toHaveText(
    "3,90 € de moins que le montant de la facture",
  );
  await expect(totalOf(page).locator("small")).toHaveAttribute("data-tone", "bad");
  await expect(amount).toHaveValue("130,00 €");
  expect(changed).toHaveLength(1);

  const unavailable = recordButton(page, "Enregistrer 1 prix");
  await expect(unavailable).toBeDisabled();
  await expect(unavailable).toHaveAttribute("title", "1 ligne à relier avant d'enregistrer.");
  await expect(unavailable).toHaveAccessibleDescription("1 ligne à relier avant d'enregistrer.");
  await checkScreen(page);

  // Every line decided: the mascarpone created, as the core now reads the invoice.
  answerTheInvoice(page, EX_2041_MASCARPONE_CREATED);
  await dataChanged(page);
  await expect(recordButton(page, "Enregistrer 2 prix")).toBeEnabled();

  await selectLine(page, "Beurre doux 82 %", LINE.butter);
  const corrected = answerCommand(page, {
    command: "correctInvoiceLine",
    arguments: [EX_2041, LINE.butter, { unitPrice: "9,50" }],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_BUTTER_CORRECTED);
  const unitPrice = inspectorOf(page).getByRole("textbox", { name: "Prix unitaire HT" });
  await expect(unitPrice).toHaveValue("9,60");
  await unitPrice.fill("9,50");
  await unitPrice.press("Enter");
  await expect(rowOf(page, "Beurre doux 82 %").locator(".ui-change-after")).toHaveText("9,50 €");
  await expect(unitPrice).toHaveValue("9,50");
  expect(corrected).toHaveLength(1);
  await checkScreen(page);

  answerTheArticlesOfTheExample(page);
  const recorded = answerCommand(page, {
    command: "recordInvoice",
    arguments: [EX_2041],
    answer: EX_2041_RECORDING,
  });
  await recordButton(page, "Enregistrer 2 prix").click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER_ID}$`, "u"));
  expect(recorded).toHaveLength(1);
  // Articles opens with the recording, whose banner is CPT-29.8's.
  expect(await page.evaluate(() => window.history.state?.usr)).toEqual({
    invoiceRecorded: EX_2041_RECORDING,
  });
});

test("CPT-29.7 AC5: EX-2041 recorded shows no field to type and no button, its subtitle saying when it was recorded, its menu holding Ouvrir dans Aperçu alone", async ({
  page,
}) => {
  await openTheInvoice(page, "recorded", EX_2041_RECORDED);

  await expect(toolbarOf(page)).toContainText("enregistrée aujourd'hui à 14:12");
  await expect(mainOf(page).getByRole("textbox")).toHaveCount(0);
  await expect(toolbarOf(page).getByRole("button", { name: /^Enregistrer/u })).toHaveCount(0);
  await expect(mainOf(page).locator(".invoice-field-read")).toHaveText([
    "FournisseurLaiterie exemple",
    "NuméroEX-2041",
    "Prix valables à partir du28 nov. 2026",
    "Montant HT126,10 €",
  ]);
  await toolbarOf(page).getByRole("button", { name: "Plus" }).click();
  await expect(page.getByRole("menuitem")).toHaveText(["Ouvrir dans Aperçu"]);
  await checkScreen(page);
  await page.keyboard.press("Escape");

  // A line of an invoice recorded is read, not corrected.
  await rowOf(page, "Lait entier").getByRole("button").first().click();
  await expect(inspectorOf(page).getByRole("textbox")).toHaveCount(0);
  await expect(
    inspectorOf(page).locator(".ui-line").filter({ hasText: "Prix unitaire HT" }),
  ).toHaveText("Prix unitaire HT1,00\u00a0€");
  await expect(inspectorOf(page).locator(".ui-line").filter({ hasText: "TVA" })).toHaveText(
    "TVA5,5\u00a0%",
  );
  await keepScreen(page);
});

test("Recette 0.3.0-rc.1 CPT-12: an invoice opened while its reading is under way says Lecture en cours under its title, after the spinner", async ({
  page,
}) => {
  await openTheInvoice(page, "under-reading", EX_2041_UNDER_READING);

  const subtitle = toolbarOf(page).locator(".invoices-reading");
  await expect(subtitle).toHaveText("Lecture en cours");
  await expect(subtitle.locator(".invoices-reading-spinner")).toBeVisible();
  await expect(toolbarOf(page).getByRole("button", { name: /^Enregistrer/u })).toBeDisabled();
  // No line yet, and none said missing while the reading is under way (CPT-29).
  await expect(mainOf(page).getByText(NO_LINE)).toHaveCount(0);
  await keepScreen(page);
});

test("Recette 0.3.0-rc.1 CPT-12, reopened: while its reading is under way, a band sweeps down the page and rows stand in for the lines, which come once it is read", async ({
  page,
}) => {
  await openTheInvoice(page, "under-reading-animated", EX_2041_UNDER_READING);

  const sweep = inspectorOf(page).locator(".invoice-picture-frame .invoice-reading-sweep");
  await expect(sweep).toBeVisible();
  await expect(sweep).toHaveCSS("animation-name", "invoice-sweep");
  const beingRead = mainOf(page).locator(".invoice-lines-being-read");
  await expect(beingRead).toHaveAttribute("aria-hidden", "true");
  await expect(beingRead.locator(".invoice-line-being-read")).toHaveCount(4);
  await expect(mainOf(page).getByRole("list", { name: "Lignes" })).toHaveCount(0);
  await expect(totalOf(page)).toHaveCount(0);

  answerTheInvoice(page, EX_2041_READ);
  await dataChanged(page);
  await expect(linesOf(page)).toHaveCount(4);
  await expect(beingRead).toHaveCount(0);
  await expect(sweep).toHaveCount(0);
});

test("Recette 0.3.0-rc.3 CPT-12: while its reading is under way, La facture shows a bar under each of its four labels, as the rows of the lines, and its fields once it is read", async ({
  page,
}) => {
  await openTheInvoice(page, "under-reading-fields", EX_2041_UNDER_READING);

  const fields = mainOf(page).locator(".invoice-fields");
  await expect(fields.locator(".ui-label")).toHaveText([
    "Fournisseur",
    "Numéro",
    "Prix valables à partir du",
    "Montant HT",
  ]);
  const bars = fields.locator(".invoice-field-being-read");
  await expect(bars).toHaveCount(4);
  for (const bar of await bars.all()) {
    await expect(bar).toHaveAttribute("aria-hidden", "true");
    await expect(bar).toHaveCSS("animation-name", "invoice-breathe");
    expect((await bar.boundingBox())?.height ?? 0).toBeGreaterThan(20);
  }
  const lineBar = mainOf(page).locator(".invoice-lines-being-read .invoice-bar").first();
  await expect(bars.first()).toHaveCSS(
    "background-color",
    await lineBar.evaluate((bar) => getComputedStyle(bar).backgroundColor),
  );
  await keepScreen(page);

  answerTheInvoice(page, EX_2041_READ);
  await dataChanged(page);
  await expect(bars).toHaveCount(0);
  await expect(fields.getByRole("textbox", { name: "Numéro" })).toBeVisible();
});

test("Recette 0.3.0-rc.1 CPT-12, reopened: for a person who asks for less motion, the band and the rows stand still", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openTheInvoice(page, "under-reading-still", EX_2041_UNDER_READING);

  const sweep = inspectorOf(page).locator(".invoice-reading-sweep");
  await expect(sweep).toBeVisible();
  await expect(sweep).toHaveCSS("animation-name", "none");
  await expect(mainOf(page).locator(".invoice-line-being-read").first()).toHaveCSS(
    "animation-name",
    "none",
  );
  await expect(mainOf(page).locator(".invoice-field-being-read").first()).toHaveCSS(
    "animation-name",
    "none",
  );
  await keepScreen(page);
});

test("CPT-29.7 AC5: Nouveau fournisseur opens the sheet of a new supplier, and the invoice takes the supplier created", async ({
  page,
}) => {
  await openTheInvoice(page, "new-supplier");
  await mainOf(page).getByRole("button", { name: "Fournisseur, Laiterie exemple" }).click();
  await expect(page.getByRole("menuitemradio", { name: "Laiterie exemple" })).toHaveAttribute(
    "aria-checked",
    "true",
  );
  await page.getByRole("menuitem", { name: "Nouveau fournisseur" }).click();

  const sheet = page.getByRole("dialog", { name: "Nouveau fournisseur" });
  await expect(sheet).toBeVisible();
  await checkScreen(page);

  const created = {
    id: "10000000-0000-4000-8000-000000000007",
    name: "Crèmerie exemple",
    note: null,
  };
  answerCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "Crèmerie exemple", note: "" }],
    answer: created,
  });
  const given = answerCommand(page, {
    command: "changeInvoice",
    arguments: [EX_2041, { supplierId: created.id }],
    answer: null,
  });
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: {
      suppliers: [
        { id: created.id, name: created.name, note: null, offersShown: "", hasOffers: false },
        ...SUPPLIERS_OF_THE_EXAMPLE,
      ],
      countShown: "7 fournisseurs",
    },
  });
  answerTheInvoice(page, {
    ...EX_2041_READ,
    subtitle: "Crèmerie exemple, 28 nov. 2026, 4 lignes à relier",
    fields: { ...EX_2041_READ.fields, supplierId: created.id, supplierShown: created.name },
  });
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Crèmerie exemple");
  await sheet.getByRole("button", { name: "Créer le fournisseur" }).click();

  await expect(sheet).toHaveCount(0);
  await expect(
    mainOf(page).getByRole("button", { name: "Fournisseur, Crèmerie exemple" }),
  ).toHaveText("Crèmerie exemple");
  await expect(toolbarOf(page)).toContainText("Crèmerie exemple, 28 nov. 2026");
  expect(given).toHaveLength(1);
  await checkScreen(page);
});

/** The invoice without a supplier, the name it writes, and the one the core says to create. */
function withoutASupplier(written: string, toCreate: string | null): ShownInvoiceRead {
  return {
    ...EX_2041_READ,
    subtitle: "Fournisseur à choisir, 28 nov. 2026, 4 lignes à relier",
    fields: {
      ...EX_2041_READ.fields,
      supplierId: null,
      supplierShown: null,
      supplierWritten: written,
      supplierToCreate: toCreate,
    },
  };
}

/** The name the reading read on EX-2041 without a supplier, as the invoice writes it (example). */
const NAME_READ = "ETS FROMAGERIE EXEMPLE";

/** The pop-up of the supplier of EX-2041 without one, its reading having read `NAME_READ`. */
async function openThePopUpOfTheNameRead(page: Page, state: string): Promise<void> {
  await openTheInvoice(page, state, withoutASupplier(NAME_READ, NAME_READ));
  await mainOf(page).getByRole("button", { name: "Fournisseur, Fournisseur à choisir" }).click();
}

/** Chooses "Créer « ETS FROMAGERIE EXEMPLE »" in the pop-up open, which opens the sheet. */
async function chooseTheNameRead(page: Page): Promise<Locator> {
  await page.getByRole("menuitem", { name: `Créer « ${NAME_READ} »` }).click();
  const sheet = page.getByRole("dialog", { name: "Nouveau fournisseur" });
  await expect(sheet).toBeVisible();
  return sheet;
}

/** Whether the whole text of the name of the sheet is selected. */
const isAllSelected = (input: HTMLElement | SVGElement) =>
  input instanceof HTMLInputElement &&
  input.value.length > 0 &&
  input.selectionStart === 0 &&
  input.selectionEnd === input.value.length;

test("Recette 0.3.0-rc.3 CPT-28: Créer « … », first in the pop-up, opens the sheet of a new supplier on the name read, selected, and creates nothing yet", async ({
  page,
}) => {
  await openThePopUpOfTheNameRead(page, "supplier-read");
  await expect(page.getByRole("menu").getByRole("menuitem").first()).toHaveAccessibleName(
    `Créer « ${NAME_READ} »`,
  );
  await checkScreen(page);

  const asked = answerCommand(page, {
    command: "createSupplier",
    arguments: [{ name: NAME_READ, note: "" }],
    answer: { id: "10000000-0000-4000-8000-000000000008", name: NAME_READ, note: null },
  });
  const sheet = await chooseTheNameRead(page);
  const name = sheet.getByRole("textbox", { name: "Nom", exact: true });

  await expect(name).toHaveValue(NAME_READ);
  await expect(name).toBeFocused();
  expect(await name.evaluate(isAllSelected)).toBe(true);
  await expect(sheet.getByRole("button", { name: "Annuler" })).toBeVisible();
  await expect(sheet.getByRole("button", { name: "Créer le fournisseur" })).toBeVisible();
  expect(asked).toHaveLength(0);
  await keepScreen(page);
});

test("Recette 0.3.0-rc.3 CPT-28: the supplier read, renamed in the sheet, is created under the name typed, and the invoice takes it", async ({
  page,
}) => {
  await openThePopUpOfTheNameRead(page, "supplier-read-renamed");
  const sheet = await chooseTheNameRead(page);

  const created = {
    id: "10000000-0000-4000-8000-000000000008",
    name: "Fromagerie exemple",
    note: null,
  };
  const asked = answerCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "Fromagerie exemple", note: "" }],
    answer: created,
  });
  const given = answerCommand(page, {
    command: "changeInvoice",
    arguments: [EX_2041, { supplierId: created.id }],
    answer: null,
  });
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: {
      suppliers: [
        { id: created.id, name: created.name, note: null, offersShown: "", hasOffers: false },
        ...SUPPLIERS_OF_THE_EXAMPLE,
      ],
      countShown: "7 fournisseurs",
    },
  });
  answerTheInvoice(page, {
    ...EX_2041_READ,
    subtitle: "Fromagerie exemple, 28 nov. 2026, 4 lignes à relier",
    fields: { ...EX_2041_READ.fields, supplierId: created.id, supplierShown: created.name },
  });
  // The name read is selected: what is typed replaces it.
  const name = sheet.getByRole("textbox", { name: "Nom", exact: true });
  await expect(name).toBeFocused();
  await page.keyboard.type("Fromagerie exemple");
  await expect(name).toHaveValue("Fromagerie exemple");
  await sheet.getByRole("button", { name: "Créer le fournisseur" }).click();

  await expect(sheet).toHaveCount(0);
  await expect(
    mainOf(page).getByRole("button", { name: "Fournisseur, Fromagerie exemple" }),
  ).toHaveText("Fromagerie exemple");
  await expect(toolbarOf(page)).toContainText("Fromagerie exemple, 28 nov. 2026");
  expect(asked).toHaveLength(1);
  expect(given).toHaveLength(1);
  await checkScreen(page);
});

test("Recette 0.3.0-rc.3 CPT-28: Annuler closes the sheet of the supplier read and creates nothing, the invoice still without a supplier", async ({
  page,
}) => {
  await openThePopUpOfTheNameRead(page, "supplier-read-cancelled");
  const asked = answerCommand(page, {
    command: "createSupplier",
    arguments: [{ name: NAME_READ, note: "" }],
    answer: { id: "10000000-0000-4000-8000-000000000008", name: NAME_READ, note: null },
  });
  const sheet = await chooseTheNameRead(page);

  await sheet.getByRole("button", { name: "Annuler" }).click();

  await expect(sheet).toHaveCount(0);
  const popUp = mainOf(page).getByRole("button", { name: "Fournisseur, Fournisseur à choisir" });
  await expect(popUp).toBeFocused();
  expect(asked).toHaveLength(0);
  await checkScreen(page);
});

test("Recette 0.3.0-rc.3 CPT-28: a name another supplier has is refused on the field, the sheet open and the invoice without a supplier", async ({
  page,
}) => {
  await openThePopUpOfTheNameRead(page, "supplier-read-name-used");
  const sheet = await chooseTheNameRead(page);
  const refused = failCommand(page, {
    command: "createSupplier",
    arguments: [{ name: "LAITERIE EXEMPLE", note: "" }],
    refusal: {
      kind: "supplier_name_already_used",
      message: "An example of a message.",
      data: { supplier: { id: "10000000-0000-4000-8000-000000000002", name: "Laiterie exemple" } },
    },
  });
  const name = sheet.getByRole("textbox", { name: "Nom", exact: true });

  await name.fill("LAITERIE EXEMPLE");
  await sheet.getByRole("button", { name: "Créer le fournisseur" }).click();

  await expect(name).toHaveAccessibleDescription(
    "Ce nom est déjà celui du fournisseur « Laiterie exemple ».",
  );
  await expect(name).toBeFocused();
  await expect(sheet).toBeVisible();
  expect(refused).toHaveLength(1);
  await checkScreen(page);
});

test("Recette 0.3.0-rc.2 CPT-28: a supplier read the core does not say to create, one the station has whatever the case of its letters, is not proposed", async ({
  page,
}) => {
  await openTheInvoice(page, "supplier-read-known", withoutASupplier("LAITERIE EXEMPLE", null));
  await mainOf(page).getByRole("button", { name: "Fournisseur, Fournisseur à choisir" }).click();
  await expect(page.getByRole("menuitemradio", { name: "Laiterie exemple" })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: /^Créer/ })).toHaveCount(0);
});

test("CPT-29.7: Supprimer la facture asks first, then discards the invoice and its file, Factures opening", async ({
  page,
}) => {
  await openTheInvoice(page, "discard");
  await toolbarOf(page).getByRole("button", { name: "Plus" }).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Ouvrir dans Aperçu",
    "Supprimer la facture",
  ]);
  await page.getByRole("menuitem", { name: "Supprimer la facture" }).click();

  const asked = page.getByRole("alertdialog", { name: "Supprimer cette facture ?" });
  await expect(asked).toContainText("Son fichier et ce qui a été relu sont supprimés.");
  await checkScreen(page);

  const discarded = answerCommand(page, {
    command: "discardInvoice",
    arguments: [EX_2041],
    answer: null,
  });
  answerTheList(page, INVOICES_OF_THE_EXAMPLE);
  await asked.getByRole("button", { name: "Supprimer" }).click();
  await expect(page).toHaveURL(/\/achats\/factures$/u);
  expect(discarded).toHaveLength(1);
});

test("CPT-29.7: a value the core refuses is said on its field in the screen's words, the field keeping what was typed", async ({
  page,
}) => {
  await openTheInvoice(page, "refused");
  await selectLine(page, "Beurre doux 82 %", LINE.butter);
  failCommand(page, {
    command: "correctInvoiceLine",
    arguments: [EX_2041, LINE.butter, { vatRate: "150" }],
    refusal: {
      kind: "invalid_input",
      message: "A VAT rate is 0 % or more and below 100 %.",
      data: { field: "vatRate" },
    },
  });
  const rate = inspectorOf(page).getByRole("textbox", { name: "TVA" });
  await rate.fill("150");
  await rate.press("Enter");
  await expect(rate).toHaveAccessibleDescription("Écris un taux de 0 à moins de 100 %, comme 5,5.");
  await expect(rate).toHaveValue("150");
  await checkScreen(page);

  failCommand(page, {
    command: "changeInvoice",
    arguments: [EX_2041, { date: "31/12/2026" }],
    refusal: {
      kind: "invalid_input",
      message: "The date of an invoice is a day, today or before.",
      data: { field: "date" },
    },
  });
  const date = mainOf(page).getByRole("textbox", { name: "Prix valables à partir du" });
  await date.fill("31/12/2026");
  await date.press("Enter");
  await expect(date).toHaveAccessibleDescription(
    "Écris un jour passé ou aujourd'hui, comme 28/11/2026.",
  );
});

test("CPT-29.7: a value taken shows the core's writing once the invoice is read again, and Return then leaving the field sends it once", async ({
  page,
}) => {
  await openTheInvoice(page, "amount-written");
  const changed = answerCommand(page, {
    command: "changeInvoice",
    arguments: [EX_2041, { amount: "126,1" }],
    answer: null,
  });
  // The invoice read again after the change is held, so that the field is left before it comes.
  const readAgain = answerCommandOnceReleased(page, {
    command: "readInvoice",
    arguments: [EX_2041],
    answer: EX_2041_READ,
  });
  const amount = mainOf(page).getByRole("textbox", { name: "Montant HT" });
  await amount.fill("126,1");
  await amount.press("Enter");
  await expect.poll(() => changed.length).toBe(1);
  await expect.poll(() => readAgain.received.length).toBe(1);
  await amount.press("Tab");
  expect(changed).toHaveLength(1);

  // The core holds the same amount: the field takes the core's writing of it all the same.
  readAgain.release();
  await readAgain.handedBack();
  await expect(amount).toHaveValue("126,10 €");
  await amount.focus();
  await amount.press("Tab");
  expect(changed).toHaveLength(1);
});

test("CPT-29.7: a correction under way keeps the button from recording until the core has answered it", async ({
  page,
}) => {
  await openTheInvoice(page, "record-waits", EX_2041_MASCARPONE_CREATED);
  await selectLine(page, "Beurre doux 82 %", LINE.butter);
  const corrected = answerCommandOnceReleased(page, {
    command: "correctInvoiceLine",
    arguments: [EX_2041, LINE.butter, { unitPrice: "9,50" }],
    answer: null,
  });
  const recorded = answerCommand(page, {
    command: "recordInvoice",
    arguments: [EX_2041],
    answer: EX_2041_RECORDING,
  });
  const unitPrice = inspectorOf(page).getByRole("textbox", { name: "Prix unitaire HT" });
  await unitPrice.fill("9,50");
  const record = recordButton(page, "Enregistrer 2 prix");
  // Pressing the button leaves the field, which sends the correction first.
  await record.click({ force: true });
  await expect(record).toBeDisabled();
  expect(corrected.received).toHaveLength(1);
  expect(recorded).toHaveLength(0);

  answerTheInvoice(page, EX_2041_BUTTER_CORRECTED);
  corrected.release();
  await corrected.handedBack();
  await expect(rowOf(page, "Beurre doux 82 %").locator(".ui-change-after")).toHaveText("9,50 €");
  await expect(record).toBeEnabled();
  expect(recorded).toHaveLength(0);
});

test("CPT-29.7: the first page is drawn once, the file shown again after a line without asking for it again", async ({
  page,
}) => {
  await openTheInvoice(page, "picture-once");
  const picture = inspectorOf(page).getByRole("img", { name: "Page 1 de EX-2041.pdf" });
  await expect(picture).toBeVisible();
  const askedAgain = answerCommand(page, {
    command: "readInvoicePreview",
    arguments: [EX_2041, 1],
    answer: PREVIEW_OF_EX_2041,
  });
  await selectLine(page, "Lait entier", LINE.milk);
  await expect(picture).toHaveCount(0);
  await rowOf(page, "Lait entier").getByRole("button").first().click();
  await expect(picture).toBeVisible();
  expect(askedAgain).toHaveLength(0);
});

test("CPT-30: in the dark appearance, the page of the file is drawn on the white of paper", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await openTheInvoice(page, "picture-on-paper");
  const picture = inspectorOf(page).getByRole("img", { name: "Page 1 de EX-2041.pdf" });
  await expect(picture).toBeVisible();

  await expect(picture).toHaveCSS("background-color", "rgb(255, 255, 255)");
  await expect(inspectorOf(page)).not.toHaveCSS("background-color", "rgb(255, 255, 255)");
  await keepScreen(page);
});

/** EX-2041 as a file of three pages, the page asked drawn as the first is. */
function answerThreePages(page: Page): void {
  for (const shown of [1, 2, 3]) {
    answerCommand(page, {
      command: "readInvoicePreview",
      arguments: [EX_2041, shown],
      answer: { ...PREVIEW_OF_EX_2041, page: shown, pages: 3, pagesShown: "3 pages" },
    });
  }
}

test("The preview's pages: a file of three pages turns its pages under its picture, 1/3 to 3/3, from the keyboard, a button with no page beyond it keeping the focus", async ({
  page,
}) => {
  answerTheInvoiceScreen(page);
  answerThreePages(page);
  await openScreen(page, {
    screen: Screen.Invoice,
    state: "three-pages",
    path: generatePath(Path.Invoice, { id: EX_2041 }),
  });
  const inspector = inspectorOf(page);
  const previous = inspector.getByRole("button", { name: "Page précédente" });
  const next = inspector.getByRole("button", { name: "Page suivante" });
  const at = inspector.locator(".invoice-pages-at");
  await expect(inspector.getByRole("img", { name: "Page 1 de EX-2041.pdf" })).toBeVisible();
  await expect(at).toHaveText("1/3Page 1 sur 3");
  await expect(previous).toHaveAttribute("aria-disabled", "true");
  await expect(inspector.locator(".invoice-file-note")).toHaveText(
    "Analysée par l'IA aujourd'hui à 10:15, 3 pages",
  );
  await keepScreen(page);

  await next.focus();
  await page.keyboard.press("Enter");
  await expect(inspector.getByRole("img", { name: "Page 2 de EX-2041.pdf" })).toBeVisible();
  await expect(at).toHaveText("2/3Page 2 sur 3");
  await expect(previous).toHaveAttribute("aria-disabled", "false");
  await page.keyboard.press("Space");
  await expect(inspector.getByRole("img", { name: "Page 3 de EX-2041.pdf" })).toBeVisible();
  await expect(next).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Enter");
  await expect(at).toHaveText("3/3Page 3 sur 3");
  await expect(next).toBeFocused();

  await previous.click();
  await expect(inspector.getByRole("img", { name: "Page 2 de EX-2041.pdf" })).toBeVisible();
});

test("The preview's pages: a file of one page shows no way to turn its pages", async ({ page }) => {
  await openTheInvoice(page, "one-page");

  await expect(inspectorOf(page).getByRole("img", { name: "Page 1 de EX-2041.pdf" })).toBeVisible();
  await expect(inspectorOf(page).locator(".invoice-pages")).toHaveCount(0);
});

// CPT-2 of the acceptance of 0.3.0-rc.1: "Ou le créer" starts from what the reading proposes
// (`Ligne-prefillee`, `Ligne-type-incertain`, `Ligne-frais`, `Ligne-deja-dans-tes-articles`,
// `Ligne-creee-par-une-autre`). Examples on the fictional EX-2041.

test("CPT-2: the mascarpone's form starts from what its reading proposes, each value marked until it is changed, its first offer priced", async ({
  page,
}) => {
  await openTheInvoice(page, "line-proposed");
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  await expect(inspector).toContainText("Interprété par l'IA depuis la ligne, à relire");
  await expect(inspector.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(
    "Mascarpone",
  );
  await expect(inspector.getByRole("radio", { name: "Ingrédient" })).toBeChecked();
  await expect(inspector.getByRole("radio", { name: "Grammes" })).toBeChecked();
  await expect(inspector.getByRole("textbox", { name: "Format" })).toHaveValue("500");
  await expect(inspector.getByRole("textbox", { name: "Contenant" })).toHaveValue("pot");
  await expect(marksOf(page)).toHaveCount(5);
  await expect(inspector).toContainText("Prix de la première offrepot de 500 g6,80 € / kg");
  await keepScreen(page);

  await inspector.getByRole("textbox", { name: "Nom de l'article" }).fill("Mascarpone 40 %");
  await expect(marksOf(page)).toHaveCount(4);
  const created = answerCommand(page, {
    command: "createArticleForInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        name: "Mascarpone 40 %",
        type: "ingredient",
        unit: "gram",
        packSize: { value: "500", unit: "gram" },
        packName: "pot",
        note: "",
        variant: "",
        brand: "",
        range: "",
        label: "",
      },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_MASCARPONE_CREATED);
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  await expect(rowOf(page, "Mascarpone 40 %")).toContainText("créé");
  expect(created).toHaveLength(1);
});

test("Recette 0.3.0-rc.2 CPT-22: neither Return nor ⌘↵ in a field creates the article; Créer et relier does, and its banner's Annuler puts the line back to link", async ({
  page,
}) => {
  await openTheInvoice(page, "line-created-undo");
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);
  const inspector = inspectorOf(page);
  const created = answerCommand(page, {
    command: "createArticleForInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        name: "Mascarpone",
        type: "ingredient",
        unit: "gram",
        packSize: { value: "500", unit: "gram" },
        packName: "pot",
        note: "",
        variant: "",
        brand: "",
        range: "",
        label: "",
      },
    ],
    answer: null,
  });

  const name = inspector.getByRole("textbox", { name: "Nom de l'article" });
  await name.press("Enter");
  await name.press("ControlOrMeta+Enter");
  await inspector.getByRole("textbox", { name: "Contenant" }).press("ControlOrMeta+Enter");
  expect(created).toHaveLength(0);

  answerTheInvoice(page, EX_2041_MASCARPONE_CREATED);
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  const banner = page.getByRole("status").filter({ hasText: "Annuler" });
  await expect(banner).toContainText(
    "Mascarpone sera créé à l'enregistrement, la ligne y est reliée.",
  );
  expect(created).toHaveLength(1);
  await keepScreen(page);

  const unlinked = answerCommand(page, {
    command: "unlinkInvoiceLine",
    arguments: [EX_2041, LINE.mascarpone],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_READ);
  await banner.getByRole("button", { name: "Annuler", exact: true }).click();
  await expect.poll(() => unlinked.length).toBe(1);
  await expect(banner).toHaveCount(0);
});

test("Recette 0.3.0-rc.2 CPT-19: every field of the line has its label at one gap above its input, and Contenant stands on the line of Format", async ({
  page,
}) => {
  await openTheInvoice(page, "line-fields-aligned", withTheMascarpone(WITH_ITS_NOTE));
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  await expect(marksOf(page)).toHaveCount(5);
  // The note is a detail of the offer, folded under "Détails de l'offre" (CPT-20).
  await inspector.getByRole("button", { name: /Détails de l'offre/ }).click();
  await expect(marksOf(page)).toHaveCount(6);
  /** The space between the label of a field and its input, and the top of its input. */
  const gapOf = async (name: string) => {
    const input = inspector.getByRole("textbox", { name, exact: true });
    return input.evaluate((element) => {
      // The nearest box that holds a label of its own: the field, or the format of the pack.
      let label: Element | null = null;
      for (let box = element.parentElement; box !== null && label === null; ) {
        label = box.querySelector(":scope > .ui-label");
        box = box.parentElement;
      }
      if (label === null) {
        throw new Error("The field has no label.");
      }
      const top = element.getBoundingClientRect().top;
      return { gap: top - label.getBoundingClientRect().bottom, top };
    });
  };
  const quantity = await gapOf("Quantité");
  for (const name of ["Nom de l'article", "Format", "Contenant", "Note"]) {
    expect((await gapOf(name)).gap, name).toBe(quantity.gap);
  }
  expect((await gapOf("Contenant")).top).toBe((await gapOf("Format")).top);
  await keepScreen(page);
});

test("Recette 0.3.0-rc.2 CPT-21: the note of the offer wraps on as many lines as it takes, and Return writes no line break in it", async ({
  page,
}) => {
  await openTheInvoice(page, "line-note-wraps", withTheMascarpone(WITH_ITS_NOTE));
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  await inspectorOf(page)
    .getByRole("button", { name: /Détails de l'offre/ })
    .click();
  const note = inspectorOf(page).getByRole("textbox", { name: "Note", exact: true });
  // A text area under "Détails de l'offre", on the whole width of its fields (acceptance of
  // 0.3.0-rc.3, CPT-21).
  expect(await note.evaluate((field) => field.tagName)).toBe("TEXTAREA");
  const details = await inspectorOf(page).locator(".invoice-details-fields").boundingBox();
  const brand = await inspectorOf(page).getByRole("textbox", { name: "Marque" }).boundingBox();
  const noteBox = await note.boundingBox();
  expect(noteBox?.width ?? 0).toBeGreaterThan(2 * (brand?.width ?? 0));
  expect(Math.abs((noteBox?.width ?? 0) - (details?.width ?? 0))).toBeLessThan(1);
  const oneLine = noteBox?.height ?? 0;
  // Typed again, so that what follows is typed at its end.
  await note.fill("Réf. EX-500");
  await note.press("Enter");
  await page.keyboard.type(", à commander le lundi pour une livraison le jeudi suivant");
  await expect(note).toHaveValue(
    "Réf. EX-500, à commander le lundi pour une livraison le jeudi suivant",
  );
  expect((await note.boundingBox())?.height ?? 0).toBeGreaterThan(oneLine);
  await keepScreen(page);
});

test("CPT-2: a type the reading is not sure of is none chosen, and asked before Créer et relier", async ({
  page,
}) => {
  await openTheInvoice(
    page,
    "line-type-unsure",
    withTheMascarpone({
      type: null,
      interpreted: {
        name: true,
        type: false,
        unit: true,
        packSize: true,
        packName: true,
        note: false,
        variant: false,
        brand: false,
        range: false,
        label: false,
      },
    }),
  );
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  const types = inspector.getByRole("radiogroup", { name: "Type" });
  await expect(types.getByRole("radio", { checked: true })).toHaveCount(0);
  await expect(inspector).toContainText("Choisis un type avant « Créer et relier ».");
  await expect(marksOf(page)).toHaveCount(4);
  await keepScreen(page);

  // Nothing is sent without a type: the command is not answered, which the stage would say.
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  await expect(inspector).toContainText("Choisis un type avant « Créer et relier ».");
  await types.getByRole("radio", { name: "Ingrédient" }).click();
  await expect(inspector).not.toContainText("Choisis un type");
});

test("CPT-2: a line the reading takes for a charge says so with Laisser la ligne, its form empty", async ({
  page,
}) => {
  const charge = withTheMascarpone(
    {
      kind: "charge",
      name: null,
      type: null,
      unit: null,
      packSize: null,
      packName: null,
      interpreted: {
        name: false,
        type: false,
        unit: false,
        packSize: false,
        packName: false,
        note: false,
        variant: false,
        brand: false,
        range: false,
        label: false,
      },
    },
    "Ressemble à des frais",
    false,
  );
  await openTheInvoice(page, "line-charge", charge);
  await expect(rowOf(page, "MASCARPONE 500G")).toContainText("Ressemble à des frais");
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  const callout = inspector.locator(".ui-callout");
  await expect(callout).toContainText("Ressemble à des frais : laisse la ligne.");
  await expect(inspector.getByRole("button", { name: "Laisser la ligne" })).toHaveCount(1);
  await expect(inspector.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue("");
  await expect(inspector).not.toContainText("Interprété par l'IA");
  await keepScreen(page);

  const left = answerCommand(page, {
    command: "leaveInvoiceLine",
    arguments: [EX_2041, LINE.mascarpone],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_READ);
  await callout.getByRole("button", { name: "Laisser la ligne" }).click();
  await expect.poll(() => left.length).toBe(1);
});

/** What the card shows of an article of the station without variants, but its words. */
const THE_STATION_S = {
  subtitle: "Dans tes articles, sans variante",
  isSure: true,
  variants: [],
  variant: { kind: "none" },
  offer: { supplier: "Laiterie exemple", pack: "pot de 500 g", price: "6,80 € / kg" },
  details: [],
  optionSaid: "",
  newSaid: "",
} satisfies Partial<ProposedArticle>;

test("CPT-2: an article of the station of the name proposed comes first in Relier à un article, the offer it gains said under it", async ({
  page,
}) => {
  const articleId = "20000000-0000-4000-8000-0000000000e1";
  await openTheInvoice(
    page,
    "line-existing",
    withTheMascarpone({
      name: null,
      interpreted: {
        name: false,
        type: true,
        unit: true,
        packSize: true,
        packName: true,
        note: false,
        variant: false,
        brand: false,
        range: false,
        label: false,
      },
      existingArticle: {
        articleId,
        name: "Mascarpone exemple",
        icon: "wheat",
        packSize: { value: "500", unit: "gram" },
        said: "Une offre de plus : pot de 500 g, 6,80 € / kg.",
        ...THE_STATION_S,
      },
    }),
  );
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  const proposed = inspector.locator(".invoice-link");
  await expect(proposed).toContainText("Mascarpone exempleDans tes articles, sans variante");
  await expect(proposed).toContainText("Une offre de plus : pot de 500 g, 6,80 € / kg.");
  await expect(inspector.getByRole("textbox", { name: "Nom de l'article" })).toHaveCount(0);
  await keepScreen(page);

  const linked = answerCommand(page, {
    command: "linkInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      { kind: "article", articleId, packSize: { value: "500", unit: "gram" } },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_READ);
  await proposed.getByRole("button", { name: "Relier à Mascarpone exemple" }).click();
  await expect.poll(() => linked.length).toBe(1);
});

test("Recette 0.3.0-rc.2 CPT-27: without a supplier, the article of the station of the name proposed comes first, its name not proposed again, and Relier asks the supplier first", async ({
  page,
}) => {
  const articleId = "20000000-0000-4000-8000-0000000000e1";
  const proposing = withTheMascarpone({
    name: null,
    interpreted: {
      name: false,
      type: true,
      unit: true,
      packSize: true,
      packName: true,
      note: false,
      variant: false,
      brand: false,
      range: false,
      label: false,
    },
    existingArticle: {
      articleId,
      name: "Mascarpone exemple",
      icon: "wheat",
      packSize: { value: "500", unit: "gram" },
      said: "Une offre de plus, une fois le fournisseur choisi : pot de 500 g, 6,80 € / kg.",
      ...THE_STATION_S,
    },
  });
  await openTheInvoice(page, "line-existing-without-supplier", {
    ...proposing,
    fields: { ...proposing.fields, supplierId: null, supplierShown: null },
  });
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  const proposed = inspector.locator(".invoice-link");
  await expect(proposed).toContainText("Mascarpone exempleDans tes articles, sans variante");
  await expect(proposed).toContainText(
    "Une offre de plus, une fois le fournisseur choisi : pot de 500 g, 6,80 € / kg.",
  );
  await expect(inspector.getByRole("textbox", { name: "Nom de l'article" })).toHaveCount(0);
  await keepScreen(page);

  failCommand(page, {
    command: "linkInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      { kind: "article", articleId, packSize: { value: "500", unit: "gram" } },
    ],
    refusal: {
      kind: "supplier_missing",
      message: "The invoice has no supplier: choose it before its lines are linked.",
      data: { field: "supplierId" },
    },
  });
  await proposed.getByRole("button", { name: "Relier à Mascarpone exemple" }).click();
  await expect(inspector).toContainText("Choisis d'abord le fournisseur de la facture.");
});

test("CPT-2: the article another line creates comes first, and Relier gives it a second offer", async ({
  page,
}) => {
  await openTheInvoice(
    page,
    "line-created-by-another",
    withTheMascarpone({
      name: null,
      interpreted: {
        name: false,
        type: true,
        unit: true,
        packSize: true,
        packName: true,
        note: false,
        variant: false,
        brand: false,
        range: false,
        label: false,
      },
      createdByLine: {
        lineNumber: 2,
        name: "Mascarpone 40 %",
        type: "ingredient",
        unit: "gram",
        packSize: { value: "500", unit: "gram" },
        packName: "pot",
        note: null,
        said: "Sa deuxième offre : pot de 500 g, 6,80 € / kg.",
        variant: null,
        brand: null,
        range: null,
        label: null,
        subtitle: "Créé par la ligne 2",
        offer: { supplier: "Laiterie exemple", pack: "pot de 500 g", price: "6,80 € / kg" },
        details: [],
      },
    }),
  );
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  const proposed = inspector.locator(".invoice-link");
  await expect(proposed).toContainText("Mascarpone 40 %Créé par la ligne 2");
  await expect(proposed).toContainText("Sa deuxième offre : pot de 500 g, 6,80 € / kg.");
  await keepScreen(page);

  const created = answerCommand(page, {
    command: "createArticleForInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        name: "Mascarpone 40 %",
        type: "ingredient",
        unit: "gram",
        packSize: { value: "500", unit: "gram" },
        packName: "pot",
        note: "",
        variant: "",
        brand: "",
        range: "",
        label: "",
      },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_MASCARPONE_CREATED);
  await proposed.getByRole("button", { name: "Relier à Mascarpone 40 %" }).click();
  await expect.poll(() => created.length).toBe(1);
});

// CPT-2 of the acceptance of 0.3.0-rc.1, CPT-20 of the acceptance of 0.3.0-rc.2: what the reading
// found comes first in "Relier à un article", in a card: the article, its variant, the offer the
// line gives and its details (`docs/design/prune-a/build/proposals-cpt20.mjs`). Examples on the
// fictional EX-2041: "Farine exemple", "Grossiste exemple" and "Marque exemple" are fictional.

const FLOUR_ID = "20000000-0000-4000-8000-0000000000f1";
const T45 = "30000000-0000-4000-8000-0000000000f1";
const T55 = "30000000-0000-4000-8000-0000000000f2";
const T80 = "30000000-0000-4000-8000-0000000000f3";

/** Farine exemple of the station, its three variants, as the card proposes it. */
function flourProposed(variant: ProposedArticle["variant"], said: string): ProposedArticle {
  return {
    articleId: FLOUR_ID,
    name: "Farine exemple",
    icon: "wheat",
    packSize: { value: "500", unit: "gram" },
    said,
    subtitle:
      variant.kind === "new"
        ? "Dans tes articles, 3 variantes : T45, T55, T80"
        : "Dans tes articles, 3 variantes",
    isSure: true,
    variants: [
      { variantId: T45, name: "T45" },
      { variantId: T55, name: "T55" },
      { variantId: T80, name: "T80" },
    ],
    variant,
    offer: { supplier: "Laiterie exemple", pack: "pot de 500 g", price: "6,80 € / kg" },
    details: ["Marque exemple"],
    optionSaid: "",
    newSaid: "",
  };
}

/** The mascarpone's proposal once the reading found an article: no name to create. */
const FOUND = {
  name: null,
  interpreted: {
    name: false,
    type: true,
    unit: true,
    packSize: true,
    packName: true,
    note: false,
    variant: false,
    brand: true,
    range: false,
    label: false,
  },
  brand: "Marque exemple",
} satisfies Partial<ShownInvoiceLineProposal>;

/** The card of what the reading found, on top of "Relier à un article". */
const cardOf = (page: Page) => inspectorOf(page).locator(".invoice-card");

test("Recette 0.3.0-rc.2 CPT-20: the article and its variant exist, the card adds an offer to the variant, Ou le créer folded", async ({
  page,
}) => {
  await openTheInvoice(
    page,
    "cpt20-offre-en-plus",
    withTheMascarpone(
      {
        ...FOUND,
        existingArticle: flourProposed(
          { kind: "existing", variantId: T55, name: "T55" },
          "Une offre de plus pour T55, 0,06 € de moins par kg que Minoterie exemple, qui reste retenue.",
        ),
      },
      "Farine exemple, T55 : une offre de plus",
    ),
  );
  answerTheFirstOffer(page);
  await expect(rowOf(page, "MASCARPONE 500G")).toContainText(
    "Farine exemple, T55 : une offre de plus",
  );
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const card = cardOf(page);
  await expect(card).toContainText("Farine exempleDans tes articles, 3 variantes");
  await expect(card.getByRole("combobox", { name: "Variante" })).toContainText("T55");
  await expect(card).toContainText("existe");
  await expect(card).toContainText("OffreLaiterie exemplepot de 500 g6,80 € / kgnouvelle");
  await expect(card).toContainText("DétailsMarque exemple");
  await expect(inspectorOf(page)).toContainText(
    "Une offre de plus pour T55, 0,06 € de moins par kg que Minoterie exemple, qui reste retenue.",
  );
  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("textbox", { name: "Nom de l'article" })).toHaveCount(0);
  await expect(inspector).toContainText("Le formulaire s'ouvre prérempli depuis la ligne.");
  await keepScreen(page);

  const linked = answerCommand(page, {
    command: "linkInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        kind: "article",
        articleId: FLOUR_ID,
        packSize: { value: "500", unit: "gram" },
        variant: { kind: "existing", variantId: T55 },
      },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_READ);
  await card.getByRole("button", { name: "Relier à Farine exemple" }).click();
  await expect.poll(() => linked.length).toBe(1);
});

test("Recette 0.3.0-rc.2 CPT-20: the article exists and the variant is new, Relier creates it with the offer", async ({
  page,
}) => {
  await openTheInvoice(
    page,
    "cpt20-nouvelle-variante",
    withTheMascarpone(
      {
        ...FOUND,
        existingArticle: flourProposed(
          { kind: "new", name: "T65" },
          "Relier crée la variante T65 avec cette offre, sa retenue. Le menu propose aussi T45, T55 et T80.",
        ),
      },
      "Farine exemple : nouvelle variante T65",
    ),
  );
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const card = cardOf(page);
  await expect(card.getByRole("combobox", { name: "Variante" })).toContainText(
    "Nouvelle variante : T65",
  );
  await expect(card.locator(".invoice-card-variant .ui-tag")).toHaveText("nouvelle");
  await keepScreen(page);

  const linked = answerCommand(page, {
    command: "linkInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        kind: "article",
        articleId: FLOUR_ID,
        packSize: { value: "500", unit: "gram" },
        variant: { kind: "new", name: "T65" },
      },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_READ);
  await card.getByRole("button", { name: "Relier à Farine exemple" }).click();
  await expect.poll(() => linked.length).toBe(1);
});

test("Recette 0.3.0-rc.2 CPT-20: an article without variants the line gives one, its offers go into a first variant read from their details, editable", async ({
  page,
}) => {
  const chocolate: ProposedArticle = {
    ...flourProposed(
      {
        kind: "first_variants",
        ofTheLine: "70 %",
        ofItsOffers: "64 %",
        lineSaid: "La ligne dit 70 %, qui change l'usage.",
        offersSaid: "Cette offre va dans 70 %. Tes 2 offres vont dans :",
        readSaid: "Lu dans leurs détails : Dessert 64 %. Les recettes gardent leur prix.",
        keptSaid: "Une offre de plus ; 70 % va dans sa gamme.",
      },
      "",
    ),
    name: "Chocolat noir exemple",
    icon: "chocolat",
    subtitle: "Dans tes articles, sans variante, 2 offres",
    variants: [],
    details: ["Marque exemple", "Couverture, pistoles"],
  };
  await openTheInvoice(
    page,
    "cpt20-premieres-variantes",
    withTheMascarpone(
      { ...FOUND, existingArticle: chocolate },
      "Chocolat noir exemple : des variantes à créer",
    ),
  );
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const card = cardOf(page);
  await expect(card).toContainText("La ligne dit 70 %, qui change l'usage.");
  await expect(card.getByRole("radio", { name: /Créer des variantes/ })).toBeChecked();
  const ofItsOffers = card.getByRole("textbox", { name: "Variante de tes offres" });
  await expect(ofItsOffers).toHaveValue("64 %");
  await keepScreen(page);

  await card.getByRole("radio", { name: /Garder sans variante/ }).check();
  await expect(card.getByRole("button", { name: "Relier à Chocolat noir exemple" })).toHaveText(
    "Relier",
  );
  await card.getByRole("radio", { name: /Créer des variantes/ }).check();
  await ofItsOffers.fill("Dessert 64 %");
  const linked = answerCommand(page, {
    command: "linkInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        kind: "article",
        articleId: FLOUR_ID,
        packSize: { value: "500", unit: "gram" },
        variant: { kind: "first_variants", ofItsOffers: "Dessert 64 %", ofTheLine: "70 %" },
      },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_READ);
  await card.getByRole("button", { name: "Créer les variantes et relier" }).click();
  await expect.poll(() => linked.length).toBe(1);
});

test("Recette 0.3.0-rc.2 CPT-20: a new article, its brand, range and label in the details of its first offer, the reference in its note", async ({
  page,
}) => {
  await openTheInvoice(
    page,
    "cpt20-nouvel-article",
    withTheMascarpone({
      brand: "Marque exemple",
      range: "Gamme exemple",
      label: "bio",
      note: "Réf. MS-5012",
      detailsShown:
        "Marque : Marque exemple ; gamme : Gamme exemple ; label : bio ; note : réf. MS-5012",
      interpreted: {
        name: true,
        type: true,
        unit: true,
        packSize: true,
        packName: true,
        note: true,
        variant: false,
        brand: true,
        range: true,
        label: true,
      },
    }),
  );
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  await expect(inspector).toContainText("Aucun de tes articles ne ressemble à cette ligne.");
  await expect(inspector.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(
    "Mascarpone",
  );
  await expect(inspector.getByRole("textbox", { name: "Variante" })).toHaveValue("");
  await expect(inspector).toContainText("Première offre, chez Laiterie exemple");
  await inspector.getByRole("button", { name: /Détails de l'offre/ }).click();
  await expect(inspector.getByRole("textbox", { name: "Marque" })).toHaveValue("Marque exemple");
  await expect(inspector.getByRole("textbox", { name: "Gamme" })).toHaveValue("Gamme exemple");
  await expect(inspector.getByRole("textbox", { name: "Label" })).toHaveValue("bio");
  await expect(inspector.getByRole("textbox", { name: "Note", exact: true })).toHaveValue(
    "Réf. MS-5012",
  );
  await keepScreen(page);

  const created = answerCommand(page, {
    command: "createArticleForInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        name: "Mascarpone",
        type: "ingredient",
        unit: "gram",
        packSize: { value: "500", unit: "gram" },
        packName: "pot",
        note: "Réf. MS-5012",
        variant: "",
        brand: "Marque exemple",
        range: "Gamme exemple",
        label: "bio",
      },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_MASCARPONE_CREATED);
  await inspector.getByRole("button", { name: "Créer et relier" }).click();
  await expect.poll(() => created.length).toBe(1);
});

test("Recette 0.3.0-rc.2 CPT-20: the form of Ou le créer, the article, its variant, then the first offer and its details folded", async ({
  page,
}) => {
  await openTheInvoice(
    page,
    "cpt20-formulaire",
    withTheMascarpone(
      {
        name: "Boîte gâteau carrée",
        type: "packaging",
        unit: "piece",
        packSize: { value: "50", unit: "piece" },
        packName: "paquet",
        variant: "18 x 8 cm",
        note: "Blanche, réf. BX-1808",
        variantSaid: "Les lignes 7 à 10 ajoutent les autres variantes.",
        interpreted: {
          name: true,
          type: true,
          unit: true,
          packSize: true,
          packName: true,
          note: true,
          variant: true,
          brand: false,
          range: false,
          label: false,
        },
      },
      "Nouvel article : Boîte gâteau carrée, 18 x 8 cm",
    ),
  );
  answerCommand(page, {
    command: "readInvoiceLineFirstOffer",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      { unit: "piece", packSize: { value: "50", unit: "piece" }, packName: "paquet" },
    ],
    answer: { packShown: "paquet de 50", priceShown: "0,23 € / pièce" },
  });
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  const variant = inspector.getByRole("textbox", { name: "Variante" });
  await expect(variant).toHaveValue("18 x 8 cm");
  await expect(variant).toHaveAccessibleDescription(
    "Ce qui change l'usage : une taille, un pourcentage, un type. Les lignes 7 à 10 ajoutent les autres variantes.",
  );
  await expect(inspector.locator(".invoice-details-closed")).toContainText(
    "Détails de l'offreNote : blanche, réf. BX-1808",
  );
  await inspector.getByRole("button", { name: "Créer et relier" }).scrollIntoViewIfNeeded();
  await keepScreen(page);
});

test("Recette 0.3.0-rc.2 CPT-20: five lines, one article, the line after the one that creates it adds its own variant", async ({
  page,
}) => {
  await openTheInvoice(
    page,
    "cpt20-variantes-d-une-facture",
    withTheMascarpone(
      {
        name: null,
        interpreted: {
          name: false,
          type: true,
          unit: true,
          packSize: true,
          packName: true,
          note: true,
          variant: true,
          brand: false,
          range: false,
          label: false,
        },
        createdByLine: {
          lineNumber: 2,
          name: "Boîte gâteau carrée",
          type: "packaging",
          unit: "piece",
          packSize: { value: "500", unit: "gram" },
          packName: "pot",
          note: "Blanche, réf. BX-2008",
          said: "Relier crée la variante 20 x 8 cm avec cette offre.",
          variant: "20 x 8 cm",
          brand: null,
          range: null,
          label: null,
          subtitle: "Créé par la ligne 2, avec 18 x 8 cm",
          offer: { supplier: "Laiterie exemple", pack: "pot de 500 g", price: "6,80 € / kg" },
          details: ["Note : blanche, réf. BX-2008"],
        },
      },
      "Boîte gâteau carrée (ligne 2) : nouvelle variante 20 x 8 cm",
    ),
  );
  answerTheFirstOffer(page);
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const card = cardOf(page);
  await expect(card).toContainText("Boîte gâteau carréeCréé par la ligne 2, avec 18 x 8 cm");
  await expect(card.getByRole("combobox", { name: "Variante" })).toContainText(
    "Nouvelle variante : 20 x 8 cm",
  );
  await keepScreen(page);

  const created = answerCommand(page, {
    command: "createArticleForInvoiceLine",
    arguments: [
      EX_2041,
      LINE.mascarpone,
      {
        name: "Boîte gâteau carrée",
        type: "packaging",
        unit: "piece",
        packSize: { value: "500", unit: "gram" },
        packName: "pot",
        note: "Blanche, réf. BX-2008",
        variant: "20 x 8 cm",
        brand: "",
        range: "",
        label: "",
      },
    ],
    answer: null,
  });
  answerTheInvoice(page, EX_2041_MASCARPONE_CREATED);
  await card.getByRole("button", { name: "Relier à Boîte gâteau carrée" }).click();
  await expect.poll(() => created.length).toBe(1);
});

test("Recette 0.3.0-rc.2 CPT-20: the reading hesitates, the line says so in orange and Relier waits for the choice", async ({
  page,
}) => {
  const pecan: ProposedArticle = {
    ...flourProposed({ kind: "none" }, ""),
    name: "Noix de pécan exemple",
    icon: "nut",
    subtitle: "Dans tes articles, sans variante",
    isSure: false,
    variants: [],
    optionSaid:
      "Dans tes articles, sans variante. Le même produit : une offre de plus, pot de 500 g, 6,80 € / kg.",
    newSaid: "Mascarpone, prérempli ci-dessous depuis la ligne.",
  };
  const hesitating = withTheMascarpone(
    { existingArticle: pecan },
    "Ressemble à Noix de pécan exemple",
  );
  await openTheInvoice(page, "cpt20-hesite", {
    ...hesitating,
    lines: hesitating.lines.map((line) =>
      line.id === LINE.mascarpone ? { ...line, subtitleWarns: true } : line,
    ),
  });
  answerTheFirstOffer(page);
  const row = rowOf(page, "MASCARPONE 500G");
  await expect(row.locator("small")).toHaveAttribute("data-tone", "warn");
  await selectLine(page, "MASCARPONE 500G", LINE.mascarpone);

  const inspector = inspectorOf(page);
  await expect(inspector).toContainText("La lecture hésite. Choisis ce que dit la ligne.");
  const link = inspector.locator(".invoice-hesitation").getByRole("button", { name: "Relier" });
  await expect(link).toBeDisabled();
  await expect(inspector.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(
    "Mascarpone",
  );
  await keepScreen(page);

  await inspector.getByRole("radio", { name: /Noix de pécan exemple/ }).check();
  await expect(link).toBeEnabled();
});

test("Recette 0.3.0-rc.2 CPT-20: the list once read says what each line became, its article and its variant", async ({
  page,
}) => {
  const [butter] = EX_2041_READ.lines;
  if (butter === undefined) {
    throw new Error("EX-2041 has its butter.");
  }
  const linked = (
    id: string,
    title: string,
    tag: string,
    shown: string,
  ): ShownInvoiceRead["lines"][number] => ({
    ...butter,
    id,
    state: "linked",
    title,
    price: { kind: "tagged", tag, shown },
  });
  await openTheInvoice(page, "cpt20-liste", {
    ...EX_2041_READ,
    linesMeta: "6",
    lines: [
      linked(LINE.butter, "Farine exemple, T55", "offre ajoutée", "0,86 € / kg"),
      linked(
        "0193a000-0000-7000-8000-0000000004d1",
        "Farine exemple, T65",
        "variante créée",
        "0,91 € / kg",
      ),
      linked(
        "0193a000-0000-7000-8000-0000000004d2",
        "Chocolat noir exemple, 70 %",
        "variantes créées",
        "18,50 € / kg",
      ),
      ...EX_2041_READ.lines.slice(1),
    ],
  });
  await expect(rowOf(page, "Farine exemple, T65").locator(".ui-tag")).toHaveText("variante créée");
  await expect(rowOf(page, "Chocolat noir exemple, 70 %").locator(".ui-tag")).toHaveText(
    "variantes créées",
  );
  await keepScreen(page);
});

test("CPT-29: an invoice whose reading gave no line says so under Lignes", async ({ page }) => {
  // Example: EX-2041 read without a line.
  await openTheInvoice(page, "no-line", { ...EX_2041_READ, linesMeta: "0", lines: [] });
  await expect(mainOf(page).getByText(NO_LINE)).toBeVisible();
  await keepScreen(page);
});
