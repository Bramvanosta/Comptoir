import type { Page } from "@playwright/test";
import type { ArticleOnItsPage, ShownOffer, ShownPurchasePrices } from "../api/bindings.ts";
import { type ArgumentsOf, answerCommand } from "./command-answers.ts";
import { aShownPrice, thePricesOfAnOffer } from "./offer-prices-builder.ts";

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
      [20_769, 940],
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
};

/**
 * Answers the commands the page of an article starts with, from now on: the article, its offers,
 * and the prices of its preferred offer, if it has one; returns the arguments of each read of the
 * offers, which a change asks again.
 */
export function answerTheArticle(
  page: Page,
  { article, offers = [], prices = ITS_CURRENT_PRICE }: ArticleHeld,
): readonly ArgumentsOf<"listOffersOfArticle">[] {
  answerCommand(page, { command: "readArticle", arguments: [article.id], answer: article });
  const preferred = offers.find(({ isPreferred }) => isPreferred);
  if (preferred !== undefined) {
    answerCommand(page, {
      command: "listPurchasePricesOfOffer",
      arguments: [preferred.id],
      answer: prices,
    });
  }
  return answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [article.id],
    answer: { offers: [...offers] },
  });
}
