import type { Page } from "@playwright/test";
import type {
  ArticleOnItsPage,
  ArticleUses,
  ErrorDto,
  OfferWithItsUnitPrice,
  ShownArticle,
  ShownArticleMerge,
  ShownArticles,
  ShownOfferMove,
  ShownOffers,
} from "../api/bindings.ts";
import { NOT_SAID, notTypedFactsOf } from "./article-facts-of-the-example.ts";
import {
  ARTICLES_OF_THE_EXAMPLE,
  answerTheArticlesOfTheExample,
  OFFERS_OF_THE_BUTTER,
  USES_OF_THE_BUTTER,
} from "./articles-of-the-example.ts";
import { answerCommand } from "./command-answers.ts";
import {
  BUTTER,
  CARTON,
  PRICES_OF_THE_CARTON,
  SIDEBAR_OF_THE_EXAMPLE,
} from "./offer-comparison-of-the-example.ts";
import { aRecipe } from "./recipe-builder.ts";

// Examples: the move of Grossiste exemple's carton of butter and the merge of two butters, on the
// fictional example data set with "Beurre doux" made beside "Beurre doux 82 %" as CPT-15.4 does,
// as the core answers them on the set's today, 30 November 2026 (`preview_offer_move`,
// `move_offer`, `preview_article_merge`, `merge_articles`, CPT-15.11, and Articles before and
// after). Dumped once from the core on SQLite by a test not committed, the identifiers the core
// made for "Beurre doux" and for the recipe of the test replaced by those below; a space that never
// breaks before "€", "%" and ":".

/** The identifier of "Beurre doux", made for the test beside "Beurre doux 82 %". */
export const BEURRE_DOUX = "20000000-0000-4000-8000-0000000000b1";

/** The identifier of "Recette exemple", a recipe made for the test that holds "Beurre doux". */
export const RECIPE = "60000000-0000-4000-8000-0000000000b1";

/** "Beurre doux" without an offer, as Articles lists it. */
const BEURRE_DOUX_WITHOUT_OFFER: ShownArticle = {
  id: BEURRE_DOUX,
  name: "Beurre doux",
  type: "ingredient",
  icon: "beurre",
  offerCount: 0,
  offersShown: "0 offre",
  variantCount: 0,
  variantsShown: null,
  preferredOffer: null,
  unitPrice: { outcome: "not_priced", reason: "no_offer" },
  allergensShown: { shown: "Pas saisis", tone: "warn" },
  energyShown: null,
  toComplete: true,
};

/** "Beurre doux" holding the carton, as Articles lists it once the carton moved. */
const BEURRE_DOUX_WITH_THE_CARTON: ShownArticle = {
  ...BEURRE_DOUX_WITHOUT_OFFER,
  offerCount: 1,
  offersShown: "1 offre",
  preferredOffer: {
    supplierName: "Grossiste exemple",
    packName: "carton",
    packSize: "10 kg",
    variantName: null,
  },
  unitPrice: {
    outcome: "priced",
    shown: "8,90 € / kg",
    since: "20 oct. 2026",
    amountShown: "8,90 €",
    referenceUnitShown: "kg",
    sinceBeside: "20 oct.",
    daysOld: 41,
    sinceShown: "depuis le 20 oct.",
  },
};

const [WITHOUT_A_PRICE, ...PRICED] = ARTICLES_OF_THE_EXAMPLE.articles;

/** Articles with "Beurre doux" made beside the butter: the first of those without a price. */
export const ARTICLES_WITH_BEURRE_DOUX: ShownArticles = {
  ...ARTICLES_OF_THE_EXAMPLE,
  articles: [
    BEURRE_DOUX_WITHOUT_OFFER,
    ...(WITHOUT_A_PRICE === undefined ? [] : [WITHOUT_A_PRICE]),
    ...PRICED,
  ],
  count: 18,
  countShown: "18 articles",
  keptShown: "18 articles",
  withoutPriceShown: "2",
};

