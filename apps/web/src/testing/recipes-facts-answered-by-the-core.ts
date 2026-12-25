import type {
  RecipeAllergensShown,
  RecipeLabelShown,
  RecipeValuesShown,
  ShownRecipeSheet,
} from "../api/bindings.ts";

// Examples, on the fictional example data set (CPT-26.15): the technical sheets of the tartelette,
// the cookie and the Paris-brest and the two details of their allergens and values, as the core
// answers them on the example data on SQLite, `read_recipe_sheet`, `read_recipe_allergens` and
// `read_recipe_values`, word for word (dumped from `ExampleOnSqlite` of
// `src-tauri/tests/labelling_support` on 2026-12-25); and the tabs Étiquette of those three, of
// the crème citron and of the thé vert sencha, with the sheets of the last two, `read_recipe_label`
// (CPT-26.9, dumped the same way the same day).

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

export const TART_LABEL_OF_THE_EXAMPLE: RecipeLabelShown = {
  allergens: [
    {
      broughtBy: "Crème citron, pâte sucrée, par farine T55",
      tag: { icon: "wheat", key: "gluten", shown: "Gluten (blé)" },
    },
    {
      broughtBy: "Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides",
      tag: { icon: "egg", key: "eggs", shown: "Œufs" },
    },
    {
      broughtBy:
        "Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 %",
      tag: { icon: "milk", key: "milk", shown: "Lait" },
    },
  ],
  allergensShown: "3 sur 14, tirés des composants",
  label: {
    declaration:
      "Pour 100 g : énergie 2 065 kJ / 494 kcal ; matières grasses 27 g, dont acides gras saturés 16 g ; glucides 57 g, dont sucres 47 g ; protéines 6,3 g ; sel 0,13 g.",
    foot: "Pâtisserie exemple, fait le 30 nov. 2026",
    list: [
      { bold: true, text: "Ingrédients : " },
      { bold: false, text: "crème citron (jus de citron, " },
      { bold: true, text: "beurre" },
      { bold: false, text: ", sucre, crème pâtissière vanille (" },
      { bold: true, text: "œufs" },
      { bold: false, text: ", sucre, farine de " },
      { bold: true, text: "blé" },
      { bold: false, text: "), " },
      { bold: true, text: "œufs" },
      { bold: false, text: "), pâte sucrée (farine de " },
      { bold: true, text: "blé" },
      { bold: false, text: ", " },
      { bold: true, text: "beurre" },
      { bold: false, text: ", sucre, " },
      { bold: true, text: "œufs" },
      { bold: false, text: "), meringue italienne (sucre, " },
      { bold: true, text: "œufs" },
      { bold: false, text: "), citron vert, " },
      { bold: true, text: "beurre" },
      { bold: false, text: "." },
    ],
    name: "Tartelette citron meringuée",
    sizeShown: "70 × 42,3 mm",
    traces: null,
  },
  notContained: [
    { icon: "shrimp", key: "crustaceans", shown: "Crustacés" },
    { icon: "fish", key: "fish", shown: "Poissons" },
    { icon: "arachide", key: "peanuts", shown: "Arachides" },
    { icon: "bean", key: "soybeans", shown: "Soja" },
    { icon: "nut", key: "nuts", shown: "Fruits à coque" },
    { icon: "celeri", key: "celery", shown: "Céleri" },
    { icon: "moutarde", key: "mustard", shown: "Moutarde" },
    { icon: "sesame", key: "sesame", shown: "Sésame" },
    { icon: "sulfites", key: "sulphites", shown: "Sulfites" },
    { icon: "lupin", key: "lupin", shown: "Lupin" },
    { icon: "shell", key: "molluscs", shown: "Mollusques" },
  ],
  notContainedShown: "11, sous réserve de Citron vert",
  toType: [
    {
      detail: "allergènes et valeurs pas saisis",
      label: "Citron vert",
      opens: { articleId: "20000000-0000-4000-8000-000000000001", kind: "article" },
    },
  ],
  traces: [],
  tracesShown: null,
  values: {
    shown: "tirées des composants, cuisson comprise",
    state: "drawn",
    table: {
      columns: ["Pour 100 g", "Une pièce"],
      rows: [
        { label: "Énergie", muted: false, values: ["494 kcal", "494 kcal"] },
        { label: "Matières grasses", muted: false, values: ["27 g", "27 g"] },
        { label: "dont saturées", muted: true, values: ["16 g", "16 g"] },
        { label: "Glucides", muted: false, values: ["57 g", "57 g"] },
        { label: "dont sucres", muted: true, values: ["47 g", "47 g"] },
        { label: "Protéines", muted: false, values: ["6,3 g", "6,3 g"] },
        { label: "Sel", muted: false, values: ["0,13 g", "0,13 g"] },
      ],
    },
  },
};

