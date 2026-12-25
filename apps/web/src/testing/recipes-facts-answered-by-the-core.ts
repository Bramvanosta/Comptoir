import type { RecipeAllergensShown, RecipeValuesShown, ShownRecipeSheet } from "../api/bindings.ts";

// Examples, on the fictional example data set (CPT-26.15): the technical sheets of the tartelette,
// the cookie and the Paris-brest and the two details of their allergens and values, as the core
// answers them on the example data on SQLite, `read_recipe_sheet`, `read_recipe_allergens` and
// `read_recipe_values`, word for word (dumped from `ExampleOnSqlite` of
// `src-tauri/tests/labelling_support` on 2026-12-25).

export const TART_SHEET_OF_THE_EXAMPLE: ShownRecipeSheet = {
  allergens: {
    contained: [
      {
        icon: "wheat",
        key: "gluten",
        shown: "Gluten (blé)",
      },
      {
        icon: "egg",
        key: "eggs",
        shown: "Œufs",
      },
      {
        icon: "milk",
        key: "milk",
        shown: "Lait",
      },
    ],
    countShown: "3 sur 14",
    noneShown: null,
    toType: [
      {
        detail: "allergènes et valeurs pas saisis",
        label: "Citron vert",
        opens: {
          articleId: "20000000-0000-4000-8000-000000000001",
          kind: "article",
        },
      },
    ],
    traces: [],
  },
  bases: [
    {
      categoryId: "50000000-0000-4000-8000-000000000005",
      icon: "creme",
      id: "70000000-0000-4000-8000-000000000501",
      nameShown: "Crème citron",
      quantityShown: "600 g",
      recipeId: "60000000-0000-4000-8000-000000000003",
    },
    {
      categoryId: "50000000-0000-4000-8000-000000000005",
      icon: "pot-pate",
      id: "70000000-0000-4000-8000-000000000502",
      nameShown: "Pâte sucrée",
      quantityShown: "360 g",
      recipeId: "60000000-0000-4000-8000-000000000002",
    },
    {
      categoryId: "50000000-0000-4000-8000-000000000005",
      icon: "meringue",
      id: "70000000-0000-4000-8000-000000000503",
      nameShown: "Meringue italienne",
      quantityShown: "300 g",
      recipeId: "60000000-0000-4000-8000-000000000004",
    },
  ],
  basesShown: "3 recettes",
  batchShown: "12 pièces de 100 g",
  categoryId: "50000000-0000-4000-8000-000000000001",
  dayShown: "30 nov. 2026",
  facts: [
    {
      kind: "batch",
      said: "pièces",
      value: "12",
    },
    {
      kind: "working",
      said: "de travail",
      value: "40 min",
    },
    {
      kind: "appliance",
      said: "de Four ventilé",
      value: "25 min",
    },
    {
      kind: "resting",
      said: "de repos",
      value: "2 h",
    },
  ],
  icon: "tartelette",
  id: "60000000-0000-4000-8000-000000000005",
  ingredients: [
    {
      icon: "beurre",
      id: "70000000-0000-4000-8000-000000000504",
      nameShown: "Beurre doux 82 %, pour les moules",
      offerShown: null,
      offerTags: [],
      quantityShown: "20 g",
      type: "ingredient",
    },
    {
      icon: "citron",
      id: "70000000-0000-4000-8000-000000000505",
      nameShown: "Citron vert, zestes",
      offerShown: null,
      offerTags: [],
      quantityShown: "1 pièce",
      type: "ingredient",
    },
  ],
  ingredientsShown: "2 ingrédients",
  name: "Tartelette citron meringuée",
  printAvailable: true,
  stepTotals: "40 min de travail, 25 min de Four ventilé, 2 h de repos",
  steps: [
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000501",
      number: "1",
      restingTime: null,
      text: "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm en chassant l'air dans les angles, puis araser le bord au couteau. Piquer le fond.",
      workingTime: {
        shown: "15 min",
        value: "15",
      },
    },
    {
      appliance: {
        name: "Four ventilé",
        time: {
          shown: "25 min",
          value: "25",
        },
      },
      id: "80000000-0000-4000-8000-000000000502",
      number: "2",
      restingTime: null,
      text: "Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler à la sortie du four et laisser refroidir sur grille.",
      workingTime: null,
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000503",
      number: "3",
      restingTime: null,
      text: "Détendre la crème citron au fouet pour la lisser. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.",
      workingTime: {
        shown: "10 min",
        value: "10",
      },
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000504",
      number: "4",
      restingTime: {
        shown: "2 h",
        value: "120",
      },
      text: "Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement.",
      workingTime: null,
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000505",
      number: "5",
      restingTime: null,
      text: "Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau en gardant la flamme en mouvement.",
      workingTime: {
        shown: "15 min",
        value: "15",
      },
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000506",
      number: "6",
      restingTime: null,
      text: "Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.",
      workingTime: null,
    },
  ],
  values: {
    givenFor: "une pièce de 100 g",
    lines: [
      {
        label: "Énergie",
        muted: false,
        values: ["494 kcal"],
      },
      {
        label: "Matières grasses",
        muted: false,
        values: ["27 g"],
      },
      {
        label: "Sucres",
        muted: false,
        values: ["47 g"],
      },
      {
        label: "Sel",
        muted: false,
        values: ["0,13 g"],
      },
    ],
    state: "drawn",
    toType: [],
  },
  venueName: "Pâtisserie exemple",
};

