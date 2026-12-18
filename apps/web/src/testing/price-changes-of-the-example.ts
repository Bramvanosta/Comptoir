import type { Page } from "@playwright/test";
import type {
  ArticleOnItsPage,
  ArticleUses,
  OffersWithTheirUnitPrices,
  PurchasePrice,
  RecipeOnItsPage,
  ShownArticles,
  ShownOffers,
  ShownPriceChange,
  ShownPurchasePrices,
} from "../api/bindings.ts";
import { type ArgumentsOf, answerCommand } from "./command-answers.ts";
import { BUTTER, CARTON, PLAQUE } from "./offer-comparison-of-the-example.ts";

// Examples: what the last change of a price did, on the fictional example data set as the core
// answers it on the set's today, 30 November 2026, labour included as a station that chose nothing
// reads it (CPT-15.9, CPT-15.2): the butter, the flour and the dark chocolate in the inspector of
// Articles, then the butter once a price of 11,00 € is added to its plaque on that day, or once its
// carton is retained. Dumped once from the commands' `_inner` functions on SQLite by tests not
// committed, for the exact requests the screens make; a space that never breaks before "€" and "%".

/** The identifier of the flour, Farine T55, whose preferred offer has one price. */
export const FLOUR: string = "20000000-0000-4000-8000-000000000003";

/** The identifier of the dark chocolate, Chocolat noir 64 %. */
export const DARK_CHOCOLATE: string = "20000000-0000-4000-8000-000000000007";

/** What the butter's last change, from 9,10 € to 9,40 € the plaque on 12 November, did. */
export const THE_BUTTERS_LAST_CHANGE: ShownPriceChange = {
  recipes: [
    {
      after: "3,74\u00a0€",
      before: "3,74\u00a0€",
      detail: "par pièce",
      name: "Tartelette citron meringuée",
      recipeId: "60000000-0000-4000-8000-000000000005",
    },
    {
      after: "0,96\u00a0€",
      before: "0,96\u00a0€",
      detail: "par pièce",
      name: "Cookie chocolat noisette",
      recipeId: "60000000-0000-4000-8000-000000000007",
    },
    {
      after: "0,71\u00a0€",
      before: "0,70\u00a0€",
      detail: "par pièce",
      name: "Financier noisette",
      recipeId: "60000000-0000-4000-8000-000000000008",
    },
    {
      after: "2,88\u00a0€",
      before: "2,86\u00a0€",
      detail: "par pièce",
      name: "Paris-brest individuel",
      recipeId: "60000000-0000-4000-8000-000000000009",
    },
    {
      after: "12,67\u00a0€",
      before: "12,55\u00a0€",
      detail: "par kg",
      name: "Pâte sucrée",
      recipeId: "60000000-0000-4000-8000-000000000002",
    },
    {
      after: "20,01\u00a0€",
      before: "19,92\u00a0€",
      detail: "par kg",
      name: "Crème citron",
      recipeId: "60000000-0000-4000-8000-000000000003",
    },
  ],
  recipesShown: "6 recettes",
  said: [
    "Tartelette citron meringuée passe de 23,0\u00a0% à 22,8\u00a0% sur Commande, sous l'objectif de 35\u00a0%.",
    "Tartelette citron meringuée passe de 12,1\u00a0% à 11,9\u00a0% sur Marché, sous l'objectif de 35\u00a0%.",
    "Paris-brest individuel passe de 31,5\u00a0% à 31,2\u00a0% sur Salon de thé, sous l'objectif de 40\u00a0%.",
    "Paris-brest individuel passe de 30,9\u00a0% à 30,6\u00a0% sur Commande, sous l'objectif de 35\u00a0%.",
  ],
  title: "Ce que la hausse a changé",
  tone: "warn",
};

/** What the butter's last change did once its plaque costs 11,00 € from 30 November. */
export const THE_BUTTERS_LAST_CHANGE_AT_ELEVEN: ShownPriceChange = {
  recipes: [
    {
      after: "3,79\u00a0€",
      before: "3,74\u00a0€",
      detail: "par pièce",
      name: "Tartelette citron meringuée",
      recipeId: "60000000-0000-4000-8000-000000000005",
    },
    {
      after: "0,98\u00a0€",
      before: "0,96\u00a0€",
      detail: "par pièce",
      name: "Cookie chocolat noisette",
      recipeId: "60000000-0000-4000-8000-000000000007",
    },
    {
      after: "0,73\u00a0€",
      before: "0,71\u00a0€",
      detail: "par pièce",
      name: "Financier noisette",
      recipeId: "60000000-0000-4000-8000-000000000008",
    },
    {
      after: "2,95\u00a0€",
      before: "2,88\u00a0€",
      detail: "par pièce",
      name: "Paris-brest individuel",
      recipeId: "60000000-0000-4000-8000-000000000009",
    },
    {
      after: "13,27\u00a0€",
      before: "12,67\u00a0€",
      detail: "par kg",
      name: "Pâte sucrée",
      recipeId: "60000000-0000-4000-8000-000000000002",
    },
    {
      after: "20,50\u00a0€",
      before: "20,01\u00a0€",
      detail: "par kg",
      name: "Crème citron",
      recipeId: "60000000-0000-4000-8000-000000000003",
    },
  ],
  recipesShown: "6 recettes",
  said: [
    "Tartelette citron meringuée passe de 40,3\u00a0% à 39,6\u00a0% sur Salon de thé, sous l'objectif de 40\u00a0%.",
    "Tartelette citron meringuée passe de 22,8\u00a0% à 21,9\u00a0% sur Commande, sous l'objectif de 35\u00a0%.",
    "Tartelette citron meringuée passe de 11,9\u00a0% à 11,0\u00a0% sur Marché, sous l'objectif de 35\u00a0%.",
    "Paris-brest individuel passe de 31,2\u00a0% à 29,5\u00a0% sur Salon de thé, sous l'objectif de 40\u00a0%.",
    "Paris-brest individuel passe de 30,6\u00a0% à 29,0\u00a0% sur Commande, sous l'objectif de 35\u00a0%.",
  ],
  title: "Ce que la hausse a changé",
  tone: "warn",
};

