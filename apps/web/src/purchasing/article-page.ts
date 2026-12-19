import { useEffect, useRef, useState } from "react";
import { useDataChanged } from "../data/data-changed.ts";
import type * as Bindings from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";

/**
 * An article as the core answers it for its page: its name, its type, its unit and its
 * conversions, their values written.
 */
export type Article = Bindings.ArticleOnItsPage;

/**
 * An offer of the article as the core answers it for its page: its pack, its current price, the
 * unit price the article has from it and its difference to the preferred offer, written.
 */
export type Offer = Bindings.ShownOffer;

/**
 * A variant of the article as the core answers it beside its offers: its name, how many offers it
 * has, whether it is the one for the article, its weights and its unit price, written.
 */
export type Variant = Bindings.ShownVariant;

/** The offers of the article and its variants, as one read answers them. */
type OffersAndVariants = {
  readonly offers: readonly Offer[];
  readonly variants: readonly Variant[];
  /** Whether its offers can be compared, as the core rules it (CPT-15.1). */
  readonly canBeCompared: boolean;
  /** Today at the venue as the day of a price is typed (`30 nov. 2026`), as the core writes it. */
  readonly todayShown: string;
};

/** Where the page of an article is: loading, shown, unknown to the core, or failed. */
export const PageStatus = {
  Loading: "loading",
  Shown: "shown",
  Unknown: "unknown",
  Failed: "failed",
} as const;
export type PageStatus = (typeof PageStatus)[keyof typeof PageStatus];

/** What the page shows of an article once the core has answered. */
export type ArticleShown = {
  readonly article: Article;
  /**
   * Its offers, the preferred one first, each with its current price and the unit price the
   * article has from it, written: the one of the preferred offer is the unit price of the article.
   */
  readonly offers: readonly Offer[];
  /**
   * Its variants, the one for the article first, each with how many offers it has and its unit
   * price; none for an article without variants.
   */
  readonly variants: readonly Variant[];
  /**
   * Whether its offers can be compared, as the core rules it: two offers or more of one variant,
   * or of an article without variants (CPT-15.1).
   */
  readonly canBeCompared: boolean;
  /**
   * Today at the venue as the core writes the day of a price (`30 nov. 2026`): the day the price
   * of a new offer applies from until the person types another.
   */
  readonly todayShown: string;
};

export type ArticlePage =
  | { readonly status: typeof PageStatus.Loading }
  | { readonly status: typeof PageStatus.Unknown }
  | { readonly status: typeof PageStatus.Failed }
  | ({ readonly status: typeof PageStatus.Shown } & ArticleShown);

/**
 * The offers of the article, each with its unit price, and its variants; nothing when the core
 * failed or did not answer.
 */
async function askForOffers(id: string): Promise<OffersAndVariants | undefined> {
  const listed = await desktopApi.listOffersOfArticle(id).catch(() => undefined);
  return listed === undefined
    ? undefined
    : {
        offers: listed.offers,
        variants: listed.variants,
        canBeCompared: listed.canBeCompared,
        todayShown: listed.todayShown,
      };
}

async function askForArticle(id: string): Promise<ArticlePage> {
  const [article, offers] = await Promise.all([
    answerOrError(desktopApi.readArticle(id)),
    askForOffers(id),
  ]);
  if (article.error !== undefined) {
    return {
      status: article.error.kind === "unknown_article" ? PageStatus.Unknown : PageStatus.Failed,
    };
  }
  return offers === undefined
    ? { status: PageStatus.Failed }
    : { status: PageStatus.Shown, article: article.data, ...offers };
}

/** What came of a read of the offers asked again. */
export const ReadAgain = {
  Read: "read",
  Failed: "failed",
  /** A read asked later is the one the page keeps: this one is dropped, whatever it answered. */
  Superseded: "superseded",
} as const;
export type ReadAgain = (typeof ReadAgain)[keyof typeof ReadAgain];

/** What a read of the offers asked again gave: the offers the page now shows, once read. */
export type OffersReadAgain =
  | { readonly outcome: typeof ReadAgain.Read; readonly offers: readonly Offer[] }
  | { readonly outcome: typeof ReadAgain.Failed }
  | { readonly outcome: typeof ReadAgain.Superseded };

/** What the page shows of an article, and what changes it once the core has answered a change. */
export type ArticlePageState = {
  readonly page: ArticlePage;
  /** Shows the article as the core answered a change of it. */
  readonly showArticle: (article: Article) => void;
  /**
   * Reads the offers again with their unit prices, which a conversion, a choice, an addition and
   * a deletion change; answers the offers read, or whether the core failed or a read asked later
   * superseded it.
   */
  readonly readOffersAgain: () => Promise<OffersReadAgain>;
};

/**
 * The page of an article once the core has answered: the article and its offers with their unit
 * prices, two calls whatever the number of offers; or that the core knows no such article, failed or
 * did not answer. It asks once: the screen asks again by mounting the component that uses it again.
 * After a change, what changed is read again, never the whole page; a read that answers after one
 * asked later is dropped, as two quick choices would otherwise show the first.
 */
export function useArticlePage(id: string): ArticlePageState {
  const [page, setPage] = useState<ArticlePage>({ status: PageStatus.Loading });
  // How many reads of the offers were asked again: one that answers after a later one is dropped.
  const reads = useRef(0);
  useEffect(() => {
    let isCurrent = true;
    const settle = (settled: ArticlePage) => {
      if (isCurrent) {
        setPage(settled);
      }
    };
    askForArticle(id).then(settle, () => settle({ status: PageStatus.Failed }));
    return () => {
      isCurrent = false;
    };
  }, [id]);

  function show(shown: Partial<ArticleShown>): void {
    setPage((current) =>
      current.status === PageStatus.Shown ? { ...current, ...shown } : current,
    );
  }

  async function readOffersAgain(): Promise<OffersReadAgain> {
    reads.current += 1;
    const read = reads.current;
    const listed = await askForOffers(id).catch(() => undefined);
    if (read !== reads.current) {
      return { outcome: ReadAgain.Superseded };
    }
    if (listed === undefined) {
      return { outcome: ReadAgain.Failed };
    }
    show(listed);
    return { outcome: ReadAgain.Read, offers: listed.offers };
  }

  // What the database holds changed, an assistant's write or an undo: the article and its offers
  // are read again, a read asked later superseding it. An article gone since, one an invoice
  // recorded created and whose recording is undone (CPT-29.8), is said unknown in place of the
  // article, which can no longer be changed.
  useDataChanged(() => {
    if (page.status !== PageStatus.Shown) {
      return;
    }
    reads.current += 1;
    const read = reads.current;
    void askForArticle(id).then(
      (asked) => {
        if (
          read === reads.current &&
          (asked.status === PageStatus.Shown || asked.status === PageStatus.Unknown)
        ) {
          setPage(asked);
        }
      },
      () => undefined,
    );
  });

  return {
    page,
    showArticle: (article) => show({ article }),
    readOffersAgain,
  };
}
