import type { Page } from "@playwright/test";
import type { ArticleType, ArticleUses, ShownArticle, ShownArticles } from "../api/bindings.ts";
import { REST_BEFORE_ASKING } from "../listing/asked-listing.ts";
import { anArticle } from "../testing/article-builder.ts";
import {
  type ArticleHeld,
  answerTheInspector,
  answerTheSidebarOfPurchasing,
  rowOf,
} from "../testing/article-page-answered.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { thePricesOfAnOffer } from "../testing/offer-prices-builder.ts";
import { aShownArticle } from "../testing/shown-article-builder.ts";
import { aShownOffer, less } from "../testing/shown-offer-builder.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional articles of the mockup (Prune A, Articles): the core is the test's, in
// the stage. The core keeps, orders and writes the articles; the screen shows what it answers.
const MESSAGE = "An example of a message.";

const article = (number: number) =>
  aShownArticle().withId(`00000000-0000-4000-8000-00000000a0${number.toString(16)}0`);

// The butter of the mockup, in the inspector: its two offers, the plaque of the dairy preferred,
// the three prices of the plaque, and the six recipes it serves in.
const BUTTER = anArticle().build();
const DAIRY = aShownOffer().build();
const WHOLESALER = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007b2")
  .from("Grossiste exemple")
  .inAPack("carton de 10 kg", "Carton de 10 kg")
  .pricedAt("89,00\u00a0€")
  .unitPricedAt("8,90\u00a0€ / kg", "3 nov. 2026")
  .notPreferred()
  .differing(less("5,3"))
  .build();
const RECIPES_OF_THE_BUTTER = [
  "Tartelette citron meringuée",
  "Financier noisette",
  "Pâte sucrée",
  "Crème citron",
  "Flan vanille",
  "Cookie chocolat noisette",
];
const USES_OF_THE_BUTTER: ArticleUses = {
  uses: [
    { kind: "offer", id: DAIRY.id, name: "Laiterie exemple" },
    { kind: "offer", id: WHOLESALER.id, name: "Grossiste exemple" },
    ...RECIPES_OF_THE_BUTTER.map((name, index) => ({
      kind: "recipe" as const,
      id: `00000000-0000-4000-8000-00000000b0${index}0`,
      name,
    })),
  ],
  recipesShown: "6 recettes",
};
const BUTTER_HELD: ArticleHeld = {
  article: BUTTER,
  offers: [DAIRY, WHOLESALER],
  prices: thePricesOfAnOffer().build(),
  uses: USES_OF_THE_BUTTER,
};

/** An ingredient of the mockup, its preferred offer and its unit price, as the core writes them. */
const ingredient = (
  number: number,
  [name, icon]: readonly [string, string],
  [supplier, pack, packName]: readonly [string, string, string],
  [shown, since]: readonly [string, string],
) =>
  article(number)
    .named(name)
    .withIcon(icon)
    .offeredBy(supplier, pack, packName)
    .pricedAt(shown, since)
    .build();

const LIME = article(1).named("Citron vert").withIcon("citron").withoutAnOffer().build();
const BUTTER_ROW = rowOf(BUTTER_HELD);
const BOX = article(2)
  .named("Boîte à tartelette")
  .withIcon("boite")
  .ofType("packaging")
  .offeredBy("Emballages exemple", "100", "lot")
  .pricedAt("0,28\u00a0€ / pièce", "8 sept. 2026")
  .build();
const CHOCOLATE = ingredient(
  3,
  ["Chocolat noir 64 %", "chocolat"],
  ["Chocolatier exemple", "5 kg", "sac"],
  ["14,80\u00a0€ / kg", "2 oct. 2026"],
);
const LEMON = ingredient(
  4,
  ["Citron jaune", "citron"],
  ["Primeur exemple", "5 kg", "cagette"],
  ["3,20\u00a0€ / kg", "17 nov. 2026"],
);
const CREAM = ingredient(
  5,
  ["Crème liquide 35 %", "creme"],
  ["Laiterie exemple", "1 l", "brique"],
  ["4,10\u00a0€ / l", "12 nov. 2026"],
);
const FLOUR = ingredient(
  6,
  ["Farine T55", "farine"],
  ["Minoterie exemple", "25 kg", "sac"],
  ["0,92\u00a0€ / kg", "3 nov. 2026"],
);
const RASPBERRY = ingredient(
  7,
  ["Framboise surgelée", "framboise"],
  ["Primeur exemple", "2,5 kg", "carton"],
  ["8,40\u00a0€ / kg", "17 nov. 2026"],
);
const CUP = article(8)
  .named("Gobelet à emporter")
  .withIcon("gobelet")
  .ofType("packaging")
  .offeredBy("Emballages exemple", "50", "lot")
  .pricedAt("0,12\u00a0€ / pièce", "8 sept. 2026")
  .build();
