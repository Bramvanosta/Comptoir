import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { Paper, printedPages } from "./testing/printed-pages.ts";

// The printed page of a technical sheet (CPT-07.7), on the example data, whose today is
// 2026-11-30: the tart of the mockups, as the browser prints it to a PDF of A4 pages, read back
// page by page; then a recipe arranged through the shell with a method too long for one page.

/** The tart of the example data (`recipe_id::TARTELETTE`). */
const TART_ID = "60000000-0000-4000-8000-000000000005";

const NAME_OF_THE_LONG_ONE = "Entremets exemple";

// A step of several sentences, as a real one is: about nine fit on the first page and ten on a
// next one, so fourteen run well past one page and well short of two.
const LONG_STEP =
  "Étaler la préparation sur une plaque chemisée, en une couche régulière de deux centimètres, puis la lisser à la spatule coudée. Laisser prendre au froid avant de détailler, en essuyant la lame entre chaque coupe pour garder des bords nets.";
const STEPS_OF_THE_LONG_ONE = 14;

const sheetOf = (id: string) => `/recettes/${id}/fiche`;

/** Waits for the printed page laid out in its pages, once the fonts have loaded. */
async function laidOut(page: Page): Promise<void> {
  await expect(page.locator(".recipe-print[data-paged]")).toBeAttached();
}

/** Calls a command of the shell as the window would, and gives what it answered. */
async function invoke(
  page: Page,
  address: string,
  command: string,
  data: object,
): Promise<{ readonly id: string }> {
  const answer = await page.request.post(new URL(`/invoke/${command}`, address).href, { data });
  expect(answer.status(), `${command}: ${await answer.text()}`).toBe(200);
  return answer.json();
}

test("CPT-07.7 AC4: the first printed page holds the title, the times, the quantities and the method, the date at its foot, and neither the navigation nor a cost", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(sheetOf(TART_ID)));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron meringuée",
  );
  await laidOut(page);

  const pages = await printedPages(page, { screen: "recipe-printed", state: "default" });

  expect(pages).toHaveLength(1);
  const [first = ""] = pages;
  expect(first.startsWith("Tartelette citron meringuée Tartes et flans")).toBe(true);
  for (const said of [
    "12 pièces",
    "40 min de travail",
    "25 min de Four ventilé",
    "2 h de repos",
    "BASES À PRÉPARER",
    "600 g Crème citron",
    "360 g Pâte sucrée",
    "300 g Meringue italienne",
    "À PESER",
    "20 g Beurre doux 82 %, pour les moules",
    "1 pièce Citron vert, zestes",
    "DÉROULÉ",
    "Abaisser la pâte sucrée à 2,5 mm",
    "Travail 15 min",
    "Four ventilé 25 min",
    "Repos 2 h",
    "au-dessus de chaque tartelette.",
    "Comptoir Fiche du 30 nov. 2026",
  ]) {
    expect(first, said).toContain(said);
  }
  for (const absent of ["Recettes", "Achats", "Activité", "Imprimer", "Édition", "€", "Coût"]) {
    expect(first, absent).not.toContain(absent);
  }
});

test("CPT-07.7 AC5: a recipe too long for one page prints on two, the second starting with its title", async ({
  page,
  exampleStation,
}) => {
  const address = exampleStation.address();
  const recipe = await invoke(page, address, "create_recipe", {
    creation: {
      name: NAME_OF_THE_LONG_ONE,
      yield: { value: "10", unit: "piece" },
      yieldNoun: "parts",
    },
  });
  for (let step = 1; step <= STEPS_OF_THE_LONG_ONE; step += 1) {
    await invoke(page, address, "add_step", {
      recipeId: recipe.id,
      addition: { text: `${LONG_STEP} (étape ${step})` },
    });
  }
  await page.goto(exampleStation.address(sheetOf(recipe.id)));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(NAME_OF_THE_LONG_ONE);
  await laidOut(page);

  const pages = await printedPages(page, { screen: "recipe-printed", state: "long" });

  expect(pages).toHaveLength(2);
  const [first = "", second = ""] = pages;
  expect(first.startsWith(NAME_OF_THE_LONG_ONE)).toBe(true);
  expect(first).toContain("(étape 1)");
  expect(first).toContain("Fiche du 30 nov. 2026");
  expect(second.startsWith(NAME_OF_THE_LONG_ONE)).toBe(true);
  expect(second).toContain("Fiche du 30 nov. 2026");
  // Each step on one page alone, and the second page holding several: far from either edge.
  const stepsOn = (text: string) => text.match(/\(étape \d+\)/gu) ?? [];
  expect(stepsOn(first).length + stepsOn(second).length).toBe(STEPS_OF_THE_LONG_ONE);
  expect(stepsOn(second).length).toBeGreaterThanOrEqual(3);
  expect(second).toContain(`(étape ${STEPS_OF_THE_LONG_ONE})`);

  // The same pages on the smallest page the window prints on: each fits it whole.
  const onTheWindow = await printedPages(
    page,
    { screen: "recipe-printed", state: "long-smallest-page" },
    Paper.SmallestOfTheWindow,
  );
  expect(onTheWindow).toEqual(pages);
});