export const TART_ALLERGENS_OF_THE_EXAMPLE: RecipeAllergensShown = {
  components: [
    {
      contained: [
        {
          icon: "wheat",
          key: "gluten",
          shown: "Gluten (blé)",
        },
        {
          icon: "egg",
          key: "eggs",
          shown: "Œufs",
        },
        {
          icon: "milk",
          key: "milk",
          shown: "Lait",
        },
      ],
      id: "70000000-0000-4000-8000-000000000501",
      kindShown: "Base",
      name: "Crème citron",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "wheat",
          key: "gluten",
          shown: "Gluten (blé)",
        },
        {
          icon: "egg",
          key: "eggs",
          shown: "Œufs",
        },
        {
          icon: "milk",
          key: "milk",
          shown: "Lait",
        },
      ],
      id: "70000000-0000-4000-8000-000000000502",
      kindShown: "Base",
      name: "Pâte sucrée",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "egg",
          key: "eggs",
          shown: "Œufs",
        },
      ],
      id: "70000000-0000-4000-8000-000000000503",
      kindShown: "Base",
      name: "Meringue italienne",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "milk",
          key: "milk",
          shown: "Lait",
        },
      ],
      id: "70000000-0000-4000-8000-000000000504",
      kindShown: "Ingrédient",
      name: "Beurre doux 82 %, pour les moules",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [],
      id: "70000000-0000-4000-8000-000000000505",
      kindShown: "Ingrédient, allergènes pas saisis",
      name: "Citron vert, zestes",
      noneShown: null,
      toType: {
        articleId: "20000000-0000-4000-8000-000000000001",
        kind: "article",
      },
      traces: [],
    },
  ],
  componentsShown: "Par composant, 1 à compléter",
  contained: [
    {
      broughtBy: "Crème citron, pâte sucrée, par farine T55",
      tag: {
        icon: "wheat",
        key: "gluten",
        shown: "Gluten (blé)",
      },
    },
    {
      broughtBy: "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides",
      tag: {
        icon: "egg",
        key: "eggs",
        shown: "Œufs",
      },
    },
    {
      broughtBy:
        "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %",
      tag: {
        icon: "milk",
        key: "milk",
        shown: "Lait",
      },
    },
  ],
  containedShown: "Contient, 3",
  notContained: [
    {
      icon: "shrimp",
      key: "crustaceans",
      shown: "Crustacés",
    },
    {
      icon: "fish",
      key: "fish",
      shown: "Poissons",
    },
    {
      icon: "arachide",
      key: "peanuts",
      shown: "Arachides",
    },
    {
      icon: "bean",
      key: "soybeans",
      shown: "Soja",
    },
    {
      icon: "nut",
      key: "nuts",
      shown: "Fruits à coque",
    },
    {
      icon: "celeri",
      key: "celery",
      shown: "Céleri",
    },
    {
      icon: "moutarde",
      key: "mustard",
      shown: "Moutarde",
    },
    {
      icon: "sesame",
      key: "sesame",
      shown: "Sésame",
    },
    {
      icon: "sulfites",
      key: "sulphites",
      shown: "Sulfites",
    },
    {
      icon: "lupin",
      key: "lupin",
      shown: "Lupin",
    },
    {
      icon: "shell",
      key: "molluscs",
      shown: "Mollusques",
    },
  ],
  notContainedShown: "Ne contient pas, 11",
  reservation: "sous réserve de Citron vert",
  text: "Tirés des composants, à jour du 30 nov. 2026.",
  traces: [],
  tracesShown: null,
};