export const COOKIE_LABEL_OF_THE_EXAMPLE: RecipeLabelShown = {
  allergens: [
    { broughtBy: "Farine T55", tag: { icon: "wheat", key: "gluten", shown: "Gluten (blé)" } },
    { broughtBy: "Oeufs entiers liquides", tag: { icon: "egg", key: "eggs", shown: "Œufs" } },
    { broughtBy: "Chocolat noir 64 %", tag: { icon: "bean", key: "soybeans", shown: "Soja" } },
    {
      broughtBy: "Beurre doux 82 %, chocolat noir 64 %",
      tag: { icon: "milk", key: "milk", shown: "Lait" },
    },
  ],
  allergensShown: "4 sur 14, tirés des composants",
  label: {
    declaration:
      "Pour 100 g : énergie 2 157 kJ / 517 kcal ; matières grasses 33 g, dont acides gras saturés 20 g ; glucides 47 g, dont sucres 25 g ; protéines 7,2 g ; sel 0,06 g.",
    foot: "Pâtisserie exemple, fait le 30 nov. 2026",
    list: [
      { bold: true, text: "Ingrédients : " },
      { bold: false, text: "farine de " },
      { bold: true, text: "blé" },
      {
        bold: false,
        text: ", chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de ",
      },
      { bold: true, text: "soja" },
      { bold: false, text: ", " },
      { bold: true, text: "lait" },
      { bold: false, text: " entier en poudre), " },
      { bold: true, text: "beurre" },
      { bold: false, text: ", sucre, " },
      { bold: true, text: "œufs" },
      { bold: false, text: "." },
    ],
    name: "Cookie chocolat",
    sizeShown: "70 × 42,3 mm",
    traces: "Peut contenir : fruits à coque.",
  },
  notContained: [
    { icon: "shrimp", key: "crustaceans", shown: "Crustacés" },
    { icon: "fish", key: "fish", shown: "Poissons" },
    { icon: "arachide", key: "peanuts", shown: "Arachides" },
    { icon: "celeri", key: "celery", shown: "Céleri" },
    { icon: "moutarde", key: "mustard", shown: "Moutarde" },
    { icon: "sesame", key: "sesame", shown: "Sésame" },
    { icon: "sulfites", key: "sulphites", shown: "Sulfites" },
    { icon: "lupin", key: "lupin", shown: "Lupin" },
    { icon: "shell", key: "molluscs", shown: "Mollusques" },
  ],
  notContainedShown: "9",
  toType: [],
  traces: [
    { broughtBy: "Chocolat noir 64 %", tag: { icon: "nut", key: "nuts", shown: "Fruits à coque" } },
  ],
  tracesShown: "1, les traces de ses composants",
  values: {
    shown: "tirées des composants, cuisson comprise",
    state: "drawn",
    table: {
      columns: ["Pour 100 g", "Une pièce"],
      rows: [
        { label: "Énergie", muted: false, values: ["517 kcal", "285 kcal"] },
        { label: "Matières grasses", muted: false, values: ["33 g", "18 g"] },
        { label: "dont saturées", muted: true, values: ["20 g", "11 g"] },
        { label: "Glucides", muted: false, values: ["47 g", "26 g"] },
        { label: "dont sucres", muted: true, values: ["25 g", "14 g"] },
        { label: "Protéines", muted: false, values: ["7,2 g", "4,0 g"] },
        { label: "Sel", muted: false, values: ["0,06 g", "0,03 g"] },
      ],
    },
  },
};