/** The ingredients but "Beurre doux", as "Garder" lists them for its merge. */
export const INGREDIENTS_WITH_BEURRE_DOUX: ShownArticles = {
  ...ARTICLES_WITH_BEURRE_DOUX,
  articles: ARTICLES_WITH_BEURRE_DOUX.articles.filter(
    ({ id, type }) => type === "ingredient" && id !== BEURRE_DOUX,
  ),
  keptShown: "12 articles",
};

/** Every article but the butter, as "Vers l'article" lists them for the move of its carton. */
const ARTICLES_BUT_THE_BUTTER: ShownArticles = {
  ...ARTICLES_WITH_BEURRE_DOUX,
  articles: ARTICLES_WITH_BEURRE_DOUX.articles.filter(({ id }) => id !== BUTTER),
  keptShown: "17 articles",
};

/** What "beurre" finds among the articles but the butter: "Beurre doux". */
const BUTTERS_FOUND: ShownArticles = {
  ...ARTICLES_WITH_BEURRE_DOUX,
  articles: [BEURRE_DOUX_WITHOUT_OFFER],
  keptShown: "1 article",
};

/** Articles once the carton moved: "Beurre doux" priced by it, the butter with one offer left. */
const ARTICLES_ONCE_MOVED: ShownArticles = {
  ...ARTICLES_WITH_BEURRE_DOUX,
  articles: [
    ...(WITHOUT_A_PRICE === undefined ? [] : [WITHOUT_A_PRICE]),
    BEURRE_DOUX_WITH_THE_CARTON,
    ...PRICED.map((article) =>
      article.id === BUTTER ? { ...article, offerCount: 1, offersShown: "1 offre" } : article,
    ),
  ],
  withoutPriceShown: "1",
  daysOldOfEveryPrice: [41, ...ARTICLES_OF_THE_EXAMPLE.daysOldOfEveryPrice],
};

/** The butter's offers once the carton moved: Laiterie exemple's plaque alone. */
const OFFERS_OF_THE_BUTTER_ONCE_MOVED: ShownOffers = {
  ...OFFERS_OF_THE_BUTTER,
  offers: OFFERS_OF_THE_BUTTER.offers.filter(({ id }) => id !== CARTON),
  canBeCompared: false,
  todayShown: "30 nov. 2026",
};

/** What moving the carton to "Beurre doux" changes: "Beurre doux" retains it. */
export const CARTON_TO_BEURRE_DOUX: ShownOfferMove = {
  offerId: CARTON,
  articleId: BEURRE_DOUX,
  title: "Déplacer l'offre de Grossiste exemple",
  text: "Carton de 10 kg à 89,00 €. Elle part avec son prix vers l'article que tu choisis.",
  note: "Un article qui se dose en grammes, comme le conditionnement de l'offre : carton de 10 kg.",
  changes: [
    {
      label: "Beurre doux",
      detail: "sans offre jusqu'ici",
      value: "la retient, 8,90 € / kg",
    },
    {
      label: "Beurre doux 82 %",
      detail: "garde son offre retenue",
      value: "9,40 € / kg",
    },
  ],
  becomesPreferred: true,
  preferredKeptOfferId: "30000000-0000-4000-8000-000000000001",
  recipesCompleted: [],
};

/** The carton once moved, as the offers of "Beurre doux" list it, its preferred offer. */
const THE_CARTON_MOVED: OfferWithItsUnitPrice = {
  id: CARTON,
  supplier: { id: "10000000-0000-4000-8000-000000000001", name: "Grossiste exemple" },
  isPreferred: true,
  packSize: { value: { numerator: "10", denominator: "1" }, unit: "kilogram" },
  packName: "carton",
  currentPrice: { amount: { numerator: "89", denominator: "1" }, date: "2026-10-20" },
  unitPrice: {
    outcome: "priced",
    offerId: CARTON,
    amount: { numerator: "89", denominator: "10" },
    per: { value: { numerator: "1", denominator: "1" }, unit: "kilogram" },
    priceDate: "2026-10-20",
  },
  details: { brand: null, range: null, label: null, link: null, note: null },
  variantId: null,
  isPreferredInVariant: false,
};

