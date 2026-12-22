import type {
  PackagingChoice,
  ShownChannelOfARecipe,
  ShownChannelsOfARecipe,
  ShownMargin,
  VatRateChoice,
} from "../api/bindings.ts";
import { TART_ID } from "./tart-of-the-mockup.ts";

// Examples: what the core answers for the fictional tart of the mockups on the example data set
// loaded on SQLite, on the set's today (CPT-14.7), a space that never breaks before "€" and "%".
// Generated from the core's answers (`src-tauri/tests/channels_of_a_recipe.rs`), the tart given the
// identifier of the tests of its page.

const TEA_ROOM: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000001",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000001",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "3,74\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "2,53\u00a0€",
    missing: [],
    noteShown: "À l'objectif de 40\u00a0% dès 6,87\u00a0€ TTC.",
    packagingShown: "aucun",
    priceExcludingTaxShown: "6,27\u00a0€",
    priceShown: "6,90\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "40.31",
    rateShown: "40,3\u00a0%",
    state: "reached",
    targetDrawn: "40",
    vatRateShown: "10\u00a0%",
  },
  name: "Salon de thé",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000001",
    id: "98000000-0000-4000-8000-000000000001",
    packaging: [],
    price: "6,90\u00a0€",
    priceValue: "6,90",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 40\u00a0%",
  targetShown: "Objectif 40\u00a0%",
};

const ORDER: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000002",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000002",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "4,02\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "1,19\u00a0€",
    missing: [],
    noteShown: "Il faudrait 6,54\u00a0€ TTC pour atteindre 35\u00a0%.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "5,21\u00a0€",
    priceShown: "5,50\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "22.81",
    rateShown: "22,8\u00a0%",
    state: "under",
    targetDrawn: "35",
    vatRateShown: "5,5\u00a0%",
  },
  name: "Commande",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000002",
    id: "98000000-0000-4000-8000-000000000003",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000001",
        quantityPerPiece: "1",
      },
    ],
    price: "5,50\u00a0€",
    priceValue: "5,50",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const MARKET: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000003",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000003",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "0,15\u00a0€",
    fullCostShown: "4,17\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "0,57\u00a0€",
    missing: [],
    noteShown: "Il faudrait 6,78\u00a0€ TTC pour atteindre 35\u00a0%.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "4,74\u00a0€",
    priceShown: "5,00\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "11.93",
    rateShown: "11,9\u00a0%",
    state: "under",
    targetDrawn: "35",
    vatRateShown: "5,5\u00a0%",
  },
  name: "Marché",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000003",
    id: "98000000-0000-4000-8000-000000000008",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000003",
        quantityPerPiece: "1",
      },
    ],
    price: "5,00\u00a0€",
    priceValue: "5,00",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const EVENT: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000004",
  margin: null,
  name: "Événement",
  sale: null,
  targetSaid: "objectif 40\u00a0%",
  targetShown: "Objectif 40\u00a0%",
};

const EVENT_SOLD_ON_EVENT: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000004",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000004",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "4,02\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "2,79\u00a0€",
    missing: [],
    noteShown: "À l'objectif de 40\u00a0% dès 7,38\u00a0€ TTC.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "6,82\u00a0€",
    priceShown: "7,50\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "40.98",
    rateShown: "41,0\u00a0%",
    state: "reached",
    targetDrawn: "40",
    vatRateShown: "10\u00a0%",
  },
  name: "Événement",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000004",
    id: "98000000-0000-4000-8000-000000000099",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "00000000-0000-4000-8000-00000000ba63",
        quantityPerPiece: "1",
      },
    ],
    price: "7,50\u00a0€",
    priceValue: "7,50",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 40\u00a0%",
  targetShown: "Objectif 40\u00a0%",
};