/** What the dark chocolate's last change did: the cookie, and the entremets, whose cost is incomplete. */
const THE_DARK_CHOCOLATES_LAST_CHANGE: ShownPriceChange = {
  recipes: [
    {
      after: "0,96\u00a0€",
      before: "0,95\u00a0€",
      detail: "par pièce",
      name: "Cookie chocolat noisette",
      recipeId: "60000000-0000-4000-8000-000000000007",
    },
    {
      after: "au moins 16,65\u00a0€",
      before: "au moins 16,21\u00a0€",
      detail: "au moins, par pièce",
      name: "Entremets framboise pistache",
      recipeId: "60000000-0000-4000-8000-000000000010",
    },
  ],
  recipesShown: "2 recettes",
  said: [],
  title: "Ce que la hausse a changé",
  tone: "warn",
};

/** The flour as its inspector reads it. */
const FLOUR_ON_ITS_PAGE: ArticleOnItsPage = {
  conversions: ["pieceWeight", "litreWeight"],
  icon: "farine",
  id: "20000000-0000-4000-8000-000000000003",
  litreWeight: null,
  name: "Farine T55",
  pieceWeight: null,
  referenceUnit: "kilogram",
  type: "ingredient",
  unit: "gram",
  variants: [],
};

/** The offers of the flour. */
const OFFERS_OF_THE_FLOUR: ShownOffers = {
  canBeCompared: false,
  todayShown: "30 nov. 2026",
  offers: [
    {
      currentPrice: "23,00\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: null,
      id: "30000000-0000-4000-8000-000000000003",
      isPreferred: true,
      isPreferredInVariant: false,
      pack: "sac de 25 kg",
      packName: "sac",
      packSizeHeld: {
        unit: "kilogram",
        value: "25",
      },
      packStartingASentence: "Sac de 25 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000003",
        name: "Minoterie exemple",
      },
      unitPrice: {
        amountShown: "0,92\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "0,92\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantId: null,
    },
  ],
  variants: [],
};

/** What uses the flour. */
const USES_OF_THE_FLOUR: ArticleUses = {
  recipesShown: "6 recettes",
  uses: [
    {
      id: "30000000-0000-4000-8000-000000000003",
      kind: "offer",
      name: "Minoterie exemple, sac, 25 kg",
    },
    {
      id: "60000000-0000-4000-8000-000000000007",
      kind: "recipe",
      name: "Cookie chocolat noisette",
    },
    {
      id: "60000000-0000-4000-8000-000000000001",
      kind: "recipe",
      name: "Crème pâtissière vanille",
    },
    {
      id: "60000000-0000-4000-8000-000000000010",
      kind: "recipe",
      name: "Entremets framboise pistache",
    },
    {
      id: "60000000-0000-4000-8000-000000000008",
      kind: "recipe",
      name: "Financier noisette",
    },
    {
      id: "60000000-0000-4000-8000-000000000009",
      kind: "recipe",
      name: "Paris-brest individuel",
    },
    {
      id: "60000000-0000-4000-8000-000000000002",
      kind: "recipe",
      name: "Pâte sucrée",
    },
  ],
};

/** The prices of the preferred offer of the flour. */
const PRICES_OF_THE_FLOUR: ShownPurchasePrices = {
  countShown: "1",
  drawnToday: 20787,
  marks: [
    {
      day: "15 nov.",
      drawnDay: 20772,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "nov.",
      monthOfTheYear: "nov. 2026",
    },
  ],
  per: "kg",
  prices: [
    {
      amount: "23,00\u00a0€",
      change: null,
      day: "3 nov. 2026",
      dayBeside: "3 nov.",
      dayOfTheYear: "3 nov.",
      drawnDay: 20760,
      drawnShown: 9200,
      id: "40000000-0000-4000-8000-000000000006",
      shown: "0,92\u00a0€",
      standing: "current",
      value: "23,00",
    },
  ],
  today: "2026-11-30",
  todayShown: "30 nov. 2026",
};

/** The chocolate as its inspector reads it. */
const DARK_CHOCOLATE_ON_ITS_PAGE: ArticleOnItsPage = {
  conversions: ["pieceWeight", "litreWeight"],
  icon: "chocolat",
  id: "20000000-0000-4000-8000-000000000007",
  litreWeight: null,
  name: "Chocolat noir 64 %",
  pieceWeight: null,
  referenceUnit: "kilogram",
  type: "ingredient",
  unit: "gram",
  variants: [],
};

/** The offers of the chocolate. */
const OFFERS_OF_THE_DARK_CHOCOLATE: ShownOffers = {
  canBeCompared: false,
  todayShown: "30 nov. 2026",
  offers: [
    {
      currentPrice: "74,00\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: null,
      id: "30000000-0000-4000-8000-000000000007",
      isPreferred: true,
      isPreferredInVariant: false,
      pack: "sac de 5 kg",
      packName: "sac",
      packSizeHeld: {
        unit: "kilogram",
        value: "5",
      },
      packStartingASentence: "Sac de 5 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000005",
        name: "Chocolatier exemple",
      },
      unitPrice: {
        amountShown: "14,80\u00a0€",
        daysOld: 59,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "14,80\u00a0€ / kg",
        since: "2 oct. 2026",
        sinceBeside: "2 oct.",
      },
      variantId: null,
    },
  ],
  variants: [],
};

