import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { Area } from "../routes/areas.ts";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";
import { keyOfShownOn, useShownOn } from "./listed-recipes.ts";
import { subEntriesOf } from "./recipes-groups.ts";

// What the core writes of "À regarder" when no recipe is to look at (CPT-14.4): the sidebar then
// leaves it out.
const NONE_TO_LOOK_AT = "0";

/**
 * Gives the sidebar the sub-entries of Recettes as the core counts them, read once a page of a
 * recipe shows and again when what is given as `readAgainWhen` changes, or the channel or the
 * labour the station keeps: what they count may have changed. The category of the recipe is
 * current; "À regarder" shows while a recipe is to look at.
 */
export function useRecipesInTheSidebar(categoryId: string | null, readAgainWhen: string): void {
  const { t } = useTranslation();
  const toLookAtLabel = t("recipes.list.toLookAt");
  const shownOn = keyOfShownOn(useShownOn());
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), {
    atOnce: `${readAgainWhen} ${shownOn}`,
  });
  const recipes = sidebar.listed?.recipes;
  const current = categoryId ?? undefined;
  const given = useMemo(
    () =>
      recipes === undefined
        ? undefined
        : {
            area: Area.Recipes,
            subEntries: subEntriesOf(recipes, {
              toLookAtLabel,
              isToLookAtShown: recipes.toLookAtShown !== NONE_TO_LOOK_AT,
            }),
            current,
          },
    [recipes, toLookAtLabel, current],
  );
  useSubEntriesInTheSidebar(given);
}
