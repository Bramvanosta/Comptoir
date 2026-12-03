import type * as Bindings from "../api/bindings.ts";
import type { RecipeFilter, ShownRecipes } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { type AskedListing, useAskedListing } from "../listing/asked-listing.ts";

/** A category of recipes: its name, its colour and its icon. */
export type Category = Bindings.Category;

/**
 * The lines of the list the filter keeps, as the core answers them: the categories and their
 * recipes in their order, each tile written, with the counts and the chips. The first list and a
 * chip changed are asked at once; a search changed once the typing rests, keyed on the search
 * trimmed and sent as typed. What was listed stays until it is answered, and when the core fails
 * or does not answer.
 */
export function useListedRecipes(filter: RecipeFilter): AskedListing<ShownRecipes> {
  const { search, toComplete, categoryId } = filter;
  return useAskedListing(() => desktopApi.listRecipes({ search, toComplete, categoryId }), {
    atOnce: `${String(toComplete)} ${categoryId ?? ""}`,
    resting: search.trim(),
  });
}