/** What uses the chocolate. */
const USES_OF_THE_DARK_CHOCOLATE: ArticleUses = {
  recipesShown: "2 recettes",
  uses: [
    {
      id: "30000000-0000-4000-8000-000000000007",
      kind: "offer",
      name: "Chocolatier exemple, sac, 5 kg",
    },
    {
      id: "60000000-0000-4000-8000-000000000007",
      kind: "recipe",
      name: "Cookie chocolat noisette",
    },
    {
      id: "60000000-0000-4000-8000-000000000010",
      kind: "recipe",
      name: "Entremets framboise pistache",
    },
  ],
};

/** The prices of the preferred offer of the chocolate. */
const PRICES_OF_THE_DARK_CHOCOLATE: ShownPurchasePrices = {
  countShown: "2",
  drawnToday: 20787,
  marks: [
    {
      day: "15 sept.",
      drawnDay: 20711,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "sept.",
      monthOfTheYear: "sept. 2026",
    },
    {
      day: "1 oct.",
      drawnDay: 20727,
      drawnYear: 2026,
      isFirstOfAMonth: true,
      month: "oct.",
      monthOfTheYear: "oct. 2026",
    },
    {
      day: "15 oct.",
      drawnDay: 20741,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "oct.",
      monthOfTheYear: "oct. 2026",
    },
    {
      day: "1 nov.",
      drawnDay: 20758,
      drawnYear: 2026,
      isFirstOfAMonth: true,
      month: "nov.",
      monthOfTheYear: "nov. 2026",
    },
    {
      day: "15 nov.",
      drawnDay: 20772,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "nov.",
      monthOfTheYear: "nov. 2026",
    },
  ],
  per: "kg",
  prices: [
    {
      amount: "69,50\u00a0€",
      change: null,
      day: "4 sept. 2026",
      dayBeside: "4 sept.",
      dayOfTheYear: "4 sept.",
      drawnDay: 20700,
      drawnShown: 139000,
      id: "40000000-0000-4000-8000-000000000022",
      shown: "13,90\u00a0€",
      standing: "past",
      value: "69,50",
    },
    {
      amount: "74,00\u00a0€",
      change: {
        amount: "+0,90\u00a0€",
        percent: "+6,5\u00a0%",
        way: "more",
      },
      day: "2 oct. 2026",
      dayBeside: "2 oct.",
      dayOfTheYear: "2 oct.",
      drawnDay: 20728,
      drawnShown: 148000,
      id: "40000000-0000-4000-8000-000000000010",
      shown: "14,80\u00a0€",
      standing: "current",
      value: "74,00",
    },
  ],
  today: "2026-11-30",
  todayShown: "30 nov. 2026",
};

/** The recipes that use the flour or the dark chocolate and not the butter, as "Sert dans" reads each. */
const RECIPES_USING_THE_FLOUR_OR_THE_CHOCOLATE: readonly RecipeOnItsPage[] = [
  {
    batchShown: "1,8 kg",
    categoryId: "50000000-0000-4000-8000-000000000005",
    components: [
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000000101",
        ingredient: {
          icon: "egg",
          id: "20000000-0000-4000-8000-000000000005",
          name: "Oeufs entiers liquides",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "1\u202f400",
        },
        type: "ingredient",
        variant: null,
      },
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000000102",
        ingredient: {
          icon: "sucre",
          id: "20000000-0000-4000-8000-000000000004",
          name: "Sucre semoule",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "560",
        },
        type: "ingredient",
        variant: null,
      },
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000000103",
        ingredient: {
          icon: "farine",
          id: "20000000-0000-4000-8000-000000000003",
          name: "Farine T55",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "200",
        },
        type: "ingredient",
        variant: null,
      },
    ],
    componentsShown: "3",
    icon: "creme",
    id: "60000000-0000-4000-8000-000000000001",
    name: "Crème pâtissière vanille",
    stepTotals: "25 min de travail",
    steps: [
      {
        appliance: null,
        id: "80000000-0000-4000-8000-000000000101",
        number: "1",
        restingTime: null,
        text: "Blanchir les oeufs avec le sucre, puis ajouter la farine tamisée.",
        workingTime: {
          shown: "10 min",
          value: "10",
        },
      },
      {
        appliance: null,
        id: "80000000-0000-4000-8000-000000000102",
        number: "2",
        restingTime: null,
        text: "Cuire en fouettant sans arrêt jusqu'à ébullition, puis une minute de plus.",
        workingTime: {
          shown: "10 min",
          value: "10",
        },
      },
      {
        appliance: null,
        id: "80000000-0000-4000-8000-000000000103",
        number: "3",
        restingTime: null,
        text: "Débarrasser, filmer au contact et refroidir rapidement.",
        workingTime: {
          shown: "5 min",
          value: "5",
        },
      },
    ],
    yieldNoun: null,
    yieldUnit: "kilogram",
    yieldValue: "1,8",
  },
  {
    batchShown: "2 entremets",
    categoryId: "50000000-0000-4000-8000-000000000004",
    components: [
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000001001",
        ingredient: {
          icon: "chocolat",
          id: "20000000-0000-4000-8000-000000000007",
          name: "Chocolat noir 64 %",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "980",
        },
        type: "ingredient",
        variant: null,
      },
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000001002",
        ingredient: {
          icon: "sucre",
          id: "20000000-0000-4000-8000-000000000004",
          name: "Sucre semoule",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "320",
        },
        type: "ingredient",
        variant: null,
      },
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000001003",
        ingredient: {
          icon: "farine",
          id: "20000000-0000-4000-8000-000000000003",
          name: "Farine T55",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "200",
        },
        type: "ingredient",
        variant: null,
      },
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000001004",
        ingredient: {
          icon: "egg",
          id: "20000000-0000-4000-8000-000000000005",
          name: "Oeufs entiers liquides",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "800",
        },
        type: "ingredient",
        variant: null,
      },
      {
        canNudgeDown: true,
        id: "70000000-0000-4000-8000-000000001005",
        ingredient: {
          icon: "framboise",
          id: "20000000-0000-4000-8000-000000000010",
          name: "Purée de framboise",
          unit: "gram",
        },
        kind: "ingredient",
        lossValue: null,
        note: null,
        offerId: null,
        onDemandShown: null,
        quantity: {
          unit: "gram",
          unitShown: "g",
          value: "400",
        },
        type: "ingredient",
        variant: null,
      },
    ],
    componentsShown: "5",
    icon: "entremets",
    id: "60000000-0000-4000-8000-000000000010",
    name: "Entremets framboise pistache",
    stepTotals: "30 min de travail, 35 min de Four à sole",
    steps: [
      {
        appliance: null,
        id: "80000000-0000-4000-8000-000000001001",
        number: "1",
        restingTime: null,
        text: "Mixer la purée de framboise avec le sucre, chauffer à 40 °C et incorporer la gélatine.",
        workingTime: {
          shown: "15 min",
          value: "15",
        },
      },
      {
        appliance: null,
        id: "80000000-0000-4000-8000-000000001002",
        number: "2",
        restingTime: null,
        text: "Monter les oeufs avec le sucre, puis incorporer la farine et le chocolat fondu.",
        workingTime: {
          shown: "15 min",
          value: "15",
        },
      },
      {
        appliance: {
          name: "Four à sole",
          time: {
            shown: "35 min",
            value: "35",
          },
        },
        id: "80000000-0000-4000-8000-000000001003",
        number: "3",
        restingTime: null,
        text: "Cuire le biscuit au four à sole, 35 min à 170 °C.",
        workingTime: null,
      },
    ],
    yieldNoun: "entremets",
    yieldUnit: "piece",
    yieldValue: "2",
  },
];

