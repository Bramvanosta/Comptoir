import { readFileSync } from "node:fs";
import type { PrintedSheetWritten } from "../api/bindings.ts";

// Examples, on the fictional example data set (CPT-26.15): the technical sheet of the tartelette
// on paper, as the core writes it on the example data on SQLite at noon on 30 November 2026,
// `write_printed_sheet`, word for word, its first page as `sips` draws it, 595 by 842 pixels
// (dumped from `ExampleOnSqlite::printed_sheet` of `src-tauri/tests/labelling_support` on
// 2026-12-25, CPT-26.13). The identifiers of the documents are examples: the core gives each
// sheet written one of its own.

/** The first page of a sheet drawn, as the core answers it. */
const pageOf = (file: string) => ({
  mediaType: "image/png",
  base64: readFileSync(new URL(`./photos/${file}`, import.meta.url)).toString("base64"),
});

/** What the core says of the tartelette before printing: the citron vert not typed. */
const LIME_NOT_TYPED =
  "Citron vert, allergènes pas saisis : la fiche imprime les trois allergènes connus.";

/** The tartelette in black and white, as the sheet opens on it. */
export const TART_PRINTED_SHEET_IN_BLACK_AND_WHITE: PrintedSheetWritten = {
  document: "90000000-0000-4000-8000-000000002613",
  preview: pageOf("fiche-tartelette-nb.png"),
  pageShown: "A4, une page",
  said: LIME_NOT_TYPED,
};

/** The tartelette in colour, its badge in the gold of Tartes et flans. */
export const TART_PRINTED_SHEET_IN_COLOUR: PrintedSheetWritten = {
  document: "90000000-0000-4000-8000-000000002614",
  preview: pageOf("fiche-tartelette.png"),
  pageShown: "A4, une page",
  said: LIME_NOT_TYPED,
};
