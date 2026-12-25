import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { expect, test } from "./testing/example-data.ts";
import { pagesOfAPdf } from "./testing/printed-pages.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The technical sheet of the tartelette printed from its sheet (CPT-26.13), on the example data,
// whose today is 2026-11-30: the journeys' shell reaches no printer, it writes each print into the
// folder `prints` of its data folder, named with its printer and its copies; the PDF is the
// core's, read back page by page.

/** The tart of the example data (`recipe_id::TARTELETTE`). */
const TART_ID = "60000000-0000-4000-8000-000000000005";

test("CPT-26.13 AC5: « Imprimer » on the tartelette's sheet prints the core's PDF, one A4 page holding its head, its bases, what to weigh, its allergens and its method, and no cost", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(`/recettes/${TART_ID}/fiche`));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron meringuée",
  );
  const printSheet = page.getByRole("dialog", { name: "Imprimer" });

  await page.locator(".ui-toolbar").getByRole("button", { name: "Imprimer", exact: true }).click();
  await expect(printSheet.getByRole("radio", { name: "Fiche technique" })).toBeChecked();
  await expect(printSheet.locator(".print-sheet-caption")).toHaveText("A4, une page");
  await expect(printSheet.locator(".ui-callout")).toHaveText(
    "Citron vert, allergènes pas saisis : la fiche imprime les trois allergènes connus.",
  );
  await expect(printSheet.getByRole("combobox", { name: "Imprimante" })).toHaveText(
    "Imprimante du bureau",
  );
  await checkAndKeepScreen(page, { screen: "recipe", state: "print-sheet-journey" });
  await printSheet.getByRole("button", { name: "Imprimer", exact: true }).click();
  await expect(printSheet).toBeHidden();

  const prints = join(exampleStation.dataFolder, "prints");
  await expect
    .poll(() => readdir(prints))
    .toEqual(["Tartelette citron meringuée, fiche technique (Imprimante du bureau, 1 copie).pdf"]);
  const pages = await pagesOfAPdf(
    page,
    await readFile(join(prints, (await readdir(prints))[0] ?? "")),
    { screen: "recipe-sheet-pdf", state: "journey" },
  );
  expect(pages).toHaveLength(1);
  const [first = ""] = pages;
  for (const said of [
    "Tartelette citron meringuée",
    "12 pièces de 100 g par fournée",
    "Bases à préparer",
    "Crème citron",
    "Pâte sucrée",
    "Meringue italienne",
    "À peser",
    "Beurre doux 82 %",
    "Citron vert",
    "Allergènes",
    "3 sur 14",
    "Gluten (blé)",
    "Œufs",
    "Lait",
    "Déroulé",
    "6 étapes",
    "Pâtisserie exemple, Tartelette citron meringuée, fiche à jour du 30 nov. 2026",
  ]) {
    expect(first, said).toContain(said);
  }
  for (const absent of ["€", "Matériel", "Ne contient", "Valeurs"]) {
    expect(first, absent).not.toContain(absent);
  }
});