const ORDER_ORDER_AT_6_60: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000002",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000002",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "4,02\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "2,23\u00a0€",
    missing: [],
    noteShown: "À l'objectif de 35\u00a0% dès 6,54\u00a0€ TTC.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "6,26\u00a0€",
    priceShown: "6,60\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "35.68",
    rateShown: "35,7\u00a0%",
    state: "reached",
    targetDrawn: "35",
    vatRateShown: "5,5\u00a0%",
  },
  name: "Commande",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000002",
    id: "98000000-0000-4000-8000-000000000003",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000001",
        quantityPerPiece: "1",
      },
    ],
    price: "6,60\u00a0€",
    priceValue: "6,60",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const ORDER_STOPPING_ORDER: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000002",
  margin: null,
  name: "Commande",
  sale: null,
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const TEA_ROOM_WITHOUT_VAT: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000001",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000001",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "3,74\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "3,16\u00a0€",
    missing: [],
    noteShown: "À l'objectif de 40\u00a0% dès 6,25\u00a0€.",
    packagingShown: "aucun",
    priceExcludingTaxShown: "6,90\u00a0€",
    priceShown: "6,90\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "45.74",
    rateShown: "45,7\u00a0%",
    state: "reached",
    targetDrawn: "40",
    vatRateShown: null,
  },
  name: "Salon de thé",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000001",
    id: "98000000-0000-4000-8000-000000000001",
    packaging: [],
    price: "6,90\u00a0€",
    priceValue: "6,90",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 40\u00a0%",
  targetShown: "Objectif 40\u00a0%",
};

const ORDER_WITHOUT_VAT: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000002",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000002",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "4,02\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "1,48\u00a0€",
    missing: [],
    noteShown: "Il faudrait 6,20\u00a0€ pour atteindre 35\u00a0%.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "5,50\u00a0€",
    priceShown: "5,50\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "26.84",
    rateShown: "26,8\u00a0%",
    state: "under",
    targetDrawn: "35",
    vatRateShown: null,
  },
  name: "Commande",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000002",
    id: "98000000-0000-4000-8000-000000000003",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000001",
        quantityPerPiece: "1",
      },
    ],
    price: "5,50\u00a0€",
    priceValue: "5,50",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const MARKET_WITHOUT_VAT: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000003",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000003",
    costBeforeTheChannelShown: "3,74\u00a0€",
    flatAmountShown: "0,15\u00a0€",
    fullCostShown: "4,17\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "0,83\u00a0€",
    missing: [],
    noteShown: "Il faudrait 6,43\u00a0€ pour atteindre 35\u00a0%.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "5,00\u00a0€",
    priceShown: "5,00\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "16.52",
    rateShown: "16,5\u00a0%",
    state: "under",
    targetDrawn: "35",
    vatRateShown: null,
  },
  name: "Marché",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000003",
    id: "98000000-0000-4000-8000-000000000008",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000003",
        quantityPerPiece: "1",
      },
    ],
    price: "5,00\u00a0€",
    priceValue: "5,00",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const TEA_ROOM_WITHOUT_KWH: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000001",
  margin: {
    atMostShown: "au plus",
    channelId: "97000000-0000-4000-8000-000000000001",
    costBeforeTheChannelShown: "au moins 3,70\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "au moins 3,70\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "2,57\u00a0€",
    missing: [
      {
        name: "Prix du kWh",
        saidShown: "réglage de l'établissement, non saisi",
      },
    ],
    noteShown: "Marge au plus : le coût est incomplet.",
    packagingShown: "aucun",
    priceExcludingTaxShown: "6,27\u00a0€",
    priceShown: "6,90\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "41.02",
    rateShown: "41,0\u00a0%",
    state: "incomplete",
    targetDrawn: "40",
    vatRateShown: "10\u00a0%",
  },
  name: "Salon de thé",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000001",
    id: "98000000-0000-4000-8000-000000000001",
    packaging: [],
    price: "6,90\u00a0€",
    priceValue: "6,90",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 40\u00a0%",
  targetShown: "Objectif 40\u00a0%",
};

