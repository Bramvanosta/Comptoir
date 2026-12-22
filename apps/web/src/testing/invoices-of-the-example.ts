import type { Page } from "@playwright/test";
import type { ShownInvoice, ShownInvoices, ShownSupplier, Sidebar } from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";
import { aSupplier } from "./supplier-builder.ts";
import { VENUE_NAME } from "./venue-of-the-mockup.ts";

// Examples: the invoices of the fictional example data set as the core lists them on the set's
// today, 30 November 2026 (`list_invoices`, CPT-29.13): the ten recorded, the latest first, at a
// venue subject to VAT and at one that is not; and the files of EX-2041 given on that day, not read
// yet, then read. A space that never breaks before "€".

/** The identifier of an invoice of the set, by its count: `invoice_id` of the example data. */
const invoiceId = (count: number) => `a0000000-0000-4000-8000-${String(count).padStart(12, "0")}`;

/** The suppliers of the set, by their identifiers, in the order of their names in French. */
export const SUPPLIERS_OF_THE_EXAMPLE: readonly ShownSupplier[] = (
  [
    ["Chocolatier exemple", "10000000-0000-4000-8000-000000000005"],
    ["Emballages exemple", "10000000-0000-4000-8000-000000000006"],
    ["Grossiste exemple", "10000000-0000-4000-8000-000000000001"],
    ["Laiterie exemple", "10000000-0000-4000-8000-000000000002"],
    ["Minoterie exemple", "10000000-0000-4000-8000-000000000003"],
    ["Primeur exemple", "10000000-0000-4000-8000-000000000004"],
  ] as const
).map(([name, id]) => aSupplier().withId(id).named(name).build());

/** Primeur exemple, whose invoice the pop-up keeps alone. */
export const PRIMEUR_ID = "10000000-0000-4000-8000-000000000004";

/** An invoice recorded, as its row says it. */
function recorded(
  count: number,
  [title, supplier, day, lines, amount]: readonly [string, string, string, string, string],
): ShownInvoice {
  return {
    id: invoiceId(count),
    state: "recorded",
    isAPhoto: false,
    title,
    supplierShown: supplier,
    dateShown: day,
    linesShown: lines,
    amountShown: `${amount} €`,
    stateShown: "Enregistrée",
    hintShown: null,
    canRetry: false,
  };
}

/** The ten invoices recorded, in the order of the list, and their amounts including VAT. */
const RECORDED: readonly {
  readonly count: number;
  readonly row: readonly [string, string, string, string, string];
  readonly includingVat: string;
}[] = [
  {
    count: 9,
    row: ["EX-2033", "Laiterie exemple", "17 nov. 2026", "3", "122,50"],
    includingVat: "129,24",
  },
  {
    count: 10,
    row: ["PR-0898", "Primeur exemple", "17 nov. 2026", "2", "38,00"],
    includingVat: "40,09",
  },
  {
    count: 8,
    row: ["EX-2026", "Laiterie exemple", "12 nov. 2026", "1", "188,00"],
    includingVat: "198,34",
  },
  {
    count: 7,
    row: ["EM-1201", "Emballages exemple", "3 nov. 2026", "1", "24,00"],
    includingVat: "28,80",
  },
  {
    count: 5,
    row: ["GR-55102", "Grossiste exemple", "3 nov. 2026", "4", "142,80"],
    includingVat: "150,65",
  },
  {
    count: 6,
    row: ["MX-7702", "Minoterie exemple", "3 nov. 2026", "1", "46,00"],
    includingVat: "48,53",
  },
  {
    count: 4,
    row: ["GR-54870", "Grossiste exemple", "20 oct. 2026", "2", "135,00"],
    includingVat: "142,43",
  },
  {
    count: 3,
    row: ["CH-331", "Chocolatier exemple", "2 oct. 2026", "1", "74,00"],
    includingVat: "78,07",
  },
  {
    count: 2,
    row: ["EX-2012", "Laiterie exemple", "2 oct. 2026", "1", "182,00"],
    includingVat: "192,01",
  },
  {
    count: 1,
    row: ["EX-2001", "Laiterie exemple", "4 sept. 2026", "1", "179,00"],
    includingVat: "188,85",
  },
];

const RECORDED_ROWS = RECORDED.map(({ count, row }) => recorded(count, row));

/** The ten invoices of the set at its venue, subject to VAT. */
export const INVOICES_OF_THE_EXAMPLE: ShownInvoices = {
  subtitle: "Novembre, 6 factures",
  amountHeading: "Montant HT",
  invoices: RECORDED_ROWS,
};

/** The ten invoices of the set at a venue not subject to VAT: their amounts including VAT. */
export const INVOICES_WITHOUT_VAT: ShownInvoices = {
  subtitle: "Novembre, 6 factures",
  amountHeading: "Montant",
  invoices: RECORDED.map(({ count, row: [title, supplier, day, lines], includingVat }) =>
    recorded(count, [title, supplier, day, lines, includingVat]),
  ),
};

