import type { ArticleFacts, ArticleFactsForm } from "../api/bindings.ts";
import type { ArticleHeld } from "./article-page-answered.ts";

// Examples: six articles of the fictional example data set as the inspector of Articles reads them
// on the set's today, 30 November 2026 (CPT-26.3): the page of each with its facts for the label,
// its offers, the prices of its preferred offer, and what uses it. Dumped once from the core on
// SQLite by a test not committed; a space that never breaks before "€" and "%".

/**
 * What the sheet "Modifier" offers, the same for every article: the fourteen, the six cereals, the
 * eight nuts and the four sources, in their order.
 */
const CHOICES: Pick<ArticleFactsForm, "allergenChoices" | "cerealChoices" | "nutChoices"> = {
  allergenChoices: [
    {
      icon: "wheat",
      key: "gluten",
      name: "Gluten",
    },
    {
      icon: "shrimp",
      key: "crustaceans",
      name: "Crustacés",
    },
    {
      icon: "egg",
      key: "eggs",
      name: "Œufs",
    },
    {
      icon: "fish",
      key: "fish",
      name: "Poissons",
    },
    {
      icon: "arachide",
      key: "peanuts",
      name: "Arachides",
    },
    {
      icon: "bean",
      key: "soybeans",
      name: "Soja",
    },
    {
      icon: "milk",
      key: "milk",
      name: "Lait",
    },
    {
      icon: "nut",
      key: "nuts",
      name: "Fruits à coque",
    },
    {
      icon: "celeri",
      key: "celery",
      name: "Céleri",
    },
    {
      icon: "moutarde",
      key: "mustard",
      name: "Moutarde",
    },
    {
      icon: "sesame",
      key: "sesame",
      name: "Sésame",
    },
    {
      icon: "sulfites",
      key: "sulphites",
      name: "Sulfites",
    },
    {
      icon: "lupin",
      key: "lupin",
      name: "Lupin",
    },
    {
      icon: "shell",
      key: "molluscs",
      name: "Mollusques",
    },
  ],
  cerealChoices: [
    {
      key: "wheat",
      name: "Blé",
    },
    {
      key: "rye",
      name: "Seigle",
    },
    {
      key: "barley",
      name: "Orge",
    },
    {
      key: "oats",
      name: "Avoine",
    },
    {
      key: "spelt",
      name: "Épeautre",
    },
    {
      key: "kamut",
      name: "Kamut",
    },
  ],
  nutChoices: [
    {
      key: "almonds",
      name: "Amandes",
    },
    {
      key: "hazelnuts",
      name: "Noisettes",
    },
    {
      key: "walnuts",
      name: "Noix",
    },
    {
      key: "cashews",
      name: "Noix de cajou",
    },
    {
      key: "pecans",
      name: "Noix de pécan",
    },
    {
      key: "brazil_nuts",
      name: "Noix du Brésil",
    },
    {
      key: "pistachios",
      name: "Pistaches",
    },
    {
      key: "macadamia",
      name: "Noix de macadamia",
    },
  ],
};

/**
 * The four sources of "D'après" of an article, a supplier's label or sheet naming its preferred
 * offer, the values keeping it the day they are saved (CPT-26.4).
 */
export function sourcesNaming(offer: string | null): ArticleFactsForm["sourceChoices"] {
  const detail = offer === null ? null : `${offer}, l'offre retenue le jour de l'enregistrement`;
  return [
    { key: "supplier_label", name: "Étiquette du fournisseur", detail },
    { key: "supplier_sheet", name: "Fiche technique du fournisseur", detail },
    { key: "reference_table", name: "Table de référence", detail: null },
    { key: "estimated", name: "Estimé", detail: null },
  ];
}

