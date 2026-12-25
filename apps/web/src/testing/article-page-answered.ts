import type { Page } from "@playwright/test";
import type {
  ArticleOnItsPage,
  ArticleUses,
  Category,
  RecipeOnItsPage,
  PurchasingInTheSidebar,
  ShownArticle,
  ShownOffer,
  ShownPriceChange,
  ShownPurchasePrices,
} from "../api/bindings.ts";
import { type ArgumentsOf, answerCommand } from "./command-answers.ts";
import { aShownPrice, thePricesOfAnOffer } from "./offer-prices-builder.ts";
import { aRecipe } from "./recipe-builder.ts";
import { aShownArticle } from "./shown-article-builder.ts";

/** What uses an article when a test gives nothing: no offer, no recipe, as the core writes it. */
export const NO_USE: ArticleUses = { uses: [], recipesShown: "0 recette", offersShown: "0 offre" };

/** The counts of Achats in the sidebar when a test gives none: nothing, which it does not show. */
const NOTHING_PURCHASED: PurchasingInTheSidebar = {
  articlesShown: "0",
  suppliersShown: "0",
  invoicesShown: "0",
};

/**
 * Answers `readSidebar` from now on with these counts under Achats, and none under Recettes, as
 * the screens of Achats read it once they answered.
 */
export function answerTheSidebarOfPurchasing(
  page: Page,
  purchasing: PurchasingInTheSidebar = NOTHING_PURCHASED,
): void {
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: null,
      recipes: { toLookAtShown: "0", categories: [] },
      purchasing,
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
}

/**
 * The prices of the preferred offer of the mockup when a test gives none: its current price
 * alone, 9,40 € from 12 November 2026, on 30 November.
 */
export const ITS_CURRENT_PRICE: ShownPurchasePrices = thePricesOfAnOffer()
  .listing([
    aShownPrice(
      "00000000-0000-4000-8000-0000000007c0",
      "current",
      ["9,40 €", "9,40"],
      ["12 nov. 2026", "12 nov."],
      [20_769, 94_000],
    ),
  ])
  .build();

/** What the core answers of one article, for a test of its page: without an offer unless said. */
export type ArticleHeld = {
  readonly article: ArticleOnItsPage;
  /** Its offers, each as the core writes it. */
  readonly offers?: readonly ShownOffer[];
  /**
   * The prices of its preferred offer, if it has one: by default `ITS_CURRENT_PRICE`, the price
   * of the plaque of the mockup; a test of another preferred offer gives its own.
   */
  readonly prices?: ShownPurchasePrices;
  /** What uses it, as the inspector reads it: `NO_USE` unless said. */
  readonly uses?: ArticleUses;
  /**
   * The recipes that use it, as "Sert dans" reads each: by default each in no category, with 50 g
   * of the article.
   */
  readonly recipesUsing?: readonly RecipeOnItsPage[];
  /** The categories of the recipes, as "Sert dans" reads them: none unless said. */
  readonly categories?: readonly Category[];
  /**
   * What the last change of the price of its preferred offer did, if it has one, as the inspector
   * reads it: `null`, no change, unless said.
   */
  readonly priceChange?: ShownPriceChange | null;
};

/**
 * The row of an article in the list, as the core would write it from the article and its
 * offers: its preferred offer, its pack, its variants, and its unit price or why it has none.
 */
export function rowOf({ article, offers = [] }: ArticleHeld): ShownArticle {
  const preferred = offers.find(({ isPreferred }) => isPreferred);
  const row = aShownArticle()
    .withId(article.id)
    .named(article.name)
    .ofType(article.type)
    .withIcon(article.icon);
  if (preferred === undefined) {
    return row.withoutAnOffer().build();
  }
  row.offeredBy(preferred.supplier.name, preferred.pack, null, offers.length);
  const ofThePreferred = article.variants.find(({ id }) => id === preferred.variantId);
  if (ofThePreferred !== undefined) {
    row.withVariants(article.variants.length, ofThePreferred.name);
  }
  const { unitPrice } = preferred;
  if (unitPrice.outcome === "priced") {
    return row.pricedAt(unitPrice.shown, unitPrice.since, unitPrice.daysOld).build();
  }
  return unitPrice.reason === "no_offer"
    ? row.withoutAnOffer().build()
    : row.notPriced(unitPrice.reason).build();
}

/**
 * Answers the inspector of one article, from now on: the article, what uses it, its offers, and
 * the prices of its preferred offer and what their last change did, if it has one; returns the
 * arguments of each read of the offers, which a change asks again.
 */
export function answerTheInspector(
  page: Page,
  {
    article,
    offers = [],
    prices = ITS_CURRENT_PRICE,
    uses = NO_USE,
    recipesUsing = [],
    categories = [],
    priceChange = null,
  }: ArticleHeld,
): readonly ArgumentsOf<"listOffersOfArticle">[] {
  answerCommand(page, { command: "readArticle", arguments: [article.id], answer: article });
  answerCommand(page, { command: "readArticleUses", arguments: [article.id], answer: uses });
  const recipes = uses.uses.filter(({ kind }) => kind === "recipe");
  if (recipes.length > 0) {
    answerCommand(page, {
      command: "listCategories",
      arguments: [],
      answer: { categories: [...categories] },
    });
  }
  for (const { id, name } of recipes) {
    const recipe =
      recipesUsing.find((one) => one.id === id) ??
      aRecipe().withId(id).named(name).withIngredient(article, ["50", "gram", "g"]).build();
    answerCommand(page, { command: "readRecipe", arguments: [id], answer: recipe });
  }
  const preferred = offers.find(({ isPreferred }) => isPreferred);
  if (preferred !== undefined) {
    answerCommand(page, {
      command: "listPurchasePricesOfOffer",
      arguments: [preferred.id],
      answer: prices,
    });
    answerCommand(page, {
      command: "readLastPriceChangeOfArticle",
      arguments: [article.id],
      answer: priceChange,
    });
  }
  return answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [article.id],
    answer: {
      offers: [...offers],
      variants: [...article.variants],
      canBeCompared: canBeCompared(offers),
      todayShown: "30 nov. 2026",
    },
  });
}

/**
 * Whether offers can be compared, as the core answers it (`can_be_compared`): two offers or more of
 * one variant, or of an article without variants.
 */
function canBeCompared(offers: readonly ShownOffer[]): boolean {
  const byVariant = new Map<string | null, number>();
  for (const { variantId } of offers) {
    byVariant.set(variantId, (byVariant.get(variantId) ?? 0) + 1);
  }
  return [...byVariant.values()].some((count) => count >= 2);
}

/**
 * Answers the commands the address of an article starts with, from now on: the list of the
 * articles, which holds it alone, the sidebar, and its inspector (`answerTheInspector`); returns
 * the arguments of each read of the offers, which a change asks again.
 */
export function answerTheArticle(
  page: Page,
  held: ArticleHeld,
): readonly ArgumentsOf<"listOffersOfArticle">[] {
  const row = rowOf(held);
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: {
      articles: [row],
      count: 1,
      countShown: "1 article",
      withoutPriceShown: row.unitPrice.outcome === "priced" ? null : "1",
      toCompleteShown: row.toComplete ? "1" : null,
      keptShown: "1 article",
      daysOldOfEveryPrice: row.unitPrice.outcome === "priced" ? [row.unitPrice.daysOld] : [],
    },
  });
  answerTheSidebarOfPurchasing(page, {
    articlesShown: "1",
    suppliersShown: "0",
    invoicesShown: "0",
  });
  return answerTheInspector(page, held);
}
