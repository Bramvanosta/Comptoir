import type { Locator, Page } from "@playwright/test";
import {
  ARTICLES_OF_THE_EXAMPLE,
  answerTheArticlesOfTheExample,
  CUP,
} from "../testing/articles-of-the-example.ts";
import { answerTheArticle } from "../testing/article-page-answered.ts";
import { listingTheSuppliersOfTheMockup } from "../testing/articles-of-the-mockup.ts";
import { answerCommand, callsHandedBackTo, failCommand } from "../testing/command-answers.ts";
import {
  answerTheComparison,
  BUTTER,
  CARTON,
  CARTON_CHOSEN,
  CARTON_RETAINED,
  CARTON_SELECTED,
  PLAQUE,
  PLAQUE_SELECTED,
} from "../testing/offer-comparison-of-the-example.ts";
import { SUPPLIERS_OF_THE_EXAMPLE } from "../testing/purchases-of-suppliers-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { answerTheSupplierReport } from "../testing/supplier-report-of-the-example.ts";
import {
  DELICATESSEN_70,
  SIXTY_FOUR,
  SUPERMARKET_64,
  THE_DARK_CHOCOLATE,
} from "../testing/variants-of-the-mockup.ts";

// Examples, on the fictional example data set: the report, the comparison of the butter's offers
// and Articles as the core answers them on the set's today, 30 November 2026 (CPT-15.9, CPT-15.1);
// the core is the test's, in the stage.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const offersOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Offres" }).locator("tbody tr");
const offerOf = (page: Page, supplier: string) => offersOf(page).filter({ hasText: supplier });
const recipesOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Si tu retiens Grossiste exemple" }).locator("tbody tr");
const recipeOf = (page: Page, name: string) => recipesOf(page).filter({ hasText: name });
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Offre choisie" });
const partOf = (page: Page, title: string): Locator =>
  inspectorOf(page)
    .locator(".article-inspector-section")
    .filter({ has: page.getByRole("heading", { name: title }) });
const sectionOf = (page: Page, title: string): Locator =>
  mainOf(page)
    .locator(".ui-section")
    .filter({ has: page.locator(".ui-section-title", { hasText: title }) });
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

/** The text of each cell of a row, in the order of the columns, its spaces made plain. */
async function cellsOf(row: Locator): Promise<string[]> {
  return await row.evaluate((element) =>
    [...element.querySelectorAll("td")].map((cell) =>
      (cell.textContent ?? "").replaceAll(" ", " ").trim(),
    ),
  );
}

/** Opens the report, then the comparison of the butter from its row of "Moins cher ailleurs". */
async function compareFromTheReport(page: Page, state: string): Promise<void> {
  answerTheSupplierReport(page);
  answerTheComparison(page, [{ offerId: CARTON, answer: CARTON_SELECTED }]);
  await openScreen(page, { screen: Screen.SupplierReport, state });
  await mainOf(page)
    .getByRole("button", { name: "Comparer les offres de Beurre doux 82 %" })
    .click();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Beurre doux 82 %");
}

/** Opens the comparison of the butter at its path, the offer given selected. */
async function openTheComparison(page: Page, state: string, offer: string): Promise<void> {
  answerTheComparison(page, [
    { offerId: CARTON, answer: CARTON_SELECTED },
    { offerId: PLAQUE, answer: PLAQUE_SELECTED },
  ]);
  await openScreen(page, {
    screen: Screen.OfferComparison,
    state,
    path: `/achats/articles/${BUTTER}/comparer?offre=${offer}`,
  });
  await expect(offersOf(page)).toHaveCount(2);
}

