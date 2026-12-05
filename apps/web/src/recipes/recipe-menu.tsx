import { EllipsisIcon, Menu } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { Path } from "../routes/paths.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { useRecipeActions } from "./recipe-actions.ts";
import type { Recipe } from "./recipe-page.ts";

/** The entries of the menu of a recipe. */
const Action = { Duplicate: "duplicate", Delete: "delete" } as const;

/**
 * The menu "…" of the recipe, beside the mode switch (CPT-07.12): Dupliquer and Supprimer la
 * recette, as `useRecipeActions` does them, the list of the recipes opening once the recipe is
 * hidden behind the banner of its deletion.
 */
export function RecipeMenu({
  recipe,
  onSaid,
}: {
  readonly recipe: Recipe;
  /** Says why a duplication or a deletion did not go through, or nothing when one is asked again. */
  readonly onSaid: (said: string | undefined) => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const actions = useRecipeActions(onSaid);
  const duplicate = () => actions.duplicate(recipe);
  const remove = async (): Promise<void> => {
    if (await actions.remove(recipe)) {
      void navigate(Path.Home);
    }
  };

  // "Dupliquer" (⌘D) and "Supprimer" (⌘⌫) in the menu Édition do what the items of this menu do.
  useMenuItem(MenuItem.Duplicate, () => void duplicate());
  useMenuItem(MenuItem.Delete, () => void remove());

  return (
    <Menu
      trigger={{
        label: t("recipes.page.actions"),
        icon: EllipsisIcon,
        isLabelHidden: true,
      }}
      items={[
        { value: Action.Duplicate, label: t("recipes.page.duplicate"), shortcut: "⌘D" },
        { value: Action.Delete, label: t("recipes.page.delete"), shortcut: "⌘⌫" },
      ]}
      onChoose={(value) => {
        void (value === Action.Duplicate ? duplicate() : remove());
      }}
    />
  );
}
