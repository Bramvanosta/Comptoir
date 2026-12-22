import type { Page } from "@playwright/test";
import type {
  OffersWithTheirUnitPrices,
  ShownOfferComparison,
  ShownPurchasePrices,
  Sidebar,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";

// Examples: the comparison of the offers of the butter of the fictional example data set as the
// core answers it on the set's today, 30 November 2026 (`compare_offers_of_article`, CPT-15.9,
// CPT-15.1), on the channel and with the labour of a station that chose neither: Grossiste
// exemple's carton selected, Laiterie exemple's plaque selected, and the carton once retained; the
// prices of the two offers (`list_purchase_prices_of_offer`), what retaining the carton answers
// (`choose_preferred_offer`) and the sidebar of the set (`read_sidebar`). Dumped once from the core
// on SQLite by a test not committed; a space that never breaks before "€" and "%".

/** The identifier of the butter, Beurre doux 82 %, in the example data. */
export const BUTTER = "20000000-0000-4000-8000-000000000002";
/** The identifier of Laiterie exemple's plaque of butter, its preferred offer. */
export const PLAQUE = "30000000-0000-4000-8000-000000000001";
/** The identifier of Grossiste exemple's carton of butter, the cheaper one. */
export const CARTON = "30000000-0000-4000-8000-000000000002";

/** The butter's offers compared, the carton selected: what retaining it would change. */
export const CARTON_SELECTED: ShownOfferComparison = {
  articleId: "20000000-0000-4000-8000-000000000002",
  name: "Beurre doux 82 %",
  icon: "beurre",
  subtitle: "Comparer les offres, 2 offres",
  offersShown: "2",
  offers: [
    {
      offerId: "30000000-0000-4000-8000-000000000001",
      supplierId: "10000000-0000-4000-8000-000000000002",
      supplierName: "Laiterie exemple",
      supplierSaid: "Offre retenue",
      pack: "Plaque de 1 kg",
      detail: "plaque de 1 kg à 9,40\u00a0€",
      price: "9,40\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 12 nov.",
      difference: {
        shown: "Retenue",
        tone: "good",
      },
      isPreferred: true,
      isSelected: false,
    },
    {
      offerId: "30000000-0000-4000-8000-000000000002",
      supplierId: "10000000-0000-4000-8000-000000000001",
      supplierName: "Grossiste exemple",
      supplierSaid: "Livraison le mardi et le vendredi",
      pack: "Carton de 10 kg",
      detail: "carton de 10 kg à 89,00\u00a0€",
      price: "8,90\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 20 oct.",
      difference: {
        shown: "-5,3\u00a0%",
        tone: "good",
      },
      isPreferred: false,
      isSelected: true,
    },
  ],
  selectedSaid: "Carton de 10 kg, 8,90\u00a0€ / kg",
  ifChosen: {
    title: "Si tu retiens Grossiste exemple",
    recipesShown: "6 recettes",
    channelName: "Salon de thé",
    recipes: [
      {
        recipeId: "60000000-0000-4000-8000-000000000005",
        name: "Tartelette citron meringuée",
        icon: "tartelette",
        category: {
          id: "50000000-0000-4000-8000-000000000001",
          name: "Tartes et flans",
          colour: "gold",
          icon: "citrus",
        },
        costShown: "3,73\u00a0€ / pièce",
        beforeShown: "3,74\u00a0€ avant",
        rate: {
          shown: "40,5\u00a0%",
          tone: "good",
        },
      },
      {
        recipeId: "60000000-0000-4000-8000-000000000007",
        name: "Cookie chocolat noisette",
        icon: "cookie",
        category: {
          id: "50000000-0000-4000-8000-000000000002",
          name: "Biscuits",
          colour: "amber",
          icon: "cookie",
        },
        costShown: "0,95\u00a0€ / pièce",
        beforeShown: "0,96\u00a0€ avant",
        rate: {
          shown: "Pas vendue ici",
          tone: "muted",
        },
      },
      {
        recipeId: "60000000-0000-4000-8000-000000000008",
        name: "Financier noisette",
        icon: "financier",
        category: {
          id: "50000000-0000-4000-8000-000000000002",
          name: "Biscuits",
          colour: "amber",
          icon: "cookie",
        },
        costShown: "0,70\u00a0€ / pièce",
        beforeShown: "0,71\u00a0€ avant",
        rate: {
          shown: "Pas vendue ici",
          tone: "muted",
        },
      },
      {
        recipeId: "60000000-0000-4000-8000-000000000009",
        name: "Paris-brest individuel",
        icon: "paris-brest",
        category: {
          id: "50000000-0000-4000-8000-000000000003",
          name: "Choux",
          colour: "copper",
          icon: "croissant",
        },
        costShown: "2,85\u00a0€ / pièce",
        beforeShown: "2,88\u00a0€ avant",
        rate: {
          shown: "31,7\u00a0%",
          tone: "bad",
        },
      },
      {
        recipeId: "60000000-0000-4000-8000-000000000002",
        name: "Pâte sucrée",
        icon: "pot-pate",
        category: {
          id: "50000000-0000-4000-8000-000000000005",
          name: "Bases",
          colour: "lavender",
          icon: "layers",
        },
        costShown: "12,48\u00a0€ / kg",
        beforeShown: "12,67\u00a0€ avant",
        rate: {
          shown: "base",
          tone: "muted",
        },
      },
      {
        recipeId: "60000000-0000-4000-8000-000000000003",
        name: "Crème citron",
        icon: "creme",
        category: {
          id: "50000000-0000-4000-8000-000000000005",
          name: "Bases",
          colour: "lavender",
          icon: "layers",
        },
        costShown: "19,86\u00a0€ / kg",
        beforeShown: "20,01\u00a0€ avant",
        rate: {
          shown: "base",
          tone: "muted",
        },
      },
    ],
    figure: {
      value: "0,50\u00a0€",
      unit: "de moins par kg",
    },
    said: "6 recettes moins chères, aucune ne passe sous son objectif.",
  },
  variantId: null,
};

/** The butter's offers compared, the plaque, the preferred offer, selected. */
export const PLAQUE_SELECTED: ShownOfferComparison = {
  articleId: "20000000-0000-4000-8000-000000000002",
  name: "Beurre doux 82 %",
  icon: "beurre",
  subtitle: "Comparer les offres, 2 offres",
  offersShown: "2",
  offers: [
    {
      offerId: "30000000-0000-4000-8000-000000000001",
      supplierId: "10000000-0000-4000-8000-000000000002",
      supplierName: "Laiterie exemple",
      supplierSaid: "Offre retenue",
      pack: "Plaque de 1 kg",
      detail: "plaque de 1 kg à 9,40\u00a0€",
      price: "9,40\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 12 nov.",
      difference: {
        shown: "Retenue",
        tone: "good",
      },
      isPreferred: true,
      isSelected: true,
    },
    {
      offerId: "30000000-0000-4000-8000-000000000002",
      supplierId: "10000000-0000-4000-8000-000000000001",
      supplierName: "Grossiste exemple",
      supplierSaid: "Livraison le mardi et le vendredi",
      pack: "Carton de 10 kg",
      detail: "carton de 10 kg à 89,00\u00a0€",
      price: "8,90\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 20 oct.",
      difference: {
        shown: "-5,3\u00a0%",
        tone: "good",
      },
      isPreferred: false,
      isSelected: false,
    },
  ],
  selectedSaid: "Plaque de 1 kg, 9,40\u00a0€ / kg",
  ifChosen: null,
  variantId: null,
};

/** The butter's offers compared once the carton is retained, the carton selected. */
export const CARTON_RETAINED: ShownOfferComparison = {
  articleId: "20000000-0000-4000-8000-000000000002",
  name: "Beurre doux 82 %",
  icon: "beurre",
  subtitle: "Comparer les offres, 2 offres",
  offersShown: "2",
  offers: [
    {
      offerId: "30000000-0000-4000-8000-000000000002",
      supplierId: "10000000-0000-4000-8000-000000000001",
      supplierName: "Grossiste exemple",
      supplierSaid: "Offre retenue",
      pack: "Carton de 10 kg",
      detail: "carton de 10 kg à 89,00\u00a0€",
      price: "8,90\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 20 oct.",
      difference: {
        shown: "Retenue",
        tone: "good",
      },
      isPreferred: true,
      isSelected: true,
    },
    {
      offerId: "30000000-0000-4000-8000-000000000001",
      supplierId: "10000000-0000-4000-8000-000000000002",
      supplierName: "Laiterie exemple",
      supplierSaid: "Minimum de commande : 60 €",
      pack: "Plaque de 1 kg",
      detail: "plaque de 1 kg à 9,40\u00a0€",
      price: "9,40\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 12 nov.",
      difference: {
        shown: "+5,6\u00a0%",
        tone: "plain",
      },
      isPreferred: false,
      isSelected: false,
    },
  ],
  selectedSaid: "Carton de 10 kg, 8,90\u00a0€ / kg",
  ifChosen: null,
  variantId: null,
};

/** The prices of the carton: one current from 20 October 2026, one that waits for 1 December. */
export const PRICES_OF_THE_CARTON: ShownPurchasePrices = {
  prices: [
    {
      id: "40000000-0000-4000-8000-000000000004",
      standing: "current",
      amount: "89,00\u00a0€",
      value: "89,00",
      day: "20 oct. 2026",
      dayOfTheYear: "20 oct.",
      dayBeside: "20 oct.",
      shown: "8,90\u00a0€",
      change: null,
      drawnDay: 20746,
      drawnShown: 89000,
      source: null,
    },
    {
      id: "40000000-0000-4000-8000-000000000005",
      standing: "waiting",
      amount: "91,00\u00a0€",
      value: "91,00",
      day: "1 déc. 2026",
      dayOfTheYear: "1 déc.",
      dayBeside: "1 déc.",
      shown: "9,10\u00a0€",
      change: {
        way: "more",
        amount: "+0,20\u00a0€",
        percent: "+2,2\u00a0%",
      },
      drawnDay: 20788,
      drawnShown: 91000,
      source: null,
    },
  ],
  countShown: "2",
  per: "kg",
  today: "2026-11-30",
  todayShown: "30 nov. 2026",
  drawnToday: 20787,
  marks: [
    {
      drawnDay: 20758,
      day: "1 nov.",
      month: "nov.",
      monthOfTheYear: "nov. 2026",
      isFirstOfAMonth: true,
      drawnYear: 2026,
    },
    {
      drawnDay: 20772,
      day: "15 nov.",
      month: "nov.",
      monthOfTheYear: "nov. 2026",
      isFirstOfAMonth: false,
      drawnYear: 2026,
    },
  ],
};

/** The prices of the plaque: three, from 4 September 2026. */
export const PRICES_OF_THE_PLAQUE: ShownPurchasePrices = {
  prices: [
    {
      id: "40000000-0000-4000-8000-000000000001",
      standing: "past",
      amount: "8,95\u00a0€",
      value: "8,95",
      day: "4 sept. 2026",
      dayOfTheYear: "4 sept.",
      dayBeside: "4 sept.",
      shown: "8,95\u00a0€",
      change: null,
      drawnDay: 20700,
      drawnShown: 89500,
      source: {
        detail: "Laiterie exemple, 4 sept. 2026",
        invoiceId: "a0000000-0000-4000-8000-000000000001",
        recordedBy: "Données d'exemple",
        recordedWhen: "aujourd'hui à 12:00",
        title: "Facture EX-2001",
      },
    },
    {
      id: "40000000-0000-4000-8000-000000000002",
      standing: "past",
      amount: "9,10\u00a0€",
      value: "9,10",
      day: "2 oct. 2026",
      dayOfTheYear: "2 oct.",
      dayBeside: "2 oct.",
      shown: "9,10\u00a0€",
      change: {
        way: "more",
        amount: "+0,15\u00a0€",
        percent: "+1,7\u00a0%",
      },
      drawnDay: 20728,
      drawnShown: 91000,
      source: {
        detail: "Laiterie exemple, 2 oct. 2026",
        invoiceId: "a0000000-0000-4000-8000-000000000002",
        recordedBy: "Données d'exemple",
        recordedWhen: "aujourd'hui à 12:00",
        title: "Facture EX-2012",
      },
    },
    {
      id: "40000000-0000-4000-8000-000000000003",
      standing: "current",
      amount: "9,40\u00a0€",
      value: "9,40",
      day: "12 nov. 2026",
      dayOfTheYear: "12 nov.",
      dayBeside: "12 nov.",
      shown: "9,40\u00a0€",
      change: {
        way: "more",
        amount: "+0,30\u00a0€",
        percent: "+3,3\u00a0%",
      },
      drawnDay: 20769,
      drawnShown: 94000,
      source: {
        detail: "Laiterie exemple, 12 nov. 2026",
        invoiceId: "a0000000-0000-4000-8000-000000000008",
        recordedBy: "Données d'exemple",
        recordedWhen: "aujourd'hui à 12:00",
        title: "Facture EX-2026",
      },
    },
  ],
  countShown: "3",
  per: "kg",
  today: "2026-11-30",
  todayShown: "30 nov. 2026",
  drawnToday: 20787,
  marks: [
    {
      drawnDay: 20711,
      day: "15 sept.",
      month: "sept.",
      monthOfTheYear: "sept. 2026",
      isFirstOfAMonth: false,
      drawnYear: 2026,
    },
    {
      drawnDay: 20727,
      day: "1 oct.",
      month: "oct.",
      monthOfTheYear: "oct. 2026",
      isFirstOfAMonth: true,
      drawnYear: 2026,
    },
    {
      drawnDay: 20741,
      day: "15 oct.",
      month: "oct.",
      monthOfTheYear: "oct. 2026",
      isFirstOfAMonth: false,
      drawnYear: 2026,
    },
    {
      drawnDay: 20758,
      day: "1 nov.",
      month: "nov.",
      monthOfTheYear: "nov. 2026",
      isFirstOfAMonth: true,
      drawnYear: 2026,
    },
    {
      drawnDay: 20772,
      day: "15 nov.",
      month: "nov.",
      monthOfTheYear: "nov. 2026",
      isFirstOfAMonth: false,
      drawnYear: 2026,
    },
  ],
};

/** What retaining the carton answers: the butter's offers with their unit prices. */
export const CARTON_CHOSEN: OffersWithTheirUnitPrices = {
  offers: [
    {
      id: "30000000-0000-4000-8000-000000000002",
      supplier: {
        id: "10000000-0000-4000-8000-000000000001",
        name: "Grossiste exemple",
      },
      packSize: {
        value: {
          numerator: "10",
          denominator: "1",
        },
        unit: "kilogram",
      },
      packName: "carton",
      isPreferred: true,
      currentPrice: {
        date: "2026-10-20",
        amount: {
          numerator: "89",
          denominator: "1",
        },
      },
      unitPrice: {
        outcome: "priced",
        amount: {
          numerator: "89",
          denominator: "10",
        },
        per: {
          value: {
            numerator: "1",
            denominator: "1",
          },
          unit: "kilogram",
        },
        offerId: "30000000-0000-4000-8000-000000000002",
        priceDate: "2026-10-20",
      },
      details: {
        brand: null,
        range: null,
        label: null,
        link: null,
        note: null,
      },
      variantId: null,
      isPreferredInVariant: false,
    },
    {
      id: "30000000-0000-4000-8000-000000000001",
      supplier: {
        id: "10000000-0000-4000-8000-000000000002",
        name: "Laiterie exemple",
      },
      packSize: {
        value: {
          numerator: "1",
          denominator: "1",
        },
        unit: "kilogram",
      },
      packName: "plaque",
      isPreferred: false,
      currentPrice: {
        date: "2026-11-12",
        amount: {
          numerator: "47",
          denominator: "5",
        },
      },
      unitPrice: {
        outcome: "priced",
        amount: {
          numerator: "47",
          denominator: "5",
        },
        per: {
          value: {
            numerator: "1",
            denominator: "1",
          },
          unit: "kilogram",
        },
        offerId: "30000000-0000-4000-8000-000000000001",
        priceDate: "2026-11-12",
      },
      details: {
        brand: null,
        range: null,
        label: null,
        link: null,
        note: null,
      },
      variantId: null,
      isPreferredInVariant: false,
    },
  ],
};

/** The sidebar of the example data set. */
export const SIDEBAR_OF_THE_EXAMPLE: Sidebar = {
  venueName: null,
  recipes: {
    toLookAtShown: "2",
    categories: [
      {
        category: {
          id: "50000000-0000-4000-8000-000000000001",
          name: "Tartes et flans",
          colour: "gold",
          icon: "citrus",
        },
        countShown: "2",
      },
      {
        category: {
          id: "50000000-0000-4000-8000-000000000002",
          name: "Biscuits",
          colour: "amber",
          icon: "cookie",
        },
        countShown: "2",
      },
      {
        category: {
          id: "50000000-0000-4000-8000-000000000003",
          name: "Choux",
          colour: "copper",
          icon: "croissant",
        },
        countShown: "1",
      },
      {
        category: {
          id: "50000000-0000-4000-8000-000000000004",
          name: "Entremets",
          colour: "rose",
          icon: "cake-slice",
        },
        countShown: "1",
      },
      {
        category: {
          id: "50000000-0000-4000-8000-000000000006",
          name: "Boissons",
          colour: "green",
          icon: "tasse-the",
        },
        countShown: "4",
      },
      {
        category: {
          id: "50000000-0000-4000-8000-000000000005",
          name: "Bases",
          colour: "lavender",
          icon: "layers",
        },
        countShown: "4",
      },
    ],
  },
  purchasing: {
    articlesShown: "17",
    suppliersShown: "6",
    invoicesShown: "0",
  },
  profitability: {
    channelsShown: "4",
    appliancesShown: "5",
  },
  activity: { requestsShown: "0" },
  forecast: null,
};

/**
 * Answers the comparison of the butter's offers, for each offer asked (`null` for none, the
 * cheapest that is not the preferred one), with the prices of its two offers and the sidebar.
 */
export function answerTheComparison(
  page: Page,
  comparisons: readonly {
    readonly offerId: string | null;
    readonly answer: ShownOfferComparison;
  }[],
): void {
  for (const { offerId, answer } of comparisons) {
    answerCommand(page, {
      command: "compareOffersOfArticle",
      arguments: [BUTTER, offerId],
      answer,
    });
  }
  answerCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [CARTON],
    answer: PRICES_OF_THE_CARTON,
  });
  answerCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [PLAQUE],
    answer: PRICES_OF_THE_PLAQUE,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: SIDEBAR_OF_THE_EXAMPLE });
}