export const PARIS_BREST_LABEL_OF_THE_EXAMPLE: RecipeLabelShown = {
  allergens: [
    {
      broughtBy: "Crème pâtissière vanille, farine T55, par farine T55",
      tag: { icon: "wheat", key: "gluten", shown: "Gluten (blé)" },
    },
    {
      broughtBy: "Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides",
      tag: { icon: "egg", key: "eggs", shown: "Œufs" },
    },
    { broughtBy: "Beurre doux 82 %", tag: { icon: "milk", key: "milk", shown: "Lait" } },
  ],
  allergensShown: "3 sur 14, tirés des composants",
  label: {
    declaration: null,
    foot: "Pâtisserie exemple, fait le 30 nov. 2026",
    list: [
      { bold: true, text: "Ingrédients : " },
      { bold: true, text: "œufs" },
      { bold: false, text: ", " },
      { bold: true, text: "beurre" },
      { bold: false, text: ", crème pâtissière vanille (" },
      { bold: true, text: "œufs" },
      { bold: false, text: ", sucre, farine de " },
      { bold: true, text: "blé" },
      { bold: false, text: "), farine de " },
      { bold: true, text: "blé" },
      { bold: false, text: "." },
    ],
    name: "Paris-brest individuel",
    sizeShown: "70 × 42,3 mm",
    traces: null,
  },
  notContained: [
    { icon: "shrimp", key: "crustaceans", shown: "Crustacés" },
    { icon: "fish", key: "fish", shown: "Poissons" },
    { icon: "arachide", key: "peanuts", shown: "Arachides" },
    { icon: "bean", key: "soybeans", shown: "Soja" },
    { icon: "nut", key: "nuts", shown: "Fruits à coque" },
    { icon: "celeri", key: "celery", shown: "Céleri" },
    { icon: "moutarde", key: "mustard", shown: "Moutarde" },
    { icon: "sesame", key: "sesame", shown: "Sésame" },
    { icon: "sulfites", key: "sulphites", shown: "Sulfites" },
    { icon: "lupin", key: "lupin", shown: "Lupin" },
    { icon: "shell", key: "molluscs", shown: "Mollusques" },
  ],
  notContainedShown: "11",
  toType: [
    {
      detail: "les valeurs pour 100 g l'attendent, l'étiquette les imprime sans",
      label: "Poids après cuisson à saisir",
      opens: { kind: "yield" },
    },
  ],
  traces: [],
  tracesShown: null,
  values: {
    shown: "tirées des composants, cuisson comprise ; pour 100 g, le poids après cuisson manque",
    state: "drawn",
    table: {
      columns: ["Une pièce"],
      rows: [
        { label: "Énergie", muted: false, values: ["621 kcal"] },
        { label: "Matières grasses", muted: false, values: ["48 g"] },
        { label: "dont saturées", muted: true, values: ["27 g"] },
        { label: "Glucides", muted: false, values: ["30 g"] },
        { label: "dont sucres", muted: true, values: ["13 g"] },
        { label: "Protéines", muted: false, values: ["17 g"] },
        { label: "Sel", muted: false, values: ["0,40 g"] },
      ],
    },
  },
};

export const LEMON_CURD_SHEET_OF_THE_EXAMPLE: ShownRecipeSheet = {
  allergens: {
    contained: [
      { icon: "wheat", key: "gluten", shown: "Gluten (blé)" },
      { icon: "egg", key: "eggs", shown: "Œufs" },
      { icon: "milk", key: "milk", shown: "Lait" },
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
      id: "70000000-0000-4000-8000-000000000302",
      nameShown: "Crème pâtissière vanille",
      quantityShown: "360 g",
      recipeId: "60000000-0000-4000-8000-000000000001",
    },
  ],
  basesShown: "1 recette",
  batchShown: "1,5 kg",
  categoryId: "50000000-0000-4000-8000-000000000005",
  dayShown: "30 nov. 2026",
  facts: [
    { kind: "batch", said: "kg", value: "1,5" },
    { kind: "working", said: "de travail", value: "25 min" },
    { kind: "appliance", said: "de Plaque à induction", value: "10 min" },
    { kind: "resting", said: "de repos", value: "2 h" },
  ],
  icon: "creme",
  id: "60000000-0000-4000-8000-000000000003",
  ingredients: [
    {
      icon: "citron",
      id: "70000000-0000-4000-8000-000000000301",
      nameShown: "Citron jaune, jus et zestes",
      offerShown: null,
      offerTags: [],
      quantityShown: "10 pièces",
      type: "ingredient",
    },
    {
      icon: "beurre",
      id: "70000000-0000-4000-8000-000000000303",
      nameShown: "Beurre doux 82 %",
      offerShown: null,
      offerTags: [],
      quantityShown: "460 g",
      type: "ingredient",
    },
    {
      icon: "sucre",
      id: "70000000-0000-4000-8000-000000000304",
      nameShown: "Sucre semoule",
      offerShown: null,
      offerTags: [],
      quantityShown: "400 g",
      type: "ingredient",
    },
    {
      icon: "egg",
      id: "70000000-0000-4000-8000-000000000305",
      nameShown: "Oeufs entiers liquides",
      offerShown: null,
      offerTags: [],
      quantityShown: "225 g",
      type: "ingredient",
    },
  ],
  ingredientsShown: "4 ingrédients",
  name: "Crème citron",
  printAvailable: true,
  stepTotals: "25 min de travail, 10 min de Plaque à induction, 2 h de repos",
  steps: [
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000301",
      number: "1",
      restingTime: null,
      text: "Zester et presser les citrons.",
      workingTime: { shown: "10 min", value: "10" },
    },
    {
      appliance: { name: "Plaque à induction", time: { shown: "10 min", value: "10" } },
      id: "80000000-0000-4000-8000-000000000302",
      number: "2",
      restingTime: null,
      text: "Cuire le jus avec le sucre et les oeufs jusqu'à ce que la crème nappe, puis lisser la crème pâtissière dedans.",
      workingTime: { shown: "10 min", value: "10" },
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000000303",
      number: "3",
      restingTime: { shown: "2 h", value: "120" },
      text: "Incorporer le beurre en morceaux au mixeur, filmer au contact et réserver au froid.",
      workingTime: { shown: "5 min", value: "5" },
    },
  ],
  values: {
    givenFor: "pour 100 g",
    lines: [
      { label: "Énergie", muted: false, values: ["437 kcal"] },
      { label: "Matières grasses", muted: false, values: ["29 g"] },
      { label: "Sucres", muted: false, values: ["37 g"] },
      { label: "Sel", muted: false, values: ["0,12 g"] },
    ],
    state: "drawn",
    toType: [],
  },
  venueName: "Pâtisserie exemple",
};