/** The refusal of the move of the carton to the paper cup, dosed by the piece. */
export const CARTON_TO_THE_CUP_REFUSED: ErrorDto = {
  kind: "pack_does_not_convert",
  message:
    "Le conditionnement de l'offre ne se convertit pas dans l'unité de cet article : il lui manque le poids d'une pièce.",
  data: { field: "articleId", offerId: CARTON, from: "mass", to: "piece" },
};

/**
 * Answers Articles with "Beurre doux" made beside the butter, from now on: the list, the inspector
 * of the butter, what "beurre" finds, and the move of the carton to "Beurre doux" previewed and
 * sent, after which the list and the butter's offers answer what the move left.
 */
export function answerTheMoveOfTheCarton(page: Page): void {
  answerTheArticlesOfTheExample(page);
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      ...SIDEBAR_OF_THE_EXAMPLE,
      purchasing: { ...SIDEBAR_OF_THE_EXAMPLE.purchasing, articlesShown: "18" },
    },
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_WITH_BEURRE_DOUX,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: BUTTER }],
    answer: ARTICLES_BUT_THE_BUTTER,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "beurre", type: null, without: BUTTER }],
    answer: BUTTERS_FOUND,
  });
  answerCommand(page, {
    command: "previewOfferMove",
    arguments: [CARTON, BEURRE_DOUX, null],
    answer: CARTON_TO_BEURRE_DOUX,
  });
}

/** Answers the move of the carton to "Beurre doux", and what Articles reads once it is done. */
export function answerTheCartonMoved(page: Page): void {
  answerCommand(page, {
    command: "moveOffer",
    arguments: [CARTON, BEURRE_DOUX, null],
    answer: THE_CARTON_MOVED,
  });
}

/** Answers Articles and the butter's offers as the move of the carton left them, from now on. */
export function answerWhatTheMoveLeft(page: Page): void {
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_ONCE_MOVED,
  });
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER],
    answer: OFFERS_OF_THE_BUTTER_ONCE_MOVED,
  });
}

/** "Beurre doux", as its inspector reads it. */
const BEURRE_DOUX_ON_ITS_PAGE: ArticleOnItsPage = {
  id: BEURRE_DOUX,
  name: "Beurre doux",
  type: "ingredient",
  icon: "beurre",
  unit: "gram",
  referenceUnit: "kilogram",
  pieceWeight: null,
  litreWeight: null,
  conversions: ["pieceWeight", "litreWeight"],
  variants: [],
  facts: notTypedFactsOf(
    "Beurre doux",
    `${NOT_SAID} La recette «\u202fRecette exemple\u202f» reste incomplète tant qu'il ne l'est pas.`,
  ),
};

/** The recipe made for the test, which holds "Beurre doux". */
const THE_RECIPE = { kind: "recipe", id: RECIPE, name: "Recette exemple" } as const;

/** The recipe made for the test, of 1 kg, holding 100 g of "Beurre doux", as "Sert dans" reads it. */
const THE_RECIPE_ON_ITS_PAGE = aRecipe()
  .withId(RECIPE)
  .named("Recette exemple")
  .yielding("1", "kilogram", "1\u00a0kg")
  .withIngredient({ id: BEURRE_DOUX, name: "Beurre doux", unit: "gram", icon: "beurre" }, [
    "100",
    "gram",
    "g",
  ])
  .build();

/** What uses "Beurre doux": the recipe made for the test. */
const USES_OF_BEURRE_DOUX: ArticleUses = {
  uses: [THE_RECIPE],
  recipesShown: "1 recette",
  offersShown: "0 offre",
};

/** What uses the butter once "Beurre doux" merged into it: the recipe made for the test too. */
const USES_OF_THE_BUTTER_ONCE_MERGED: ArticleUses = {
  uses: [...USES_OF_THE_BUTTER.uses.slice(0, -1), THE_RECIPE, ...USES_OF_THE_BUTTER.uses.slice(-1)],
  recipesShown: "7 recettes",
  offersShown: USES_OF_THE_BUTTER.offersShown,
};

