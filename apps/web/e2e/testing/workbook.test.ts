import { readFile } from "node:fs/promises";
import { describe, expect, it } from "vitest";
import { sheetsOfTheWorkbook } from "./workbook.ts";

// The workbook of the example data that CPT-27.15 keeps as its evidence, written by the core.
const WORKBOOK = new URL(
  "../../../../docs/tickets/27-forecast/evidence/27.15/Prévisionnel 2027, Pâtisserie exemple.xlsx",
  import.meta.url,
);

describe("sheetsOfTheWorkbook", () => {
  it("reads the ten sheets of the workbook of the example data, in their order", async () => {
    expect(sheetsOfTheWorkbook(await readFile(WORKBOOK))).toEqual([
      "Synthèse",
      "Hypothèses",
      "Compte de résultat",
      "Trésorerie 2027",
      "Trésorerie 2028",
      "Trésorerie 2029",
      "Plan de financement",
      "Seuil",
      "Investissements",
      "Prêts",
    ]);
  });

  it("refuses a file that is not a ZIP archive", () => {
    expect(() => sheetsOfTheWorkbook(Buffer.from("%PDF-1.7"))).toThrow(
      "The file is not a ZIP archive.",
    );
  });
});