const ORDER_WITHOUT_KWH: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000002",
  margin: {
    atMostShown: "au plus",
    channelId: "97000000-0000-4000-8000-000000000002",
    costBeforeTheChannelShown: "au moins 3,70\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "au moins 3,98\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "1,23\u00a0€",
    missing: [
      {
        name: "Prix du kWh",
        saidShown: "réglage de l'établissement, non saisi",
      },
    ],
    noteShown: "Marge au plus : le coût est incomplet.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "5,21\u00a0€",
    priceShown: "5,50\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "23.66",
    rateShown: "23,7\u00a0%",
    state: "incomplete",
    targetDrawn: "35",
    vatRateShown: "5,5\u00a0%",
  },
  name: "Commande",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000002",
    id: "98000000-0000-4000-8000-000000000003",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000001",
        quantityPerPiece: "1",
      },
    ],
    price: "5,50\u00a0€",
    priceValue: "5,50",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const MARKET_WITHOUT_KWH: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000003",
  margin: {
    atMostShown: "au plus",
    channelId: "97000000-0000-4000-8000-000000000003",
    costBeforeTheChannelShown: "au moins 3,70\u00a0€",
    flatAmountShown: "0,15\u00a0€",
    fullCostShown: "au moins 4,13\u00a0€",
    countedParts: { labour: true, energy: true, workshop: true },
    marginShown: "0,61\u00a0€",
    missing: [
      {
        name: "Prix du kWh",
        saidShown: "réglage de l'établissement, non saisi",
      },
    ],
    noteShown: "Marge au plus : le coût est incomplet.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "4,74\u00a0€",
    priceShown: "5,00\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "12.86",
    rateShown: "12,9\u00a0%",
    state: "incomplete",
    targetDrawn: "35",
    vatRateShown: "5,5\u00a0%",
  },
  name: "Marché",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000003",
    id: "98000000-0000-4000-8000-000000000008",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000003",
        quantityPerPiece: "1",
      },
    ],
    price: "5,00\u00a0€",
    priceValue: "5,00",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const TEA_ROOM_WITHOUT_LABOUR: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000001",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000001",
    costBeforeTheChannelShown: "1,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "1,74\u00a0€",
    countedParts: { labour: false, energy: true, workshop: true },
    marginShown: "4,53\u00a0€",
    missing: [],
    noteShown: "À l'objectif de 40\u00a0% dès 3,20\u00a0€ TTC.",
    packagingShown: "aucun",
    priceExcludingTaxShown: "6,27\u00a0€",
    priceShown: "6,90\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "72.2",
    rateShown: "72,2\u00a0%",
    state: "reached",
    targetDrawn: "40",
    vatRateShown: "10\u00a0%",
  },
  name: "Salon de thé",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000001",
    id: "98000000-0000-4000-8000-000000000001",
    packaging: [],
    price: "6,90\u00a0€",
    priceValue: "6,90",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 40\u00a0%",
  targetShown: "Objectif 40\u00a0%",
};

const ORDER_WITHOUT_LABOUR: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000002",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000002",
    costBeforeTheChannelShown: "1,74\u00a0€",
    flatAmountShown: "aucun",
    fullCostShown: "2,02\u00a0€",
    countedParts: { labour: false, energy: true, workshop: true },
    marginShown: "3,19\u00a0€",
    missing: [],
    noteShown: "À l'objectif de 35\u00a0% dès 3,29\u00a0€ TTC.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "5,21\u00a0€",
    priceShown: "5,50\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "61.17",
    rateShown: "61,2\u00a0%",
    state: "reached",
    targetDrawn: "35",
    vatRateShown: "5,5\u00a0%",
  },
  name: "Commande",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000002",
    id: "98000000-0000-4000-8000-000000000003",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000001",
        quantityPerPiece: "1",
      },
    ],
    price: "5,50\u00a0€",
    priceValue: "5,50",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

const MARKET_WITHOUT_LABOUR: ShownChannelOfARecipe = {
  channelId: "97000000-0000-4000-8000-000000000003",
  margin: {
    atMostShown: null,
    channelId: "97000000-0000-4000-8000-000000000003",
    costBeforeTheChannelShown: "1,74\u00a0€",
    flatAmountShown: "0,15\u00a0€",
    fullCostShown: "2,17\u00a0€",
    countedParts: { labour: false, energy: true, workshop: true },
    marginShown: "2,57\u00a0€",
    missing: [],
    noteShown: "À l'objectif de 35\u00a0% dès 3,53\u00a0€ TTC.",
    packagingShown: "0,28\u00a0€",
    priceExcludingTaxShown: "4,74\u00a0€",
    priceShown: "5,00\u00a0€",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    rateDrawn: "54.13",
    rateShown: "54,1\u00a0%",
    state: "reached",
    targetDrawn: "35",
    vatRateShown: "5,5\u00a0%",
  },
  name: "Marché",
  sale: {
    channelId: "97000000-0000-4000-8000-000000000003",
    id: "98000000-0000-4000-8000-000000000008",
    packaging: [
      {
        articleId: "20000000-0000-4000-8000-000000000008",
        id: "99000000-0000-4000-8000-000000000003",
        quantityPerPiece: "1",
      },
    ],
    price: "5,00\u00a0€",
    priceValue: "5,00",
    product: {
      id: TART_ID,
      kind: "recipe",
    },
    vatRate: null,
    vatRateValue: null,
  },
  targetSaid: "objectif 35\u00a0%",
  targetShown: "Objectif 35\u00a0%",
};