export const TART_VALUES_OF_THE_EXAMPLE: RecipeValuesShown = {
  components: [
    {
      energyShown: "2 623 kcal",
      id: "70000000-0000-4000-8000-000000000501",
      name: "Crème citron",
      quantityShown: "600 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "1 889 kcal",
      id: "70000000-0000-4000-8000-000000000502",
      name: "Pâte sucrée",
      quantityShown: "360 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "1 265 kcal",
      id: "70000000-0000-4000-8000-000000000503",
      name: "Meringue italienne",
      quantityShown: "300 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "149 kcal",
      id: "70000000-0000-4000-8000-000000000504",
      name: "Beurre doux 82 %, pour les moules",
      quantityShown: "20 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: null,
      id: "70000000-0000-4000-8000-000000000505",
      name: "Citron vert, zestes",
      quantityShown: "1 pièce",
      toType: {
        articleId: "20000000-0000-4000-8000-000000000001",
        kind: "article",
      },
      tone: "warn",
      whyShown: "valeurs pas saisies",
    },
  ],
  componentsShown: "Par composant, une fournée",
  state: "drawn",
  table: {
    columns: ["Pour 100 g", "Une pièce"],
    rows: [
      {
        label: "Énergie",
        muted: false,
        values: ["494 kcal", "494 kcal"],
      },
      {
        label: "Matières grasses",
        muted: false,
        values: ["27 g", "27 g"],
      },
      {
        label: "dont saturées",
        muted: true,
        values: ["16 g", "16 g"],
      },
      {
        label: "Glucides",
        muted: false,
        values: ["57 g", "57 g"],
      },
      {
        label: "dont sucres",
        muted: true,
        values: ["47 g", "47 g"],
      },
      {
        label: "Protéines",
        muted: false,
        values: ["6,3 g", "6,3 g"],
      },
      {
        label: "Sel",
        muted: false,
        values: ["0,13 g", "0,13 g"],
      },
    ],
  },
  text: "Tirées des composants, cuisson comprise.",
};