const MILK = ingredient(
  9,
  ["Lait entier", "milk"],
  ["Laiterie exemple", "1 l", "brique"],
  ["1,15\u00a0€ / l", "12 nov. 2026"],
);
const EGGS = ingredient(
  10,
  ["Oeufs entiers liquides", "egg"],
  ["Grossiste exemple", "2 kg", "bidon"],
  ["4,60\u00a0€ / kg", "20 oct. 2026"],
);
const PISTACHIO = ingredient(
  11,
  ["Pistache émondée", "pistache"],
  ["Grossiste exemple", "1 kg", "sachet"],
  ["32,50\u00a0€ / kg", "2 oct. 2026"],
);
const ALMOND = ingredient(
  12,
  ["Poudre d'amande", "amande"],
  ["Grossiste exemple", "1 kg", "sac"],
  ["11,20\u00a0€ / kg", "20 oct. 2026"],
);
const SUGAR = ingredient(
  13,
  ["Sucre semoule", "sucre"],
  ["Grossiste exemple", "10 kg", "sac"],
  ["1,35\u00a0€ / kg", "3 nov. 2026"],
);
const TEA = article(14)
  .named("Thé vert en vrac")
  .withIcon("the")
  .ofType("resold_as_it_is")
  .offeredBy("Grossiste exemple", "1 kg", "sachet")
  .pricedAt("38,00\u00a0€ / kg", "8 sept. 2026")
  .build();
// The articles of the mockup in the order the core answers them: those without a price first,
// then in the order of French.
const OF_THE_MOCKUP = [
  LIME,
  BUTTER_ROW,
  BOX,
  CHOCOLATE,
  LEMON,
  CREAM,
  FLOUR,
  RASPBERRY,
  CUP,
  MILK,
  EGGS,
  PISTACHIO,
  ALMOND,
  SUGAR,
  TEA,
];

/** A number of articles as the core writes it: `1 article`, `15 articles`. */
const articlesWritten = (count: number) => `${count} ${count >= 2 ? "articles" : "article"}`;

/**
 * How many articles the core counts, and how many of them have no price, whatever it keeps, as
 * it writes them.
 */
type Counts = Pick<ShownArticles, "count" | "countShown" | "withoutPriceShown">;
const countsOf = (count: number, withoutPrice: number): Counts => ({
  count,
  countShown: articlesWritten(count),
  withoutPriceShown: withoutPrice === 0 ? null : `${withoutPrice}`,
});
// How many articles the core counts in the mockup, and how many have no price.
const MOCKUP_COUNTS = countsOf(15, 1);

/** What the core answers when it keeps these articles: they, how many, and the counts. */
const answerOf = (articles: readonly ShownArticle[], counts: Counts): ShownArticles => ({
  articles: [...articles],
  keptShown: articlesWritten(articles.length),
  ...counts,
});

/** What the list is asked for: the text typed and the type, `null` for every type. */
type Asked = { readonly search?: string; readonly type?: ArticleType | null };

/**
 * Answers the inspector of each article listed, from now on, as the core holds it: without an
 * offer, the butter of the mockup with its own.
 */
function answerTheInspectorsOf(page: Page, articles: readonly ShownArticle[]): void {
  for (const listed of articles) {
    if (listed.id === BUTTER.id) {
      answerTheInspector(page, BUTTER_HELD);
    } else {
      const held = anArticle().withId(listed.id).named(listed.name).ofType(listed.type).build();
      answerTheInspector(page, { article: { ...held, icon: listed.icon } });
    }
  }
}

/**
 * Answers the list of the articles asked for with these, from now on, the inspector of each, and
 * the sidebar with how many articles the core counts.
 */
function listing(
  page: Page,
  articles: readonly ShownArticle[],
  counts: Counts,
  { search = "", type = null }: Asked = {},
): void {
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search, type }],
    answer: answerOf(articles, counts),
  });
  answerTheInspectorsOf(page, articles);
  // The suppliers of the mockup, none at a station without an article.
  const suppliersShown = counts.count === 0 ? "0" : "6";
  answerTheSidebarOfPurchasing(page, { articlesShown: `${counts.count}`, suppliersShown });
}

/** Opens Articles in the desktop window, at its address or at an article's. */
function openTheArticles(page: Page, state: string, chosen?: ShownArticle): Promise<void> {
  return openScreen(page, {
    screen: Screen.ArticlesList,
    state,
    ...(chosen === undefined ? {} : { path: `/achats/articles/${chosen.id}` }),
  });
}

const table = (page: Page) => page.getByRole("table", { name: "Articles" });
const rows = (page: Page) => table(page).getByRole("row");
/** The names of the articles listed, in their order. */
const names = (page: Page) => table(page).locator("tbody tr td:first-child b");
/** The row of an article. */
const rowNamed = (page: Page, name: string) =>
  rows(page).filter({ has: page.getByText(name, { exact: true }) });
