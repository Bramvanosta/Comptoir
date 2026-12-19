import type { ShownSpending, ShownSpendingOfSupplier } from "../api/bindings.ts";

// Examples: the spending per supplier of the fictional example data set as the core answers it on
// the set's today, 30 November 2026 (`read_spending`, `read_spending_of_supplier`, CPT-29.15),
// read from its ten invoices recorded from September to November. Dumped once from the core on
// SQLite by a test not committed; a space that never breaks before "€" and "%", a narrow one
// between the thousands.

/** The identifier of Chocolatier exemple in the example data. */
export const CHOCOLATIER = "10000000-0000-4000-8000-000000000005";

/** The spending of November, read without a month, as Fournisseurs first reads it. */
export const NOVEMBER: ShownSpending = {
  meta: "hors taxes, d'après 6 factures lues",
  month: "2026-11",
  months: [
    {
      isChosen: false,
      month: "2026-09",
      shown: "Septembre",
    },
    {
      isChosen: false,
      month: "2026-10",
      shown: "Octobre",
    },
    {
      isChosen: true,
      month: "2026-11",
      shown: "Novembre",
    },
  ],
  period: "month",
  periods: [
    {
      isChosen: true,
      period: "month",
      shown: "Novembre",
    },
    {
      isChosen: false,
      period: "three_months",
      shown: "3 mois",
    },
    {
      isChosen: false,
      period: "twelve_months",
      shown: "12 mois",
    },
  ],
  subtitle: "6 fournisseurs, 561,30\u00a0€ d'achats en novembre",
  suppliers: [
    {
      amountShown: "310,50\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "2 factures",
      name: "Laiterie exemple",
      shareDrawn: "55.32",
      shareShown: "55,3\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000002",
    },
    {
      amountShown: "142,80\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Grossiste exemple",
      shareDrawn: "25.44",
      shareShown: "25,4\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000001",
    },
    {
      amountShown: "46,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Minoterie exemple",
      shareDrawn: "8.2",
      shareShown: "8,2\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000003",
    },
    {
      amountShown: "38,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Primeur exemple",
      shareDrawn: "6.77",
      shareShown: "6,8\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000004",
    },
    {
      amountShown: "24,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Emballages exemple",
      shareDrawn: "4.28",
      shareShown: "4,3\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000006",
    },
    {
      amountShown: null,
      hasNoInvoice: true,
      invoicesShown: "aucune facture",
      name: "Chocolatier exemple",
      shareDrawn: null,
      shareShown: null,
      supplierId: "10000000-0000-4000-8000-000000000005",
    },
  ],
  title: "Achats de novembre",
  totalHeading: "Total",
  totalShown: "561,30\u00a0€",
};

/** The spending of the three months that end with November. */
export const THREE_MONTHS: ShownSpending = {
  meta: "hors taxes, d'après 10 factures lues",
  month: "2026-11",
  months: [
    {
      isChosen: false,
      month: "2026-09",
      shown: "Septembre",
    },
    {
      isChosen: false,
      month: "2026-10",
      shown: "Octobre",
    },
    {
      isChosen: true,
      month: "2026-11",
      shown: "Novembre",
    },
  ],
  period: "three_months",
  periods: [
    {
      isChosen: false,
      period: "month",
      shown: "Novembre",
    },
    {
      isChosen: true,
      period: "three_months",
      shown: "3 mois",
    },
    {
      isChosen: false,
      period: "twelve_months",
      shown: "12 mois",
    },
  ],
  subtitle: "6 fournisseurs, 1\u202f131,30\u00a0€ d'achats sur 3 mois",
  suppliers: [
    {
      amountShown: "671,50\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "4 factures",
      name: "Laiterie exemple",
      shareDrawn: "59.36",
      shareShown: "59,4\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000002",
    },
    {
      amountShown: "277,80\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "2 factures",
      name: "Grossiste exemple",
      shareDrawn: "24.56",
      shareShown: "24,6\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000001",
    },
    {
      amountShown: "74,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Chocolatier exemple",
      shareDrawn: "6.54",
      shareShown: "6,5\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000005",
    },
    {
      amountShown: "46,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Minoterie exemple",
      shareDrawn: "4.07",
      shareShown: "4,1\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000003",
    },
    {
      amountShown: "38,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Primeur exemple",
      shareDrawn: "3.36",
      shareShown: "3,4\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000004",
    },
    {
      amountShown: "24,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Emballages exemple",
      shareDrawn: "2.12",
      shareShown: "2,1\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000006",
    },
  ],
  title: "Achats sur 3 mois",
  totalHeading: "Total",
  totalShown: "1\u202f131,30\u00a0€",
};