export const COOKIE_SHEET_OF_THE_EXAMPLE: ShownRecipeSheet = {
  allergens: {
    contained: [
      {
        icon: "wheat",
        key: "gluten",
        shown: "Gluten (blé)",
      },
      {
        icon: "egg",
        key: "eggs",
        shown: "Œufs",
      },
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
    countShown: "4 sur 14",
    noneShown: null,
    toType: [],
    traces: [
      {
        icon: "nut",
        key: "nuts",
        shown: "Fruits à coque",
      },
    ],
  },
  bases: [],
  basesShown: "0 recette",
  batchShown: "24 pièces de 55 g",
  categoryId: "50000000-0000-4000-8000-000000000002",
  dayShown: "30 nov. 2026",
  facts: [
    {
      kind: "batch",
      said: "pièces",
      value: "24",
    },
    {
      kind: "working",
      said: "de travail",
      value: "27 min",
    },
    {
      kind: "appliance",
      said: "de Four ventilé",
      value: "12 min",
    },
  ],
  icon: "cookie",
  id: "60000000-0000-4000-8000-000000000007",
  ingredients: [
    {
      icon: "beurre",
      id: "70000000-0000-4000-8000-000000000701",
      nameShown: "Beurre doux 82 %",
      offerShown: null,
      offerTags: [],
      quantityShown: "330 g",
      type: "ingredient",
    },
    {
      icon: "sucre",
      id: "70000000-0000-4000-8000-000000000702",
      nameShown: "Sucre semoule",
      offerShown: null,
      offerTags: [],
      quantityShown: "200 g",
      type: "ingredient",
    },
    {
      icon: "farine",
      id: "70000000-0000-4000-8000-000000000703",
      nameShown: "Farine T55",
      offerShown: null,
      offerTags: [],
      quantityShown: "400 g",
      type: "ingredient",
    },
    {
      icon: "egg",
      id: "70000000-0000-4000-8000-000000000704",
      nameShown: "Oeufs entiers liquides",
      offerShown: null,
      offerTags: [],
      quantityShown: "200 g",
      type: "ingredient",
    },
    {
      icon: "chocolat",
      id: "70000000-0000-4000-8000-000000000705",
      nameShown: "Chocolat noir 64 %",
      offerShown: null,
      offerTags: [],
      quantityShown: "350 g",
      type: "ingredient",
    },
  ],
  ingredientsShown: "5 ingrédients",
  name: "Cookie chocolat",
  printAvailable: true,
  stepTotals: "27 min de travail, 12 min de Four ventilé",
  steps: [
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000701",
      number: "1",
      restingTime: null,
      text: "Crémer le beurre avec le sucre, ajouter les oeufs, la farine, puis le chocolat concassé.",
      workingTime: {
        shown: "15 min",
        value: "15",
      },
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000702",
      number: "2",
      restingTime: null,
      text: "Bouler la pâte en pièces de 75 g sur les plaques.",
      workingTime: {
        shown: "12 min",
        value: "12",
      },
    },
    {
      appliance: {
        name: "Four ventilé",
        time: {
          shown: "12 min",
          value: "12",
        },
      },
      id: "80000000-0000-4000-8000-000000000703",
      number: "3",
      restingTime: null,
      text: "Cuire à 175 °C, four ventilé, en gardant le coeur moelleux.",
      workingTime: null,
    },
  ],
  values: {
    givenFor: "une pièce de 55 g",
    lines: [
      {
        label: "Énergie",
        muted: false,
        values: ["285 kcal"],
      },
      {
        label: "Matières grasses",
        muted: false,
        values: ["18 g"],
      },
      {
        label: "Sucres",
        muted: false,
        values: ["14 g"],
      },
      {
        label: "Sel",
        muted: false,
        values: ["0,03 g"],
      },
    ],
    state: "drawn",
    toType: [],
  },
  venueName: "Pâtisserie exemple",
};

