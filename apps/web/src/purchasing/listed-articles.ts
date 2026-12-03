import type { ShownArticles } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { type AskedListing, useAskedListing } from "../listing/asked-listing.ts";
import { type ArticleFilter, sentFilter } from "./article-filter.ts";

/**
 * The articles the core kept for a filter, in the order the list shows them, with how many
 * articles there are and how many have no price, written by the core, and the filter they were
 * asked for.
 */
export type ListedArticles = ShownArticles & { readonly askedFor: ArticleFilter };

/**
 * The articles the filter keeps, as the core answers them, in the order the list shows them. The
 * first list and a type changed are asked at once; a search changed once the typing rests, keyed
 * on the search trimmed and sent as typed. What was listed stays until it is answered, and when
 * the core fails or does not answer.
 */
export function useListedArticles(filter: ArticleFilter): AskedListing<ListedArticles> {
  const { search, type } = filter;
  return useAskedListing(
    async () => {
      const askedFor = { search, type };
      return { ...(await desktopApi.listArticles(sentFilter(askedFor))), askedFor };
    },
    { atOnce: type, resting: search.trim() },
  );
}