/** The spending of October, chosen from the months of "Période". */
export const OCTOBER: ShownSpending = {
  meta: "hors taxes, d'après 3 factures lues",
  month: "2026-10",
  months: [
    {
      isChosen: false,
      month: "2026-09",
      shown: "Septembre",
    },
    {
      isChosen: true,
      month: "2026-10",
      shown: "Octobre",
    },
    {
      isChosen: false,
      month: "2026-11",
      shown: "Novembre",
    },
  ],
  period: "month",
  periods: [
    {
      isChosen: true,
      period: "month",
      shown: "Octobre",
    },
    {
      isChosen: false,
      period: "three_months",
      shown: "3 mois",
    },
    {
      isChosen: false,
      period: "twelve_months",
      shown: "12 mois",
    },
  ],
  subtitle: "6 fournisseurs, 391,00\u00a0€ d'achats en octobre",
  suppliers: [
    {
      amountShown: "182,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Laiterie exemple",
      shareDrawn: "46.55",
      shareShown: "46,5\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000002",
    },
    {
      amountShown: "135,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Grossiste exemple",
      shareDrawn: "34.53",
      shareShown: "34,5\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000001",
    },
    {
      amountShown: "74,00\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Chocolatier exemple",
      shareDrawn: "18.93",
      shareShown: "18,9\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000005",
    },
    {
      amountShown: null,
      hasNoInvoice: true,
      invoicesShown: "aucune facture",
      name: "Emballages exemple",
      shareDrawn: null,
      shareShown: null,
      supplierId: "10000000-0000-4000-8000-000000000006",
    },
    {
      amountShown: null,
      hasNoInvoice: true,
      invoicesShown: "aucune facture",
      name: "Minoterie exemple",
      shareDrawn: null,
      shareShown: null,
      supplierId: "10000000-0000-4000-8000-000000000003",
    },
    {
      amountShown: null,
      hasNoInvoice: true,
      invoicesShown: "aucune facture",
      name: "Primeur exemple",
      shareDrawn: null,
      shareShown: null,
      supplierId: "10000000-0000-4000-8000-000000000004",
    },
  ],
  title: "Achats d'octobre",
  totalHeading: "Total",
  totalShown: "391,00\u00a0€",
};

/** The spending of November at the venue made not subject to VAT. */
export const NOVEMBER_NOT_SUBJECT_TO_VAT: ShownSpending = {
  meta: "d'après 6 factures lues",
  month: "2026-11",
  months: [
    {
      isChosen: false,
      month: "2026-09",
      shown: "Septembre",
    },
    {
      isChosen: false,
      month: "2026-10",
      shown: "Octobre",
    },
    {
      isChosen: true,
      month: "2026-11",
      shown: "Novembre",
    },
  ],
  period: "month",
  periods: [
    {
      isChosen: true,
      period: "month",
      shown: "Novembre",
    },
    {
      isChosen: false,
      period: "three_months",
      shown: "3 mois",
    },
    {
      isChosen: false,
      period: "twelve_months",
      shown: "12 mois",
    },
  ],
  subtitle: "6 fournisseurs, 595,65\u00a0€ d'achats en novembre",
  suppliers: [
    {
      amountShown: "327,58\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "2 factures",
      name: "Laiterie exemple",
      shareDrawn: "55",
      shareShown: "55,0\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000002",
    },
    {
      amountShown: "150,65\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Grossiste exemple",
      shareDrawn: "25.29",
      shareShown: "25,3\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000001",
    },
    {
      amountShown: "48,53\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Minoterie exemple",
      shareDrawn: "8.15",
      shareShown: "8,1\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000003",
    },
    {
      amountShown: "40,09\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Primeur exemple",
      shareDrawn: "6.73",
      shareShown: "6,7\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000004",
    },
    {
      amountShown: "28,80\u00a0€",
      hasNoInvoice: false,
      invoicesShown: "1 facture",
      name: "Emballages exemple",
      shareDrawn: "4.84",
      shareShown: "4,8\u00a0%",
      supplierId: "10000000-0000-4000-8000-000000000006",
    },
    {
      amountShown: null,
      hasNoInvoice: true,
      invoicesShown: "aucune facture",
      name: "Chocolatier exemple",
      shareDrawn: null,
      shareShown: null,
      supplierId: "10000000-0000-4000-8000-000000000005",
    },
  ],
  title: "Achats de novembre",
  totalHeading: "Total",
  totalShown: "595,65\u00a0€",
};