/** The price of 11,00 € added to the plaque on 30 November, as the core answers it. */
const ELEVEN_EUROS_ADDED: PurchasePrice = {
  amount: {
    denominator: "1",
    numerator: "11",
  },
  date: "2026-11-30",
  id: "01a2699d-bf32-77d5-8acb-6b4fc151056a",
  offerId: "30000000-0000-4000-8000-000000000001",
};

/** The plaque's prices once 11,00 € is added. */
const PRICES_OF_THE_PLAQUE_AT_ELEVEN: ShownPurchasePrices = {
  countShown: "4",
  drawnToday: 20787,
  marks: [
    {
      day: "15 sept.",
      drawnDay: 20711,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "sept.",
      monthOfTheYear: "sept. 2026",
    },
    {
      day: "1 oct.",
      drawnDay: 20727,
      drawnYear: 2026,
      isFirstOfAMonth: true,
      month: "oct.",
      monthOfTheYear: "oct. 2026",
    },
    {
      day: "15 oct.",
      drawnDay: 20741,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "oct.",
      monthOfTheYear: "oct. 2026",
    },
    {
      day: "1 nov.",
      drawnDay: 20758,
      drawnYear: 2026,
      isFirstOfAMonth: true,
      month: "nov.",
      monthOfTheYear: "nov. 2026",
    },
    {
      day: "15 nov.",
      drawnDay: 20772,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "nov.",
      monthOfTheYear: "nov. 2026",
    },
  ],
  per: "kg",
  prices: [
    {
      amount: "8,95\u00a0€",
      change: null,
      day: "4 sept. 2026",
      dayBeside: "4 sept.",
      dayOfTheYear: "4 sept.",
      drawnDay: 20700,
      drawnShown: 89500,
      id: "40000000-0000-4000-8000-000000000001",
      shown: "8,95\u00a0€",
      standing: "past",
      value: "8,95",
    },
    {
      amount: "9,10\u00a0€",
      change: {
        amount: "+0,15\u00a0€",
        percent: "+1,7\u00a0%",
        way: "more",
      },
      day: "2 oct. 2026",
      dayBeside: "2 oct.",
      dayOfTheYear: "2 oct.",
      drawnDay: 20728,
      drawnShown: 91000,
      id: "40000000-0000-4000-8000-000000000002",
      shown: "9,10\u00a0€",
      standing: "past",
      value: "9,10",
    },
    {
      amount: "9,40\u00a0€",
      change: {
        amount: "+0,30\u00a0€",
        percent: "+3,3\u00a0%",
        way: "more",
      },
      day: "12 nov. 2026",
      dayBeside: "12 nov.",
      dayOfTheYear: "12 nov.",
      drawnDay: 20769,
      drawnShown: 94000,
      id: "40000000-0000-4000-8000-000000000003",
      shown: "9,40\u00a0€",
      standing: "past",
      value: "9,40",
    },
    {
      amount: "11,00\u00a0€",
      change: {
        amount: "+1,60\u00a0€",
        percent: "+17,0\u00a0%",
        way: "more",
      },
      day: "30 nov. 2026",
      dayBeside: "30 nov.",
      dayOfTheYear: "30 nov.",
      drawnDay: 20787,
      drawnShown: 110000,
      id: "01a2699d-bf32-77d5-8acb-6b4fc151056a",
      shown: "11,00\u00a0€",
      standing: "current",
      value: "11,00",
    },
  ],
  today: "2026-11-30",
  todayShown: "30 nov. 2026",
};

