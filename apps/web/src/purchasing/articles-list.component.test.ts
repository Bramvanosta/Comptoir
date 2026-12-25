import type { Page } from "@playwright/test";
import type { ShownArticle } from "../api/bindings.ts";
import { REST_BEFORE_ASKING } from "../listing/asked-listing.ts";
import { anArticle } from "../testing/article-builder.ts";
import {
  BOX_HELD,
  CHOCOLATE_HELD,
  FLOUR_HELD,
  LIME_HELD,
  SUGAR_HELD,
} from "../testing/article-facts-of-the-example.ts";
import { type ArticleHeld, answerTheInspector, rowOf } from "../testing/article-page-answered.ts";
import { ARTICLES_OF_THE_EXAMPLE } from "../testing/articles-of-the-example.ts";
import {
  answerOf,
  article,
  BOX,
  BUTTER_HELD,
  BUTTER_ROW,
  countsOf,
  FLOUR,
  LEMON,
  LIME,
  listing,
  listingTheSuppliersOfTheMockup,
  MOCKUP_COUNTS,
  OF_THE_MOCKUP,
  openTheArticles,
  RECIPES_OF_THE_BUTTER,
  TEA,
} from "../testing/articles-of-the-mockup.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { boxOf, roomAcross, scrollingBeyondTheColumns } from "../testing/geometry.ts";
import { SIDEBAR_OF_THE_EXAMPLE } from "../testing/offer-comparison-of-the-example.ts";
import { aPrice, aShownPrice, thePricesOfAnOffer } from "../testing/offer-prices-builder.ts";
import { openThePriceForm } from "../testing/price-change-form.ts";
import { aShownOffer } from "../testing/shown-offer-builder.ts";
import { checkScreen, expect, keepScreen, test } from "../testing/stage.ts";
import {
  MILL,
  PLAIN_FLOUR,
  T45,
  T55,
  THE_DARK_CHOCOLATE,
  THE_FLOUR,
} from "../testing/variants-of-the-mockup.ts";

// Examples, on the fictional articles of the mockup (Prune A, Articles): the core is the test's, in
// the stage. The core keeps, orders and writes the articles; the screen shows what it answers.
const MESSAGE = "An example of a message.";
const OLD_PRICE_ID = "00000000-0000-4000-8000-0000000007c9";
// A second offer of the flour, of the same mill, for its first variants.
const SECOND_OFFER_OF_THE_FLOUR = "00000000-0000-4000-8000-0000000007d9";

const table = (page: Page) => page.getByRole("table", { name: "Articles" });
const rows = (page: Page) => table(page).getByRole("row");
/** The names of the articles listed, in their order. */
const names = (page: Page) => table(page).locator("tbody tr td:first-child b");
/** The row of an article. */
const rowNamed = (page: Page, name: string) =>
  rows(page).filter({ has: page.getByText(name, { exact: true }) });
/**
 * The cells of the row of an article: its name and its type, its offer, its price, its allergens
 * and its energy.
 */
const cellsOf = (page: Page, name: string) => rowNamed(page, name).getByRole("cell");
/** The cells of the row of an article that tell its name and its type, its offer and its price. */
const pricedCellsOf = (page: Page, name: string) =>
  rowNamed(page, name).locator("td:nth-child(-n+3)");
const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
/** What the search and the type keep, said beside the table; the inspector says its own. */
const results = (page: Page) => page.locator(".ui-content").getByRole("status");
const inspectedName = (page: Page) =>
  inspector(page).getByRole("textbox", { name: "Nom de l'article" });

test("CPT-25.20 AC1: the articles show as in the mockup, those without a price first with the reason, each with its icon, its type, its preferred offer and its unit price since its day, and the first selected", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  await openTheArticles(page, "first");

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Articles");
  await expect(page.getByText("15 articles, 1 sans prix")).toBeVisible();
  await expect(names(page)).toHaveText(OF_THE_MOCKUP.map(({ name }) => name));
  await expect(pricedCellsOf(page, "Citron vert")).toHaveText([
    /Citron vert\s*Ingrédient/u,
    "Aucune offre",
    "",
  ]);
  await expect(pricedCellsOf(page, "Beurre doux 82 %")).toHaveText([
    /Beurre doux 82 %\s*Ingrédient, 2 offres/u,
    /Laiterie exemple\s*plaque de 1 kg/u,
    /9,40\s€\s\/ kg\s*depuis le 12 nov\./u,
  ]);
  await expect(pricedCellsOf(page, "Boîte à tartelette")).toHaveText([
    /Boîte à tartelette\s*Emballage/u,
    /Emballages exemple\s*lot de 100/u,
    /0,28\s€\s\/ pièce\s*depuis le 8 sept\./u,
  ]);
  await expect(pricedCellsOf(page, "Thé vert en vrac").first()).toContainText("Revendu tel quel");
  // The first article is selected, and its inspector shows it.
  await expect(rowNamed(page, "Citron vert")).toHaveAttribute("aria-current", "true");
  await expect(inspectedName(page)).toHaveValue("Citron vert");
  await expect(page.getByRole("link", { name: /^Articles/u })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(page.getByRole("link", { name: /^Articles/u })).toHaveText("Articles15");
  await keepScreen(page);
});

test("CPT-25.20 AC2: the address of an article selects its row, and the inspector shows it as in the mockup: its prices, its offers and the recipes it serves in", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  await openTheArticles(page, "default", BUTTER_ROW);

  await expect(rowNamed(page, "Beurre doux 82 %")).toHaveAttribute("aria-current", "true");
  await expect(rowNamed(page, "Citron vert")).not.toHaveAttribute("aria-current", "true");
  await expect(inspectedName(page)).toHaveValue("Beurre doux 82 %");
  await expect(inspector(page).locator(".ui-tag", { hasText: "6 recettes" })).toBeVisible();
  const prices = inspector(page).getByRole("region", { name: "Prix de l'offre retenue" });
  await expect(prices.locator(".ui-figure")).toHaveText("9,40 € / kg");
  await expect(prices.getByText("Laiterie exemple, plaque de 1 kg à 9,40 € HT")).toBeVisible();
  const offers = inspector(page).getByRole("region", { name: /^Offres/u });
  await expect(offers.getByRole("listitem")).toHaveCount(2);
  await expect(offers.getByRole("listitem").first()).toContainText("Retenue");
  await expect(offers.getByRole("button", { name: "Retenir" })).toBeVisible();
  const uses = inspector(page).getByRole("region", { name: /^Sert dans/u });
  await expect(uses.getByRole("link")).toHaveText(RECIPES_OF_THE_BUTTER);
  await keepScreen(page);
});