test("CPT-15.1 AC1: Comparer les offres on the butter in the report opens its comparison at its path, Articles current, the plaque Retenue and the carton selected at 8,90 € / kg and -5,3 %", async ({
  page,
}) => {
  await compareFromTheReport(page, "offers-compared");

  await expect(page).toHaveURL(
    new RegExp(`/achats/articles/${BUTTER}/comparer\\?offre=${CARTON}$`, "u"),
  );
  await expect(subEntry(page, "Articles")).toHaveAttribute("aria-current", "page");
  await expect(toolbarOf(page)).toContainText("Comparer les offres, 2 offres");
  await expect(toolbarOf(page).getByRole("button", { name: "Précédent" })).toBeEnabled();
  await expect(toolbarOf(page).getByRole("button", { name: "Ajouter une offre" })).toBeVisible();
  await expect(sectionOf(page, "Offres").locator(".ui-section-meta")).toHaveText("2");
  await expect(mainOf(page).getByRole("table", { name: "Offres" })).toContainText(
    "FournisseurOffrePrixÉcart",
  );
  expect(await cellsOf(offersOf(page).first())).toEqual([
    "Laiterie exempleOffre retenue",
    "Plaque de 1 kgplaque de 1 kg à 9,40 €",
    "9,40 € / kgdepuis le 12 nov.",
    "Retenue",
  ]);
  await expect(offersOf(page).first().locator(".ui-rate")).toHaveText("Retenue");
  const carton = offerOf(page, "Grossiste exemple");
  expect(await cellsOf(carton)).toEqual([
    "Grossiste exempleLivraison le mardi et le vendredi",
    "Carton de 10 kgcarton de 10 kg à 89,00 €",
    "8,90 € / kgdepuis le 20 oct.",
    "-5,3 %",
  ]);
  await expect(carton.locator(".ui-cell-figure")).toHaveAttribute("data-tone", "good");
  await expect(carton).toHaveAttribute("aria-current", "true");
  await checkScreen(page);
});