/** The butter's offers once its plaque costs 11,00 €. */
const OFFERS_OF_THE_BUTTER_AT_ELEVEN: ShownOffers = {
  canBeCompared: true,
  todayShown: "30 nov. 2026",
  offers: [
    {
      currentPrice: "11,00\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: null,
      id: "30000000-0000-4000-8000-000000000001",
      isPreferred: true,
      isPreferredInVariant: false,
      pack: "plaque de 1 kg",
      packName: "plaque",
      packSizeHeld: {
        unit: "kilogram",
        value: "1",
      },
      packStartingASentence: "Plaque de 1 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000002",
        name: "Laiterie exemple",
      },
      unitPrice: {
        amountShown: "11,00\u00a0€",
        daysOld: 0,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "11,00\u00a0€ / kg",
        since: "30 nov. 2026",
        sinceBeside: "30 nov.",
      },
      variantId: null,
    },
    {
      currentPrice: "89,00\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: {
        amount: "2,10\u00a0€",
        per: "par kg",
        percent: "19,1",
        way: "less",
      },
      id: "30000000-0000-4000-8000-000000000002",
      isPreferred: false,
      isPreferredInVariant: false,
      pack: "carton de 10 kg",
      packName: "carton",
      packSizeHeld: {
        unit: "kilogram",
        value: "10",
      },
      packStartingASentence: "Carton de 10 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000001",
        name: "Grossiste exemple",
      },
      unitPrice: {
        amountShown: "8,90\u00a0€",
        daysOld: 41,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "8,90\u00a0€ / kg",
        since: "20 oct. 2026",
        sinceBeside: "20 oct.",
      },
      variantId: null,
    },
  ],
  variants: [],
};

/** Articles once the butter's plaque costs 11,00 €. */
const ARTICLES_AT_ELEVEN: ShownArticles = {
  articles: [
    {
      icon: "framboise",
      id: "20000000-0000-4000-8000-000000000010",
      name: "Purée de framboise",
      offerCount: 0,
      offersShown: "0 offre",
      preferredOffer: null,
      type: "ingredient",
      unitPrice: {
        outcome: "not_priced",
        reason: "no_offer",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "beurre",
      id: "20000000-0000-4000-8000-000000000002",
      name: "Beurre doux 82 %",
      offerCount: 2,
      offersShown: "2 offres",
      preferredOffer: {
        packName: "plaque",
        packSize: "1 kg",
        supplierName: "Laiterie exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "11,00\u00a0€",
        daysOld: 0,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "11,00\u00a0€ / kg",
        since: "30 nov. 2026",
        sinceBeside: "30 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "boite",
      id: "20000000-0000-4000-8000-000000000008",
      name: "Boîte à tartelette",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "lot",
        packSize: "100 pièces",
        supplierName: "Emballages exemple",
        variantName: null,
      },
      type: "packaging",
      unitPrice: {
        amountShown: "0,28\u00a0€",
        daysOld: 83,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "0,28\u00a0€ / pièce",
        since: "8 sept. 2026",
        sinceBeside: "8 sept.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "coffee",
      id: "20000000-0000-4000-8000-000000000015",
      name: "Café en grains",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sachet",
        packSize: "1 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "25,00\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "25,00\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "chocolat",
      id: "20000000-0000-4000-8000-000000000016",
      name: "Chocolat en poudre",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "1 kg",
        supplierName: "Chocolatier exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "16,24\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "16,24\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "chocolat",
      id: "20000000-0000-4000-8000-000000000007",
      name: "Chocolat noir 64 %",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "5 kg",
        supplierName: "Chocolatier exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "14,80\u00a0€",
        daysOld: 59,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "14,80\u00a0€ / kg",
        since: "2 oct. 2026",
        sinceBeside: "2 oct.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "citron",
      id: "20000000-0000-4000-8000-000000000006",
      name: "Citron jaune",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "cagette",
        packSize: "5 kg",
        supplierName: "Primeur exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "3,20\u00a0€",
        daysOld: 13,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "3,20\u00a0€ / kg",
        since: "17 nov. 2026",
        sinceBeside: "17 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "citron",
      id: "20000000-0000-4000-8000-000000000001",
      name: "Citron vert",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "filet",
        packSize: "1 kg",
        supplierName: "Primeur exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "2,00\u00a0€",
        daysOld: 13,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "2,00\u00a0€ / kg",
        since: "17 nov. 2026",
        sinceBeside: "17 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "farine",
      id: "20000000-0000-4000-8000-000000000003",
      name: "Farine T55",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "25 kg",
        supplierName: "Minoterie exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "0,92\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "0,92\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "gobelet",
      id: "20000000-0000-4000-8000-000000000014",
      name: "Gobelet à emporter",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "lot",
        packSize: "100 pièces",
        supplierName: "Emballages exemple",
        variantName: null,
      },
      type: "packaging",
      unitPrice: {
        amountShown: "0,12\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "0,12\u00a0€ / pièce",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "milk",
      id: "20000000-0000-4000-8000-000000000013",
      name: "Lait entier",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "brique",
        packSize: "1 l",
        supplierName: "Laiterie exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "1,00\u00a0€",
        daysOld: 13,
        outcome: "priced",
        referenceUnitShown: "l",
        shown: "1,00\u00a0€ / l",
        since: "17 nov. 2026",
        sinceBeside: "17 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "limonade",
      id: "20000000-0000-4000-8000-000000000012",
      name: "Limonade 33 cl",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "pack",
        packSize: "24 pièces",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "resold_as_it_is",
      unitPrice: {
        amountShown: "1,10\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "1,10\u00a0€ / pièce",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "egg",
      id: "20000000-0000-4000-8000-000000000005",
      name: "Oeufs entiers liquides",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "bidon",
        packSize: "2 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "4,60\u00a0€",
        daysOld: 41,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "4,60\u00a0€ / kg",
        since: "20 oct. 2026",
        sinceBeside: "20 oct.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "shopping-bag",
      id: "20000000-0000-4000-8000-000000000011",
      name: "Sachet kraft",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "lot",
        packSize: "500 pièces",
        supplierName: "Emballages exemple",
        variantName: null,
      },
      type: "packaging",
      unitPrice: {
        amountShown: "0,05\u00a0€",
        daysOld: 83,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "0,05\u00a0€ / pièce",
        since: "8 sept. 2026",
        sinceBeside: "8 sept.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "sucre",
      id: "20000000-0000-4000-8000-000000000004",
      name: "Sucre semoule",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "10 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "1,35\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "1,35\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "the",
      id: "20000000-0000-4000-8000-000000000017",
      name: "Thé matcha",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "boîte",
        packSize: "100 g",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "130,00\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "130,00\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "the",
      id: "20000000-0000-4000-8000-000000000009",
      name: "Thé vert en vrac",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sachet",
        packSize: "1 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "resold_as_it_is",
      unitPrice: {
        amountShown: "38,00\u00a0€",
        daysOld: 83,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "38,00\u00a0€ / kg",
        since: "8 sept. 2026",
        sinceBeside: "8 sept.",
      },
      variantCount: 0,
      variantsShown: null,
    },
  ],
  count: 17,
  countShown: "17 articles",
  daysOldOfEveryPrice: [0, 83, 27, 27, 59, 13, 13, 27, 27, 13, 27, 41, 83, 27, 27, 83],
  keptShown: "17 articles",
  withoutPriceShown: "1",
};

/**
 * Answers the inspectors of the flour and of the dark chocolate from now on, each with what uses
 * it, the prices of its preferred offer and what its last change did, as Articles reads them; with
 * `answerTheArticlesOfTheExample`, which answers the list, the recipes that use the butter and the
 * categories.
 */
export function answerTheFlourAndTheDarkChocolate(page: Page): void {
  for (const [id, article, offers, uses, offer, prices] of [
    [
      FLOUR,
      FLOUR_ON_ITS_PAGE,
      OFFERS_OF_THE_FLOUR,
      USES_OF_THE_FLOUR,
      "30000000-0000-4000-8000-000000000003",
      PRICES_OF_THE_FLOUR,
    ],
    [
      DARK_CHOCOLATE,
      DARK_CHOCOLATE_ON_ITS_PAGE,
      OFFERS_OF_THE_DARK_CHOCOLATE,
      USES_OF_THE_DARK_CHOCOLATE,
      "30000000-0000-4000-8000-000000000007",
      PRICES_OF_THE_DARK_CHOCOLATE,
    ],
  ] as const) {
    answerCommand(page, { command: "readArticle", arguments: [id], answer: article });
    answerCommand(page, { command: "listOffersOfArticle", arguments: [id], answer: offers });
    answerCommand(page, { command: "readArticleUses", arguments: [id], answer: uses });
    answerCommand(page, {
      command: "listPurchasePricesOfOffer",
      arguments: [offer],
      answer: prices,
    });
  }
  answerCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [FLOUR],
    answer: null,
  });
  answerCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [DARK_CHOCOLATE],
    answer: THE_DARK_CHOCOLATES_LAST_CHANGE,
  });
  for (const recipe of RECIPES_USING_THE_FLOUR_OR_THE_CHOCOLATE) {
    answerCommand(page, { command: "readRecipe", arguments: [recipe.id], answer: recipe });
  }
}