export const COOKIE_ALLERGENS_OF_THE_EXAMPLE: RecipeAllergensShown = {
  components: [
    {
      contained: [
        {
          icon: "milk",
          key: "milk",
          shown: "Lait",
        },
      ],
      id: "70000000-0000-4000-8000-000000000701",
      kindShown: "Ingrédient",
      name: "Beurre doux 82 %",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [],
      id: "70000000-0000-4000-8000-000000000702",
      kindShown: "Ingrédient",
      name: "Sucre semoule",
      noneShown: "aucun",
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "wheat",
          key: "gluten",
          shown: "Gluten (blé)",
        },
      ],
      id: "70000000-0000-4000-8000-000000000703",
      kindShown: "Ingrédient",
      name: "Farine T55",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "egg",
          key: "eggs",
          shown: "Œufs",
        },
      ],
      id: "70000000-0000-4000-8000-000000000704",
      kindShown: "Ingrédient",
      name: "Oeufs entiers liquides",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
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
      id: "70000000-0000-4000-8000-000000000705",
      kindShown: "Ingrédient",
      name: "Chocolat noir 64 %",
      noneShown: null,
      toType: null,
      traces: [
        {
          icon: "nut",
          key: "nuts",
          shown: "traces de fruits à coque",
        },
      ],
    },
  ],
  componentsShown: "Par composant, tous saisis",
  contained: [
    {
      broughtBy: "Farine T55",
      tag: {
        icon: "wheat",
        key: "gluten",
        shown: "Gluten (blé)",
      },
    },
    {
      broughtBy: "Oeufs entiers liquides",
      tag: {
        icon: "egg",
        key: "eggs",
        shown: "Œufs",
      },
    },
    {
      broughtBy: "Chocolat noir 64 %",
      tag: {
        icon: "bean",
        key: "soybeans",
        shown: "Soja",
      },
    },
    {
      broughtBy: "Beurre doux 82 %, chocolat noir 64 %",
      tag: {
        icon: "milk",
        key: "milk",
        shown: "Lait",
      },
    },
  ],
  containedShown: "Contient, 4",
  notContained: [
    {
      icon: "shrimp",
      key: "crustaceans",
      shown: "Crustacés",
    },
    {
      icon: "fish",
      key: "fish",
      shown: "Poissons",
    },
    {
      icon: "arachide",
      key: "peanuts",
      shown: "Arachides",
    },
    {
      icon: "celeri",
      key: "celery",
      shown: "Céleri",
    },
    {
      icon: "moutarde",
      key: "mustard",
      shown: "Moutarde",
    },
    {
      icon: "sesame",
      key: "sesame",
      shown: "Sésame",
    },
    {
      icon: "sulfites",
      key: "sulphites",
      shown: "Sulfites",
    },
    {
      icon: "lupin",
      key: "lupin",
      shown: "Lupin",
    },
    {
      icon: "shell",
      key: "molluscs",
      shown: "Mollusques",
    },
  ],
  notContainedShown: "Ne contient pas, 9",
  reservation: null,
  text: "Tirés des composants, à jour du 30 nov. 2026.",
  traces: [
    {
      broughtBy: "Chocolat noir 64 %",
      tag: {
        icon: "nut",
        key: "nuts",
        shown: "Fruits à coque",
      },
    },
  ],
  tracesShown: "Peut contenir, 1",
};