/** The facts of the beurre doux 82 %. */
export const FACTS_OF_THE_BUTTER: ArticleFacts = {
  allergens: {
    contained: [
      {
        icon: "milk",
        key: "milk",
        shown: "Lait",
      },
    ],
    countShown: "1 sur 14",
    noneShown: null,
    state: "typed",
    traces: [],
  },
  values: {
    lines: [
      {
        detail: null,
        label: "Énergie",
        value: "745 kcal",
      },
      {
        detail: "dont saturées 52 g",
        label: "Matières grasses",
        value: "82 g",
      },
      {
        detail: "dont sucres 0,7 g",
        label: "Glucides",
        value: "0,7 g",
      },
      {
        detail: null,
        label: "Protéines",
        value: "0,7 g",
      },
      {
        detail: null,
        label: "Sel",
        value: "0,02 g",
      },
    ],
    source: {
      day: "30 nov. 2026",
      detail: "Laiterie exemple, plaque de 1 kg",
      source: "Étiquette du fournisseur",
    },
    state: "typed",
  },
  form: {
    ...CHOICES,
    sourceChoices: sourcesNaming("Laiterie exemple, plaque de 1 kg"),
    allergens: ["milk"],
    cereals: [],
    labelName: "*beurre*",
    labelNamePlaceholder: "Beurre doux 82 %",
    nutKinds: [],
    traces: [],
    values: {
      carbohydrate: "0,7",
      energy: "745",
      fat: "82",
      protein: "0,7",
      salt: "0,02",
      saturates: "52",
      sugars: "0,7",
    },
    valuesSource: "supplier_label",
  },
};

/** The facts of the chocolat noir 64 %. */
export const FACTS_OF_THE_CHOCOLATE: ArticleFacts = {
  allergens: {
    contained: [
      {
        icon: "bean",
        key: "soybeans",
        shown: "Soja",
      },
      {
        icon: "milk",
        key: "milk",
        shown: "Lait",
      },
    ],
    countShown: "2 sur 14",
    noneShown: null,
    state: "typed",
    traces: [
      {
        icon: "nut",
        key: "nuts",
        shown: "traces de fruits à coque",
      },
    ],
  },
  values: {
    lines: [
      {
        detail: null,
        label: "Énergie",
        value: "565 kcal",
      },
      {
        detail: "dont saturées 25 g",
        label: "Matières grasses",
        value: "41 g",
      },
      {
        detail: "dont sucres 34 g",
        label: "Glucides",
        value: "38 g",
      },
      {
        detail: null,
        label: "Protéines",
        value: "8,1 g",
      },
      {
        detail: null,
        label: "Sel",
        value: "0,02 g",
      },
    ],
    source: {
      day: "30 nov. 2026",
      detail: "Chocolatier exemple, sac de 5 kg",
      source: "Étiquette du fournisseur",
    },
    state: "typed",
  },
  form: {
    ...CHOICES,
    sourceChoices: sourcesNaming("Chocolatier exemple, sac de 5 kg"),
    allergens: ["soybeans", "milk"],
    cereals: [],
    labelName:
      "chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de *soja*, *lait* entier en poudre)",
    labelNamePlaceholder: "Chocolat noir 64 %",
    nutKinds: [],
    traces: ["nuts"],
    values: {
      carbohydrate: "38",
      energy: "565",
      fat: "41",
      protein: "8,1",
      salt: "0,02",
      saturates: "25",
      sugars: "34",
    },
    valuesSource: "supplier_label",
  },
};

/** The facts of the citron vert, not typed. */
export const FACTS_OF_THE_LIME: ArticleFacts = {
  allergens: {
    note: "Pas encore dit, ce qui n'est pas «\u202faucun\u202f». La recette «\u202fTartelette citron meringuée\u202f» reste incomplète tant qu'il ne l'est pas.",
    shown: "Pas saisis",
    state: "not_typed",
  },
  values: {
    shown: "Pas saisis",
    state: "not_typed",
  },
  form: {
    ...CHOICES,
    sourceChoices: sourcesNaming("Primeur exemple, filet de 1 kg"),
    allergens: [],
    cereals: [],
    labelName: "",
    labelNamePlaceholder: "Citron vert",
    nutKinds: [],
    traces: [],
    values: {
      carbohydrate: "",
      energy: "",
      fat: "",
      protein: "",
      salt: "",
      saturates: "",
      sugars: "",
    },
    valuesSource: null,
  },
};