/**
 * Answers from now on what the core answers once a price of 11,00 € is saved on the plaque on 30
 * November from the inspector: the price added, the plaque's prices, the butter's offers, Articles
 * and what the butter's last change did; returns the calls of the addition.
 */
export function answerElevenEurosOnThePlaque(
  page: Page,
): readonly ArgumentsOf<"addPurchasePrice">[] {
  answerCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [PLAQUE],
    answer: PRICES_OF_THE_PLAQUE_AT_ELEVEN,
  });
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER],
    answer: OFFERS_OF_THE_BUTTER_AT_ELEVEN,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_AT_ELEVEN,
  });
  answerCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [BUTTER],
    answer: THE_BUTTERS_LAST_CHANGE_AT_ELEVEN,
  });
  return answerCommand(page, {
    command: "addPurchasePrice",
    arguments: [PLAQUE, { date: "30 nov. 2026", amount: "11,00" }],
    answer: ELEVEN_EUROS_ADDED,
  });
}

/** What retaining the carton from the butter's inspector answers: its offers with their unit prices. */
const CARTON_RETAINED_FROM_THE_INSPECTOR: OffersWithTheirUnitPrices = {
  offers: [
    {
      currentPrice: {
        amount: {
          denominator: "1",
          numerator: "89",
        },
        date: "2026-10-20",
      },
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      id: "30000000-0000-4000-8000-000000000002",
      isPreferred: true,
      isPreferredInVariant: false,
      packName: "carton",
      packSize: {
        unit: "kilogram",
        value: {
          denominator: "1",
          numerator: "10",
        },
      },
      supplier: {
        id: "10000000-0000-4000-8000-000000000001",
        name: "Grossiste exemple",
      },
      unitPrice: {
        amount: {
          denominator: "10",
          numerator: "89",
        },
        offerId: "30000000-0000-4000-8000-000000000002",
        outcome: "priced",
        per: {
          unit: "kilogram",
          value: {
            denominator: "1",
            numerator: "1",
          },
        },
        priceDate: "2026-10-20",
      },
      variantId: null,
    },
    {
      currentPrice: {
        amount: {
          denominator: "5",
          numerator: "47",
        },
        date: "2026-11-12",
      },
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      id: "30000000-0000-4000-8000-000000000001",
      isPreferred: false,
      isPreferredInVariant: false,
      packName: "plaque",
      packSize: {
        unit: "kilogram",
        value: {
          denominator: "1",
          numerator: "1",
        },
      },
      supplier: {
        id: "10000000-0000-4000-8000-000000000002",
        name: "Laiterie exemple",
      },
      unitPrice: {
        amount: {
          denominator: "5",
          numerator: "47",
        },
        offerId: "30000000-0000-4000-8000-000000000001",
        outcome: "priced",
        per: {
          unit: "kilogram",
          value: {
            denominator: "1",
            numerator: "1",
          },
        },
        priceDate: "2026-11-12",
      },
      variantId: null,
    },
  ],
};

