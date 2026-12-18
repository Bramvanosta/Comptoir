import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { Paper, printedPages } from "./testing/printed-pages.ts";

// The printed page of a technical sheet (CPT-07.7), on the example data, whose today is
// 2026-11-30: the tart of the mockups, as the browser prints it to a PDF of A4 pages, read back
// page by page; then a recipe arranged through the shell with a method too long for one page.

/** The tart of the example data (`recipe_id::TARTELETTE`). */
const TART_ID = "60000000-0000-4000-8000-000000000005";

const NAME_OF_THE_LONG_ONE = "Entremets exemple";

/** The name the example data gives the venue. */
const VENUE = "Pâtisserie exemple";

// A step of several sentences, as a real one is: about nine fit on the first page and ten on a
// next one, so fourteen run well past one page and well short of two.
const LONG_STEP =
  "Étaler la préparation sur une plaque chemisée, en une couche régulière de deux centimètres, puis la lisser à la spatule coudée. Laisser prendre au froid avant de détailler, en essuyant la lame entre chaque coupe pour garder des bords nets.";
const STEPS_OF_THE_LONG_ONE = 14;

const sheetOf = (id: string) => `/recettes/${id}/fiche`;

/**
 * The text of the one page the tart prints on, as CPT-07.7 laid it out and the branch of CPT-25.18
 * printed it, read back word for word: the sheet on Prune A (CPT-25.19) leaves it unchanged. Its
 * foot names the venue, which the example data names (CPT-12.6 AC4).
 */
const PRINTED_TART = [
  "Tartelette citron meringuée Tartes et flans",
  "12 pièces 40 min de travail 25 min de Four ventilé 2 h de repos",
  "BASES À PRÉPARER 600 g Crème citron 360 g Pâte sucrée 300 g Meringue italienne",
  "À PESER 20 g Beurre doux 82 %, pour les moules 1 pièce Citron vert, zestes",
  "DÉROULÉ",
  "1 Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm en chassant l'air dans les angles, puis araser le bord au couteau. Piquer le fond. Travail 15 min",
  "2 Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler à la sortie du four et laisser refroidir sur grille. Four ventilé 25 min",
  "3 Détendre la crème citron au fouet pour la lisser. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée. Travail 10 min",
  "4 Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement. Repos 2 h",
  "5 Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau en gardant la flamme en mouvement. Travail 15 min",
  "6 Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.",
  `Comptoir ${VENUE}, fiche du 30 nov. 2026`,
].join(" ");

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
    `Comptoir ${VENUE}, fiche du 30 nov. 2026`,
  ]) {
    expect(first, said).toContain(said);
  }
  for (const absent of ["Recettes", "Achats", "Activité", "Imprimer", "Édition", "€", "Coût"]) {
    expect(first, absent).not.toContain(absent);
  }
});

test("CPT-25.19 AC2: « Imprimer » in the toolbar prints the page of CPT-07.7, unchanged", async ({
  page,
  exampleStation,
}) => {
  // The print of the page counted instead of opened: a journey never opens a dialog of printing.
  await page.addInitScript(() => {
    window.print = () => {
      document.body.dataset.printed = String(Number(document.body.dataset.printed ?? "0") + 1);
    };
  });
  await page.goto(exampleStation.address(sheetOf(TART_ID)));
  await laidOut(page);

  await page.locator(".ui-toolbar").getByRole("button", { name: "Imprimer" }).click();

  await expect(page.locator("body")).toHaveAttribute("data-printed", "1");
  const pages = await printedPages(page, { screen: "recipe-printed", state: "from-the-toolbar" });

  expect(pages).toEqual([PRINTED_TART]);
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
  expect(first).toContain(`${VENUE}, fiche du 30 nov. 2026`);
  expect(second.startsWith(NAME_OF_THE_LONG_ONE)).toBe(true);
  expect(second).toContain(`${VENUE}, fiche du 30 nov. 2026`);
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

test("CPT-12.6 AC4: the venue named by the example data, its name sits at the foot of the printed page beside the date, and under Comptoir in the sidebar", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(sheetOf(TART_ID)));
  await expect(page.getByRole("navigation", { name: "Navigation" }).getByText(VENUE)).toBeVisible();
  await laidOut(page);

  const pages = await printedPages(page, { screen: "recipe-printed", state: "venue" });

  expect(pages).toEqual([PRINTED_TART]);
  expect(PRINTED_TART.endsWith(`Comptoir ${VENUE}, fiche du 30 nov. 2026`)).toBe(true);
});
