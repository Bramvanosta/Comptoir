import { readFileSync } from "node:fs";
import type { ErrorDto, ProductLabelsOfARecipe, ProductLabelsWritten } from "../api/bindings.ts";

// Examples, on the fictional example data set (CPT-26.15) and two recipes of the tests added to it,
// "Recette mi-longue exemple" and "Recette longue exemple" (src-tauri/tests/product_labels.rs): the
// product labels of the tartelette, the cookie and those two recipes as the core writes them at
// noon on 30 November 2026, `write_product_labels`, word for word, for each sheet the steps of the
// component tests reach, the sheet asked drawn by `sips` with its cuts, 595 by 842 pixels (dumped
// from `write_product_labels_inner` on that set on 2026-12-25, CPT-26.12). The identifiers of the
// documents are examples: the core gives each sheet written one of its own.

/** A sheet drawn, as the core answers it. */
const sheetOf = (file: string) => ({
  mediaType: "image/png",
  base64: readFileSync(new URL(`./photos/${file}`, import.meta.url)).toString("base64"),
});

const TART = "60000000-0000-4000-8000-000000000005";
const COOKIE = "60000000-0000-4000-8000-000000000007";
/** The two recipes of the tests, in the category of the entremets. */
export const MID = "72000000-0000-4000-8000-000000000001";
export const LONG = "72000000-0000-4000-8000-000000000002";

const PAGE_SHOWN = "A4, 21 étiquettes de 70 × 42,3 mm";

/** What the core says the tartelette misses, word for word. */
export const TARTELETTE_SAID =
  "Tartelette citron meringuée : citron vert, allergènes et valeurs pas saisis. Ses étiquettes impriment ce qui est connu.";

/** What the core writes for the recipes given, the day typed and the sheet asked. */
export type ProductLabelsAnswered = {
  readonly labels: ProductLabelsOfARecipe[];
  readonly made: string | null;
  readonly sheet: number;
  readonly answer: ProductLabelsWritten;
};

/** The tartelette at 12 and the cookie at 9 on the sheet, as the cookie was added. */
export const TARTELETTE_AND_COOKIE: ProductLabelsWritten = {
  document: "90000000-0000-4000-8000-000000002602",
  preview: sheetOf("produit-t12-c9.png"),
  sheet: 1,
  sheets: 1,
  pageShown: PAGE_SHOWN,
  countShown: "21 sur 21",
  madeShown: "30 nov. 2026",
  recipes: [
    { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
    { recipeId: COOKIE, labels: 9, shown: null, doesNotFit: false },
  ],
  said: [TARTELETTE_SAID],
};

/** Every sheet the steps of the tests reach, in their order. */
export const PRODUCT_LABELS_ANSWERED: readonly ProductLabelsAnswered[] = [
  {
    labels: [{ recipeId: TART, labels: null }],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002601",
      preview: sheetOf("produit-t12.png"),
      sheet: 1,
      sheets: 1,
      pageShown: PAGE_SHOWN,
      countShown: "12 sur 21",
      madeShown: "30 nov. 2026",
      recipes: [{ recipeId: TART, labels: 12, shown: null, doesNotFit: false }],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: null },
    ],
    made: null,
    sheet: 1,
    answer: TARTELETTE_AND_COOKIE,
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 10 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002603",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "22 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 10, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 11 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002604",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "23 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 11, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 12 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002605",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "24 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 12, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 13 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002606",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "25 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 13, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 14 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002607",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "26 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 14, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 15 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002608",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "27 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 15, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 16 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002609",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "28 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 16, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 17 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002610",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "29 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 17, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 18 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002611",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "30 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 18, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 19 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002612",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "31 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 19, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 20 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002613",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "32 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 20, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 21 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002614",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "33 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 21, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 22 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002615",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "34 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 22, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 23 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002616",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "35 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 23, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 24 },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002617",
      preview: sheetOf("produit-t12-c9.png"),
      sheet: 1,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "36 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 24, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 24 },
    ],
    made: null,
    sheet: 2,
    answer: {
      document: "90000000-0000-4000-8000-000000002618",
      preview: sheetOf("produit-t12-c24-feuille-2.png"),
      sheet: 2,
      sheets: 2,
      pageShown: PAGE_SHOWN,
      countShown: "36 sur 42, 2 feuilles",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 24, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: COOKIE, labels: 9 },
    ],
    made: "1/12/2026",
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002619",
      preview: sheetOf("produit-t12-c9-1-dec.png"),
      sheet: 1,
      sheets: 1,
      pageShown: PAGE_SHOWN,
      countShown: "21 sur 21",
      madeShown: "1 déc. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: COOKIE, labels: 9, shown: null, doesNotFit: false },
      ],
      said: [TARTELETTE_SAID],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: MID, labels: null },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002620",
      preview: sheetOf("produit-t12-mi-longue.png"),
      sheet: 1,
      sheets: 1,
      pageShown: PAGE_SHOWN,
      countShown: "21 sur 21",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: MID, labels: 9, shown: "avec la déclaration courte", doesNotFit: false },
      ],
      said: [
        TARTELETTE_SAID,
        "Recette mi-longue exemple : avec toute sa déclaration, elle ne tient pas. Elle s'imprime avec la déclaration courte : énergie, matières grasses, acides gras saturés, sucres et sel.",
      ],
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 12 },
      { recipeId: MID, labels: 9 },
      { recipeId: LONG, labels: null },
    ],
    made: null,
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002621",
      preview: sheetOf("produit-t12-mi-longue.png"),
      sheet: 1,
      sheets: 1,
      pageShown: PAGE_SHOWN,
      countShown: "21 sur 21",
      madeShown: "30 nov. 2026",
      recipes: [
        { recipeId: TART, labels: 12, shown: null, doesNotFit: false },
        { recipeId: MID, labels: 9, shown: "avec la déclaration courte", doesNotFit: false },
        { recipeId: LONG, labels: 0, shown: "ne tient pas sur l'étiquette", doesNotFit: true },
      ],
      said: [
        TARTELETTE_SAID,
        "Recette mi-longue exemple : avec toute sa déclaration, elle ne tient pas. Elle s'imprime avec la déclaration courte : énergie, matières grasses, acides gras saturés, sucres et sel.",
        "Recette longue exemple : même avec la déclaration courte, son étiquette ne tient pas sans réduire le texte sous 1,2 mm de hauteur de x. Elle n'est pas imprimée.",
      ],
    },
  },
];

/** The day typed that the core does not read as a day, and its refusal, word for word. */
export const MADE_REFUSED = {
  labels: [
    { recipeId: TART, labels: 12 },
    { recipeId: COOKIE, labels: 9 },
  ] satisfies ProductLabelsOfARecipe[],
  made: "31 nov.",
  sheet: 1,
  refusal: {
    data: {
      field: "made",
      reason: "not_a_day",
    },
    kind: "invalid_input",
    message:
      "A day is written as French writes it, such as 30 nov. 2026, 30 novembre 2026, 30/11/2026 or 30/11, or as the year, the month and the day, such as 2026-11-30.",
  } satisfies ErrorDto,
};