/** The facts of the farine T55. */
export const FACTS_OF_THE_FLOUR: ArticleFacts = {
  allergens: {
    contained: [
      {
        icon: "wheat",
        key: "gluten",
        shown: "Gluten (blé)",
      },
    ],
    countShown: "1 sur 14",
    noneShown: null,
    state: "typed",
    traces: [],
  },
  values: {
    lines: [
      {
        detail: null,
        label: "Énergie",
        value: "349 kcal",
      },
      {
        detail: "dont saturées 0,2 g",
        label: "Matières grasses",
        value: "1,2 g",
      },
      {
        detail: "dont sucres 1,5 g",
        label: "Glucides",
        value: "72 g",
      },
      {
        detail: null,
        label: "Protéines",
        value: "10 g",
      },
      {
        detail: null,
        label: "Sel",
        value: "0 g",
      },
    ],
    source: {
      day: "30 nov. 2026",
      detail: "Minoterie exemple, sac de 25 kg",
      source: "Étiquette du fournisseur",
    },
    state: "typed",
  },
  form: {
    ...CHOICES,
    sourceChoices: sourcesNaming("Minoterie exemple, sac de 25 kg"),
    allergens: ["gluten"],
    cereals: ["wheat"],
    labelName: "farine de *blé*",
    labelNamePlaceholder: "Farine T55",
    nutKinds: [],
    traces: [],
    values: {
      carbohydrate: "72",
      energy: "349",
      fat: "1,2",
      protein: "10",
      salt: "0",
      saturates: "0,2",
      sugars: "1,5",
    },
    valuesSource: "supplier_label",
  },
};

/** The facts of the sucre semoule, typed "aucun". */
export const FACTS_OF_THE_SUGAR: ArticleFacts = {
  allergens: {
    contained: [],
    countShown: "aucun sur 14",
    noneShown: "Ne contient aucun des 14, ni trace.",
    state: "typed",
    traces: [],
  },
  values: {
    lines: [
      {
        detail: null,
        label: "Énergie",
        value: "400 kcal",
      },
      {
        detail: "dont saturées 0 g",
        label: "Matières grasses",
        value: "0 g",
      },
      {
        detail: "dont sucres 100 g",
        label: "Glucides",
        value: "100 g",
      },
      {
        detail: null,
        label: "Protéines",
        value: "0 g",
      },
      {
        detail: null,
        label: "Sel",
        value: "0 g",
      },
    ],
    source: {
      day: "30 nov. 2026",
      detail: "Grossiste exemple, sac de 10 kg",
      source: "Étiquette du fournisseur",
    },
    state: "typed",
  },
  form: {
    ...CHOICES,
    sourceChoices: sourcesNaming("Grossiste exemple, sac de 10 kg"),
    allergens: [],
    cereals: [],
    labelName: "sucre",
    labelNamePlaceholder: "Sucre semoule",
    nutKinds: [],
    traces: [],
    values: {
      carbohydrate: "100",
      energy: "400",
      fat: "0",
      protein: "0",
      salt: "0",
      saturates: "0",
      sugars: "100",
    },
    valuesSource: "supplier_label",
  },
};