/** Primeur exemple kept in the pop-up: PR-0898 alone. */
export const INVOICES_OF_PRIMEUR: ShownInvoices = {
  ...INVOICES_OF_THE_EXAMPLE,
  invoices: RECORDED_ROWS.filter(({ title }) => title === "PR-0898"),
};

/** The files of EX-2041 chosen in the open panel: its PDF and a photo of it. */
export const PATHS_CHOSEN = [
  "/Users/exemple/Factures/facture-laiterie-EX-2041.pdf",
  "/Users/exemple/Factures/IMG_0412.HEIC",
] as const;

/** The identifiers of the invoices of the two files given. */
export const GIVEN_IDS = [
  "0193a000-0000-7000-8000-000000000041",
  "0193a000-0000-7000-8000-000000000042",
] as const;

/** A file given on the set's today, not read yet: its title, a PDF's name or a photo's day. */
function notReadYet(id: string, title: string, isAPhoto: boolean): ShownInvoice {
  return {
    id,
    state: "to_read",
    isAPhoto,
    title,
    supplierShown: null,
    dateShown: "30 nov. 2026",
    linesShown: null,
    amountShown: null,
    stateShown: "Lecture en cours",
    hintShown: null,
    canRetry: false,
  };
}

/** EX-2041 read, to review, one line to link. */
function readToReview(id: string, isAPhoto: boolean): ShownInvoice {
  return {
    id,
    state: "to_review",
    isAPhoto,
    title: "EX-2041",
    supplierShown: "Laiterie exemple",
    dateShown: "28 nov. 2026",
    linesShown: "4",
    amountShown: "126,10 €",
    stateShown: "À relire, 1 ligne à relier",
    hintShown: null,
    canRetry: false,
  };
}

/** The two files given, not read yet, first of the list. */
export const TWO_GIVEN: ShownInvoices = {
  ...INVOICES_OF_THE_EXAMPLE,
  subtitle: "Novembre, 8 factures",
  invoices: [
    notReadYet(GIVEN_IDS[0], "facture-laiterie-EX-2041.pdf", false),
    notReadYet(GIVEN_IDS[1], "Photo du 30 nov.", true),
    ...RECORDED_ROWS,
  ],
};

/** The two files read: EX-2041 twice, each to review. */
export const TWO_READ: ShownInvoices = {
  ...INVOICES_OF_THE_EXAMPLE,
  subtitle: "Novembre, 8 factures, 2 à relire",
  invoices: [readToReview(GIVEN_IDS[0], false), readToReview(GIVEN_IDS[1], true), ...RECORDED_ROWS],
};

/** A photo that waits for the network, and one in which the reading found no invoice. */
export const WAITING_AND_FAILED: ShownInvoices = {
  ...INVOICES_OF_THE_EXAMPLE,
  subtitle: "Novembre, 8 factures",
  invoices: [
    {
      ...notReadYet(GIVEN_IDS[1], "Photo du 30 nov.", true),
      state: "waiting_for_the_network",
      stateShown: "Attend le réseau",
      canRetry: true,
    },
    {
      ...notReadYet(GIVEN_IDS[0], "facture-laiterie-EX-2041.pdf", false),
      state: "failed",
      stateShown: "Aucun prix dans ce fichier.",
      hintShown: "Choisis un autre fichier.",
    },
    ...RECORDED_ROWS,
  ],
};

/** The sidebar of the venue of the example, `invoices` beside Factures. */
export function sidebarCounting(invoices: string): Sidebar {
  return {
    venueName: VENUE_NAME,
    recipes: { toLookAtShown: "0", categories: [] },
    purchasing: { articlesShown: "15", suppliersShown: "6", invoicesShown: invoices },
    profitability: { channelsShown: "4", appliancesShown: "4" },
    activity: { requestsShown: "0" },
    forecast: null,
  };
}

/**
 * Answers what Factures reads: the sidebar, nothing to read or to review; the suppliers; and the
 * list of every supplier without a search, as `answer`.
 */
export function answerTheInvoices(
  page: Page,
  answer: ShownInvoices = INVOICES_OF_THE_EXAMPLE,
): void {
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarCounting("0") });
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: { suppliers: [...SUPPLIERS_OF_THE_EXAMPLE], countShown: "6 fournisseurs" },
  });
  answerTheList(page, answer);
}

/** The list of every supplier without a search answers `answer` from now on. */
export function answerTheList(page: Page, answer: ShownInvoices): readonly unknown[] {
  return answerCommand(page, {
    command: "listInvoices",
    arguments: [{ supplierId: null, search: "" }],
    answer,
  });
}
