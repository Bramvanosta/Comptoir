import type * as Bindings from "../api/bindings.ts";
import type { Labour, RecipeTiles, RecipeTilesFilter } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { type AskedListing, useAskedListing } from "../listing/asked-listing.ts";
import { useStationPreferences } from "../profitability/station-preferences.tsx";

/** A category of recipes: its name, its colour and its icon. */
export type Category = Bindings.Category;

/** What the tiles are asked on: the channel the station keeps, none before one is chosen, and the labour. */
export type ShownOn = { readonly channelId: string | null; readonly labour: Labour };

/** The channel and the labour the station keeps, once read; undefined until then. */
export function useShownOn(): ShownOn | undefined {
  const preferences = useStationPreferences()?.preferences;
  return preferences === undefined
    ? undefined
    : { channelId: preferences.channelId, labour: preferences.labour };
}

/** What changes what the tiles show, as a key: the channel and the labour. */
export const keyOfShownOn = (shownOn: ShownOn | undefined): string =>
  shownOn === undefined ? "" : `${shownOn.channelId ?? ""} ${shownOn.labour}`;

/**
 * The lines of the list the filter keeps, as the core answers them on the channel and with the
 * labour the station keeps (CPT-14.4): the categories and their recipes in their order, each tile
 * written, with the counts and the channels. Asked once the preferences of the station are read;
 * the first list, a group chosen, a channel or the labour changed are asked at once; a search
 * changed once the typing rests, keyed on the search trimmed and sent as typed. What was listed
 * stays until it is answered, and when the core fails or does not answer.
 */
export function useListedRecipes(
  filter: RecipeTilesFilter,
  shownOn: ShownOn | undefined,
): AskedListing<RecipeTiles> {
  const { search, toLookAt, categoryId } = filter;
  return useAskedListing(
    async () =>
      shownOn === undefined
        ? undefined
        : desktopApi.listRecipes(
            { search, toLookAt, categoryId },
            shownOn.channelId,
            shownOn.labour,
          ),
    {
      atOnce: `${String(toLookAt)} ${categoryId ?? ""} ${keyOfShownOn(shownOn)}`,
      resting: search.trim(),
      skip: shownOn === undefined,
    },
  );
}