/** What merging "Beurre doux" into the butter changes: the recipe follows it. */
export const BEURRE_DOUX_INTO_THE_BUTTER: ShownArticleMerge = {
  keptArticleId: BUTTER,
  mergedArticleId: BEURRE_DOUX,
  title: "Fusionner Beurre doux",
  text: "Beurre doux disparaît : ses recettes et ses offres passent à l'article que tu gardes.",
  changes: [
    {
      label: "Recette exemple",
      detail: "Beurre doux devient Beurre doux 82 %",
      value: "au moins 0,94 € / kg",
    },
    { label: "Offres reprises", detail: null, value: "aucune" },
    {
      label: "Offre retenue",
      detail: "celle de Beurre doux 82 %",
      value: "Laiterie exemple",
    },
  ],
  offersMoved: [],
  preferredOfferId: "30000000-0000-4000-8000-000000000001",
  recipesFollowing: [{ id: RECIPE, name: "Recette exemple" }],
  recipesHoldingBoth: [],
  holdingBothSaid: null,
  note: "Du même type, Ingrédient. Ses offres et ses prix restent les siens.",
  footnote:
    "Une recette qui contient les deux garde ses deux lignes. La fusion s'annule depuis Activité.",
};

/** The refusal of the merge of "Beurre doux" into an article of another type. */
/**
 * The refusal of a merge into the butter whose recipe would hold "Beurre doux" in a quantity the
 * butter does not convert to its unit, as the core says it (CPT-15.17): "Recette exemple" taken, for
 * the test, as holding "Beurre doux" in pieces, the butter having no weight of a piece.
 */
export const A_QUANTITY_NOT_CONVERTING: ErrorDto = {
  kind: "quantity_does_not_convert",
  message:
    "La quantité de l'article fusionné dans la recette « Recette exemple » ne se convertit pas dans l'unité de l'article gardé : il lui manque le poids d'une pièce.",
  data: {
    field: "mergedArticleId",
    recipes: [{ id: RECIPE, name: "Recette exemple" }],
    recipesShown: "« Recette exemple »",
  },
};

export const OF_ANOTHER_TYPE: ErrorDto = {
  kind: "articles_of_different_types",
  message: "Les deux articles ne sont pas du même type : garde un article du même type.",
  data: { field: "keptArticleId" },
};

/**
 * Answers Articles with "Beurre doux" made beside the butter and a recipe that holds it, from now
 * on: the list, the inspector of "Beurre doux", the ingredients "Garder" lists, the offers of both
 * butters and the merge previewed and sent; then the list and the butter's uses as the merge left
 * them, and once "Annuler" brought "Beurre doux" back.
 */
export function answerTheMergeOfBeurreDoux(page: Page): void {
  answerTheMoveOfTheCarton(page);
  answerCommand(page, {
    command: "readArticle",
    arguments: [BEURRE_DOUX],
    answer: BEURRE_DOUX_ON_ITS_PAGE,
  });
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BEURRE_DOUX],
    answer: { offers: [], variants: [], canBeCompared: false, todayShown: "30 nov. 2026" },
  });
  answerCommand(page, {
    command: "readArticleUses",
    arguments: [BEURRE_DOUX],
    answer: USES_OF_BEURRE_DOUX,
  });
  answerCommand(page, {
    command: "readRecipe",
    arguments: [RECIPE],
    answer: THE_RECIPE_ON_ITS_PAGE,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: "ingredient", without: BEURRE_DOUX }],
    answer: INGREDIENTS_WITH_BEURRE_DOUX,
  });
  answerCommand(page, {
    command: "previewArticleMerge",
    arguments: [BUTTER, BEURRE_DOUX, null],
    answer: BEURRE_DOUX_INTO_THE_BUTTER,
  });
}

