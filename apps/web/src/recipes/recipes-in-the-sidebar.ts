import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { Area } from "../routes/areas.ts";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";
import { subEntriesOf } from "./recipes-groups.ts";

// What the core writes of "À compléter" when no recipe is to complete (CPT-25.10): the sidebar
// then leaves it out.
const NONE_TO_COMPLETE = "0";

/**
 * Gives the sidebar the sub-entries of Recettes as the core counts them, read once a page of a
 * recipe shows and again when what is given as `readAgainWhen` changes: what they count may have
 * changed. The category of the recipe is current; "À compléter" shows while a recipe is to
 * complete.
 */
export function useRecipesInTheSidebar(categoryId: string | null, readAgainWhen: string): void {
  const { t } = useTranslation();
  const toCompleteLabel = t("recipes.list.toComplete");
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), { atOnce: readAgainWhen });
  const recipes = sidebar.listed?.recipes;
  const current = categoryId ?? undefined;
  const given = useMemo(
    () =>
      recipes === undefined
        ? undefined
        : {
            area: Area.Recipes,
            subEntries: subEntriesOf(recipes, {
              toCompleteLabel,
              isToCompleteShown: recipes.toCompleteShown !== NONE_TO_COMPLETE,
            }),
            current,
          },
    [recipes, toCompleteLabel, current],
  );
  useSubEntriesInTheSidebar(given);
}