/** The butter's offers once the carton is retained. */
const OFFERS_OF_THE_BUTTER_THE_CARTON_RETAINED: ShownOffers = {
  canBeCompared: true,
  todayShown: "30 nov. 2026",
  offers: [
    {
      currentPrice: "89,00\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: null,
      id: "30000000-0000-4000-8000-000000000002",
      isPreferred: true,
      isPreferredInVariant: false,
      pack: "carton de 10 kg",
      packName: "carton",
      packSizeHeld: {
        unit: "kilogram",
        value: "10",
      },
      packStartingASentence: "Carton de 10 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000001",
        name: "Grossiste exemple",
      },
      unitPrice: {
        amountShown: "8,90\u00a0€",
        daysOld: 41,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "8,90\u00a0€ / kg",
        since: "20 oct. 2026",
        sinceBeside: "20 oct.",
      },
      variantId: null,
    },
    {
      currentPrice: "9,40\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: {
        amount: "0,50\u00a0€",
        per: "par kg",
        percent: "5,6",
        way: "more",
      },
      id: "30000000-0000-4000-8000-000000000001",
      isPreferred: false,
      isPreferredInVariant: false,
      pack: "plaque de 1 kg",
      packName: "plaque",
      packSizeHeld: {
        unit: "kilogram",
        value: "1",
      },
      packStartingASentence: "Plaque de 1 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000002",
        name: "Laiterie exemple",
      },
      unitPrice: {
        amountShown: "9,40\u00a0€",
        daysOld: 18,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "9,40\u00a0€ / kg",
        since: "12 nov. 2026",
        sinceBeside: "12 nov.",
      },
      variantId: null,
    },
  ],
  variants: [],
};

/** The carton's prices, as the inspector reads those of the preferred offer. */
const PRICES_OF_THE_RETAINED_CARTON: ShownPurchasePrices = {
  countShown: "2",
  drawnToday: 20787,
  marks: [
    {
      day: "1 nov.",
      drawnDay: 20758,
      drawnYear: 2026,
      isFirstOfAMonth: true,
      month: "nov.",
      monthOfTheYear: "nov. 2026",
    },
    {
      day: "15 nov.",
      drawnDay: 20772,
      drawnYear: 2026,
      isFirstOfAMonth: false,
      month: "nov.",
      monthOfTheYear: "nov. 2026",
    },
  ],
  per: "kg",
  prices: [
    {
      amount: "89,00\u00a0€",
      change: null,
      day: "20 oct. 2026",
      dayBeside: "20 oct.",
      dayOfTheYear: "20 oct.",
      drawnDay: 20746,
      drawnShown: 89000,
      id: "40000000-0000-4000-8000-000000000004",
      shown: "8,90\u00a0€",
      standing: "current",
      value: "89,00",
    },
    {
      amount: "91,00\u00a0€",
      change: {
        amount: "+0,20\u00a0€",
        percent: "+2,2\u00a0%",
        way: "more",
      },
      day: "1 déc. 2026",
      dayBeside: "1 déc.",
      dayOfTheYear: "1 déc.",
      drawnDay: 20788,
      drawnShown: 91000,
      id: "40000000-0000-4000-8000-000000000005",
      shown: "9,10\u00a0€",
      standing: "waiting",
      value: "91,00",
    },
  ],
  today: "2026-11-30",
  todayShown: "30 nov. 2026",
};