/** With labour left out. */
export const WITHOUT_LABOUR: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: "vendue sur 3 canaux",
  metaShown: "prix saisis TTC, marge et taux de marque hors taxes",
  channels: [TEA_ROOM_WITHOUT_LABOUR, ORDER_WITHOUT_LABOUR, MARKET_WITHOUT_LABOUR, EVENT],
};

/** The tart sold on three channels of four, as Recette-edition draws it. */
export const ON_THE_FOUR: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: "vendue sur 3 canaux",
  metaShown: "prix saisis TTC, marge et taux de marque hors taxes",
  channels: [TEA_ROOM, ORDER, MARKET, EVENT],
};

/**
 * Sold on Salon de thé alone (CPT-43 of the acceptance of 0.3.0-rc.3): Commande and Marché as the
 * core answers a channel whose sale was stopped.
 */
export const ON_THE_TEA_ROOM_ALONE: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: "vendue sur 1 canal",
  metaShown: "prix saisis TTC, marge et taux de marque hors taxes",
  channels: [TEA_ROOM, ORDER_STOPPING_ORDER, { ...MARKET, margin: null, sale: null }, EVENT],
};

/** Sold on Événement too, at 7,50 € with the box. */
export const SOLD_ON_EVENT: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: "vendue sur 4 canaux",
  metaShown: "prix saisis TTC, marge et taux de marque hors taxes",
  channels: [TEA_ROOM, ORDER, MARKET, EVENT_SOLD_ON_EVENT],
};

/** Commande at 6,60 € with the box. */
export const ORDER_AT_6_60: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: "vendue sur 3 canaux",
  metaShown: "prix saisis TTC, marge et taux de marque hors taxes",
  channels: [TEA_ROOM, ORDER_ORDER_AT_6_60, MARKET, EVENT],
};

/** Commande read as stopped while its banner shows. */
export const STOPPING_ORDER: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: "vendue sur 2 canaux",
  metaShown: "prix saisis TTC, marge et taux de marque hors taxes",
  channels: [TEA_ROOM, ORDER_STOPPING_ORDER, MARKET, EVENT],
};

/** At a venue not subject to VAT. */
export const WITHOUT_VAT: ShownChannelsOfARecipe = {
  subjectToVat: false,
  subtitleShown: "vendue sur 3 canaux",
  metaShown: "prix saisis, marge et taux de marque",
  channels: [TEA_ROOM_WITHOUT_VAT, ORDER_WITHOUT_VAT, MARKET_WITHOUT_VAT, EVENT],
};

/** At a venue without a price of the kWh: the cost is incomplete. */
export const WITHOUT_KWH: ShownChannelsOfARecipe = {
  subjectToVat: true,
  subtitleShown: "coût incomplet",
  metaShown: "marges au plus, le coût est incomplet",
  channels: [TEA_ROOM_WITHOUT_KWH, ORDER_WITHOUT_KWH, MARKET_WITHOUT_KWH, EVENT],
};

/** Événement at 7,50 €, without packaging. */
export const EVENT_AT_7_50: ShownMargin = {
  atMostShown: null,
  channelId: "97000000-0000-4000-8000-000000000004",
  costBeforeTheChannelShown: "3,74\u00a0€",
  flatAmountShown: "aucun",
  fullCostShown: "3,74\u00a0€",
  countedParts: { labour: true, energy: true, workshop: true },
  marginShown: "3,07\u00a0€",
  missing: [],
  noteShown: "À l'objectif de 40\u00a0% dès 6,87\u00a0€ TTC.",
  packagingShown: "aucun",
  priceExcludingTaxShown: "6,82\u00a0€",
  priceShown: "7,50\u00a0€",
  product: {
    id: TART_ID,
    kind: "recipe",
  },
  rateDrawn: "45.09",
  rateShown: "45,1\u00a0%",
  state: "reached",
  targetDrawn: "40",
  vatRateShown: "10\u00a0%",
};

/** Événement at 7,50 € with the box. */
export const EVENT_AT_7_50_BOXED: ShownMargin = {
  atMostShown: null,
  channelId: "97000000-0000-4000-8000-000000000004",
  costBeforeTheChannelShown: "3,74\u00a0€",
  flatAmountShown: "aucun",
  fullCostShown: "4,02\u00a0€",
  countedParts: { labour: true, energy: true, workshop: true },
  marginShown: "2,79\u00a0€",
  missing: [],
  noteShown: "À l'objectif de 40\u00a0% dès 7,38\u00a0€ TTC.",
  packagingShown: "0,28\u00a0€",
  priceExcludingTaxShown: "6,82\u00a0€",
  priceShown: "7,50\u00a0€",
  product: {
    id: TART_ID,
    kind: "recipe",
  },
  rateDrawn: "40.98",
  rateShown: "41,0\u00a0%",
  state: "reached",
  targetDrawn: "40",
  vatRateShown: "10\u00a0%",
};