export const LEMON_CURD_LABEL_OF_THE_EXAMPLE: RecipeLabelShown = {
  allergens: [
    {
      broughtBy: "Crème pâtissière vanille, par farine T55",
      tag: { icon: "wheat", key: "gluten", shown: "Gluten (blé)" },
    },
    {
      broughtBy: "Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides",
      tag: { icon: "egg", key: "eggs", shown: "Œufs" },
    },
    { broughtBy: "Beurre doux 82 %", tag: { icon: "milk", key: "milk", shown: "Lait" } },
  ],
  allergensShown: "3 sur 14, tirés des composants",
  label: {
    declaration:
      "Pour 100 g : énergie 1 822 kJ / 437 kcal ; matières grasses 29 g, dont acides gras saturés 17 g ; glucides 39 g, dont sucres 37 g ; protéines 5,6 g ; sel 0,12 g.",
    foot: "Pâtisserie exemple, fait le 30 nov. 2026",
    list: [
      { bold: true, text: "Ingrédients : " },
      { bold: false, text: "jus de citron, " },
      { bold: true, text: "beurre" },
      { bold: false, text: ", sucre, crème pâtissière vanille (" },
      { bold: true, text: "œufs" },
      { bold: false, text: ", sucre, farine de " },
      { bold: true, text: "blé" },
      { bold: false, text: "), " },
      { bold: true, text: "œufs" },
      { bold: false, text: "." },
    ],
    name: "Crème citron",
    sizeShown: "70 × 42,3 mm",
    traces: null,
  },
  notContained: [
    { icon: "shrimp", key: "crustaceans", shown: "Crustacés" },
    { icon: "fish", key: "fish", shown: "Poissons" },
    { icon: "arachide", key: "peanuts", shown: "Arachides" },
    { icon: "bean", key: "soybeans", shown: "Soja" },
    { icon: "nut", key: "nuts", shown: "Fruits à coque" },
    { icon: "celeri", key: "celery", shown: "Céleri" },
    { icon: "moutarde", key: "mustard", shown: "Moutarde" },
    { icon: "sesame", key: "sesame", shown: "Sésame" },
    { icon: "sulfites", key: "sulphites", shown: "Sulfites" },
    { icon: "lupin", key: "lupin", shown: "Lupin" },
    { icon: "shell", key: "molluscs", shown: "Mollusques" },
  ],
  notContainedShown: "11",
  toType: [],
  traces: [],
  tracesShown: null,
  values: {
    shown: "pour 100 g de ce qu'elle donne, tirées des composants, cuisson comprise",
    state: "drawn",
    table: {
      columns: ["Pour 100 g"],
      rows: [
        { label: "Énergie", muted: false, values: ["437 kcal"] },
        { label: "Matières grasses", muted: false, values: ["29 g"] },
        { label: "dont saturées", muted: true, values: ["17 g"] },
        { label: "Glucides", muted: false, values: ["39 g"] },
        { label: "dont sucres", muted: true, values: ["37 g"] },
        { label: "Protéines", muted: false, values: ["5,6 g"] },
        { label: "Sel", muted: false, values: ["0,12 g"] },
      ],
    },
  },
};