test("CPT-15.1 AC1: Ajouter une offre opens the butter in Articles on the form of a new offer", async ({
  page,
}) => {
  answerTheArticlesOfTheExample(page);
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: SUPPLIERS_OF_THE_EXAMPLE,
  });
  await openTheComparison(page, "add-offer", CARTON);

  await toolbarOf(page).getByRole("button", { name: "Ajouter une offre" }).click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER}$`, "u"));
  await expect(subEntry(page, "Articles")).toHaveAttribute("aria-current", "page");
  const inspector = page.getByRole("region", { name: "Inspecteur de l'article" });
  await expect(inspector.getByRole("form", { name: "Nouvelle offre" })).toBeVisible();
  await checkScreen(page);
});

test("CPT-15.1 AC2: the carton selected says what retaining it saves, its six recipes, Retenir cette offre, and its one price unchanged since 20 October, the next waiting", async ({
  page,
}) => {
  await openTheComparison(page, "offers-compared", CARTON);

  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText("Grossiste exemple");
  await expect(inspector.locator(".supplier-inspector-note")).toHaveText(
    "Carton de 10 kg, 8,90 € / kg",
  );
  const retaining = partOf(page, "En la retenant");
  await expect(retaining.locator(".ui-figure")).toHaveText("0,50 € de moins par kg");
  await expect(retaining.locator(".offer-comparison-said")).toHaveText(
    "6 recettes moins chères, aucune ne passe sous son objectif.",
  );
  await expect(retaining.getByRole("button", { name: "Retenir cette offre" })).toBeVisible();
  const price = partOf(page, "Son prix");
  await expect(price.getByRole("figure")).toHaveCount(0);
  await expect(price.locator(".article-prices-since")).toHaveText([
    "Prix inchangé depuis le 20 oct. 2026",
    "Puis 91,00 € à partir du 1 déc. 2026.",
  ]);
  await keepScreen(page);
});

test("CPT-15.1 AC3: Si tu retiens Grossiste exemple counts 6 recettes on Salon de thé, the tart at 3,73 € / pièce and 40,5 % in the good tone, a base and the financier not sold there", async ({
  page,
}) => {
  await compareFromTheReport(page, "recipes");

  await expect(
    sectionOf(page, "Si tu retiens Grossiste exemple").locator(".ui-section-meta"),
  ).toHaveText("6 recettes");
  await expect(mainOf(page).getByRole("columnheader", { name: "Salon de thé" })).toBeVisible();
  await expect(recipesOf(page)).toHaveCount(6);
  const tart = recipeOf(page, "Tartelette citron meringuée");
  expect(await cellsOf(tart)).toEqual([
    "Tartelette citron meringuéeTartes et flans",
    "3,73 € / pièce3,74 € avant",
    "40,5 %",
  ]);
  await expect(tart.locator(".ui-cell-figure")).toHaveAttribute("data-tone", "good");
  const base = recipeOf(page, "Pâte sucrée");
  expect(await cellsOf(base)).toEqual(["Pâte sucréeBases", "12,48 € / kg12,67 € avant", "base"]);
  await expect(base.locator("td").last().locator(".ui-cell-text")).toHaveAttribute(
    "data-muted",
    "",
  );
  const financier = recipeOf(page, "Financier noisette");
  await expect(financier.locator("td").last()).toHaveText("Pas vendue ici");
  await expect(financier.locator("td").last().locator(".ui-cell-text")).toHaveAttribute(
    "data-muted",
    "",
  );
});

test("CPT-15.1 AC4: Retenir cette offre makes the carton the preferred offer, the comparison reads again and the carton shows Retenue", async ({
  page,
}) => {
  await openTheComparison(page, "retained", CARTON);
  const before = await callsHandedBackTo(page, "compare_offers_of_article");
  answerTheComparison(page, [{ offerId: CARTON, answer: CARTON_RETAINED }]);
  const chosen = answerCommand(page, {
    command: "choosePreferredOffer",
    arguments: [BUTTER, { offerId: CARTON }],
    answer: CARTON_CHOSEN,
  });

  await partOf(page, "En la retenant").getByRole("button", { name: "Retenir cette offre" }).click();

  await expect(offerOf(page, "Grossiste exemple").locator(".ui-rate")).toHaveText("Retenue");
  expect(chosen).toHaveLength(1);
  expect(await callsHandedBackTo(page, "compare_offers_of_article")).toBe(before + 1);
  await expect(offersOf(page).first()).toContainText("Grossiste exempleOffre retenue");
  await expect(offerOf(page, "Laiterie exemple").locator(".ui-cell-figure")).toHaveText("+5,6 %");
  await expect(partOf(page, "En la retenant")).toHaveCount(0);
  await expect(sectionOf(page, "Si tu retiens Grossiste exemple")).toHaveCount(0);
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toBeFocused();
  await expect(inspectorOf(page).getByRole("status")).toHaveText(
    "L'offre Grossiste exemple est retenue.",
  );
  await keepScreen(page);
});

test("CPT-15.1 AC4: opened without an offer, the carton the core chose stays selected once retained, Retenue, with what is said and the focus", async ({
  page,
}) => {
  answerTheComparison(page, [
    { offerId: null, answer: CARTON_SELECTED },
    { offerId: CARTON, answer: CARTON_SELECTED },
  ]);
  await openScreen(page, {
    screen: Screen.OfferComparison,
    state: "retained-without-offer",
    path: `/achats/articles/${BUTTER}/comparer`,
  });
  await expect(page).toHaveURL(
    new RegExp(`/achats/articles/${BUTTER}/comparer\\?offre=${CARTON}$`, "u"),
  );
  // Once retained, the comparison of the carton reads it retained; without an offer, the core
  // would choose the plaque.
  answerTheComparison(page, [
    { offerId: CARTON, answer: CARTON_RETAINED },
    { offerId: null, answer: PLAQUE_SELECTED },
  ]);
  answerCommand(page, {
    command: "choosePreferredOffer",
    arguments: [BUTTER, { offerId: CARTON }],
    answer: CARTON_CHOSEN,
  });

  await partOf(page, "En la retenant").getByRole("button", { name: "Retenir cette offre" }).click();

  await expect(offerOf(page, "Grossiste exemple").locator(".ui-rate")).toHaveText("Retenue");
  await expect(offerOf(page, "Grossiste exemple")).toHaveAttribute("aria-current", "true");
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText(
    "Grossiste exemple",
  );
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toBeFocused();
  await expect(inspectorOf(page).getByRole("status")).toHaveText(
    "L'offre Grossiste exemple est retenue.",
  );
});

test("CPT-15.1 AC5: the row of Laiterie exemple chosen shows the plaque and its prices without En la retenant nor Retenir cette offre, and the screen has no accessibility violation", async ({
  page,
}) => {
  await openTheComparison(page, "plaque", CARTON);

  await offerOf(page, "Laiterie exemple").click();

  await expect(page).toHaveURL(
    new RegExp(`/achats/articles/${BUTTER}/comparer\\?offre=${PLAQUE}$`, "u"),
  );
  await expect(offerOf(page, "Laiterie exemple")).toHaveAttribute("aria-current", "true");
  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText("Laiterie exemple");
  await expect(inspector.locator(".supplier-inspector-note")).toHaveText(
    "Plaque de 1 kg, 9,40 € / kg",
  );
  await expect(partOf(page, "En la retenant")).toHaveCount(0);
  await expect(inspector.getByRole("button", { name: "Retenir cette offre" })).toHaveCount(0);
  await expect(sectionOf(page, "Si tu retiens Grossiste exemple")).toHaveCount(0);
  const price = partOf(page, "Son prix");
  // Three prices: the compact chart, under the change of the last.
  await expect(
    price.getByRole("img", { name: "Les prix de cette offre dans le temps" }),
  ).toBeVisible();
  await expect(price.locator("figcaption li")).toHaveText([
    "8,95 € le 4 sept. 2026",
    "9,10 € le 2 oct. 2026",
    "9,40 € le 12 nov. 2026, prix actuel",
  ]);
  await expect(price.locator(".article-prices-change")).toContainText("depuis le 12 nov., avant");
  await keepScreen(page);
});

test("CPT-15.1 AC6: the butter's inspector in Articles has Comparer les offres beside the menu +, which opens the comparison with the carton selected; the paper cup, one offer, has none", async ({
  page,
}) => {
  answerTheArticlesOfTheExample(page);
  answerTheComparison(page, [
    { offerId: null, answer: CARTON_SELECTED },
    { offerId: CARTON, answer: CARTON_SELECTED },
  ]);
  await openScreen(page, {
    screen: Screen.Article,
    state: "compare-button",
    path: `/achats/articles/${BUTTER}`,
  });
  const inspector = page.getByRole("region", { name: "Inspecteur de l'article" });
  const actions = inspector
    .locator(".article-inspector-section")
    .filter({ has: page.getByRole("heading", { name: /^Offres/u }) })
    .locator(".article-inspector-actions");
  // One row, "Comparer les offres" then the menu + of the additions (CPT-7, acceptance of
  // 0.3.0-rc.1).
  await expect(actions.getByRole("button")).toHaveText(["Comparer les offres", ""]);
  await expect(actions.getByRole("button", { name: "Ajouter", exact: true })).toBeVisible();
  // The inspector scrolled to the offers, as the mockup shows them.
  await actions.scrollIntoViewIfNeeded();
  await keepScreen(page);

  await actions.getByRole("button", { name: "Comparer les offres" }).click();

  // The core chose the carton, which the address then keeps.
  await expect(page).toHaveURL(
    new RegExp(`/achats/articles/${BUTTER}/comparer\\?offre=${CARTON}$`, "u"),
  );
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Beurre doux 82 %");
  await expect(offerOf(page, "Grossiste exemple")).toHaveAttribute("aria-current", "true");
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText(
    "Grossiste exemple",
  );
  await checkScreen(page);

  await toolbarOf(page).getByRole("button", { name: "Précédent" }).click();
  await mainOf(page)
    .getByRole("table")
    .locator("tbody tr")
    .filter({ hasText: ARTICLES_OF_THE_EXAMPLE.articles.find(({ id }) => id === CUP)?.name ?? "" })
    .click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${CUP}$`, "u"));
  await expect(inspector.getByRole("heading", { name: /^Offres/u })).toBeVisible();
  await expect(inspector.getByRole("button", { name: "Ajouter", exact: true })).toBeVisible();
  await expect(inspector.getByRole("button", { name: "Comparer les offres" })).toHaveCount(0);
});

