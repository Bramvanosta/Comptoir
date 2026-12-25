import { readFileSync } from "node:fs";
import type { Page } from "@playwright/test";
import type {
  InvoicePreview,
  ShownArticles,
  ShownInvoiceLine,
  ShownInvoiceLineChange,
  ShownInvoiceRead,
  ShownInvoiceRecording,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";
import { GIVEN_IDS, SUPPLIERS_OF_THE_EXAMPLE, sidebarCounting } from "./invoices-of-the-example.ts";

// Examples: EX-2041 of the fictional example data set read on the set's today, 30 November 2026,
// as `read_invoice` answers it (CPT-29.14): the butter that rises from 9,40 € to 9,60 €, the milk
// at its price, the mascarpone to link and the delivery left; what the butter's price changes
// (`read_invoice_line_change`, CPT-29.17); the invoice once its mascarpone is created, its amount
// changed, its butter corrected, and recorded. A space that never breaks before "€" and "%", a
// narrow one inside the quotes.

/** EX-2041 read, the first file given in Factures. */
export const EX_2041 = GIVEN_IDS[0];

/** The lines of EX-2041, by their identifiers. */
export const LINE = {
  butter: "0193a000-0000-7000-8000-0000000004b1",
  milk: "0193a000-0000-7000-8000-0000000004b2",
  mascarpone: "0193a000-0000-7000-8000-0000000004b3",
  delivery: "0193a000-0000-7000-8000-0000000004b4",
} as const;

/** The butter of the set, which the recording opens Articles on. */
export const BUTTER_ID = "20000000-0000-4000-8000-000000000002";

const LAITERIE_ID = "10000000-0000-4000-8000-000000000002";

const BUTTER: ShownInvoiceLine = {
  id: LINE.butter,
  state: "linked",
  articleId: BUTTER_ID,
  icon: "beurre",
  title: "Beurre doux 82 %",
  subtitle: "« BEURRE DX 82% PLQ 1KG », plaque de 1 kg",
  subtitleWarns: false,
  proposed: false,
  flagged: false,
  quantityShown: "10 plaques",
  price: { kind: "change", before: "9,40 €", after: "9,60 €", tone: "bad" },
  said: null,
  label: "BEURRE DX 82% PLQ 1KG",
  quantity: "10",
  unitPrice: "9,60",
  vatRate: "5,5",
  proposal: null,
};

const MILK: ShownInvoiceLine = {
  id: LINE.milk,
  state: "linked",
  articleId: "20000000-0000-4000-8000-000000000013",
  icon: "milk",
  title: "Lait entier",
  subtitle: "« LAIT ENTIER 1L », brique de 1 l",
  subtitleWarns: false,
  proposed: false,
  flagged: false,
  quantityShown: "12 briques",
  price: { kind: "rate", shown: "inchangé, 1,00 €", tone: "plain" },
  said: null,
  label: "LAIT ENTIER 1L",
  quantity: "12",
  unitPrice: "1,00",
  vatRate: "5,5",
  proposal: null,
};

const MASCARPONE: ShownInvoiceLine = {
  id: LINE.mascarpone,
  state: "to_link",
  articleId: null,
  icon: null,
  title: "« MASCARPONE 500G »",
  subtitle: "Nouvel article\u202f: Mascarpone",
  subtitleWarns: false,
  proposed: true,
  flagged: true,
  quantityShown: "4 × 3,40 €",
  price: { kind: "to_link" },
  said: null,
  label: "MASCARPONE 500G",
  quantity: "4",
  unitPrice: "3,40",
  vatRate: "5,5",
  proposal: {
    kind: "article",
    name: "Mascarpone",
    type: "ingredient",
    unit: "gram",
    packSize: { value: "500", unit: "gram" },
    packName: "pot",
    note: null,
    variant: null,
    brand: null,
    range: null,
    label: null,
    detailsShown: null,
    variantSaid: null,
    supplier: "Laiterie exemple",
    interpreted: {
      name: true,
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
    existingArticle: null,
    createdByLine: null,
  },
};

const DELIVERY: ShownInvoiceLine = {
  id: LINE.delivery,
  state: "left",
  articleId: null,
  icon: null,
  title: "Participation livraison",
  subtitle: "Pas un article",
  subtitleWarns: false,
  proposed: false,
  flagged: false,
  quantityShown: "4,50 €",
  price: { kind: "rate", shown: "laissée", tone: "plain" },
  said: null,
  label: "PARTICIPATION LIVRAISON",
  quantity: "1",
  unitPrice: "4,50",
  vatRate: "5,5",
  proposal: null,
};

/** EX-2041 read, to review: its mascarpone to link, so that it does not record yet. */
export const EX_2041_READ: ShownInvoiceRead = {
  id: EX_2041,
  state: "to_review",
  title: "Facture EX-2041",
  subtitle: "Laiterie exemple, 28 nov. 2026, 1 ligne à relier",
  fields: {
    supplierId: LAITERIE_ID,
    supplierShown: "Laiterie exemple",
    supplierWritten: "LAITERIE EXEMPLE",
    supplierToCreate: null,
    number: "EX-2041",
    dateShown: "28 nov. 2026",
    amountHeading: "Montant HT",
    amountShown: "126,10 €",
    canChange: true,
  },
  linesMeta: "4, dont 1 hausse",
  lines: [BUTTER, MILK, MASCARPONE, DELIVERY],
  total: {
    heading: "Total des lignes",
    shown: "126,10 €",
    checked: { shown: "égal au montant de la facture", tone: "good" },
  },
  recordShown: "Enregistrer 1 prix",
  canRecord: false,
  recordHelp: "1 ligne à relier avant d'enregistrer.",
  file: {
    name: "EX-2041.pdf",
    isAPhoto: false,
    readShown: "Analysée par l'IA aujourd'hui à 10:15",
  },
};

/** EX-2041 once its mascarpone is marked to create "Mascarpone 40 %": it records two prices. */
export const EX_2041_MASCARPONE_CREATED: ShownInvoiceRead = {
  ...EX_2041_READ,
  subtitle: "Laiterie exemple, 28 nov. 2026",
  lines: [
    BUTTER,
    MILK,
    {
      ...MASCARPONE,
      state: "to_create",
      icon: "wheat",
      title: "Mascarpone 40 %",
      subtitle: "« MASCARPONE 500G », pot de 500 g",
      flagged: false,
      quantityShown: "4 pots",
      price: { kind: "tagged", tag: "créé", shown: "6,80 € / kg" },
    },
    DELIVERY,
  ],
  recordShown: "Enregistrer 2 prix",
  canRecord: true,
  recordHelp: null,
};

/** EX-2041 whose amount is changed to 130,00 €: the lines are 3,90 € under it. */
export const EX_2041_AMOUNT_CHANGED: ShownInvoiceRead = {
  ...EX_2041_READ,
  fields: { ...EX_2041_READ.fields, amountShown: "130,00 €" },
  total: {
    ...EX_2041_READ.total,
    checked: { shown: "3,90 € de moins que le montant de la facture", tone: "bad" },
  },
};

/** EX-2041 whose butter is corrected to 9,50 € the plaque. */
export const EX_2041_BUTTER_CORRECTED: ShownInvoiceRead = {
  ...EX_2041_MASCARPONE_CREATED,
  lines: EX_2041_MASCARPONE_CREATED.lines.map((line) =>
    line.id === LINE.butter
      ? {
          ...line,
          price: { kind: "change", before: "9,40 €", after: "9,50 €", tone: "bad" },
          unitPrice: "9,50",
        }
      : line,
  ),
  total: {
    ...EX_2041_READ.total,
    shown: "125,10 €",
    checked: { shown: "1,00 € de moins que le montant de la facture", tone: "bad" },
  },
};

/** EX-2041 recorded: nothing to type, its subtitle saying when it was recorded. */
export const EX_2041_RECORDED: ShownInvoiceRead = {
  ...EX_2041_MASCARPONE_CREATED,
  state: "recorded",
  subtitle: "Laiterie exemple, 28 nov. 2026, enregistrée aujourd'hui à 14:12",
  fields: { ...EX_2041_MASCARPONE_CREATED.fields, canChange: false },
  canRecord: false,
};

/**
 * The PDF of EX-2041 opened while its reading is under way (Recette 0.3.0-rc.1, CPT-12): titled by
 * its file, "Lecture en cours" under it, nothing read yet.
 */
export const EX_2041_UNDER_READING: ShownInvoiceRead = {
  id: EX_2041,
  state: "to_read",
  title: "EX-2041.pdf",
  subtitle: "Lecture en cours",
  fields: {
    supplierId: null,
    supplierShown: null,
    supplierWritten: null,
    supplierToCreate: null,
    number: "",
    dateShown: "",
    amountHeading: "Montant HT",
    amountShown: "",
    canChange: false,
  },
  linesMeta: "0",
  lines: [],
  total: {
    heading: "Total des lignes",
    shown: "0,00 €",
    checked: { shown: "montant de la facture à saisir", tone: "muted" },
  },
  recordShown: "Enregistrer la facture",
  canRecord: false,
  recordHelp: null,
  file: { ...EX_2041_READ.file, readShown: null },
};

/** The identifier the core gives the article "Mascarpone 40 %" its recording creates. */
export const MASCARPONE_ID = "0193a000-0000-7000-8000-0000000004c1";

/**
 * What recording EX-2041 answers: its write, the sentence of the banner, the butter to open and the
 * mascarpone it created.
 */
export const EX_2041_RECORDING: ShownInvoiceRecording = {
  write: "0193a000-0000-7000-8000-0000000000f1",
  said: "2 prix enregistrés depuis la facture EX-2041",
  articleId: BUTTER_ID,
  createdArticleIds: [MASCARPONE_ID],
};

/** What the butter's price changes, as the reference case of the set says it. */
export const BUTTER_CHANGE: ShownInvoiceLineChange = {
  lineId: LINE.butter,
  articleId: BUTTER_ID,
  priceShown: "9,60 €",
  per: "/ kg",
  fromShown: "à partir du 28 nov. 2026",
  beforeShown: "9,40 €",
  beforeSince: "depuis le 12 nov. 2026",
  changeHeading: "Hausse",
  change: { shown: "2,1 %", tone: "bad" },
  recipesShown: "6 recettes",
  recipes: [
    {
      recipeId: "60000000-0000-4000-8000-000000000005",
      name: "Tartelette citron meringuée",
      detail: "par pièce",
      before: "3,74 €",
      after: "3,75 €",
    },
    {
      recipeId: "60000000-0000-4000-8000-000000000002",
      name: "Paris-brest individuel",
      detail: "par pièce",
      before: "1,62 €",
      after: "1,63 €",
    },
  ],
  marginsSaid: [
    "Tartelette citron meringuée passe de 22,8 % à 22,7 % sur Commande, sous l'objectif de 35 %.",
    "Tartelette citron meringuée passe de 11,9 % à 11,8 % sur Marché, sous l'objectif de 35 %.",
  ],
  cheaper: [
    {
      offerId: "30000000-0000-4000-8000-000000000002",
      supplierName: "Grossiste exemple",
      said: "8,90 € / kg, carton de 10 kg",
    },
  ],
};

/** The first page of EX-2041, a picture of a fictional invoice, as the core draws it. */
export const PREVIEW_OF_EX_2041: InvoicePreview = {
  mediaType: "image/png",
  base64: readFileSync(new URL("./photos/facture-exemple.png", import.meta.url)).toString("base64"),
  page: 1,
  pages: 1,
  pagesShown: "1 page",
};

/** No article of the station holds what was searched. */
export const NO_ARTICLE: ShownArticles = {
  articles: [],
  count: 17,
  countShown: "17 articles",
  keptShown: "0 article",
  withoutPriceShown: "1",
  toCompleteShown: "1",
  daysOldOfEveryPrice: [],
};

/** `read_invoice` of EX-2041 answers `invoice` from now on. */
export function answerTheInvoice(page: Page, invoice: ShownInvoiceRead): void {
  answerCommand(page, { command: "readInvoice", arguments: [invoice.id], answer: invoice });
}

/**
 * Answers what the screen of an invoice reads: the sidebar, one invoice to review; the invoice as
 * given; the picture of its first page; and the suppliers of its pop-up.
 */
export function answerTheInvoiceScreen(page: Page, invoice: ShownInvoiceRead = EX_2041_READ): void {
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("1") });
  answerTheInvoice(page, invoice);
  answerCommand(page, {
    command: "readInvoicePreview",
    arguments: [invoice.id, 1],
    answer: PREVIEW_OF_EX_2041,
  });
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: { suppliers: [...SUPPLIERS_OF_THE_EXAMPLE], countShown: "6 fournisseurs" },
  });
}