export const TEA_SHEET_OF_THE_EXAMPLE: ShownRecipeSheet = {
  allergens: {
    contained: [{ icon: "milk", key: "milk", shown: "Lait" }],
    countShown: "1 sur 14",
    noneShown: null,
    toType: [],
    traces: [],
  },
  bases: [],
  basesShown: "0 recette",
  batchShown: "1 tasse",
  categoryId: "50000000-0000-4000-8000-000000000006",
  dayShown: "30 nov. 2026",
  facts: [
    { kind: "batch", said: "tasse", value: "1" },
    { kind: "working", said: "de travail", value: "1 min" },
    { kind: "appliance", said: "de Bouilloire", value: "2 min" },
    { kind: "resting", said: "de repos", value: "3 min" },
  ],
  icon: "tasse-the",
  id: "60000000-0000-4000-8000-000000000011",
  ingredients: [
    {
      icon: "the",
      id: "70000000-0000-4000-8000-000000001101",
      nameShown: "Thé vert en vrac",
      offerShown: null,
      offerTags: [],
      quantityShown: "4 g",
      type: "resold_as_it_is",
    },
    {
      icon: "sucre",
      id: "70000000-0000-4000-8000-000000001102",
      nameShown: "Sucre semoule, 1 morceau",
      offerShown: null,
      offerTags: [],
      quantityShown: "5 g",
      type: "ingredient",
    },
    {
      icon: "milk",
      id: "70000000-0000-4000-8000-000000001103",
      nameShown: "Lait entier",
      offerShown: null,
      offerTags: [],
      quantityShown: "20 ml",
      type: "ingredient",
    },
  ],
  ingredientsShown: "3 ingrédients",
  name: "Thé vert sencha",
  printAvailable: true,
  stepTotals: "1 min de travail, 2 min de Bouilloire, 3 min de repos",
  steps: [
    {
      appliance: { name: "Bouilloire", time: { shown: "2 min", value: "2" } },
      id: "80000000-0000-4000-8000-000000001101",
      number: "1",
      restingTime: null,
      text: "Chauffer l'eau à 80 °C, pas plus, pour ne pas brûler les feuilles.",
      workingTime: null,
    },
    {
      appliance: null,
      id: "80000000-0000-4000-8000-000000001102",
      number: "2",
      restingTime: { shown: "3 min", value: "3" },
      text: "Infuser 3 minutes dans la théière, retirer les feuilles et servir avec le sucre à part.",
      workingTime: { shown: "1 min", value: "1" },
    },
  ],
  values: { shown: "aucune", state: "none" },
  venueName: "Pâtisserie exemple",
};

export const TEA_LABEL_OF_THE_EXAMPLE: RecipeLabelShown = {
  allergens: [
    {
      broughtBy: "Sur demande, par lait entier",
      tag: { icon: "milk", key: "milk", shown: "Lait" },
    },
  ],
  allergensShown: "1 sur 14, tirés des composants",
  label: {
    declaration: null,
    foot: "Pâtisserie exemple, fait le 30 nov. 2026",
    list: [
      { bold: true, text: "Ingrédients : " },
      { bold: false, text: "sucre, thé vert en vrac" },
      { bold: false, text: "." },
    ],
    name: "Thé vert sencha",
    sizeShown: "70 × 42,3 mm",
    traces: null,
  },
  notContained: [
    { icon: "wheat", key: "gluten", shown: "Gluten" },
    { icon: "shrimp", key: "crustaceans", shown: "Crustacés" },
    { icon: "egg", key: "eggs", shown: "Œufs" },
    { icon: "fish", key: "fish", shown: "Poissons" },
    { icon: "arachide", key: "peanuts", shown: "Arachides" },
    { icon: "bean", key: "soybeans", shown: "Soja" },
    { icon: "nut", key: "nuts", shown: "Fruits à coque" },
    { icon: "celeri", key: "celery", shown: "Céleri" },
    { icon: "moutarde", key: "mustard", shown: "Moutarde" },
    { icon: "sesame", key: "sesame", shown: "Sésame" },
    { icon: "sulfites", key: "sulphites", shown: "Sulfites" },
    { icon: "lupin", key: "lupin", shown: "Lupin" },
    { icon: "shell", key: "molluscs", shown: "Mollusques" },
  ],
  notContainedShown: "13",
  toType: [],
  traces: [],
  tracesShown: null,
  values: {
    shown: "aucune",
    state: "none",
    text: "Sans valeurs nutritionnelles, comme marqué dans son rendement : ses allergènes seuls sont donnés.",
  },
};
