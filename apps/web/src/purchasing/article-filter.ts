import type * as Bindings from "../api/bindings.ts";
import type { ArticleType } from "./article-types.ts";

/** The value of the filter that keeps every type. */
export const ALL_TYPES = "all";

/** What the list is filtered by: a text its names hold, and every type or one. */
export type ArticleFilter = {
  readonly search: string;
  readonly type: ArticleType | typeof ALL_TYPES;
};

/** The filter that keeps every article: no search, every type. */
export const NO_FILTER: ArticleFilter = { search: "", type: ALL_TYPES };

/**
 * The filter as the command of the articles takes it, the core keeping the articles: the text as
 * it was typed, `null` for every type, and no article left out.
 */
export function sentFilter({ search, type }: ArticleFilter): Bindings.ArticleFilter {
  return { search, type: type === ALL_TYPES ? null : type, without: null };
}

/** Whether the filter keeps fewer articles than every one: a text typed, or one type. */
export function isFiltering({ search, type }: ArticleFilter): boolean {
  return search.trim() !== "" || type !== ALL_TYPES;
}