/** The boîte à tartelette, a packaging, as its inspector reads it. */
export const BOX_HELD: ArticleHeld = {
  article: {
    conversions: ["pieceWeight"],
    facts: null,
    icon: "boite",
    id: "20000000-0000-4000-8000-000000000008",
    litreWeight: null,
    name: "Boîte à tartelette",
    pieceWeight: null,
    referenceUnit: "piece",
    type: "packaging",
    unit: "piece",
    variants: [],
  },
  offers: [
    {
      currentPrice: "28,00\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: null,
      id: "30000000-0000-4000-8000-000000000008",
      isPreferred: true,
      isPreferredInVariant: false,
      pack: "lot de 100 pièces",
      packName: "lot",
      packSizeHeld: {
        unit: "piece",
        value: "100",
      },
      packStartingASentence: "Lot de 100 pièces",
      supplier: {
        id: "10000000-0000-4000-8000-000000000006",
        name: "Emballages exemple",
      },
      unitPrice: {
        amountShown: "0,28\u00a0€",
        daysOld: 83,
        outcome: "priced",
        referenceUnitShown: "pièce",
        shown: "0,28\u00a0€ / pièce",
        since: "8 sept. 2026",
        sinceBeside: "8 sept.",
        sinceShown: "depuis le 8 sept.",
      },
      variantId: null,
    },
  ],
  prices: {
    countShown: "1",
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
    per: "pièce",
    prices: [
      {
        amount: "28,00\u00a0€",
        change: null,
        day: "8 sept. 2026",
        dayBeside: "8 sept.",
        dayOfTheYear: "8 sept.",
        drawnDay: 20704,
        drawnShown: 2800,
        id: "40000000-0000-4000-8000-000000000011",
        shown: "0,28\u00a0€",
        source: null,
        standing: "current",
        value: "28,00",
      },
    ],
    today: "2026-11-30",
    todayShown: "30 nov. 2026",
  },
  uses: {
    offersShown: "1 offre",
    recipesShown: "0 recette",
    uses: [
      {
        id: "30000000-0000-4000-8000-000000000008",
        kind: "offer",
        name: "Emballages exemple, lot, 100 pieces",
      },
    ],
  },
};

/** The chocolat noir 64 %, as its inspector reads it. */
export const CHOCOLATE_HELD: ArticleHeld = {
  article: {
    conversions: ["pieceWeight", "litreWeight"],
    facts: FACTS_OF_THE_CHOCOLATE,
    icon: "chocolat",
    id: "20000000-0000-4000-8000-000000000007",
    litreWeight: null,
    name: "Chocolat noir 64 %",
    pieceWeight: null,
    referenceUnit: "kilogram",
    type: "ingredient",
    unit: "gram",
    variants: [],
  },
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
        sinceShown: "depuis le 2 oct., facture CH-331",
      },
      variantId: null,
    },
  ],
  prices: {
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
        source: null,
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
        source: {
          detail: "Chocolatier exemple, 2 oct. 2026",
          invoiceId: "a0000000-0000-4000-8000-000000000003",
          recordedBy: "Données d'exemple",
          recordedWhen: "aujourd'hui à 12:00",
          title: "Facture CH-331",
        },
        standing: "current",
        value: "74,00",
      },
    ],
    today: "2026-11-30",
    todayShown: "30 nov. 2026",
  },
  uses: {
    offersShown: "1 offre",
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
        name: "Cookie chocolat",
      },
      {
        id: "60000000-0000-4000-8000-000000000010",
        kind: "recipe",
        name: "Entremets framboise",
      },
    ],
  },
};