test("Acceptance CPT-7: under the butter's offers, Comparer les offres and the menu + on one row, the menu holding Ajouter une offre and Ajouter une variante, each opening its form", async ({
  page,
}) => {
  answerTheArticlesOfTheExample(page);
  await openScreen(page, {
    screen: Screen.Article,
    state: "additions-menu",
    path: `/achats/articles/${BUTTER}`,
  });
  const inspector = page.getByRole("region", { name: "Inspecteur de l'article" });
  const actions = inspector
    .locator(".article-inspector-section")
    .filter({ has: page.getByRole("heading", { name: /^Offres/u }) })
    .locator(".article-inspector-actions");
  const compare = actions.getByRole("button", { name: "Comparer les offres" });
  const additions = actions.getByRole("button", { name: "Ajouter", exact: true });
  // One row: both buttons centred on the same line, the menu + on the right of the comparison.
  const [compareBox, additionsBox] = [await compare.boundingBox(), await additions.boundingBox()];
  expect(compareBox).not.toBeNull();
  expect(additionsBox).not.toBeNull();
  if (compareBox !== null && additionsBox !== null) {
    expect(additionsBox.y + additionsBox.height / 2).toBeCloseTo(
      compareBox.y + compareBox.height / 2,
      0,
    );
    expect(additionsBox.x).toBeGreaterThan(compareBox.x + compareBox.width);
  }

  await additions.click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitem")).toHaveText([
    "Ajouter une offre",
    "Ajouter une variante",
  ]);
  await actions.scrollIntoViewIfNeeded();
  await keepScreen(page);
  await menu.getByRole("menuitem", { name: "Ajouter une variante" }).click();
  const form = page.getByRole("dialog", { name: "Des variantes pour Beurre doux 82 %" });
  await expect(form).toBeVisible();
  await form.getByRole("button", { name: "Annuler" }).click();
  await expect(form).toHaveCount(0);
  await expect(additions).toBeFocused();

  listingTheSuppliersOfTheMockup(page);
  await additions.click();
  await menu.getByRole("menuitem", { name: "Ajouter une offre" }).click();
  await expect(inspector.getByRole("combobox", { name: "Fournisseur" })).toBeVisible();
  // The row of the actions leaves while the form of a new offer is open.
  await expect(additions).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-15.1 AC6: an article with variants has Comparer les offres when the core says one variant has two offers, and none with one offer in each", async ({
  page,
}) => {
  const variantsOf = () => page.getByRole("region", { name: "Inspecteur de l'article" });
  answerTheArticle(page, THE_DARK_CHOCOLATE);
  await openScreen(page, {
    screen: Screen.Article,
    state: "compare-button-variants",
    path: `/achats/articles/${THE_DARK_CHOCOLATE.article.id}`,
  });

  await expect(variantsOf().getByRole("heading", { name: /^Variantes/u })).toBeVisible();
  await expect(variantsOf().getByRole("button", { name: "Comparer les offres" })).toBeVisible();

  answerTheArticle(page, {
    ...THE_DARK_CHOCOLATE,
    offers: [SUPERMARKET_64, DELICATESSEN_70],
  });
  await page.reload();

  await expect(variantsOf().getByRole("heading", { name: /^Variantes/u })).toBeVisible();
  await expect(variantsOf().getByRole("button", { name: "Ajouter une variante" })).toBeVisible();
  await expect(variantsOf().getByRole("button", { name: "Comparer les offres" })).toHaveCount(0);
});

