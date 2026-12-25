import type { Page } from "@playwright/test";
import type { ArticleType, ArticleUses, ShownArticle, ShownArticles } from "../api/bindings.ts";
import { anArticle } from "./article-builder.ts";
import {
  type ArticleHeld,
  answerTheInspector,
  answerTheSidebarOfPurchasing,
  rowOf,
} from "./article-page-answered.ts";
import { answerCommand } from "./command-answers.ts";
import { thePricesOfAnOffer } from "./offer-prices-builder.ts";
import { aShownArticle } from "./shown-article-builder.ts";
import { aShownOffer, less } from "./shown-offer-builder.ts";
import { openScreen, Screen } from "./stage.ts";
import { aSupplier } from "./supplier-builder.ts";

// The fictional articles of the mockup (Prune A, Articles), as the core answers them, for the
// tests of Articles and of the states of an article: fifteen, the lime without an offer, the butter
// with two offers, the three prices of its plaque and the six recipes it serves in.

export const article = (number: number) =>
  aShownArticle().withId(`00000000-0000-4000-8000-00000000a0${number.toString(16)}0`);

// The butter of the mockup, in the inspector: its two offers, the plaque of the dairy preferred,
// the three prices of the plaque, and the six recipes it serves in.
export const BUTTER = anArticle().build();
export const DAIRY = aShownOffer().build();
export const WHOLESALER = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007b2")
  .from("Grossiste exemple")
  .inAPack("carton de 10 kg", "Carton de 10 kg")
  .pricedAt("89,00\u00a0€")
  .unitPricedAt("8,90\u00a0€ / kg", "3 nov. 2026")
  .notPreferred()
  .differing(less("5,3", "0,50\u00a0€"))
  .build();
export const RECIPES_OF_THE_BUTTER = [
  "Tartelette citron meringuée",
  "Financier",
  "Pâte sucrée",
  "Crème citron",
  "Flan vanille",
  "Cookie chocolat",
];
export const USES_OF_THE_BUTTER: ArticleUses = {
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
  offersShown: "2 offres",
};
export const BUTTER_HELD: ArticleHeld = {
  article: BUTTER,
  offers: [DAIRY, WHOLESALER],
  prices: thePricesOfAnOffer().build(),
  uses: USES_OF_THE_BUTTER,
};