/** The citron vert, not typed, as its inspector reads it. */
export const LIME_HELD: ArticleHeld = {
  article: {
    conversions: ["pieceWeight", "litreWeight"],
    facts: FACTS_OF_THE_LIME,
    icon: "citron",
    id: "20000000-0000-4000-8000-000000000001",
    litreWeight: null,
    name: "Citron vert",
    pieceWeight: {
      unit: "gram",
      value: "80",
    },
    referenceUnit: "kilogram",
    type: "ingredient",
    unit: "gram",
    variants: [],
  },
  offers: [
    {
      currentPrice: "2,00\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: null,
      id: "30000000-0000-4000-8000-000000000010",
      isPreferred: true,
      isPreferredInVariant: false,
      pack: "filet de 1 kg",
      packName: "filet",
      packSizeHeld: {
        unit: "kilogram",
        value: "1",
      },
      packStartingASentence: "Filet de 1 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000004",
        name: "Primeur exemple",
      },
      unitPrice: {
        amountShown: "2,00\u00a0€",
        daysOld: 13,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "2,00\u00a0€ / kg",
        since: "17 nov. 2026",
        sinceBeside: "17 nov.",
        sinceShown: "depuis le 17 nov., facture PR-0898",
      },
      variantId: null,
    },
  ],
  prices: {
    countShown: "1",
    drawnToday: 20787,
    marks: [],
    per: "kg",
    prices: [
      {
        amount: "2,00\u00a0€",
        change: null,
        day: "17 nov. 2026",
        dayBeside: "17 nov.",
        dayOfTheYear: "17 nov.",
        drawnDay: 20774,
        drawnShown: 20000,
        id: "40000000-0000-4000-8000-000000000013",
        shown: "2,00\u00a0€",
        source: {
          detail: "Primeur exemple, 17 nov. 2026",
          invoiceId: "a0000000-0000-4000-8000-000000000010",
          recordedBy: "Données d'exemple",
          recordedWhen: "aujourd'hui à 12:00",
          title: "Facture PR-0898",
        },
        standing: "current",
        value: "2,00",
      },
    ],
    today: "2026-11-30",
    todayShown: "30 nov. 2026",
  },
  uses: {
    offersShown: "1 offre",
    recipesShown: "1 recette",
    uses: [
      {
        id: "30000000-0000-4000-8000-000000000010",
        kind: "offer",
        name: "Primeur exemple, filet, 1 kg",
      },
      {
        id: "60000000-0000-4000-8000-000000000005",
        kind: "recipe",
        name: "Tartelette citron meringuée",
      },
    ],
  },
};

/** The farine T55, as its inspector reads it. */
export const FLOUR_HELD: ArticleHeld = {
  article: {
    conversions: ["pieceWeight", "litreWeight"],
    facts: FACTS_OF_THE_FLOUR,
    icon: "farine",
    id: "20000000-0000-4000-8000-000000000003",
    litreWeight: null,
    name: "Farine T55",
    pieceWeight: null,
    referenceUnit: "kilogram",
    type: "ingredient",
    unit: "gram",
    variants: [],
  },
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
        sinceShown: "depuis le 3 nov., facture MX-7702",
      },
      variantId: null,
    },
  ],
  prices: {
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
        source: {
          detail: "Minoterie exemple, 3 nov. 2026",
          invoiceId: "a0000000-0000-4000-8000-000000000006",
          recordedBy: "Données d'exemple",
          recordedWhen: "aujourd'hui à 12:00",
          title: "Facture MX-7702",
        },
        standing: "current",
        value: "23,00",
      },
    ],
    today: "2026-11-30",
    todayShown: "30 nov. 2026",
  },
  uses: {
    offersShown: "1 offre",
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
        name: "Cookie chocolat",
      },
      {
        id: "60000000-0000-4000-8000-000000000001",
        kind: "recipe",
        name: "Crème pâtissière vanille",
      },
      {
        id: "60000000-0000-4000-8000-000000000010",
        kind: "recipe",
        name: "Entremets framboise",
      },
      {
        id: "60000000-0000-4000-8000-000000000008",
        kind: "recipe",
        name: "Financier",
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
  },
};

