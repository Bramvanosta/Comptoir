import type { Page } from "@playwright/test";
import type {
  ChangedPriceShown,
  CheaperElsewhereShown,
  ReportDayChoice,
  ShownSupplierReport,
  Sidebar,
  SupplierInTheReport,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";
import { VENUE_NAME } from "./venue-of-the-mockup.ts";

// Examples: the supplier report of the fictional example data set as the core answers it on the
// set's today, 30 November 2026 (`read_supplier_report`, CPT-15.8), since 1 September and since 1
// October, without a search and with "beur", and, read without a day on 15 February 2027, a station
// where nothing changed; a space that never breaks before "€" and "%".

/** The sidebar of the venue of the example, its articles and its suppliers counted. */
export const SIDEBAR_OF_THE_REPORT: Sidebar = {
  venueName: VENUE_NAME,
  recipes: { toLookAtShown: "0", categories: [] },
  purchasing: { articlesShown: "15", suppliersShown: "6" },
  profitability: { channelsShown: "4", appliancesShown: "4" },
};

/**
 * Answers what Rapport reads: the sidebar, and the report for each day and search given, the
 * report read without a day and without a search first.
 */
export function answerTheSupplierReport(
  page: Page,
  reports: readonly {
    readonly since: string | null;
    readonly search: string;
    readonly answer: ShownSupplierReport;
  }[] = [{ since: null, search: "", answer: SINCE_SEPTEMBER }],
): void {
  answerCommand(page, { command: "readSidebar", arguments: [], answer: SIDEBAR_OF_THE_REPORT });
  for (const { since, search, answer } of reports) {
    answerCommand(page, { command: "readSupplierReport", arguments: [since, search], answer });
  }
}

const CHOICES: readonly ReportDayChoice[] = [
  {
    day: "2026-10-01",
    shown: "le 1er oct. 2026",
    isDefault: false,
  },
  {
    day: "2026-09-01",
    shown: "le 1er sept. 2026",
    isDefault: true,
  },
  {
    day: "2026-08-01",
    shown: "le 1er août 2026",
    isDefault: false,
  },
  {
    day: "2026-07-01",
    shown: "le 1er juil. 2026",
    isDefault: false,
  },
  {
    day: "2026-06-01",
    shown: "le 1er juin 2026",
    isDefault: false,
  },
  {
    day: "2026-05-01",
    shown: "le 1er mai 2026",
    isDefault: false,
  },
  {
    day: "2026-04-01",
    shown: "le 1er avr. 2026",
    isDefault: false,
  },
  {
    day: "2026-03-01",
    shown: "le 1er mars 2026",
    isDefault: false,
  },
  {
    day: "2026-02-01",
    shown: "le 1er févr. 2026",
    isDefault: false,
  },
  {
    day: "2026-01-01",
    shown: "le 1er janv. 2026",
    isDefault: false,
  },
  {
    day: "2025-12-01",
    shown: "le 1er déc. 2025",
    isDefault: false,
  },
  {
    day: "2025-11-01",
    shown: "le 1er nov. 2025",
    isDefault: false,
  },
];

const SUPPLIERS: readonly SupplierInTheReport[] = [
  {
    id: "10000000-0000-4000-8000-000000000001",
    name: "Grossiste exemple",
    noteShown: "Livraison le mardi et le vendredi",
    preferredOffersShown: "6",
    otherOffers: {
      shown: "1",
      tone: "plain",
    },
    changedPrices: {
      shown: "1",
      tone: "plain",
    },
    latestPrice: {
      shown: "le 3 nov.",
      tone: "muted",
    },
  },
  {
    id: "10000000-0000-4000-8000-000000000006",
    name: "Emballages exemple",
    noteShown: "Sans note",
    preferredOffersShown: "3",
    otherOffers: {
      shown: "aucune",
      tone: "muted",
    },
    changedPrices: {
      shown: "aucun",
      tone: "muted",
    },
    latestPrice: {
      shown: "le 3 nov.",
      tone: "muted",
    },
  },
  {
    id: "10000000-0000-4000-8000-000000000002",
    name: "Laiterie exemple",
    noteShown: "Minimum de commande : 60 €",
    preferredOffersShown: "2",
    otherOffers: {
      shown: "aucune",
      tone: "muted",
    },
    changedPrices: {
      shown: "1",
      tone: "plain",
    },
    latestPrice: {
      shown: "le 17 nov.",
      tone: "muted",
    },
  },
  {
    id: "10000000-0000-4000-8000-000000000004",
    name: "Primeur exemple",
    noteShown: "Au marché, le jeudi",
    preferredOffersShown: "2",
    otherOffers: {
      shown: "aucune",
      tone: "muted",
    },
    changedPrices: {
      shown: "1",
      tone: "plain",
    },
    latestPrice: {
      shown: "le 17 nov.",
      tone: "muted",
    },
  },
  {
    id: "10000000-0000-4000-8000-000000000005",
    name: "Chocolatier exemple",
    noteShown: "Sans note",
    preferredOffersShown: "2",
    otherOffers: {
      shown: "aucune",
      tone: "muted",
    },
    changedPrices: {
      shown: "1",
      tone: "plain",
    },
    latestPrice: {
      shown: "le 3 nov.",
      tone: "muted",
    },
  },
  {
    id: "10000000-0000-4000-8000-000000000003",
    name: "Minoterie exemple",
    noteShown: "Sans note",
    preferredOffersShown: "1",
    otherOffers: {
      shown: "aucune",
      tone: "muted",
    },
    changedPrices: {
      shown: "aucun",
      tone: "muted",
    },
    latestPrice: {
      shown: "le 3 nov.",
      tone: "muted",
    },
  },
];

const BUTTER_AT_GROSSISTE: CheaperElsewhereShown = {
  articleId: "20000000-0000-4000-8000-000000000002",
  name: "Beurre doux 82 %",
  icon: "beurre",
  said: "Grossiste exemple, carton de 10 kg : 8,90\u00a0€ / kg, 5,3\u00a0% de moins que l'offre retenue",
};

const CITRON: ChangedPriceShown = {
  offerId: "30000000-0000-4000-8000-000000000006",
  articleId: "20000000-0000-4000-8000-000000000006",
  name: "Citron jaune",
  icon: "citron",
  pack: "cagette de 5 kg",
  supplierId: "10000000-0000-4000-8000-000000000004",
  supplierName: "Primeur exemple",
  price: "3,20\u00a0€",
  per: "/ kg",
  before: "2,80\u00a0€ avant le 17 nov.",
  change: {
    shown: "+14,3\u00a0%",
    tone: "plain",
  },
  recipes: {
    shown: "2",
    tone: "plain",
  },
};

const CHOCOLAT: ChangedPriceShown = {
  offerId: "30000000-0000-4000-8000-000000000007",
  articleId: "20000000-0000-4000-8000-000000000007",
  name: "Chocolat noir 64 %",
  icon: "chocolat",
  pack: "sac de 5 kg",
  supplierId: "10000000-0000-4000-8000-000000000005",
  supplierName: "Chocolatier exemple",
  price: "14,80\u00a0€",
  per: "/ kg",
  before: "13,90\u00a0€ avant le 2 oct.",
  change: {
    shown: "+6,5\u00a0%",
    tone: "plain",
  },
  recipes: {
    shown: "2",
    tone: "plain",
  },
};

export const BUTTER_AT_LAITERIE: ChangedPriceShown = {
  offerId: "30000000-0000-4000-8000-000000000001",
  articleId: "20000000-0000-4000-8000-000000000002",
  name: "Beurre doux 82 %",
  icon: "beurre",
  pack: "plaque de 1 kg",
  supplierId: "10000000-0000-4000-8000-000000000002",
  supplierName: "Laiterie exemple",
  price: "9,40\u00a0€",
  per: "/ kg",
  before: "8,95\u00a0€ avant le 12 nov.",
  change: {
    shown: "+5,0\u00a0%",
    tone: "plain",
  },
  recipes: {
    shown: "6, dont 1 sous l'objectif",
    tone: "bad",
  },
};

const SUCRE: ChangedPriceShown = {
  offerId: "30000000-0000-4000-8000-000000000004",
  articleId: "20000000-0000-4000-8000-000000000004",
  name: "Sucre semoule",
  icon: "sucre",
  pack: "sac de 10 kg",
  supplierId: "10000000-0000-4000-8000-000000000001",
  supplierName: "Grossiste exemple",
  price: "1,35\u00a0€",
  per: "/ kg",
  before: "1,29\u00a0€ avant le 3 nov.",
  change: {
    shown: "+4,7\u00a0%",
    tone: "plain",
  },
  recipes: {
    shown: "11, dont 1 sous l'objectif",
    tone: "bad",
  },
};

/** Read without a day: since 1 September 2026, the day the core reads it since. */
export const SINCE_SEPTEMBER: ShownSupplierReport = {
  since: "2026-09-01",
  sinceShown: "le 1er sept. 2026",
  choices: [...CHOICES],
  subtitle: "6 fournisseurs, 4 prix changés depuis le 1er sept.",
  suppliersShown: "16 offres retenues",
  suppliers: [...SUPPLIERS],
  cheaperElsewhereShown: "1",
  cheaperElsewhere: [BUTTER_AT_GROSSISTE],
  changedPricesShown: "4, dont 4 en hausse",
  changedPrices: [CITRON, CHOCOLAT, BUTTER_AT_LAITERIE, SUCRE],
};

/** Since 1 September 2026, the articles kept by the search "beur". */
export const SINCE_SEPTEMBER_BEUR: ShownSupplierReport = {
  since: "2026-09-01",
  sinceShown: "le 1er sept. 2026",
  choices: [...CHOICES],
  subtitle: "6 fournisseurs, 4 prix changés depuis le 1er sept.",
  suppliersShown: "16 offres retenues",
  suppliers: [...SUPPLIERS],
  cheaperElsewhereShown: "1",
  cheaperElsewhere: [BUTTER_AT_GROSSISTE],
  changedPricesShown: "1, dont 1 en hausse",
  changedPrices: [BUTTER_AT_LAITERIE],
};

/** Since 1 October 2026, chosen in "Depuis". */
export const SINCE_OCTOBER: ShownSupplierReport = {
  since: "2026-10-01",
  sinceShown: "le 1er oct. 2026",
  choices: [...CHOICES],
  subtitle: "6 fournisseurs, 4 prix changés depuis le 1er oct.",
  suppliersShown: "16 offres retenues",
  suppliers: [...SUPPLIERS],
  cheaperElsewhereShown: "1",
  cheaperElsewhere: [BUTTER_AT_GROSSISTE],
  changedPricesShown: "4, dont 4 en hausse",
  changedPrices: [CITRON, CHOCOLAT, BUTTER_AT_LAITERIE, SUCRE],
};

/** Since 1 October 2026, the articles kept by the search "beur". */
export const SINCE_OCTOBER_BEUR: ShownSupplierReport = {
  since: "2026-10-01",
  sinceShown: "le 1er oct. 2026",
  choices: [...CHOICES],
  subtitle: "6 fournisseurs, 4 prix changés depuis le 1er oct.",
  suppliersShown: "16 offres retenues",
  suppliers: [...SUPPLIERS],
  cheaperElsewhereShown: "1",
  cheaperElsewhere: [BUTTER_AT_GROSSISTE],
  changedPricesShown: "1, dont 1 en hausse",
  changedPrices: [BUTTER_AT_LAITERIE],
};

/**
 * The example data read on 15 February 2027, the butter bought at its cheapest offer, Grossiste
 * exemple's, made its preferred one: read without a day, since 1 December 2026, no price changed
 * and no article cheaper elsewhere.
 */
export const NOTHING_CHANGED: ShownSupplierReport = {
  since: "2026-12-01",
  sinceShown: "le 1er déc. 2026",
  choices: [
    {
      day: "2027-01-01",
      shown: "le 1er janv. 2027",
      isDefault: false,
    },
    {
      day: "2026-12-01",
      shown: "le 1er déc. 2026",
      isDefault: true,
    },
    {
      day: "2026-11-01",
      shown: "le 1er nov. 2026",
      isDefault: false,
    },
    {
      day: "2026-10-01",
      shown: "le 1er oct. 2026",
      isDefault: false,
    },
    {
      day: "2026-09-01",
      shown: "le 1er sept. 2026",
      isDefault: false,
    },
    {
      day: "2026-08-01",
      shown: "le 1er août 2026",
      isDefault: false,
    },
    {
      day: "2026-07-01",
      shown: "le 1er juil. 2026",
      isDefault: false,
    },
    {
      day: "2026-06-01",
      shown: "le 1er juin 2026",
      isDefault: false,
    },
    {
      day: "2026-05-01",
      shown: "le 1er mai 2026",
      isDefault: false,
    },
    {
      day: "2026-04-01",
      shown: "le 1er avr. 2026",
      isDefault: false,
    },
    {
      day: "2026-03-01",
      shown: "le 1er mars 2026",
      isDefault: false,
    },
    {
      day: "2026-02-01",
      shown: "le 1er févr. 2026",
      isDefault: false,
    },
  ],
  subtitle: "6 fournisseurs, aucun prix changé depuis le 1er déc. 2026",
  suppliersShown: "16 offres retenues",
  suppliers: [
    {
      id: "10000000-0000-4000-8000-000000000001",
      name: "Grossiste exemple",
      noteShown: "Livraison le mardi et le vendredi",
      preferredOffersShown: "7",
      otherOffers: {
        shown: "aucune",
        tone: "muted",
      },
      changedPrices: {
        shown: "aucun",
        tone: "muted",
      },
      latestPrice: {
        shown: "le 1er déc. 2026",
        tone: "muted",
      },
    },
    {
      id: "10000000-0000-4000-8000-000000000006",
      name: "Emballages exemple",
      noteShown: "Sans note",
      preferredOffersShown: "3",
      otherOffers: {
        shown: "aucune",
        tone: "muted",
      },
      changedPrices: {
        shown: "aucun",
        tone: "muted",
      },
      latestPrice: {
        shown: "le 3 nov. 2026",
        tone: "muted",
      },
    },
    {
      id: "10000000-0000-4000-8000-000000000004",
      name: "Primeur exemple",
      noteShown: "Au marché, le jeudi",
      preferredOffersShown: "2",
      otherOffers: {
        shown: "aucune",
        tone: "muted",
      },
      changedPrices: {
        shown: "aucun",
        tone: "muted",
      },
      latestPrice: {
        shown: "le 17 nov. 2026",
        tone: "muted",
      },
    },
    {
      id: "10000000-0000-4000-8000-000000000005",
      name: "Chocolatier exemple",
      noteShown: "Sans note",
      preferredOffersShown: "2",
      otherOffers: {
        shown: "aucune",
        tone: "muted",
      },
      changedPrices: {
        shown: "aucun",
        tone: "muted",
      },
      latestPrice: {
        shown: "le 3 nov. 2026",
        tone: "muted",
      },
    },
    {
      id: "10000000-0000-4000-8000-000000000002",
      name: "Laiterie exemple",
      noteShown: "Minimum de commande : 60 €",
      preferredOffersShown: "1",
      otherOffers: {
        shown: "1",
        tone: "plain",
      },
      changedPrices: {
        shown: "aucun",
        tone: "muted",
      },
      latestPrice: {
        shown: "le 17 nov. 2026",
        tone: "muted",
      },
    },
    {
      id: "10000000-0000-4000-8000-000000000003",
      name: "Minoterie exemple",
      noteShown: "Sans note",
      preferredOffersShown: "1",
      otherOffers: {
        shown: "aucune",
        tone: "muted",
      },
      changedPrices: {
        shown: "aucun",
        tone: "muted",
      },
      latestPrice: {
        shown: "le 3 nov. 2026",
        tone: "muted",
      },
    },
  ],
  cheaperElsewhereShown: "0",
  cheaperElsewhere: [],
  changedPricesShown: "0",
  changedPrices: [],
};