/** An ingredient of the mockup, its preferred offer and its unit price, as the core writes them. */
export const ingredient = (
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

export const LIME = article(1).named("Citron vert").withIcon("citron").withoutAnOffer().build();
export const BUTTER_ROW = rowOf(BUTTER_HELD);
export const BOX = article(2)
  .named("Boîte à tartelette")
  .withIcon("boite")
  .ofType("packaging")
  .offeredBy("Emballages exemple", "100", "lot")
  .pricedAt("0,28\u00a0€ / pièce", "8 sept. 2026")
  .build();
export const CHOCOLATE = ingredient(
  3,
  ["Chocolat noir 64 %", "chocolat"],
  ["Chocolatier exemple", "5 kg", "sac"],
  ["14,80\u00a0€ / kg", "2 oct. 2026"],
);
export const LEMON = ingredient(
  4,
  ["Citron jaune", "citron"],
  ["Primeur exemple", "5 kg", "cagette"],
  ["3,20\u00a0€ / kg", "17 nov. 2026"],
);
export const CREAM = ingredient(
  5,
  ["Crème liquide 35 %", "creme"],
  ["Laiterie exemple", "1 l", "brique"],
  ["4,10\u00a0€ / l", "12 nov. 2026"],
);
export const FLOUR = ingredient(
  6,
  ["Farine T55", "farine"],
  ["Minoterie exemple", "25 kg", "sac"],
  ["0,92\u00a0€ / kg", "3 nov. 2026"],
);
export const RASPBERRY = ingredient(
  7,
  ["Framboise surgelée", "framboise"],
  ["Primeur exemple", "2,5 kg", "carton"],
  ["8,40\u00a0€ / kg", "17 nov. 2026"],
);
export const CUP = article(8)
  .named("Gobelet à emporter")
  .withIcon("gobelet")
  .ofType("packaging")
  .offeredBy("Emballages exemple", "50", "lot")
  .pricedAt("0,12\u00a0€ / pièce", "8 sept. 2026")
  .build();
export const MILK = ingredient(
  9,
  ["Lait entier", "milk"],
  ["Laiterie exemple", "1 l", "brique"],
  ["1,15\u00a0€ / l", "12 nov. 2026"],
);
export const EGGS = ingredient(
  10,
  ["Oeufs entiers liquides", "egg"],
  ["Grossiste exemple", "2 kg", "bidon"],
  ["4,60\u00a0€ / kg", "20 oct. 2026"],
);
export const PISTACHIO = ingredient(
  11,
  ["Pistache émondée", "pistache"],
  ["Grossiste exemple", "1 kg", "sachet"],
  ["32,50\u00a0€ / kg", "2 oct. 2026"],
);
export const ALMOND = ingredient(
  12,
  ["Poudre d'amande", "amande"],
  ["Grossiste exemple", "1 kg", "sac"],
  ["11,20\u00a0€ / kg", "20 oct. 2026"],
);
export const SUGAR = ingredient(
  13,
  ["Sucre semoule", "sucre"],
  ["Grossiste exemple", "10 kg", "sac"],
  ["1,35\u00a0€ / kg", "3 nov. 2026"],
);
export const TEA = article(14)
  .named("Thé vert en vrac")
  .withIcon("the")
  .ofType("resold_as_it_is")
  .offeredBy("Grossiste exemple", "1 kg", "sachet")
  .pricedAt("38,00\u00a0€ / kg", "8 sept. 2026")
  .build();
// The articles of the mockup in the order the core answers them: those without a price first,
// then in the order of French.
export const OF_THE_MOCKUP = [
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
export const articlesWritten = (count: number) => `${count} ${count >= 2 ? "articles" : "article"}`;

/**
 * How many articles the core counts, and how many of them have no price, whatever it keeps, as
 * it writes them.
 */
export type Counts = Pick<
  ShownArticles,
  "count" | "countShown" | "withoutPriceShown" | "toCompleteShown" | "daysOldOfEveryPrice"
>;
export const countsOf = (
  count: number,
  withoutPrice: number,
  daysOldOfEveryPrice: readonly number[] = [],
): Counts => ({
  count,
  countShown: articlesWritten(count),
  withoutPriceShown: withoutPrice === 0 ? null : `${withoutPrice}`,
  toCompleteShown: null,
  daysOldOfEveryPrice: [...daysOldOfEveryPrice],
});
// How many articles the core counts in the mockup, and how many have no price.
export const MOCKUP_COUNTS = countsOf(15, 1);

/** What the core answers when it keeps these articles: they, how many, and the counts. */
export const answerOf = (articles: readonly ShownArticle[], counts: Counts): ShownArticles => ({
  articles: [...articles],
  keptShown: articlesWritten(articles.length),
  ...counts,
});

/** What the list is asked for: the text typed and the type, `null` for every type. */
export type Asked = { readonly search?: string; readonly type?: ArticleType | null };

/**
 * Answers the inspector of each article listed, from now on, as the core holds it: without an
 * offer, the butter of the mockup with its own.
 */
export function answerTheInspectorsOf(page: Page, articles: readonly ShownArticle[]): void {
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
export function listing(
  page: Page,
  articles: readonly ShownArticle[],
  counts: Counts,
  { search = "", type = null }: Asked = {},
): void {
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search, type, without: null }],
    answer: answerOf(articles, counts),
  });
  answerTheInspectorsOf(page, articles);
  // The suppliers of the mockup, none at a station without an article.
  const suppliersShown = counts.count === 0 ? "0" : "6";
  answerTheSidebarOfPurchasing(page, {
    articlesShown: `${counts.count}`,
    suppliersShown,
    invoicesShown: "0",
  });
}

/** Opens Articles in the desktop window, at its address or at an article's. */
export function openTheArticles(page: Page, state: string, chosen?: ShownArticle): Promise<void> {
  return openScreen(page, {
    screen: Screen.ArticlesList,
    state,
    ...(chosen === undefined ? {} : { path: `/achats/articles/${chosen.id}` }),
  });
}

/** The suppliers of the mockup, in the order of their names in French, as the core lists them. */
export const SUPPLIERS_OF_THE_MOCKUP = (
  [
    ["Chocolatier exemple", "00000000-0000-4000-8000-0000000007f4"],
    ["Emballages exemple", "00000000-0000-4000-8000-0000000007f5"],
    ["Grossiste exemple", "00000000-0000-4000-8000-0000000007f2"],
    ["Laiterie exemple", DAIRY.supplier.id],
    ["Minoterie exemple", "00000000-0000-4000-8000-0000000007f6"],
    ["Primeur exemple", "00000000-0000-4000-8000-0000000007f7"],
  ] as const
).map(([name, id]) => aSupplier().withId(id).named(name).build());

/** Answers the list of the suppliers of the mockup, from now on, as a form of an offer reads it. */
export function listingTheSuppliersOfTheMockup(page: Page): void {
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: { suppliers: SUPPLIERS_OF_THE_MOCKUP, countShown: "6 fournisseurs" },
  });
}