export const COOKIE_VALUES_OF_THE_EXAMPLE: RecipeValuesShown = {
  components: [
    {
      energyShown: "2 454 kcal",
      id: "70000000-0000-4000-8000-000000000701",
      name: "Beurre doux 82 %",
      quantityShown: "330 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "800 kcal",
      id: "70000000-0000-4000-8000-000000000702",
      name: "Sucre semoule",
      quantityShown: "200 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "1 355 kcal",
      id: "70000000-0000-4000-8000-000000000703",
      name: "Farine T55",
      quantityShown: "400 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "283 kcal",
      id: "70000000-0000-4000-8000-000000000704",
      name: "Oeufs entiers liquides",
      quantityShown: "200 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "1 937 kcal",
      id: "70000000-0000-4000-8000-000000000705",
      name: "Chocolat noir 64 %",
      quantityShown: "350 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
  ],
  componentsShown: "Par composant, une fournée",
  state: "drawn",
  table: {
    columns: ["Pour 100 g", "Une pièce"],
    rows: [
      {
        label: "Énergie",
        muted: false,
        values: ["517 kcal", "285 kcal"],
      },
      {
        label: "Matières grasses",
        muted: false,
        values: ["33 g", "18 g"],
      },
      {
        label: "dont saturées",
        muted: true,
        values: ["20 g", "11 g"],
      },
      {
        label: "Glucides",
        muted: false,
        values: ["47 g", "26 g"],
      },
      {
        label: "dont sucres",
        muted: true,
        values: ["25 g", "14 g"],
      },
      {
        label: "Protéines",
        muted: false,
        values: ["7,2 g", "4,0 g"],
      },
      {
        label: "Sel",
        muted: false,
        values: ["0,06 g", "0,03 g"],
      },
    ],
  },
  text: "Tirées des composants, cuisson comprise.",
};

export const PARIS_BREST_SHEET_OF_THE_EXAMPLE: ShownRecipeSheet = {
  allergens: {
    contained: [
      {
        icon: "wheat",
        key: "gluten",
        shown: "Gluten (blé)",
      },
      {
        icon: "egg",
        key: "eggs",
        shown: "Œufs",
      },
      {
        icon: "milk",
        key: "milk",
        shown: "Lait",
      },
    ],
    countShown: "3 sur 14",
    noneShown: null,
    toType: [],
    traces: [],
  },
  bases: [
    {
      categoryId: "50000000-0000-4000-8000-000000000005",
      icon: "creme",
      id: "70000000-0000-4000-8000-000000000901",
      nameShown: "Crème pâtissière vanille",
      quantityShown: "360 g",
      recipeId: "60000000-0000-4000-8000-000000000001",
    },
  ],
  basesShown: "1 recette",
  batchShown: "10 pièces",
  categoryId: "50000000-0000-4000-8000-000000000003",
  dayShown: "30 nov. 2026",
  facts: [
    {
      kind: "batch",
      said: "pièces",
      value: "10",
    },
    {
      kind: "working",
      said: "de travail",
      value: "33 min",
    },
    {
      kind: "appliance",
      said: "de Four ventilé",
      value: "40 min",
    },
  ],
  icon: "paris-brest",
  id: "60000000-0000-4000-8000-000000000009",
  ingredients: [
    {
      icon: "beurre",
      id: "70000000-0000-4000-8000-000000000902",
      nameShown: "Beurre doux 82 %",
      offerShown: null,
      offerTags: [],
      quantityShown: "450 g",
      type: "ingredient",
    },
    {
      icon: "farine",
      id: "70000000-0000-4000-8000-000000000903",
      nameShown: "Farine T55",
      offerShown: null,
      offerTags: [],
      quantityShown: "200 g",
      type: "ingredient",
    },
    {
      icon: "egg",
      id: "70000000-0000-4000-8000-000000000904",
      nameShown: "Oeufs entiers liquides",
      offerShown: null,
      offerTags: [],
      quantityShown: "850 g",
      type: "ingredient",
    },
  ],
  ingredientsShown: "3 ingrédients",
  name: "Paris-brest individuel",
  printAvailable: true,
  stepTotals: "33 min de travail, 40 min de Four ventilé",
  steps: [
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000901",
      number: "1",
      restingTime: null,
      text: "Porter le beurre à ébullition avec l'eau, dessécher la farine, puis incorporer les oeufs.",
      workingTime: {
        shown: "15 min",
        value: "15",
      },
    },
    {
      appliance: {
        name: "Four ventilé",
        time: {
          shown: "40 min",
          value: "40",
        },
      },
      id: "80000000-0000-4000-8000-000000000902",
      number: "2",
      restingTime: null,
      text: "Pocher dix couronnes et les cuire à 170 °C, four ventilé, sans ouvrir la porte.",
      workingTime: {
        shown: "10 min",
        value: "10",
      },
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000903",
      number: "3",
      restingTime: null,
      text: "Couper les couronnes refroidies et les garnir de crème pâtissière.",
      workingTime: {
        shown: "8 min",
        value: "8",
      },
    },
  ],
  values: {
    givenFor: "une pièce",
    lines: [
      {
        label: "Énergie",
        muted: false,
        values: ["621 kcal"],
      },
      {
        label: "Matières grasses",
        muted: false,
        values: ["48 g"],
      },
      {
        label: "Sucres",
        muted: false,
        values: ["13 g"],
      },
      {
        label: "Sel",
        muted: false,
        values: ["0,40 g"],
      },
    ],
    state: "drawn",
    toType: [
      {
        detail: "poids d'une pièce après cuisson à saisir",
        label: "Pour 100 g",
        opens: {
          kind: "yield",
        },
      },
    ],
  },
  venueName: "Pâtisserie exemple",
};

