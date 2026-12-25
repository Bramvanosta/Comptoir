import { readFileSync } from "node:fs";
import type { PosterWritten } from "../api/bindings.ts";

// Examples, on the fictional example data set (CPT-26.15): the posters of the allergens of the
// tartelette and of the cookie, as the core writes them on the example data on SQLite at noon on
// 30 November 2026, `write_allergen_poster`, word for word, their pages as `sips` draws them, 595
// by 842 pixels (dumped from `ExampleOnSqlite::poster` of `src-tauri/tests/labelling_support` on
// 2026-12-25, CPT-26.10). The identifiers of the documents are examples: the core gives each
// poster written one of its own.

/** The page of a poster drawn, as the core answers it. */
const pageOf = (file: string) => ({
  mediaType: "image/png",
  base64: readFileSync(new URL(`./photos/${file}`, import.meta.url)).toString("base64"),
});

/** The tartelette in black and white, as the sheet opens on it: the citron vert not typed. */
export const TART_POSTER_IN_BLACK_AND_WHITE: PosterWritten = {
  document: "90000000-0000-4000-8000-000000002610",
  preview: pageOf("affiche-tartelette-nb.png"),
  pageShown: "A4, une recette par page",
  said: "Citron vert, allergènes pas saisis. L'affiche imprime les trois allergènes connus.",
};

/** The tartelette in colour, its badge in the gold of Tartes et flans. */
export const TART_POSTER_IN_COLOUR: PosterWritten = {
  document: "90000000-0000-4000-8000-000000002611",
  preview: pageOf("affiche-tartelette.png"),
  pageShown: "A4, une recette par page",
  said: "Citron vert, allergènes pas saisis. L'affiche imprime les trois allergènes connus.",
};

/** The cookie in black and white: complete, "Peut contenir" with its fruits à coque. */
export const COOKIE_POSTER_IN_BLACK_AND_WHITE: PosterWritten = {
  document: "90000000-0000-4000-8000-000000002612",
  preview: pageOf("affiche-cookie-nb.png"),
  pageShown: "A4, une recette par page",
  said: null,
};
