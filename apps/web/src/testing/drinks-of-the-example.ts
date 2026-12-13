import type { RecipeTiles, RecipesInTheSidebar } from "../api/bindings.ts";

// Examples, the fictional drinks of the example data (src-tauri/crates/example-data), as the core
// writes the list of the category "Boissons" on Salon de thé with labour (CPT-14.14): answered by
// the core itself in `src-tauri/tests/recipe_list_operations.rs`
// (`cpt_14_14_ac2_boissons_chosen_each_card_gives_the_cost_per_cup_and_the_rate_and_the_table_one_line_per_drink_in_the_order_of_the_cards`),
// which writes them to the file `COMPTOIR_DUMP_THE_DRINKS` names, and copied here as they came, so
// that the component tests of the list show the figures and the sentences of the core, the web app
// computing none.

/** The list of the drinks on Salon de thé, labour included, with the table of their cups. */
export const DRINKS_ON_THE_TEA_ROOM: RecipeTiles = {
  channel: {
    id: "97000000-0000-4000-8000-000000000001",
    name: "Salon de thé",
  },
  channels: [
    {
      id: "97000000-0000-4000-8000-000000000001",
      name: "Salon de thé",
    },
    {
      id: "97000000-0000-4000-8000-000000000002",
      name: "Commande",
    },
    {
      id: "97000000-0000-4000-8000-000000000003",
      name: "Marché",
    },
    {
      id: "97000000-0000-4000-8000-000000000004",
      name: "Événement",
    },
  ],
  count: 14,
  countShown: "14 recettes",
  cups: [
    {
      fullCostShown: "0,85\u00a0€",
      icon: "coffee",
      inItShown: "8 g de café en grains, 120 ml de lait entier",
      materialShown: "0,32\u00a0€",
      name: "Café crème",
      priceShown: "3,50\u00a0€",
      rate: {
        rateDrawn: "73.38",
        rateShown: "73,4\u00a0%",
        state: "reached",
        targetDrawn: "40",
      },
      recipeId: "60000000-0000-4000-8000-000000000012",
      workingTimeShown: "1 min",
    },
    {
      fullCostShown: "1,63\u00a0€",
      icon: "chocolat-chaud",
      inItShown: "25 g de chocolat en poudre, 200 ml de lait entier",
      materialShown: "0,61\u00a0€",
      name: "Chocolat chaud",
      priceShown: "4,20\u00a0€",
      rate: {
        rateDrawn: "57.28",
        rateShown: "57,3\u00a0%",
        state: "reached",
        targetDrawn: "40",
      },
      recipeId: "60000000-0000-4000-8000-000000000013",
      workingTimeShown: "2 min",
    },
    {
      fullCostShown: "1,60\u00a0€",
      icon: "matcha",
      inItShown: "3 g de thé matcha, 200 ml de lait entier",
      materialShown: "0,59\u00a0€",
      name: "Matcha latte",
      priceShown: "5,00\u00a0€",
      rate: {
        rateDrawn: "64.79",
        rateShown: "64,8\u00a0%",
        state: "reached",
        targetDrawn: "40",
      },
      recipeId: "60000000-0000-4000-8000-000000000014",
      workingTimeShown: "2 min",
    },
    {
      fullCostShown: "0,66\u00a0€",
      icon: "tasse-the",
      inItShown: "4 g de thé vert en vrac, 5 g de sucre semoule",
      materialShown: "0,16\u00a0€",
      name: "Thé vert sencha",
      priceShown: "4,50\u00a0€",
      rate: {
        rateDrawn: "83.9",
        rateShown: "83,9\u00a0%",
        state: "reached",
        targetDrawn: "40",
      },
      recipeId: "60000000-0000-4000-8000-000000000011",
      workingTimeShown: "1 min",
    },
  ],
  keptShown: "4 recettes",
  lines: [
    {
      category: {
        colour: "green",
        icon: "tasse-the",
        id: "50000000-0000-4000-8000-000000000006",
        name: "Boissons",
      },
      countShown: "4 recettes",
      recipes: [
        {
          batchShown: "1 tasse",
          icon: "coffee",
          id: "60000000-0000-4000-8000-000000000012",
          name: "Café crème",
          tile: {
            amountShown: "0,85\u00a0€",
            costShown: "0,85\u00a0€",
            footShown: null,
            isFootAWarning: false,
            isIncomplete: false,
            isToLookAt: false,
            marginSaid:
              "Vendue 3,50\u00a0€ TTC sur Salon de thé, coût complet 0,85\u00a0€, marge 2,33\u00a0€\nTaux de marque 73,4\u00a0%, objectif 40\u00a0%\u202f: objectif atteint",
            onTheChannel: "sold",
            perShown: "/ pièce",
            rate: {
              rateDrawn: "73.38",
              rateShown: "73,4\u00a0%",
              state: "reached",
              targetDrawn: "40",
            },
            recipeId: "60000000-0000-4000-8000-000000000012",
            soldAtShown: "Vendue 3,50\u00a0€ TTC",
            unitShown: "pièce",
          },
        },
        {
          batchShown: "1 tasse",
          icon: "chocolat-chaud",
          id: "60000000-0000-4000-8000-000000000013",
          name: "Chocolat chaud",
          tile: {
            amountShown: "1,63\u00a0€",
            costShown: "1,63\u00a0€",
            footShown: null,
            isFootAWarning: false,
            isIncomplete: false,
            isToLookAt: false,
            marginSaid:
              "Vendue 4,20\u00a0€ TTC sur Salon de thé, coût complet 1,63\u00a0€, marge 2,19\u00a0€\nTaux de marque 57,3\u00a0%, objectif 40\u00a0%\u202f: objectif atteint",
            onTheChannel: "sold",
            perShown: "/ pièce",
            rate: {
              rateDrawn: "57.28",
              rateShown: "57,3\u00a0%",
              state: "reached",
              targetDrawn: "40",
            },
            recipeId: "60000000-0000-4000-8000-000000000013",
            soldAtShown: "Vendue 4,20\u00a0€ TTC",
            unitShown: "pièce",
          },
        },
        {
          batchShown: "1 tasse",
          icon: "matcha",
          id: "60000000-0000-4000-8000-000000000014",
          name: "Matcha latte",
          tile: {
            amountShown: "1,60\u00a0€",
            costShown: "1,60\u00a0€",
            footShown: null,
            isFootAWarning: false,
            isIncomplete: false,
            isToLookAt: false,
            marginSaid:
              "Vendue 5,00\u00a0€ TTC sur Salon de thé, coût complet 1,60\u00a0€, marge 2,95\u00a0€\nTaux de marque 64,8\u00a0%, objectif 40\u00a0%\u202f: objectif atteint",
            onTheChannel: "sold",
            perShown: "/ pièce",
            rate: {
              rateDrawn: "64.79",
              rateShown: "64,8\u00a0%",
              state: "reached",
              targetDrawn: "40",
            },
            recipeId: "60000000-0000-4000-8000-000000000014",
            soldAtShown: "Vendue 5,00\u00a0€ TTC",
            unitShown: "pièce",
          },
        },
        {
          batchShown: "1 tasse",
          icon: "tasse-the",
          id: "60000000-0000-4000-8000-000000000011",
          name: "Thé vert sencha",
          tile: {
            amountShown: "0,66\u00a0€",
            costShown: "0,66\u00a0€",
            footShown: null,
            isFootAWarning: false,
            isIncomplete: false,
            isToLookAt: false,
            marginSaid:
              "Vendue 4,50\u00a0€ TTC sur Salon de thé, coût complet 0,66\u00a0€, marge 3,43\u00a0€\nTaux de marque 83,9\u00a0%, objectif 40\u00a0%\u202f: objectif atteint",
            onTheChannel: "sold",
            perShown: "/ pièce",
            rate: {
              rateDrawn: "83.9",
              rateShown: "83,9\u00a0%",
              state: "reached",
              targetDrawn: "40",
            },
            recipeId: "60000000-0000-4000-8000-000000000011",
            soldAtShown: "Vendue 4,50\u00a0€ TTC",
            unitShown: "pièce",
          },
        },
      ],
    },
  ],
  summaryShown: "4 recettes d'une tasse",
  toLookAtKeptShown: null,
  toLookAtShown: "2",
};