export const PARIS_BREST_ALLERGENS_OF_THE_EXAMPLE: RecipeAllergensShown = {
  components: [
    {
      contained: [
        {
          icon: "wheat",
          key: "gluten",
          shown: "Gluten (blé)",
        },
        {
          icon: "egg",
          key: "eggs",
          shown: "Œufs",
        },
      ],
      id: "70000000-0000-4000-8000-000000000901",
      kindShown: "Base",
      name: "Crème pâtissière vanille",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "milk",
          key: "milk",
          shown: "Lait",
        },
      ],
      id: "70000000-0000-4000-8000-000000000902",
      kindShown: "Ingrédient",
      name: "Beurre doux 82 %",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "wheat",
          key: "gluten",
          shown: "Gluten (blé)",
        },
      ],
      id: "70000000-0000-4000-8000-000000000903",
      kindShown: "Ingrédient",
      name: "Farine T55",
      noneShown: null,
      toType: null,
      traces: [],
    },
    {
      contained: [
        {
          icon: "egg",
          key: "eggs",
          shown: "Œufs",
        },
      ],
      id: "70000000-0000-4000-8000-000000000904",
      kindShown: "Ingrédient",
      name: "Oeufs entiers liquides",
      noneShown: null,
      toType: null,
      traces: [],
    },
  ],
  componentsShown: "Par composant, tous saisis",
  contained: [
    {
      broughtBy: "Crème pâtissière vanille, farine T55, par farine T55",
      tag: {
        icon: "wheat",
        key: "gluten",
        shown: "Gluten (blé)",
      },
    },
    {
      broughtBy: "Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides",
      tag: {
        icon: "egg",
        key: "eggs",
        shown: "Œufs",
      },
    },
    {
      broughtBy: "Beurre doux 82 %",
      tag: {
        icon: "milk",
        key: "milk",
        shown: "Lait",
      },
    },
  ],
  containedShown: "Contient, 3",
  notContained: [
    {
      icon: "shrimp",
      key: "crustaceans",
      shown: "Crustacés",
    },
    {
      icon: "fish",
      key: "fish",
      shown: "Poissons",
    },
    {
      icon: "arachide",
      key: "peanuts",
      shown: "Arachides",
    },
    {
      icon: "bean",
      key: "soybeans",
      shown: "Soja",
    },
    {
      icon: "nut",
      key: "nuts",
      shown: "Fruits à coque",
    },
    {
      icon: "celeri",
      key: "celery",
      shown: "Céleri",
    },
    {
      icon: "moutarde",
      key: "mustard",
      shown: "Moutarde",
    },
    {
      icon: "sesame",
      key: "sesame",
      shown: "Sésame",
    },
    {
      icon: "sulfites",
      key: "sulphites",
      shown: "Sulfites",
    },
    {
      icon: "lupin",
      key: "lupin",
      shown: "Lupin",
    },
    {
      icon: "shell",
      key: "molluscs",
      shown: "Mollusques",
    },
  ],
  notContainedShown: "Ne contient pas, 11",
  reservation: null,
  text: "Tirés des composants, à jour du 30 nov. 2026.",
  traces: [],
  tracesShown: null,
};

export const PARIS_BREST_VALUES_OF_THE_EXAMPLE: RecipeValuesShown = {
  components: [
    {
      energyShown: "979 kcal",
      id: "70000000-0000-4000-8000-000000000901",
      name: "Crème pâtissière vanille",
      quantityShown: "360 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "3 346 kcal",
      id: "70000000-0000-4000-8000-000000000902",
      name: "Beurre doux 82 %",
      quantityShown: "450 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "678 kcal",
      id: "70000000-0000-4000-8000-000000000903",
      name: "Farine T55",
      quantityShown: "200 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
    {
      energyShown: "1 202 kcal",
      id: "70000000-0000-4000-8000-000000000904",
      name: "Oeufs entiers liquides",
      quantityShown: "850 g",
      toType: null,
      tone: "plain",
      whyShown: null,
    },
  ],
  componentsShown: "Par composant, une fournée",
  state: "drawn",
  table: {
    columns: ["Une pièce"],
    rows: [
      {
        label: "Énergie",
        muted: false,
        values: ["621 kcal"],
      },
      {
        label: "Matières grasses",
        muted: false,
        values: ["48 g"],
      },
      {
        label: "dont saturées",
        muted: true,
        values: ["27 g"],
      },
      {
        label: "Glucides",
        muted: false,
        values: ["30 g"],
      },
      {
        label: "dont sucres",
        muted: true,
        values: ["13 g"],
      },
      {
        label: "Protéines",
        muted: false,
        values: ["17 g"],
      },
      {
        label: "Sel",
        muted: false,
        values: ["0,40 g"],
      },
    ],
  },
  text: "Tirées des composants, cuisson comprise.",
};