/** Answers the merge of "Beurre doux" into the butter, and what Articles reads once it is done. */
export function answerTheMerge(page: Page): void {
  answerCommand(page, {
    command: "mergeArticles",
    arguments: [BUTTER, BEURRE_DOUX, "30000000-0000-4000-8000-000000000001"],
    answer: BEURRE_DOUX_INTO_THE_BUTTER,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_OF_THE_EXAMPLE,
  });
  answerCommand(page, {
    command: "readArticleUses",
    arguments: [BUTTER],
    answer: USES_OF_THE_BUTTER_ONCE_MERGED,
  });
}

/** Answers the undo of the merge, and Articles with "Beurre doux" back. */
export function answerTheMergeUndone(page: Page): void {
  answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "article", id: BEURRE_DOUX }],
    answer: null,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_WITH_BEURRE_DOUX,
  });
}

/** The offers of "Beurre doux" once the carton moved to it: the carton alone, its preferred offer. */
const OFFERS_OF_BEURRE_DOUX_WITH_THE_CARTON: ShownOffers = {
  ...OFFERS_OF_THE_BUTTER,
  offers: OFFERS_OF_THE_BUTTER.offers
    .filter(({ id }) => id === CARTON)
    .map((offer) => ({ ...offer, isPreferred: true, difference: null })),
  canBeCompared: false,
  todayShown: "30 nov. 2026",
};

/**
 * The merge of "Beurre doux", the carton moved to it, into the butter: both have a preferred
 * offer, the core retains the butter's.
 */
const BEURRE_DOUX_WITH_THE_CARTON_INTO_THE_BUTTER: ShownArticleMerge = {
  ...BEURRE_DOUX_INTO_THE_BUTTER,
  changes: [
    { label: "Offres reprises", detail: null, value: "Grossiste exemple, carton de 10 kg" },
    { label: "Offre retenue", detail: "celle de Beurre doux 82 %", value: "Laiterie exemple" },
  ],
  offersMoved: [{ offerId: CARTON, shown: "Grossiste exemple, carton de 10 kg" }],
  recipesFollowing: [],
};

/** The same merge, the carton chosen in "Offre retenue". */
export const THE_CARTON_RETAINED_IN_THE_MERGE: ShownArticleMerge = {
  ...BEURRE_DOUX_WITH_THE_CARTON_INTO_THE_BUTTER,
  changes: [
    { label: "Offres reprises", detail: null, value: "Grossiste exemple, carton de 10 kg" },
    { label: "Offre retenue", detail: "celle de Beurre doux", value: "Grossiste exemple" },
  ],
  preferredOfferId: CARTON,
};

/**
 * Answers the merge of "Beurre doux", the carton moved to it, into the butter (dumped once from
 * `preview_article_merge_inner` on SQLite): its offers, the merge previewed with the core's
 * preferred offer and with the carton, and the merge sent with the carton alone.
 */
export function answerTheMergeOfBeurreDouxWithTheCarton(page: Page): void {
  answerTheMergeOfBeurreDoux(page);
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BEURRE_DOUX],
    answer: OFFERS_OF_BEURRE_DOUX_WITH_THE_CARTON,
  });
  // The inspector of "Beurre doux" reads its preferred offer's prices, and no change of them.
  answerCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [CARTON],
    answer: PRICES_OF_THE_CARTON,
  });
  answerCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [BEURRE_DOUX],
    answer: null,
  });
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER],
    answer: OFFERS_OF_THE_BUTTER_ONCE_MOVED,
  });
  answerCommand(page, {
    command: "previewArticleMerge",
    arguments: [BUTTER, BEURRE_DOUX, null],
    answer: BEURRE_DOUX_WITH_THE_CARTON_INTO_THE_BUTTER,
  });
  answerCommand(page, {
    command: "previewArticleMerge",
    arguments: [BUTTER, BEURRE_DOUX, CARTON],
    answer: THE_CARTON_RETAINED_IN_THE_MERGE,
  });
  answerCommand(page, {
    command: "mergeArticles",
    arguments: [BUTTER, BEURRE_DOUX, CARTON],
    answer: THE_CARTON_RETAINED_IN_THE_MERGE,
  });
}