/** The counts of the sidebar on Salon de thé, labour included, the drinks before the bases. */
export const SIDEBAR_OF_THE_DRINKS: RecipesInTheSidebar = {
  categories: [
    {
      category: {
        colour: "gold",
        icon: "citrus",
        id: "50000000-0000-4000-8000-000000000001",
        name: "Tartes et flans",
      },
      countShown: "2",
    },
    {
      category: {
        colour: "amber",
        icon: "cookie",
        id: "50000000-0000-4000-8000-000000000002",
        name: "Biscuits",
      },
      countShown: "2",
    },
    {
      category: {
        colour: "copper",
        icon: "croissant",
        id: "50000000-0000-4000-8000-000000000003",
        name: "Choux",
      },
      countShown: "1",
    },
    {
      category: {
        colour: "rose",
        icon: "cake-slice",
        id: "50000000-0000-4000-8000-000000000004",
        name: "Entremets",
      },
      countShown: "1",
    },
    {
      category: {
        colour: "green",
        icon: "tasse-the",
        id: "50000000-0000-4000-8000-000000000006",
        name: "Boissons",
      },
      countShown: "4",
    },
    {
      category: {
        colour: "lavender",
        icon: "layers",
        id: "50000000-0000-4000-8000-000000000005",
        name: "Bases",
      },
      countShown: "4",
    },
  ],
  toLookAtShown: "2",
};