/** The sucre semoule, typed "aucun", as its inspector reads it. */
export const SUGAR_HELD: ArticleHeld = {
  article: {
    conversions: ["pieceWeight", "litreWeight"],
    facts: FACTS_OF_THE_SUGAR,
    icon: "sucre",
    id: "20000000-0000-4000-8000-000000000004",
    litreWeight: null,
    name: "Sucre semoule",
    pieceWeight: null,
    referenceUnit: "kilogram",
    type: "ingredient",
    unit: "gram",
    variants: [],
  },
  offers: [
    {
      currentPrice: "13,50\u00a0€",
      details: {
        brand: null,
        label: null,
        link: null,
        note: null,
        range: null,
      },
      difference: null,
      id: "30000000-0000-4000-8000-000000000004",
      isPreferred: true,
      isPreferredInVariant: false,
      pack: "sac de 10 kg",
      packName: "sac",
      packSizeHeld: {
        unit: "kilogram",
        value: "10",
      },
      packStartingASentence: "Sac de 10 kg",
      supplier: {
        id: "10000000-0000-4000-8000-000000000001",
        name: "Grossiste exemple",
      },
      unitPrice: {
        amountShown: "1,35\u00a0€",
        daysOld: 27,
        outcome: "priced",
        referenceUnitShown: "kg",
        shown: "1,35\u00a0€ / kg",
        since: "3 nov. 2026",
        sinceBeside: "3 nov.",
        sinceShown: "depuis le 3 nov., facture GR-55102",
      },
      variantId: null,
    },
  ],
  prices: {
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
        amount: "12,90\u00a0€",
        change: null,
        day: "8 sept. 2026",
        dayBeside: "8 sept.",
        dayOfTheYear: "8 sept.",
        drawnDay: 20704,
        drawnShown: 12900,
        id: "40000000-0000-4000-8000-000000000023",
        shown: "1,29\u00a0€",
        source: null,
        standing: "past",
        value: "12,90",
      },
      {
        amount: "13,50\u00a0€",
        change: {
          amount: "+0,06\u00a0€",
          percent: "+4,7\u00a0%",
          way: "more",
        },
        day: "3 nov. 2026",
        dayBeside: "3 nov.",
        dayOfTheYear: "3 nov.",
        drawnDay: 20760,
        drawnShown: 13500,
        id: "40000000-0000-4000-8000-000000000007",
        shown: "1,35\u00a0€",
        source: {
          detail: "Grossiste exemple, 3 nov. 2026",
          invoiceId: "a0000000-0000-4000-8000-000000000005",
          recordedBy: "Données d'exemple",
          recordedWhen: "aujourd'hui à 12:00",
          title: "Facture GR-55102",
        },
        standing: "current",
        value: "13,50",
      },
    ],
    today: "2026-11-30",
    todayShown: "30 nov. 2026",
  },
  uses: {
    offersShown: "1 offre",
    recipesShown: "9 recettes",
    uses: [
      {
        id: "30000000-0000-4000-8000-000000000004",
        kind: "offer",
        name: "Grossiste exemple, sac, 10 kg",
      },
      {
        id: "60000000-0000-4000-8000-000000000007",
        kind: "recipe",
        name: "Cookie chocolat",
      },
      {
        id: "60000000-0000-4000-8000-000000000003",
        kind: "recipe",
        name: "Crème citron",
      },
      {
        id: "60000000-0000-4000-8000-000000000001",
        kind: "recipe",
        name: "Crème pâtissière vanille",
      },
      {
        id: "60000000-0000-4000-8000-000000000010",
        kind: "recipe",
        name: "Entremets framboise",
      },
      {
        id: "60000000-0000-4000-8000-000000000008",
        kind: "recipe",
        name: "Financier",
      },
      {
        id: "60000000-0000-4000-8000-000000000006",
        kind: "recipe",
        name: "Flan vanille",
      },
      {
        id: "60000000-0000-4000-8000-000000000004",
        kind: "recipe",
        name: "Meringue italienne",
      },
      {
        id: "60000000-0000-4000-8000-000000000002",
        kind: "recipe",
        name: "Pâte sucrée",
      },
      {
        id: "60000000-0000-4000-8000-000000000011",
        kind: "recipe",
        name: "Thé vert sencha",
      },
    ],
  },
};

/** What the core says under "Pas saisis" for an article no recipe holds. */
export const NOT_SAID = "Pas encore dit, ce qui n'est pas «\u202faucun\u202f».";

/**
 * The facts of an ingredient of this name whose allergens and values are not typed, as the core
 * writes them, no recipe holding it unless the note says one: as the citron vert's, its name the
 * placeholder of its name on the label.
 */
export function notTypedFactsOf(name: string, note: string = NOT_SAID): ArticleFacts {
  return {
    ...FACTS_OF_THE_LIME,
    allergens: { ...FACTS_OF_THE_LIME.allergens, state: "not_typed", shown: "Pas saisis", note },
    form: { ...FACTS_OF_THE_LIME.form, labelNamePlaceholder: name },
  };
}