/** Articles once the carton is retained. */
const ARTICLES_THE_CARTON_RETAINED: ShownArticles = {
  articles: [
    {
      icon: "framboise",
      id: "20000000-0000-4000-8000-000000000010",
      name: "Purée de framboise",
      offerCount: 0,
      offersShown: "0 offre",
      preferredOffer: null,
      type: "ingredient",
      unitPrice: {
        outcome: "not_priced",
        reason: "no_offer",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "beurre",
      id: "20000000-0000-4000-8000-000000000002",
      name: "Beurre doux 82 %",
      offerCount: 2,
      offersShown: "2 offres",
      preferredOffer: {
        packName: "carton",
        packSize: "10 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "8,90\u00a0€",
        daysOld: 41,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "8,90\u00a0€ / kg",
        since: "20 oct. 2026",
        sinceBeside: "20 oct.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "boite",
      id: "20000000-0000-4000-8000-000000000008",
      name: "Boîte à tartelette",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "lot",
        packSize: "100 pièces",
        supplierName: "Emballages exemple",
        variantName: null,
      },
      type: "packaging",
      unitPrice: {
        amountShown: "0,28\u00a0€",
        daysOld: 83,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "0,28\u00a0€ / pièce",
        since: "8 sept. 2026",
        sinceBeside: "8 sept.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "coffee",
      id: "20000000-0000-4000-8000-000000000015",
      name: "Café en grains",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sachet",
        packSize: "1 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "25,00\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "25,00\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "chocolat",
      id: "20000000-0000-4000-8000-000000000016",
      name: "Chocolat en poudre",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "1 kg",
        supplierName: "Chocolatier exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "16,24\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "16,24\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "chocolat",
      id: "20000000-0000-4000-8000-000000000007",
      name: "Chocolat noir 64 %",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "5 kg",
        supplierName: "Chocolatier exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "14,80\u00a0€",
        daysOld: 59,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "14,80\u00a0€ / kg",
        since: "2 oct. 2026",
        sinceBeside: "2 oct.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "citron",
      id: "20000000-0000-4000-8000-000000000006",
      name: "Citron jaune",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "cagette",
        packSize: "5 kg",
        supplierName: "Primeur exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "3,20\u00a0€",
        daysOld: 13,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "3,20\u00a0€ / kg",
        since: "17 nov. 2026",
        sinceBeside: "17 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "citron",
      id: "20000000-0000-4000-8000-000000000001",
      name: "Citron vert",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "filet",
        packSize: "1 kg",
        supplierName: "Primeur exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "2,00\u00a0€",
        daysOld: 13,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "2,00\u00a0€ / kg",
        since: "17 nov. 2026",
        sinceBeside: "17 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "farine",
      id: "20000000-0000-4000-8000-000000000003",
      name: "Farine T55",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "25 kg",
        supplierName: "Minoterie exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "0,92\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "0,92\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "gobelet",
      id: "20000000-0000-4000-8000-000000000014",
      name: "Gobelet à emporter",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "lot",
        packSize: "100 pièces",
        supplierName: "Emballages exemple",
        variantName: null,
      },
      type: "packaging",
      unitPrice: {
        amountShown: "0,12\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "0,12\u00a0€ / pièce",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "milk",
      id: "20000000-0000-4000-8000-000000000013",
      name: "Lait entier",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "brique",
        packSize: "1 l",
        supplierName: "Laiterie exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "1,00\u00a0€",
        daysOld: 13,
        outcome: "priced",
        referenceUnitShown: "l",
        shown: "1,00\u00a0€ / l",
        since: "17 nov. 2026",
        sinceBeside: "17 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "limonade",
      id: "20000000-0000-4000-8000-000000000012",
      name: "Limonade 33 cl",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "pack",
        packSize: "24 pièces",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "resold_as_it_is",
      unitPrice: {
        amountShown: "1,10\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "1,10\u00a0€ / pièce",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "egg",
      id: "20000000-0000-4000-8000-000000000005",
      name: "Oeufs entiers liquides",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "bidon",
        packSize: "2 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "4,60\u00a0€",
        daysOld: 41,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "4,60\u00a0€ / kg",
        since: "20 oct. 2026",
        sinceBeside: "20 oct.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "shopping-bag",
      id: "20000000-0000-4000-8000-000000000011",
      name: "Sachet kraft",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "lot",
        packSize: "500 pièces",
        supplierName: "Emballages exemple",
        variantName: null,
      },
      type: "packaging",
      unitPrice: {
        amountShown: "0,05\u00a0€",
        daysOld: 83,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "0,05\u00a0€ / pièce",
        since: "8 sept. 2026",
        sinceBeside: "8 sept.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "sucre",
      id: "20000000-0000-4000-8000-000000000004",
      name: "Sucre semoule",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sac",
        packSize: "10 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "1,35\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "1,35\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "the",
      id: "20000000-0000-4000-8000-000000000017",
      name: "Thé matcha",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "boîte",
        packSize: "100 g",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "ingredient",
      unitPrice: {
        amountShown: "130,00\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "130,00\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
      },
      variantCount: 0,
      variantsShown: null,
    },
    {
      icon: "the",
      id: "20000000-0000-4000-8000-000000000009",
      name: "Thé vert en vrac",
      offerCount: 1,
      offersShown: "1 offre",
      preferredOffer: {
        packName: "sachet",
        packSize: "1 kg",
        supplierName: "Grossiste exemple",
        variantName: null,
      },
      type: "resold_as_it_is",
      unitPrice: {
        amountShown: "38,00\u00a0€",
        daysOld: 83,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "38,00\u00a0€ / kg",
        since: "8 sept. 2026",
        sinceBeside: "8 sept.",
      },
      variantCount: 0,
      variantsShown: null,
    },
  ],
  count: 17,
  countShown: "17 articles",
  daysOldOfEveryPrice: [41, 83, 27, 27, 59, 13, 13, 27, 27, 13, 27, 41, 83, 27, 27, 83],
  keptShown: "17 articles",
  withoutPriceShown: "1",
};

/**
 * Answers from now on what the core answers once the carton is retained from the butter's
 * inspector: the choice, the butter's offers, the carton's prices, Articles, and the butter's last
 * change, `null` since the carton has one price up to the set's today; returns the calls of the
 * choice.
 */
export function answerTheCartonRetained(
  page: Page,
): readonly ArgumentsOf<"choosePreferredOffer">[] {
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER],
    answer: OFFERS_OF_THE_BUTTER_THE_CARTON_RETAINED,
  });
  answerCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [CARTON],
    answer: PRICES_OF_THE_RETAINED_CARTON,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_THE_CARTON_RETAINED,
  });
  answerCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [BUTTER],
    answer: null,
  });
  return answerCommand(page, {
    command: "choosePreferredOffer",
    arguments: [BUTTER, { offerId: CARTON }],
    answer: CARTON_RETAINED_FROM_THE_INSPECTOR,
  });
}