test("CPT-25.20 AC2: a row chosen selects its article, its address and its inspector", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  await openTheArticles(page, "chosen");

  await rowNamed(page, "Farine T55").click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${FLOUR.id}$`, "u"));
  await expect(rowNamed(page, "Farine T55")).toHaveAttribute("aria-current", "true");
  await expect(inspectedName(page)).toHaveValue("Farine T55");
  // The arrows move the selection from row to row.
  await page.keyboard.press("ArrowDown");
  await expect(inspectedName(page)).toHaveValue("Framboise surgelée");
});

test("CPT-06.5 AC1: each article without a price says why, on top, and each group is in the order of the names in French", async ({
  page,
}) => {
  // In the order the core answers them; a pack without a name shows its size alone.
  const someWithoutPrice = [
    article(1).named("Beurre exemple").notPriced("no_price").build(),
    article(2).named("Crème exemple").notPriced("missing_piece_weight").build(),
    article(3).named("Lait exemple").notPriced("missing_litre_weight").build(),
    article(4)
      .named("Sirop exemple")
      .offeredBy("Grossiste exemple", "6 pièces", null)
      .notPriced("pack_does_not_convert")
      .build(),
    article(5).named("Échalote exemple").build(),
    article(6).named("Farine exemple").build(),
  ];
  listing(page, someWithoutPrice, countsOf(6, 4));
  await openTheArticles(page, "reasons");

  await expect(page.getByText("6 articles, 4 sans prix")).toBeVisible();
  await expect(names(page)).toHaveText(someWithoutPrice.map(({ name }) => name));
  await expect(cellsOf(page, "Beurre exemple").nth(1)).toHaveText(
    /Minoterie exemple\s*sac de 25 kg/u,
  );
  await expect(cellsOf(page, "Beurre exemple").nth(2)).toHaveText("Aucun prix");
  // A missing weight is shortened in the table, said whole under the pointer and to assistive
  // technology (CPT-45).
  for (const [name, whole] of [
    ["Crème exemple", "Poids d'une pièce manquant"],
    ["Lait exemple", "Poids d'un litre manquant"],
  ] as const) {
    const tag = cellsOf(page, name).nth(2).getByTitle(whole);
    await expect(tag.getByText("Poids manquant", { exact: true })).toBeVisible();
    await expect(cellsOf(page, name).nth(2)).toHaveAccessibleName(whole);
  }
  await expect(cellsOf(page, "Sirop exemple").nth(1)).toHaveText(/Grossiste exemple\s*6 pièces/u);
  await expect(cellsOf(page, "Sirop exemple").nth(2)).toHaveText("Conditionnement non convertible");
});

test("Recette 0.3.0-rc.3, CPT-45: the column of the names keeps room for about twenty characters beside a missing weight, which the table says short, and no tag of the prices is cut", async ({
  page,
}) => {
  const long = "Concentré exemple d'infusion de thé noir aux épices";
  const someWithoutPrice = [
    article(1).named(long).notPriced("missing_litre_weight").build(),
    article(2).named("Crème exemple").notPriced("missing_piece_weight").build(),
    article(3)
      .named("Sirop exemple")
      .offeredBy("Grossiste exemple", "6 pièces", null)
      .notPriced("pack_does_not_convert")
      .build(),
    article(4).named("Farine exemple").build(),
  ];
  listing(page, someWithoutPrice, countsOf(4, 3));
  await openTheArticles(page, "missing-weight");

  const price = cellsOf(page, long).nth(2);
  await expect(price.getByText("Poids manquant", { exact: true })).toBeVisible();
  await expect(price.getByTitle("Poids d'un litre manquant")).toBeVisible();
  await expect(price).toHaveAccessibleName("Poids d'un litre manquant");
  // The name keeps about twenty characters: more than "Concentré exemple d".
  const name = rowNamed(page, long).locator("td:first-child b");
  const shown = await name.evaluate((element) => ({
    width: element.getBoundingClientRect().width,
    font: getComputedStyle(element).font,
  }));
  const twentyCharacters = await page.evaluate(
    ({ font, text }) => {
      const context = document.createElement("canvas").getContext("2d");
      if (context === null) {
        return Number.POSITIVE_INFINITY;
      }
      context.font = font;
      return context.measureText(text).width;
    },
    { font: shown.font, text: long.slice(0, 18) },
  );
  expect(shown.width).toBeGreaterThanOrEqual(twentyCharacters);
  // No tag of the prices is cut by the bound of its column.
  const cut = await table(page)
    .locator(".ui-rate-text")
    .evaluateAll((texts) =>
      texts.filter((text) => text.scrollWidth > text.clientWidth).map((text) => text.textContent),
    );
  expect(cut).toEqual([]);
  await keepScreen(page);
});

test("when the core fails to give the articles, the screen says so and asks again on demand", async ({
  page,
}) => {
  failCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    refusal: { kind: "database", message: MESSAGE },
  });
  await openTheArticles(page, "failed");

  await expect(page.getByRole("alert")).toHaveText("Les articles n'ont pas pu être chargés.");
  await expect(page.getByRole("table")).toHaveCount(0);
  await keepScreen(page);

  listing(page, [FLOUR], countsOf(1, 0));
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(names(page)).toHaveText(["Farine T55"]);
  await expect(page.getByRole("alert")).toHaveCount(0);
});

const search = (page: Page) => page.getByRole("searchbox", { name: "Chercher un article" });
const typeFilter = (page: Page) => page.getByRole("combobox", { name: "Type d'article" });

async function chooseType(page: Page, type: string): Promise<void> {
  await typeFilter(page).click();
  await page.getByRole("option", { name: type, exact: true }).click();
}

test("CPT-06.5 AC2: a name typed in the search keeps the articles whose name holds it, whatever its accents and the case of its letters", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  listing(page, [LIME, LEMON], MOCKUP_COUNTS, { search: "CITRON" });
  listing(page, [TEA], MOCKUP_COUNTS, { search: "the" });
  listing(page, [], MOCKUP_COUNTS, { search: "tarte au citron" });
  await openTheArticles(page, "search");

  // One polite region, there before the search, says what the search keeps as it changes.
  await expect(results(page)).toHaveAttribute("aria-live", "polite");
  await expect(results(page)).toHaveText("");

  await search(page).fill("CITRON");
  await expect(names(page)).toHaveText(["Citron vert", "Citron jaune"]);
  await expect(results(page)).toHaveText("2 articles");
  // The head counts every article, whatever the search keeps.
  await expect(page.getByText("15 articles, 1 sans prix")).toBeVisible();
  await search(page).fill("the");
  await expect(names(page)).toHaveText(["Thé vert en vrac"]);
  await keepScreen(page);

  await search(page).fill("tarte au citron");
  await expect(page.getByRole("table")).toHaveCount(0);
  await expect(results(page)).toHaveText("Aucun article ne correspond.");
  await search(page).fill("");
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
});

test("CPT-06.5 AC2: the search reads œ as oe and æ as ae, in what is typed and in the names", async ({
  page,
}) => {
  const eggs = [article(1).named("Œufs entiers").build(), article(2).named("Oeufs frais").build()];
  const exAequo = [article(4).named("Ex æquo exemple").build()];
  const counts = countsOf(4, 0);
  listing(page, [...eggs, article(3).named("Crème brûlée exemple").build(), ...exAequo], counts);
  for (const typed of ["oeufs", "œufs"]) {
    listing(page, eggs, counts, { search: typed });
  }
  for (const typed of ["AEQUO", "Æquo"]) {
    listing(page, exAequo, counts, { search: typed });
  }
  await openTheArticles(page, "ligatures");

  await search(page).fill("oeufs");
  await expect(names(page)).toHaveText(["Œufs entiers", "Oeufs frais"]);
  await search(page).fill("œufs");
  await expect(names(page)).toHaveText(["Œufs entiers", "Oeufs frais"]);
  await search(page).fill("AEQUO");
  await expect(names(page)).toHaveText(["Ex æquo exemple"]);
  await search(page).fill("Æquo");
  await expect(names(page)).toHaveText(["Ex æquo exemple"]);
});

test("CPT-06.5 AC2: a type chosen keeps the articles of that type, and with a name typed too, those of both", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  listing(page, [BOX], MOCKUP_COUNTS, { type: "packaging" });
  listing(page, [TEA], MOCKUP_COUNTS, { type: "resold_as_it_is" });
  const ingredients = OF_THE_MOCKUP.filter(({ type }) => type === "ingredient");
  listing(page, ingredients, MOCKUP_COUNTS, { type: "ingredient" });
  // The tea is green too, and resold as it is.
  listing(page, [LIME], MOCKUP_COUNTS, { search: "vert", type: "ingredient" });
  listing(page, [LIME, TEA], MOCKUP_COUNTS, { search: "vert" });
  await openTheArticles(page, "type");

  await chooseType(page, "Emballages");
  await expect(names(page)).toHaveText(["Boîte à tartelette"]);
  await chooseType(page, "Revendus tels quels");
  await expect(names(page)).toHaveText(["Thé vert en vrac"]);
  await chooseType(page, "Ingrédients");
  await expect(names(page)).toHaveCount(ingredients.length);
  await search(page).fill("vert");
  await expect(names(page)).toHaveText(["Citron vert"]);
  await keepScreen(page);
  await chooseType(page, "Tous les types");
  await expect(names(page)).toHaveText(["Citron vert", "Thé vert en vrac"]);
});

test("CPT-23.4: the search is sent once the typing rests, and an answer to an earlier search that arrives after a later one is dropped", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  const lemons = answerCommandOnceReleased(page, {
    command: "listArticles",
    arguments: [{ search: "citron", type: null, without: null }],
    answer: answerOf([LIME, LEMON], MOCKUP_COUNTS),
  });
  listing(page, [LIME], MOCKUP_COUNTS, { search: "citron v" });
  await openTheArticles(page, "search-rest");
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
  const listed = () => commandsCalledBy(page).filter((command) => command === "list_articles");
  const before = listed().length;

  // Each key changes the text: only the text the typing rests on is sent.
  await search(page).pressSequentially("citron");
  await expect.poll(() => lemons.received.length).toBe(1);
  expect(listed()).toHaveLength(before + 1);
  await search(page).pressSequentially(" v");
  await expect(names(page)).toHaveText(["Citron vert"]);
  lemons.release();
  await lemons.handedBack();

  await expect(names(page)).toHaveText(["Citron vert"]);
  await expect(results(page)).toHaveText("1 article");
  expect(listed()).toHaveLength(before + 2);
});

test("CPT-23.4: a type chosen is asked at once, only what is typed waiting for the typing to rest", async ({
  page,
}) => {
  await page.clock.install();
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  listing(page, [BOX], MOCKUP_COUNTS, { type: "packaging" });
  listing(page, [BOX], MOCKUP_COUNTS, { search: "boîte", type: "packaging" });
  await openTheArticles(page, "type-at-once");
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
  const listed = () => commandsCalledBy(page).filter((command) => command === "list_articles");
  // The page's clock stands still from now on, unless the test moves it.
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);

  // The options draw in less time than the rest: the type is asked before it ends.
  await typeFilter(page).click();
  await page.clock.runFor(REST_BEFORE_ASKING / 2);
  await page.getByRole("option", { name: "Emballages", exact: true }).click();
  await expect(names(page)).toHaveText(["Boîte à tartelette"]);
  await page.clock.runFor(REST_BEFORE_ASKING / 2);
  const before = listed().length;
  await search(page).fill("boîte");
  await page.clock.runFor(REST_BEFORE_ASKING - 1);
  expect(listed()).toHaveLength(before);
  await page.clock.runFor(1);
  await expect.poll(() => listed().length).toBe(before + 1);
  await expect(results(page)).toHaveText("1 article");
});

test("CPT-23.4: a list the core fails to give after the first keeps the articles listed, says so politely, and asks again for the same filter on demand", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  failToReachCommand(page, {
    command: "listArticles",
    arguments: [{ search: "citron", type: null, without: null }],
  });
  await openTheArticles(page, "failed-again");

  await search(page).fill("citron");
  await expect(results(page)).toHaveText("Les articles n'ont pas pu être chargés.");
  await expect(names(page)).toHaveCount(OF_THE_MOCKUP.length);
  await expect(page.getByRole("alert")).toHaveCount(0);

  listing(page, [LIME, LEMON], MOCKUP_COUNTS, { search: "citron" });
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(names(page)).toHaveText(["Citron vert", "Citron jaune"]);
  await expect(results(page)).toHaveText("2 articles");
  await expect(page.getByRole("button", { name: "Réessayer" })).toHaveCount(0);
});

const NEW_ARTICLE = { id: "00000000-0000-4000-8000-00000000a0a0", name: "Crème liquide 35 %" };
const nameField = (page: Page) => page.getByRole("textbox", { name: "Nom", exact: true });
const PAGE_OF_THE_NEW_ARTICLE = new RegExp(`/achats/articles/${NEW_ARTICLE.id}$`, "u");

async function openCreation(page: Page, state: string): Promise<void> {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  // The inspector the creation opens, which reads the article created.
  answerTheInspector(page, {
    article: anArticle().withId(NEW_ARTICLE.id).named(NEW_ARTICLE.name).build(),
  });
  listingTheSuppliersOfTheMockup(page);
  await openTheArticles(page, state);
  await page.getByRole("button", { name: "Nouvel article" }).click();
}

/** Chooses a way of a segmented control of the sheet. */
async function choose(page: Page, way: string): Promise<void> {
  await page.getByRole("radio", { name: way, exact: true }).click();
}

test("CPT-06.5 AC3: an article created with a name, a type and a unit opens in the inspector", async ({
  page,
}) => {
  await openCreation(page, "creation");
  await expect(nameField(page)).toBeFocused();
  const created = answerCommand(page, {
    command: "createArticle",
    // Sent as typed: the core trims it.
    arguments: [{ name: `  ${NEW_ARTICLE.name} `, type: "ingredient", unit: "litre" }],
    answer: {
      ...NEW_ARTICLE,
      type: "ingredient",
      unit: "litre",
      icon: "creme",
      pieceWeight: null,
      litreWeight: null,
    },
  });

  await nameField(page).fill(`  ${NEW_ARTICLE.name} `);
  await choose(page, "Litres");
  await keepScreen(page);
  await page.getByRole("button", { name: "Créer l'article" }).click();

  await expect(page).toHaveURL(PAGE_OF_THE_NEW_ARTICLE);
  expect(created).toHaveLength(1);
  await expect(inspectedName(page)).toHaveValue(NEW_ARTICLE.name);
});

test("CPT-06.5 AC3: an article is created of the type and in the unit chosen", async ({ page }) => {
  await openCreation(page, "creation-packaging");
  const created = answerCommand(page, {
    command: "createArticle",
    arguments: [{ name: "Boîte à entremets", type: "packaging", unit: "piece" }],
    answer: {
      ...NEW_ARTICLE,
      type: "packaging",
      unit: "piece",
      icon: "creme",
      pieceWeight: null,
      litreWeight: null,
    },
  });

  await nameField(page).fill("Boîte à entremets");
  await choose(page, "Emballage");
  await choose(page, "Pièces");
  await page.getByRole("button", { name: "Créer l'article" }).click();

  await expect(page).toHaveURL(PAGE_OF_THE_NEW_ARTICLE);
  expect(created).toHaveLength(1);
});

test("CPT-06.5 AC3: a creation sent twice before the screen redraws, as a key repeated fast, is sent once, the button then saying it is busy", async ({
  page,
}) => {
  await openCreation(page, "creating");
  const creation = answerCommandOnceReleased(page, {
    command: "createArticle",
    arguments: [{ name: NEW_ARTICLE.name, type: "ingredient", unit: "gram" }],
    answer: {
      ...NEW_ARTICLE,
      type: "ingredient",
      unit: "gram",
      icon: "creme",
      pieceWeight: null,
      litreWeight: null,
    },
  });

  await nameField(page).fill(NEW_ARTICLE.name);
  // Two submissions in one task: the screen has not drawn the busy button between them.
  await page.locator("form.article-creation").evaluate((form) => {
    if (form instanceof HTMLFormElement) {
      form.requestSubmit();
      form.requestSubmit();
    }
  });
  await expect(page.getByRole("button", { name: "Création en cours" })).toHaveAttribute(
    "aria-busy",
    "true",
  );
  await page.keyboard.press("Enter");
  creation.release();

  await expect(page).toHaveURL(PAGE_OF_THE_NEW_ARTICLE);
  expect(creation.received).toHaveLength(1);
});

test("CPT-06.5 AC3: a name another article has is said beside the field, which takes the focus, and the screen stays", async ({
  page,
}) => {
  await openCreation(page, "name-used");
  failCommand(page, {
    command: "createArticle",
    arguments: [{ name: "farine t55", type: "ingredient", unit: "gram" }],
    refusal: {
      kind: "article_name_already_used",
      message: MESSAGE,
      data: { article: { id: FLOUR.id, name: FLOUR.name } },
    },
  });

  await nameField(page).fill("farine t55");
  await page.getByRole("button", { name: "Créer l'article" }).click();

  await expect(nameField(page)).toHaveAccessibleDescription(
    "Ce nom est déjà celui de l'article « Farine T55 ».",
  );
  await expect(nameField(page)).toBeFocused();
  await expect(page).toHaveURL(/\/achats$/u);
  await keepScreen(page);
});

test("CPT-06.18: a name the core refuses is said beside the field, from the field the refusal names", async ({
  page,
}) => {
  await openCreation(page, "name-refused");
  failCommand(page, {
    command: "createArticle",
    arguments: [{ name: NEW_ARTICLE.name, type: "ingredient", unit: "gram" }],
    refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "name" } },
  });

  await nameField(page).fill(NEW_ARTICLE.name);
  await page.getByRole("button", { name: "Créer l'article" }).click();

  await expect(nameField(page)).toHaveAccessibleDescription(
    "Écris un nom d'une ligne, de 120 caractères au plus.",
  );
  await expect(nameField(page)).toBeFocused();
});

test("CPT-06.5 AC3 and CPT-23.6 AC4: an empty name is sent as typed, and the core's refusal said beside the field", async ({
  page,
}) => {
  await openCreation(page, "name-missing");
  const refused = failCommand(page, {
    command: "createArticle",
    arguments: [{ name: "   ", type: "ingredient", unit: "gram" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "name", reason: "empty" },
    },
  });

  await nameField(page).fill("   ");
  await page.getByRole("button", { name: "Créer l'article" }).click();

  await expect(nameField(page)).toHaveAccessibleDescription("Écris le nom de l'article.");
  await expect(nameField(page)).toBeFocused();
  expect(refused).toHaveLength(1);
});

test("CPT-06.5 AC3: a creation that does not reach the core says so under the form, which keeps what was typed", async ({
  page,
}) => {
  await openCreation(page, "creation-unreachable");
  failToReachCommand(page, {
    command: "createArticle",
    arguments: [{ name: NEW_ARTICLE.name, type: "ingredient", unit: "gram" }],
  });

  await nameField(page).fill(NEW_ARTICLE.name);
  await page.getByRole("button", { name: "Créer l'article" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(nameField(page)).toHaveValue(NEW_ARTICLE.name);
});

test("CPT-06.5 AC3: cancelling the creation closes the sheet and gives the focus back to its button", async ({
  page,
}) => {
  await openCreation(page, "creation-cancelled");

  await page.getByRole("button", { name: "Annuler" }).click();

  await expect(nameField(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Nouvel article" })).toBeFocused();
});

test("CPT-25.20 AC4: with no article, the empty state shows the badges of the types, Nouvel article and Importer des données, which starts the import", async ({
  page,
}) => {
  listing(page, [], countsOf(0, 0));
  listingTheSuppliersOfTheMockup(page);
  const started = answerCommand(page, { command: "startImport", arguments: [], answer: null });
  await openTheArticles(page, "empty");

  await expect(page.getByText("Aucun article", { exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Pas encore d'article");
  await expect(page.locator(".ui-empty-marks .ui-badge")).toHaveCount(3);
  await expect(page.getByRole("table")).toHaveCount(0);
  await expect(search(page)).toHaveCount(0);
  await expect(page.getByRole("link", { name: /^Articles/u })).toHaveText("Articles");
  await keepScreen(page);

  await page.getByRole("button", { name: "Importer des données" }).click();
  await expect.poll(() => started.length).toBe(1);
  await expect(page.getByRole("alert")).toHaveCount(0);

  await page.getByRole("button", { name: "Nouvel article" }).last().click();
  await expect(nameField(page)).toBeFocused();
});

test("CPT-25.20 AC4: an import that does not start is said under its button", async ({ page }) => {
  listing(page, [], countsOf(0, 0));
  failToReachCommand(page, { command: "startImport", arguments: [] });
  await openTheArticles(page, "import-failed");

  await page.getByRole("button", { name: "Importer des données" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "L'import n'a pas pu commencer. Réessaie dans un instant.",
  );
});

test("Recette rc.5, entry 26: the search stands 8 points before Nouvel article", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  await openTheArticles(page, "search-apart");

  const actions = page.locator(".ui-toolbar-actions > *");
  await expect(actions.last()).toHaveText("Nouvel article");

  expect(await roomAcross(actions.nth(-2), actions.last())).toBe(8);
});

test("Recette rc.5, entry 28: the badge of the article in its inspector stands on the top of its name", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  await openTheArticles(page, "badge-on-top");

  const head = inspector(page).locator(".article-inspector-head");
  const [badge, name] = await Promise.all([
    boxOf(head.locator("> .ui-badge")),
    boxOf(inspectedName(page)),
  ]);

  expect(Math.round(badge.y)).toBe(Math.round(name.y));
});

// The butter of the mockup, its plaque priced on 28 July 2026, 125 days before today at the
// venue, 30 November 2026: older than the 90 days a price grows old after.
const OLD_PLAQUE = aShownOffer()
  .pricedAt("9,40\u00a0€")
  .unitPricedAt("9,40\u00a0€ / kg", "28 juil. 2026", 125)
  .build();
const OLD_BUTTER_HELD = {
  ...BUTTER_HELD,
  offers: [OLD_PLAQUE],
  prices: thePricesOfAnOffer()
    .listing([
      aShownPrice(
        OLD_PRICE_ID,
        "current",
        ["9,40 €", "9,40"],
        ["28 juil. 2026", "28 juil."],
        [20_662, 94_000],
      ),
    ])
    .build(),
};

test("Recette rc.5 E: a price older than the days of the station says ancien in the list, which counts it, its inspector says how old it is and saves it again from today, and its card says it", async ({
  page,
}) => {
  const oldButter = rowOf(OLD_BUTTER_HELD);
  const articles = OF_THE_MOCKUP.map((one) => (one.id === oldButter.id ? oldButter : one));
  listing(page, articles, countsOf(15, 1, [125, 30, 18]));
  answerTheInspector(page, OLD_BUTTER_HELD);
  const saved = answerCommand(page, {
    command: "addPurchasePrice",
    arguments: [OLD_PLAQUE.id, { date: "30 nov. 2026", amount: "9,40" }],
    answer: aPrice(OLD_PRICE_ID, "2026-11-30", 940),
  });
  await openTheArticles(page, "old-price", oldButter);

  await expect(page.getByText("15 articles, 1 sans prix, 1 ancien")).toBeVisible();
  await expect(cellsOf(page, "Beurre doux 82 %").nth(2)).toHaveText(
    /9,40\s€\s\/ kg\s*ancien, du 28 juil\./u,
  );
  await expect(cellsOf(page, "Boîte à tartelette").nth(2)).toContainText("depuis le 8 sept.");
  const prices = inspector(page).getByRole("region", { name: "Prix de l'offre retenue" });
  await expect(prices.getByRole("status")).toHaveText(
    "Prix de plus de 90 joursRelevé il y a 125 jours. Saisis le prix du jour, même s'il n'a pas changé\u202f: les recettes cesseront de le signaler.",
  );
  const offers = inspector(page).getByRole("region", { name: /^Offres/u });
  await expect(offers.locator(".offer-card-old")).toHaveText("Prix du 28 juil. 2026, ancien");
  await keepScreen(page);

  // The form of a new price of the plaque, in its card, saves it again from today.
  const form = await openThePriceForm(page, "Laiterie exemple");
  await form.getByRole("button", { name: "Le prix n'a pas changé" }).click();
  await expect.poll(() => saved.length).toBe(1);
});

test("Recette rc.5 E: a price as old as the days of the station is not old yet, and says the day it holds since", async ({
  page,
}) => {
  const held = {
    ...OLD_BUTTER_HELD,
    offers: [
      aShownOffer()
        .pricedAt("9,40\u00a0€")
        .unitPricedAt("9,40\u00a0€ / kg", "31 août 2026", 90)
        .build(),
    ],
    prices: thePricesOfAnOffer()
      .listing([
        aShownPrice(
          OLD_PRICE_ID,
          "current",
          ["9,40 €", "9,40"],
          ["31 août 2026", "31 août"],
          [20_697, 94_000],
        ),
      ])
      .build(),
  };
  const butter = rowOf(held);
  listing(page, [butter], countsOf(1, 0, [90]));
  answerTheInspector(page, held);
  await openTheArticles(page, "price-not-old-yet", butter);

  await expect(page.getByText("1 article", { exact: true })).toBeVisible();
  await expect(cellsOf(page, "Beurre doux 82 %").nth(2)).toContainText("depuis le 31 août");
  const form = await openThePriceForm(page, "Laiterie exemple");
  await expect(form.getByRole("button", { name: "Le prix n'a pas changé" })).toHaveCount(0);
  await expect(inspector(page).locator(".offer-card-old")).toHaveCount(0);
});

// J of the acceptance of 0.1.0-rc.5: the variants of an article, on the fictional dark chocolate
// and flour of the mockups Variante-article and Variante-premiere.
const withTheRowOf = (held: ArticleHeld) => {
  const row = rowOf(held);
  return { row, articles: OF_THE_MOCKUP.map((one) => (one.id === row.id ? row : one)) };
};

test("Recette rc.5 J: an article with variants says how many in its line and its tags, its preferred offer after its variant, and its inspector its offers by variant, as in the mockup Variante-article", async ({
  page,
}) => {
  const { row, articles } = withTheRowOf(THE_DARK_CHOCOLATE);
  listing(page, articles, MOCKUP_COUNTS);
  answerTheInspector(page, THE_DARK_CHOCOLATE);
  await openTheArticles(page, "variants", row);

  await expect(cellsOf(page, "Chocolat noir").nth(0)).toHaveText(/Ingrédient, 3 variantes/u);
  await expect(cellsOf(page, "Chocolat noir").nth(1)).toHaveText(
    /Supermarché exemple\s*64 %, sachet de 1 kg/u,
  );
  await expect(inspector(page).locator(".article-inspector-tags .ui-tag")).toHaveText([
    "Ingrédient",
    "En grammes",
    "3 variantes",
    "5 recettes",
  ]);
  const prices = inspector(page).getByRole("region", { name: "Prix de l'offre retenue" });
  await expect(prices.locator(".article-prices-since").first()).toHaveText(
    "64 %, Supermarché exemple, sachet de 1 kg à 13,95 € HT. Le prix d'une ligne qui demande Chocolat noir, sans variante.",
  );
  const variants = inspector(page).getByRole("region", { name: /^Variantes/u });
  await expect(variants.getByRole("heading", { level: 2 })).toHaveText("Variantes 3");
  await expect(variants.locator(".article-variant-head")).toHaveText([
    /^64 %2 offresPour l'article/u,
    /^50 %aucune offre/u,
    /^70 %1 offre/u,
  ]);
  const sixtyFour = variants.getByRole("list", { name: "Offres de la variante 64 %" });
  await expect(sixtyFour.getByRole("listitem")).toHaveCount(2);
  await expect(sixtyFour.getByRole("listitem").first()).toContainText("Retenue");
  await expect(sixtyFour.getByRole("listitem").first()).toHaveAttribute("data-selected", "");
  await expect(
    sixtyFour.getByRole("button", { name: /^Retenir l'offre Grossiste/u }),
  ).toBeVisible();
  await expect(variants.locator(".article-variant-empty")).toHaveText(
    /Pas encore de prix pour cette variante\.\s*Ajouter une offre/u,
  );
  await expect(variants.getByRole("button", { name: "Ajouter une variante" })).toBeVisible();

  // The variants on the top of the inspector, as the mockup draws them under the price.
  await variants.getByRole("heading", { level: 2 }).evaluate((heading) => {
    let scrolled = heading.parentElement;
    while (scrolled !== null && scrolled.scrollHeight <= scrolled.clientHeight) {
      scrolled = scrolled.parentElement;
    }
    if (scrolled !== null) {
      const above = heading.getBoundingClientRect().top - scrolled.getBoundingClientRect().top;
      scrolled.scrollTop += above - 24;
    }
  });
  await variants.getByRole("button", { name: "Autres actions, la variante 64 %" }).click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitem")).toHaveText([
    "Renommer la variante",
    "Retenir pour l'article",
    "Poids d'un litre ou d'une pièce",
    "Ajouter une offre",
    "Supprimer la variante",
  ]);
  await expect(menu.getByRole("menuitem", { name: "Retenir pour l'article" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await keepScreen(page);
});

test("Acceptance 0.2.0: the first variants of an article of several offers name the variant the current offers go into", async ({
  page,
}) => {
  const twoOffers = {
    ...THE_FLOUR,
    offers: [MILL, { ...MILL, id: SECOND_OFFER_OF_THE_FLOUR, isPreferred: false }],
  };
  const { row, articles } = withTheRowOf(twoOffers);
  listing(page, articles, MOCKUP_COUNTS);
  answerTheInspector(page, twoOffers);
  await openTheArticles(page, "first-variants-of-two-offers", row);

  const offers = inspector(page).getByRole("region", { name: /^Offres/u });
  await offers.getByRole("button", { name: "Ajouter", exact: true }).click();
  await page.getByRole("menuitem", { name: "Ajouter une variante" }).click();
  const form = page.getByRole("dialog", { name: "Des variantes pour Farine" });

  await expect(form).toContainText(
    "Les 2 offres actuelles passent dans la première variante, l'autre commence sans offre, et les recettes qui demandent Farine gardent leur prix.",
  );
  await expect(form.getByRole("textbox", { name: "Variante des offres actuelles" })).toBeVisible();
  await expect(form.getByRole("textbox", { name: "Autre variante" })).toBeVisible();
  // Empty, each name shows its example.
  await keepScreen(page);
});

test("Acceptance 0.2.0: an offer being deleted, still undoable, is not among the offers the first variants name", async ({
  page,
}) => {
  const twoOffers = {
    ...THE_FLOUR,
    offers: [MILL, { ...MILL, id: SECOND_OFFER_OF_THE_FLOUR, isPreferred: false }],
  };
  const { row, articles } = withTheRowOf(twoOffers);
  listing(page, articles, MOCKUP_COUNTS);
  answerTheInspector(page, twoOffers);
  const deleted = answerCommand(page, {
    command: "deleteOffer",
    arguments: [SECOND_OFFER_OF_THE_FLOUR],
    answer: null,
  });
  await openTheArticles(page, "first-variants-after-a-deletion", row);

  const offers = inspector(page).getByRole("region", { name: /^Offres/u });
  await offers
    .getByRole("button", { name: "Autres actions, l'offre Minoterie exemple" })
    .nth(1)
    .click();
  await page.getByRole("menuitem", { name: "Supprimer l'offre" }).click();
  await expect.poll(() => deleted.length).toBe(1);
  // The deletion can still be undone: the offer is hidden, and the first variants leave it out.
  await expect(page.getByRole("button", { name: "Annuler", exact: true })).toBeVisible();
  await offers.getByRole("button", { name: "Ajouter", exact: true }).click();
  await page.getByRole("menuitem", { name: "Ajouter une variante" }).click();
  const form = page.getByRole("dialog", { name: "Des variantes pour Farine" });

  await expect(form).toContainText(
    "L'offre de Minoterie exemple passe dans la première variante, l'autre commence sans offre, et les recettes qui demandent Farine gardent leur prix.",
  );
  await expect(
    form.getByRole("textbox", { name: "Variante de l'offre de Minoterie exemple" }),
  ).toBeVisible();
  await expect(form.getByRole("textbox", { name: "Variante des offres actuelles" })).toHaveCount(0);
});

test("Recette rc.5 J: Ajouter une variante beside Ajouter une offre asks for the variant of the current offer and the new one, as in the mockup Variante-premiere, and Créer les variantes sends them", async ({
  page,
}) => {
  const { row, articles } = withTheRowOf(THE_FLOUR);
  listing(page, articles, MOCKUP_COUNTS);
  answerTheInspector(page, THE_FLOUR);
  const created = answerCommand(page, {
    command: "createVariants",
    arguments: [PLAIN_FLOUR.id, { firstName: "T55", name: "T45" }],
    answer: { ...PLAIN_FLOUR, variants: [T55, T45] },
  });
  await openTheArticles(page, "first-variant", row);

  const offers = inspector(page).getByRole("region", { name: /^Offres/u });
  await offers.getByRole("button", { name: "Ajouter", exact: true }).click();
  await page.getByRole("menuitem", { name: "Ajouter une variante" }).click();
  const form = page.getByRole("dialog", { name: "Des variantes pour Farine" });
  // What happens, in one sentence, and the first variant named by the supplier of the offer.
  await expect(form).toContainText(
    "L'offre de Minoterie exemple passe dans la première variante, l'autre commence sans offre, et les recettes qui demandent Farine gardent leur prix.",
  );
  const first = form.getByRole("textbox", { name: "Variante de l'offre de Minoterie exemple" });
  const other = form.getByRole("textbox", { name: "Autre variante" });
  await expect(first).toHaveAttribute("placeholder", "En sachet");
  await expect(other).toHaveAttribute("placeholder", "En vrac");
  await expect(form.getByText("Offre actuelle")).toHaveCount(0);
  await expect(form.getByText("Nouvelle variante")).toHaveCount(0);
  await first.fill("T55");
  await other.fill("T45");
  await expect(form.getByRole("textbox", { name: "Poids d'un litre" })).toHaveAttribute(
    "placeholder",
    "comme l'article",
  );
  await expect(form.getByRole("textbox", { name: "Poids d'un litre" })).toHaveAccessibleDescription(
    "Seulement si la variante pèse autrement.",
  );
  await keepScreen(page);

  answerTheInspector(page, {
    ...THE_FLOUR,
    article: { ...PLAIN_FLOUR, variants: [T55, T45] },
    offers: [{ ...MILL, variantId: T55.id, isPreferredInVariant: true }],
  });
  await form.getByRole("button", { name: "Créer les variantes" }).click();

  await expect.poll(() => created.length).toBe(1);
  const variants = inspector(page).getByRole("region", { name: /^Variantes/u });
  await expect(variants.locator(".article-variant-head")).toHaveText([
    /^T551 offrePour l'article/u,
    /^T45aucune offre/u,
  ]);
  await expect(inspector(page).getByRole("status").last()).toHaveText(
    "Les variantes de Farine sont créées.",
  );
});

test("CPT-32: an article selected, the list and the inspector each scroll on their own under the toolbar, and neither the window nor the column that holds both scrolls", async ({
  page,
}) => {
  listing(page, OF_THE_MOCKUP, MOCKUP_COUNTS);
  await openTheArticles(page, "columns", BUTTER_ROW);
  await expect(inspectedName(page)).toHaveValue("Beurre doux 82 %");

  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
  const content = page.locator(".ui-content");
  await content.hover();
  await page.mouse.wheel(0, 600);
  await expect.poll(() => content.evaluate((column) => column.scrollTop)).toBeGreaterThan(0);
  await expect(page.getByRole("heading", { level: 1, name: "Articles" })).toBeInViewport();
  await expect(inspectedName(page)).toBeInViewport();
});

// CPT-26.3: the allergens and the values of the articles, on the fictional example data set as
// the core answers it on the set's today, 30 November 2026.

/** The row of an article of the example data set, by its name. */
const exampleRow = (name: string): ShownArticle => {
  const row = ARTICLES_OF_THE_EXAMPLE.articles.find((article) => article.name === name);
  if (row === undefined) {
    throw new Error(`${name} is not an article of the example data set`);
  }
  return row;
};

/**
 * Answers Articles on the example data set from now on: its seventeen articles, the sidebar, and
 * the inspector of the chocolat noir 64 %, the farine T55, the citron vert, the sucre semoule and
 * the boîte à tartelette.
 */
function listingTheExample(page: Page): void {
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_OF_THE_EXAMPLE,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: SIDEBAR_OF_THE_EXAMPLE });
  for (const held of [CHOCOLATE_HELD, FLOUR_HELD, LIME_HELD, SUGAR_HELD, BOX_HELD]) {
    answerTheInspector(page, held);
  }
}

/** A part of the inspector by the words its heading starts with. */
const factsPart = (page: Page, heading: string) =>
  inspector(page).getByRole("region", { name: heading });

/** The lines of a part, each its label and its detail, then its value. */
const linesOf = (page: Page, heading: string) => factsPart(page, heading).locator(".ui-line");

test("CPT-26.3 AC1: on the example data, each row shows its allergens and its energy as the core writes them, the citron vert flagged Pas saisis, and the toolbar counts it to complete", async ({
  page,
}) => {
  listingTheExample(page);
  await openTheArticles(page, "allergens", exampleRow("Chocolat noir 64 %"));

  await expect(page.getByText("17 articles, 1 sans prix, 1 à compléter")).toBeVisible();
  await expect(table(page).getByRole("columnheader")).toHaveText([
    "Article",
    "Offre retenue",
    "Prix",
    "Allergènes",
    "Pour 100 g",
  ]);
  /** The allergens and the energy of the row of an article, its fourth and fifth cells. */
  const factsOf = async (name: string) => (await cellsOf(page, name).allTextContents()).slice(3);
  await expect
    .poll(() => factsOf("Chocolat noir 64 %"))
    .toEqual(["Soja, lait, traces de fruits à coque", "565 kcal"]);
  await expect.poll(() => factsOf("Farine T55")).toEqual(["Gluten (blé)", "349 kcal"]);
  await expect.poll(() => factsOf("Chocolat en poudre")).toEqual(["Traces de lait", "400 kcal"]);
  await expect.poll(() => factsOf("Sucre semoule")).toEqual(["aucun", "400 kcal"]);
  await expect(cellsOf(page, "Sucre semoule").nth(3).locator(".ui-cell-text")).toHaveAttribute(
    "data-muted",
    "",
  );
  await expect.poll(() => factsOf("Boîte à tartelette")).toEqual(["", ""]);
  await expect.poll(() => factsOf("Citron vert")).toEqual(["Pas saisis", ""]);
  await expect(cellsOf(page, "Citron vert").nth(3).locator(".ui-rate")).toHaveAttribute(
    "data-tone",
    "warn",
  );
  // The citron vert alone is flagged, to complete.
  await expect(table(page).locator("tbody tr[data-flagged]")).toHaveCount(1);
  await expect(rowNamed(page, "Citron vert")).toHaveAttribute("data-flagged", "");
  await keepScreen(page);
});

test("CPT-26.3 AC2: the chocolat noir 64 % chosen, its inspector shows Allergènes 2 sur 14 with Soja, Lait and the outlined traces, its five values with their details, and where they come from, as AL-article lays them out", async ({
  page,
}) => {
  listingTheExample(page);
  await openTheArticles(page, "chocolate", exampleRow("Chocolat noir 64 %"));

  const allergens = factsPart(page, "Allergènes");
  await expect(allergens.getByRole("heading")).toHaveText("Allergènes 2 sur 14");
  await expect(allergens.locator(".ui-tag")).toHaveText([
    "Soja",
    "Lait",
    "traces de fruits à coque",
  ]);
  await expect(allergens.locator(".ui-tag").last()).toHaveAttribute("data-tone", "outline");
  await expect(allergens.locator(".ui-tag svg")).toHaveCount(3);
  await expect(linesOf(page, "Valeurs pour 100 g")).toHaveText([
    /^Énergie\s*565 kcal$/u,
    /^Matières grasses\s*dont saturées 25 g\s*41 g$/u,
    /^Glucides\s*dont sucres 34 g\s*38 g$/u,
    /^Protéines\s*8,1 g$/u,
    /^Sel\s*0,02 g$/u,
  ]);
  await expect(linesOf(page, "D'après")).toHaveText([
    /^Étiquette du fournisseur\s*Chocolatier exemple, sac de 5 kg\s*30 nov\. 2026$/u,
  ]);
  // The parts follow the head of the article, in the order of the mockup; "Modifier", at the end of
  // "D'après", opens the sheet of CPT-26.4.
  await expect(inspector(page).locator(".article-inspector-section > h2")).toHaveText([
    /^Allergènes/u,
    /^Valeurs pour 100 g/u,
    /^D'après/u,
    "Prix de l'offre retenue",
    "D'où vient ce prix",
    /^Offres/u,
    /^Sert dans/u,
  ]);
  await expect(
    factsPart(page, "D'après").getByRole("button", { name: "Modifier", exact: true }),
  ).toBeVisible();
  await keepScreen(page);
});

test("CPT-26.3 AC2: the farine T55 chosen, its inspector says Gluten (blé), 1 sur 14, and its row Gluten (blé), as AL-R-inspecteur-cereales lays them out", async ({
  page,
}) => {
  listingTheExample(page);
  await openTheArticles(page, "gluten-cereals", exampleRow("Farine T55"));

  const allergens = factsPart(page, "Allergènes");
  await expect(allergens.getByRole("heading")).toHaveText("Allergènes 1 sur 14");
  await expect(allergens.locator(".ui-tag")).toHaveText(["Gluten (blé)"]);
  await expect(cellsOf(page, "Farine T55").nth(3)).toHaveText("Gluten (blé)");
  await expect(linesOf(page, "D'après")).toHaveText([
    /^Étiquette du fournisseur\s*Minoterie exemple, sac de 25 kg\s*30 nov\. 2026$/u,
  ]);
  await keepScreen(page);
});

test("CPT-26.3 AC3: the citron vert chosen, Allergènes and Valeurs pour 100 g say Pas saisis, the first what it means and the recipe it leaves incomplete, and no D'après shows, as AL-M3-pas-saisi lays them out", async ({
  page,
}) => {
  listingTheExample(page);
  await openTheArticles(page, "not-typed", exampleRow("Citron vert"));

  const allergens = factsPart(page, "Allergènes");
  await expect(allergens.getByRole("heading")).toHaveText("Allergènes");
  await expect(allergens.locator(".ui-rate")).toHaveText("Pas saisis");
  await expect(allergens.locator(".ui-rate")).toHaveAttribute("data-tone", "warn");
  await expect(allergens.locator(".ui-text")).toHaveText(
    "Pas encore dit, ce qui n'est pas « aucun ». La recette « Tartelette citron meringuée » reste incomplète tant qu'il ne l'est pas.",
  );
  const values = factsPart(page, "Valeurs pour 100 g");
  await expect(values.locator(".ui-rate")).toHaveText("Pas saisis");
  await expect(values.locator(".ui-rate")).toHaveAttribute("data-tone", "warn");
  await expect(factsPart(page, "D'après")).toHaveCount(0);
  // "Modifier", the primary button after the values while they are not typed (CPT-26.4).
  await expect(
    inspector(page).getByRole("button", { name: "Modifier", exact: true }),
  ).toBeVisible();
  await keepScreen(page);
});

test("CPT-26.3 AC3: the sucre semoule typed aucun says aucun sur 14, that it contains none, its values and where they come from, as AL-M3-aucun lays them out", async ({
  page,
}) => {
  listingTheExample(page);
  await openTheArticles(page, "typed-none", exampleRow("Sucre semoule"));

  const allergens = factsPart(page, "Allergènes");
  await expect(allergens.getByRole("heading")).toHaveText("Allergènes aucun sur 14");
  await expect(allergens.locator(".ui-tag")).toHaveCount(0);
  await expect(allergens.locator(".ui-text")).toHaveText("Ne contient aucun des 14, ni trace.");
  await expect(linesOf(page, "Valeurs pour 100 g").first()).toHaveText(/^Énergie\s*400 kcal$/u);
  await expect(linesOf(page, "D'après")).toHaveText([
    /^Étiquette du fournisseur\s*Grossiste exemple, sac de 10 kg\s*30 nov\. 2026$/u,
  ]);
  await keepScreen(page);
});

test("CPT-26.3 AC3: the boîte à tartelette chosen, a packaging, shows neither its allergens nor its values", async ({
  page,
}) => {
  listingTheExample(page);
  await openTheArticles(page, "packaging", exampleRow("Boîte à tartelette"));

  await expect(inspectedName(page)).toHaveValue("Boîte à tartelette");
  for (const heading of ["Allergènes", "Valeurs pour 100 g", "D'après"]) {
    await expect(factsPart(page, heading)).toHaveCount(0);
  }
});

test("CPT-26.3 AC4: in the smallest window, 1180 by 720, an article typed, typed aucun and not typed each pass the accessibility rules, and the table fits beside the inspector", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1180, height: 720 });
  listingTheExample(page);
  await openTheArticles(page, "least-width", exampleRow("Chocolat noir 64 %"));

  for (const name of ["Chocolat noir 64 %", "Sucre semoule", "Citron vert"]) {
    await rowNamed(page, name).click();
    await expect(inspectedName(page)).toHaveValue(name);
    await expect(factsPart(page, "Allergènes")).toBeVisible();
    await checkScreen(page);
    const fits = await page.locator(".ui-content").evaluate((column) => ({
      column: column.scrollWidth <= column.clientWidth,
      table: [...column.querySelectorAll(".ui-table")].every(
        (table) => table.scrollWidth <= table.clientWidth,
      ),
    }));
    expect(fits).toEqual({ column: true, table: true });
  }
  await keepScreen(page);
});