/** The cells of the row of an article: its name and its type, its offer, its price. */
const cellsOf = (page: Page, name: string) => rowNamed(page, name).getByRole("cell");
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
  await expect(cellsOf(page, "Citron vert")).toHaveText([
    /Citron vert\s*Ingrédient/u,
    "Aucune offre",
    "",
  ]);
  await expect(cellsOf(page, "Beurre doux 82 %")).toHaveText([
    /Beurre doux 82 %\s*Ingrédient, 2 offres/u,
    /Laiterie exemple\s*plaque de 1 kg/u,
    /9,40\s€\s\/ kg\s*depuis le 12 nov\./u,
  ]);
  await expect(cellsOf(page, "Boîte à tartelette")).toHaveText([
    /Boîte à tartelette\s*Emballage/u,
    /Emballages exemple\s*lot de 100/u,
    /0,28\s€\s\/ pièce\s*depuis le 8 sept\./u,
  ]);
  await expect(cellsOf(page, "Thé vert en vrac").first()).toContainText("Revendu tel quel");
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
  await expect(
    prices.getByText("Laiterie exemple, plaque de 1 kg, depuis le 12 nov. 2026"),
  ).toBeVisible();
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
  await expect(cellsOf(page, "Crème exemple").nth(2)).toHaveText("Poids d'une pièce manquant");
  await expect(cellsOf(page, "Lait exemple").nth(2)).toHaveText("Poids d'un litre manquant");
  await expect(cellsOf(page, "Sirop exemple").nth(1)).toHaveText(/Grossiste exemple\s*6 pièces/u);
  await expect(cellsOf(page, "Sirop exemple").nth(2)).toHaveText("Conditionnement non convertible");
});

test("when the core fails to give the articles, the screen says so and asks again on demand", async ({
  page,
}) => {
  failCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null }],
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
    arguments: [{ search: "citron", type: null }],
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
    arguments: [{ search: "citron", type: null }],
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
  await openTheArticles(page, state);
  await page.getByRole("button", { name: "Nouvel article" }).click();
}

async function choose(page: Page, select: string, option: string): Promise<void> {
  await page.getByRole("combobox", { name: select, exact: true }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

test("CPT-06.5 AC3: an article created with a name, a type and a unit opens in the inspector", async ({
  page,
}) => {
  await openCreation(page, "creation");
  await expect(nameField(page)).toBeFocused();
  const created = answerCommand(page, {
    command: "createArticle",
    // Sent as typed: the core trims it.
    arguments: [{ name: `  ${NEW_ARTICLE.name} `, type: "ingredient", unit: "millilitre" }],
    answer: {
      ...NEW_ARTICLE,
      type: "ingredient",
      unit: "millilitre",
      icon: "creme",
      pieceWeight: null,
      litreWeight: null,
    },
  });

  await nameField(page).fill(`  ${NEW_ARTICLE.name} `);
  await choose(page, "Unité", "Millilitre");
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
  await choose(page, "Type", "Emballage");
  await choose(page, "Unité", "Pièce");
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
  await page.locator("form").evaluate((form) => {
    if (form instanceof HTMLFormElement) {
      form.requestSubmit();
      form.requestSubmit();
    }
  });
  await expect(page.getByRole("button", { name: "Création en cours…" })).toHaveAttribute(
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

test("CPT-06.5 AC3: cancelling the creation closes the form and gives the focus back to its button", async ({
  page,
}) => {
  await openCreation(page, "creation-cancelled");

  await page.getByRole("button", { name: "Annuler" }).click();

  await expect(nameField(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Nouvel article" })).toBeFocused();
});

test("CPT-25.20 AC4: with no article, the empty state shows the badges of the types, Nouvel article and Importer des données…, which starts the import", async ({
  page,
}) => {
  listing(page, [], countsOf(0, 0));
  const started = answerCommand(page, { command: "startImport", arguments: [], answer: null });
  await openTheArticles(page, "empty");

  await expect(page.getByText("Aucun article", { exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Pas encore d'article");
  await expect(page.locator(".ui-empty-marks .ui-badge")).toHaveCount(3);
  await expect(page.getByRole("table")).toHaveCount(0);
  await expect(search(page)).toHaveCount(0);
  await expect(page.getByRole("link", { name: /^Articles/u })).toHaveText("Articles");
  await keepScreen(page);

  await page.getByRole("button", { name: "Importer des données…" }).click();
  await expect.poll(() => started.length).toBe(1);
  await expect(page.getByRole("alert")).toHaveCount(0);

  await page.getByRole("button", { name: "Nouvel article" }).last().click();
  await expect(nameField(page)).toBeFocused();
});

test("CPT-25.20 AC4: an import that does not start is said under its button", async ({ page }) => {
  listing(page, [], countsOf(0, 0));
  failToReachCommand(page, { command: "startImport", arguments: [] });
  await openTheArticles(page, "import-failed");

  await page.getByRole("button", { name: "Importer des données…" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "L'import n'a pas pu commencer. Réessaie dans un instant.",
  );
});