/** Laiterie exemple in November, as its inspector reads it. */
export const LAITERIE_NOVEMBER: ShownSpendingOfSupplier = {
  amountShown: "310,50\u00a0€",
  boughtMost: [
    {
      amountShown: "282,00\u00a0€",
      detail: "30 plaques",
      label: "Beurre doux 82 %",
    },
    {
      amountShown: "24,00\u00a0€",
      detail: "24 briques",
      label: "Lait entier",
    },
    {
      amountShown: "4,50\u00a0€",
      detail: "PARTICIPATION LIVRAISON",
      label: "Le reste",
    },
  ],
  boughtMostMeta: "novembre",
  boughtMostTitle: "Ce qui s'y achète le plus",
  figureTitle: "Achats de novembre",
  months: [
    {
      amountShown: "310,50\u00a0€",
      detail: null,
      label: "Novembre",
    },
    {
      amountShown: "182,00\u00a0€",
      detail: null,
      label: "Octobre",
    },
    {
      amountShown: "179,00\u00a0€",
      detail: null,
      label: "Septembre",
    },
  ],
  monthsTitle: "Par mois",
  monthsTotal: {
    amountShown: "671,50\u00a0€",
    detail: null,
    label: "Sur 3 mois",
  },
  name: "Laiterie exemple",
  note: "Minimum de commande : 60 €",
  nothingBoughtShown: null,
  sentence: "2 factures, 55,3\u00a0% des achats du mois.",
  supplierId: "10000000-0000-4000-8000-000000000002",
  unitShown: "hors taxes",
};

/** Laiterie exemple over the three months that end with November. */
export const LAITERIE_THREE_MONTHS: ShownSpendingOfSupplier = {
  amountShown: "671,50\u00a0€",
  boughtMost: [
    {
      amountShown: "643,00\u00a0€",
      detail: "70 plaques",
      label: "Beurre doux 82 %",
    },
    {
      amountShown: "24,00\u00a0€",
      detail: "24 briques",
      label: "Lait entier",
    },
    {
      amountShown: "4,50\u00a0€",
      detail: "PARTICIPATION LIVRAISON",
      label: "Le reste",
    },
  ],
  boughtMostMeta: "sur 3 mois",
  boughtMostTitle: "Ce qui s'y achète le plus",
  figureTitle: "Achats sur 3 mois",
  months: [
    {
      amountShown: "310,50\u00a0€",
      detail: null,
      label: "Novembre",
    },
    {
      amountShown: "182,00\u00a0€",
      detail: null,
      label: "Octobre",
    },
    {
      amountShown: "179,00\u00a0€",
      detail: null,
      label: "Septembre",
    },
  ],
  monthsTitle: "Par mois",
  monthsTotal: {
    amountShown: "671,50\u00a0€",
    detail: null,
    label: "Sur 3 mois",
  },
  name: "Laiterie exemple",
  note: "Minimum de commande : 60 €",
  nothingBoughtShown: null,
  sentence: "4 factures, 59,4\u00a0% des achats sur 3 mois.",
  supplierId: "10000000-0000-4000-8000-000000000002",
  unitShown: "hors taxes",
};