test("CPT-15.1: an address that names an offer the article no longer has forgets it, and the comparison opens on the offer the core chooses", async ({
  page,
}) => {
  const gone = "30000000-0000-4000-8000-0000000000ff";
  answerTheComparison(page, [
    { offerId: null, answer: CARTON_SELECTED },
    { offerId: CARTON, answer: CARTON_SELECTED },
  ]);
  failCommand(page, {
    command: "compareOffersOfArticle",
    arguments: [BUTTER, gone],
    refusal: {
      kind: "unknown_offer",
      message: `The article has no offer with the identifier ${gone}.`,
    },
  });
  await openScreen(page, {
    screen: Screen.OfferComparison,
    state: "offer-gone",
    path: `/achats/articles/${BUTTER}/comparer?offre=${gone}`,
  });

  await expect(page).toHaveURL(
    new RegExp(`/achats/articles/${BUTTER}/comparer\\?offre=${CARTON}$`, "u"),
  );
  await expect(offerOf(page, "Grossiste exemple")).toHaveAttribute("aria-current", "true");
  await expect(
    mainOf(page).getByText("La comparaison des offres n'a pas pu être chargée."),
  ).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-15.1 AC1: Ajouter une offre of offers of a variant opens the article on the form of a new offer in that variant", async ({
  page,
}) => {
  const dark = THE_DARK_CHOCOLATE.article.id;
  answerTheComparison(page, []);
  answerCommand(page, {
    command: "compareOffersOfArticle",
    arguments: [dark, CARTON],
    answer: { ...CARTON_SELECTED, articleId: dark, variantId: SIXTY_FOUR.id },
  });
  answerTheArticle(page, THE_DARK_CHOCOLATE);
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: SUPPLIERS_OF_THE_EXAMPLE,
  });
  await openScreen(page, {
    screen: Screen.OfferComparison,
    state: "add-offer-variant",
    path: `/achats/articles/${dark}/comparer?offre=${CARTON}`,
  });

  await toolbarOf(page).getByRole("button", { name: "Ajouter une offre" }).click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${dark}$`, "u"));
  const sixtyFour = page.getByRole("list", { name: `Offres de la variante ${SIXTY_FOUR.name}` });
  await expect(sixtyFour.getByRole("form", { name: "Nouvelle offre" })).toBeVisible();
  await expect(page.getByRole("form", { name: "Nouvelle offre" })).toHaveCount(1);
});

test("CPT-15.1: a comparison the core does not answer says so without a title, and Réessayer reads it", async ({
  page,
}) => {
  answerTheComparison(page, []);
  failCommand(page, {
    command: "compareOffersOfArticle",
    arguments: [BUTTER, CARTON],
    refusal: { kind: "database", message: "An example of a message." },
  });
  await openScreen(page, {
    screen: Screen.OfferComparison,
    state: "failed",
    path: `/achats/articles/${BUTTER}/comparer?offre=${CARTON}`,
  });

  await expect(
    mainOf(page).getByText("La comparaison des offres n'a pas pu être chargée."),
  ).toBeVisible();
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Un article");
  await expect(offersOf(page)).toHaveCount(0);
  await checkScreen(page);

  answerTheComparison(page, [{ offerId: CARTON, answer: CARTON_SELECTED }]);
  await mainOf(page).getByRole("button", { name: "Réessayer" }).click();

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Beurre doux 82 %");
  await expect(offerOf(page, "Grossiste exemple")).toHaveAttribute("aria-current", "true");
  await expect(
    mainOf(page).getByText("La comparaison des offres n'a pas pu être chargée."),
  ).toHaveCount(0);
});

test("CPT-15.1: prices of the offer selected the core does not answer are said failed under Son prix, and Réessayer reads them", async ({
  page,
}) => {
  answerTheComparison(page, [{ offerId: CARTON, answer: CARTON_SELECTED }]);
  failCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [CARTON],
    refusal: { kind: "database", message: "An example of a message." },
  });
  await openScreen(page, {
    screen: Screen.OfferComparison,
    state: "prices-failed",
    path: `/achats/articles/${BUTTER}/comparer?offre=${CARTON}`,
  });

  const price = partOf(page, "Son prix");
  await expect(price.getByText("Les prix de l'offre n'ont pas pu être chargés.")).toBeVisible();
  await expect(
    partOf(page, "En la retenant").getByRole("button", { name: "Retenir cette offre" }),
  ).toBeVisible();
  await checkScreen(page);

  answerTheComparison(page, []);
  await price.getByRole("button", { name: "Réessayer" }).click();

  await expect(price.locator(".article-prices-since")).toHaveText([
    "Prix inchangé depuis le 20 oct. 2026",
    "Puis 91,00 € à partir du 1 déc. 2026.",
  ]);
  await expect(price.getByText("Les prix de l'offre n'ont pas pu être chargés.")).toHaveCount(0);
});

test("CPT-15.1 AC4: Retenir cette offre refused by the core says so in the inspector, the carton not retained and the comparison not read again", async ({
  page,
}) => {
  await openTheComparison(page, "retain-refused", CARTON);
  const before = await callsHandedBackTo(page, "compare_offers_of_article");
  const chosen = failCommand(page, {
    command: "choosePreferredOffer",
    arguments: [BUTTER, { offerId: CARTON }],
    refusal: { kind: "database", message: "An example of a message." },
  });

  await partOf(page, "En la retenant").getByRole("button", { name: "Retenir cette offre" }).click();

  await expect(partOf(page, "En la retenant").getByRole("alert")).toHaveText(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  expect(chosen).toHaveLength(1);
  await expect(
    partOf(page, "En la retenant").getByRole("button", { name: "Retenir cette offre" }),
  ).toBeEnabled();
  await expect(offerOf(page, "Grossiste exemple").locator(".ui-rate")).toHaveCount(0);
  await expect(inspectorOf(page).getByRole("status")).toHaveText("");
  expect(await callsHandedBackTo(page, "compare_offers_of_article")).toBe(before);
  await checkScreen(page);
});

test("CPT-29: an article whose offers all went says so under Offres, in place of their table", async ({
  page,
}) => {
  answerTheComparison(page, [
    // Example: the butter once its two offers were deleted.
    { offerId: CARTON, answer: { ...CARTON_SELECTED, offersShown: "aucune", offers: [] } },
  ]);
  await openScreen(page, {
    screen: Screen.OfferComparison,
    state: "no-offer",
    path: `/achats/articles/${BUTTER}/comparer?offre=${CARTON}`,
  });

  const offers = sectionOf(page, "Offres");
  await expect(offers).toContainText("Aucune offre pour l'instant.");
  await expect(offers.getByRole("table")).toHaveCount(0);
  await keepScreen(page);
});