/** Commande as sold: 5,50 € with the box. */
export const ORDER_AT_5_50: ShownMargin = {
  atMostShown: null,
  channelId: "97000000-0000-4000-8000-000000000002",
  costBeforeTheChannelShown: "3,74\u00a0€",
  flatAmountShown: "aucun",
  fullCostShown: "4,02\u00a0€",
  countedParts: { labour: true, energy: true, workshop: true },
  marginShown: "1,19\u00a0€",
  missing: [],
  noteShown: "Il faudrait 6,54\u00a0€ TTC pour atteindre 35\u00a0%.",
  packagingShown: "0,28\u00a0€",
  priceExcludingTaxShown: "5,21\u00a0€",
  priceShown: "5,50\u00a0€",
  product: {
    id: TART_ID,
    kind: "recipe",
  },
  rateDrawn: "22.81",
  rateShown: "22,8\u00a0%",
  state: "under",
  targetDrawn: "35",
  vatRateShown: "5,5\u00a0%",
};

/** Commande at 6,60 € with the box. */
export const ORDER_AT_6_60_PREVIEW: ShownMargin = {
  atMostShown: null,
  channelId: "97000000-0000-4000-8000-000000000002",
  costBeforeTheChannelShown: "3,74\u00a0€",
  flatAmountShown: "aucun",
  fullCostShown: "4,02\u00a0€",
  countedParts: { labour: true, energy: true, workshop: true },
  marginShown: "2,23\u00a0€",
  missing: [],
  noteShown: "À l'objectif de 35\u00a0% dès 6,54\u00a0€ TTC.",
  packagingShown: "0,28\u00a0€",
  priceExcludingTaxShown: "6,26\u00a0€",
  priceShown: "6,60\u00a0€",
  product: {
    id: TART_ID,
    kind: "recipe",
  },
  rateDrawn: "35.68",
  rateShown: "35,7\u00a0%",
  state: "reached",
  targetDrawn: "35",
  vatRateShown: "5,5\u00a0%",
};

/** The VAT of the tart on Événement. */
export const VAT_ON_EVENT: VatRateChoice[] = [
  {
    isChosen: true,
    isTheChannels: true,
    labelShown: "10\u00a0%, celle du canal",
    vatRate: "",
  },
  {
    isChosen: false,
    isTheChannels: false,
    labelShown: "5,5\u00a0%",
    vatRate: "5,5",
  },
];

/** The packaging of the tart on Événement, none chosen. */
export const PACKAGING_ON_EVENT: PackagingChoice[] = [
  {
    articleId: "20000000-0000-4000-8000-000000000008",
    icon: "boite",
    isChosen: false,
    name: "Boîte à tartelette",
    unitPriceShown: "0,28\u00a0€ la pièce",
  },
  {
    articleId: "20000000-0000-4000-8000-000000000011",
    icon: "shopping-bag",
    isChosen: false,
    name: "Sachet kraft",
    unitPriceShown: "0,05\u00a0€ la pièce",
  },
  {
    articleId: null,
    icon: null,
    isChosen: true,
    name: "aucun",
    unitPriceShown: null,
  },
];

/** The VAT of the tart on Commande. */
export const VAT_ON_ORDER: VatRateChoice[] = [
  {
    isChosen: true,
    isTheChannels: true,
    labelShown: "5,5\u00a0%, celle du canal",
    vatRate: "",
  },
  {
    isChosen: false,
    isTheChannels: false,
    labelShown: "10\u00a0%",
    vatRate: "10",
  },
];

/** The packaging of the tart on Commande, the box chosen. */
export const PACKAGING_ON_ORDER: PackagingChoice[] = [
  {
    articleId: "20000000-0000-4000-8000-000000000008",
    icon: "boite",
    isChosen: true,
    name: "Boîte à tartelette",
    unitPriceShown: "0,28\u00a0€ la pièce",
  },
  {
    articleId: "20000000-0000-4000-8000-000000000011",
    icon: "shopping-bag",
    isChosen: false,
    name: "Sachet kraft",
    unitPriceShown: "0,05\u00a0€ la pièce",
  },
  {
    articleId: null,
    icon: null,
    isChosen: false,
    name: "aucun",
    unitPriceShown: null,
  },
];
