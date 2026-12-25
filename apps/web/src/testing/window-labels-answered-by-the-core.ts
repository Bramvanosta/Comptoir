import { readFileSync } from "node:fs";
import type { WindowLabelsOfARecipe, WindowLabelsWritten } from "../api/bindings.ts";

// Examples, on the fictional example data set (CPT-26.15): the window labels of the tartelette,
// the flan, the cookie and the financier as the core writes them on the example data on SQLite
// at noon on 30 November 2026, `write_window_labels`, word for word, for each sheet the steps of
// the component tests reach, the sheet asked drawn by `sips` with its cuts, 595 by 842 pixels
// (dumped from `write_window_labels_inner` on the set of `src-tauri/tests/labelling_support` on
// 2026-12-25, CPT-26.11). The identifiers of the documents are examples: the core gives each
// sheet written one of its own.

/** A sheet drawn, as the core answers it. */
const sheetOf = (file: string) => ({
  mediaType: "image/png",
  base64: readFileSync(new URL(`./photos/${file}`, import.meta.url)).toString("base64"),
});

const TART = "60000000-0000-4000-8000-000000000005";
const FLAN = "60000000-0000-4000-8000-000000000006";
const COOKIE = "60000000-0000-4000-8000-000000000007";
const FINANCIER = "60000000-0000-4000-8000-000000000008";

/** What the core writes for the recipes given, each with its labels, and the sheet asked. */
export type WindowLabelsAnswered = {
  readonly labels: WindowLabelsOfARecipe[];
  readonly sheet: number;
  readonly answer: WindowLabelsWritten;
};

/** The tartelette alone at one label, as the format opens on it: its citron vert not typed. */
export const VITRINE_TARTELETTE: WindowLabelsWritten = {
  document: "90000000-0000-4000-8000-000000002601",
  preview: sheetOf("vitrine-1.png"),
  sheet: 1,
  sheets: 1,
  pageShown: "A4, 8 étiquettes de 105 × 74 mm",
  countShown: "1 sur 8",
  said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
};

/** Every sheet the steps of the tests reach, in their order. */
export const WINDOW_LABELS_ANSWERED: readonly WindowLabelsAnswered[] = [
  {
    labels: [{ recipeId: TART, labels: 1 }],
    sheet: 1,
    answer: VITRINE_TARTELETTE,
  },
  {
    labels: [
      { recipeId: TART, labels: 1 },
      { recipeId: FLAN, labels: 1 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002602",
      preview: sheetOf("vitrine-t1-f1.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "2 sur 8",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 1 },
      { recipeId: FLAN, labels: 1 },
      { recipeId: COOKIE, labels: 1 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002603",
      preview: sheetOf("vitrine-t1-f1-c1.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "3 sur 8",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 1 },
      { recipeId: FLAN, labels: 1 },
      { recipeId: COOKIE, labels: 1 },
      { recipeId: FINANCIER, labels: 1 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002604",
      preview: sheetOf("vitrine-t1-f1-c1-fi1.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "4 sur 8",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 2 },
      { recipeId: FLAN, labels: 1 },
      { recipeId: COOKIE, labels: 1 },
      { recipeId: FINANCIER, labels: 1 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002605",
      preview: sheetOf("vitrine-t2-f1-c1-fi1.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "5 sur 8",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 2 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 1 },
      { recipeId: FINANCIER, labels: 1 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002606",
      preview: sheetOf("vitrine-t2-f2-c1-fi1.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "6 sur 8",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 2 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 2 },
      { recipeId: FINANCIER, labels: 1 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002607",
      preview: sheetOf("vitrine-t2-f2-c2-fi1.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "7 sur 8",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 2 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 2 },
      { recipeId: FINANCIER, labels: 2 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002608",
      preview: sheetOf("vitrine-8.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "8 sur 8",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 3 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 2 },
      { recipeId: FINANCIER, labels: 2 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002609",
      preview: sheetOf("vitrine-t3.png"),
      sheet: 1,
      sheets: 2,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "9 sur 16, 2 feuilles",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 4 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 2 },
      { recipeId: FINANCIER, labels: 2 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002610",
      preview: sheetOf("vitrine-t4.png"),
      sheet: 1,
      sheets: 2,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "10 sur 16, 2 feuilles",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 5 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 2 },
      { recipeId: FINANCIER, labels: 2 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002611",
      preview: sheetOf("vitrine-t5.png"),
      sheet: 1,
      sheets: 2,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "11 sur 16, 2 feuilles",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 6 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 2 },
      { recipeId: FINANCIER, labels: 2 },
    ],
    sheet: 1,
    answer: {
      document: "90000000-0000-4000-8000-000000002612",
      preview: sheetOf("vitrine-12.png"),
      sheet: 1,
      sheets: 2,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "12 sur 16, 2 feuilles",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [
      { recipeId: TART, labels: 6 },
      { recipeId: FLAN, labels: 2 },
      { recipeId: COOKIE, labels: 2 },
      { recipeId: FINANCIER, labels: 2 },
    ],
    sheet: 2,
    answer: {
      document: "90000000-0000-4000-8000-000000002613",
      preview: sheetOf("vitrine-12-feuille-2.png"),
      sheet: 2,
      sheets: 2,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "12 sur 16, 2 feuilles",
      said: "Tartelette citron meringuée : citron vert, allergènes pas saisis. Ses étiquettes impriment ce qui est connu.",
    },
  },
  {
    labels: [],
    sheet: 1,
    answer: {
      document: null,
      preview: sheetOf("vitrine-vide.png"),
      sheet: 1,
      sheets: 1,
      pageShown: "A4, 8 étiquettes de 105 × 74 mm",
      countShown: "0 sur 8",
      said: null,
    },
  },
];