/** Laiterie exemple in October. */
export const LAITERIE_OCTOBER: ShownSpendingOfSupplier = {
  amountShown: "182,00\u00a0€",
  boughtMost: [
    {
      amountShown: "182,00\u00a0€",
      detail: "20 plaques",
      label: "Beurre doux 82 %",
    },
  ],
  boughtMostMeta: "octobre",
  boughtMostTitle: "Ce qui s'y achète le plus",
  figureTitle: "Achats d'octobre",
  months: [
    {
      amountShown: "182,00\u00a0€",
      detail: null,
      label: "Octobre",
    },
    {
      amountShown: "179,00\u00a0€",
      detail: null,
      label: "Septembre",
    },
    {
      amountShown: "0,00\u00a0€",
      detail: null,
      label: "Août",
    },
  ],
  monthsTitle: "Par mois",
  monthsTotal: {
    amountShown: "361,00\u00a0€",
    detail: null,
    label: "Sur 3 mois",
  },
  name: "Laiterie exemple",
  note: "Minimum de commande : 60 €",
  nothingBoughtShown: null,
  sentence: "1 facture, 46,5\u00a0% des achats du mois.",
  supplierId: "10000000-0000-4000-8000-000000000002",
  unitShown: "hors taxes",
};

/** Laiterie exemple in November at the venue made not subject to VAT. */
export const LAITERIE_NOVEMBER_NOT_SUBJECT_TO_VAT: ShownSpendingOfSupplier = {
  amountShown: "327,58\u00a0€",
  boughtMost: [
    {
      amountShown: "297,51\u00a0€",
      detail: "30 plaques",
      label: "Beurre doux 82 %",
    },
    {
      amountShown: "25,32\u00a0€",
      detail: "24 briques",
      label: "Lait entier",
    },
    {
      amountShown: "4,75\u00a0€",
      detail: "PARTICIPATION LIVRAISON",
      label: "Le reste",
    },
  ],
  boughtMostMeta: "novembre",
  boughtMostTitle: "Ce qui s'y achète le plus",
  figureTitle: "Achats de novembre",
  months: [
    {
      amountShown: "327,58\u00a0€",
      detail: null,
      label: "Novembre",
    },
    {
      amountShown: "192,01\u00a0€",
      detail: null,
      label: "Octobre",
    },
    {
      amountShown: "188,85\u00a0€",
      detail: null,
      label: "Septembre",
    },
  ],
  monthsTitle: "Par mois",
  monthsTotal: {
    amountShown: "708,44\u00a0€",
    detail: null,
    label: "Sur 3 mois",
  },
  name: "Laiterie exemple",
  note: "Minimum de commande : 60 €",
  nothingBoughtShown: null,
  sentence: "2 factures, 55,0\u00a0% des achats du mois.",
  supplierId: "10000000-0000-4000-8000-000000000002",
  unitShown: null,
};

/** Chocolatier exemple in November, without an invoice. */
export const CHOCOLATIER_NOVEMBER: ShownSpendingOfSupplier = {
  amountShown: "0,00\u00a0€",
  boughtMost: [],
  boughtMostMeta: "novembre",
  boughtMostTitle: "Ce qui s'y achète le plus",
  figureTitle: "Achats de novembre",
  months: [
    {
      amountShown: "0,00\u00a0€",
      detail: null,
      label: "Novembre",
    },
    {
      amountShown: "74,00\u00a0€",
      detail: null,
      label: "Octobre",
    },
    {
      amountShown: "0,00\u00a0€",
      detail: null,
      label: "Septembre",
    },
  ],
  monthsTitle: "Par mois",
  monthsTotal: {
    amountShown: "74,00\u00a0€",
    detail: null,
    label: "Sur 3 mois",
  },
  name: "Chocolatier exemple",
  note: null,
  nothingBoughtShown: "Aucun achat en novembre.",
  sentence: "Aucune facture en novembre.",
  supplierId: "10000000-0000-4000-8000-000000000005",
  unitShown: "hors taxes",
};
