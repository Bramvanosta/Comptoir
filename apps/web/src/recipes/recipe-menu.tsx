import { ButtonSize, CopyIcon, EllipsisIcon, Menu, MenuItemTone, Trash2Icon } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { Path } from "../routes/paths.ts";
import type { Recipe } from "./recipe-page.ts";

/** A write that did not go through: refused, or not answered. */
type Failed = { readonly failure: ErrorDto } | { readonly isUnreachable: true };

/** The entries of the menu of a recipe. */
const Action = { Duplicate: "duplicate", Delete: "delete" } as const;

/**
 * The menu "…" of the recipe, beside the mode switch (CPT-07.12): Dupliquer makes a copy, which the
 * core names, of the recipe without what a banner still holds, and opens it; Supprimer la recette first asks the core what holds the recipe. A
 * recipe other recipes hold is kept and they are said as the core joins their names; any other is
 * hidden behind the banner of its deletion and the list of the recipes opens, the deletion sent
 * once that banner closes, is replaced or the list is left.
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
  const { removeLater, flush } = usePendingRemovals();

  const notDone = (failed: Failed) =>
    "isUnreachable" in failed ? t("recipes.page.unreachable") : t("recipes.page.changeFailed");

  async function duplicate(): Promise<void> {
    onSaid(undefined);
    // A line or a step just removed is sent first, so that the copy is made without it.
    await flush();
    const copy = await sent(() => answerOrError(desktopApi.duplicateRecipe(recipe.id)));
    if ("data" in copy) {
      navigate(generatePath(Path.Recipe, { id: copy.data.id }));
      return;
    }
    onSaid(notDone(copy));
  }

  /** Sends the deletion its banner kept, and says why when it did not go through. */
  async function sendTheDeletion(): Promise<string | undefined> {
    const deleted = await sent(() => answerOrError(desktopApi.deleteRecipe(recipe.id)));
    // A recipe the core no longer has is deleted all the same.
    if ("data" in deleted || ("failure" in deleted && deleted.failure.kind === "unknown_recipe")) {
      return undefined;
    }
    const why =
      "failure" in deleted && deleted.failure.kind === "recipe_in_use"
        ? t("recipes.page.usedNow", { uses: deleted.failure.data.usesShown })
        : notDone(deleted);
    return t("recipes.page.notDeleted", { name: recipe.name, why });
  }

  async function remove(): Promise<void> {
    onSaid(undefined);
    const uses = await sent(() => answerOrError(desktopApi.readRecipeUses(recipe.id)));
    if (!("data" in uses)) {
      onSaid(notDone(uses));
      return;
    }
    if (uses.data.uses.length > 0) {
      onSaid(t("recipes.page.inUse", { uses: uses.data.usesShown }));
      return;
    }
    const tile = generatePath(Path.Recipe, { id: recipe.id });
    removeLater({
      id: recipe.id,
      message: t("recipes.page.deleted", { name: recipe.name }),
      page: Path.Home,
      send: sendTheDeletion,
      focusWhenBack: () => document.querySelector<HTMLElement>(`a[href="${tile}"]`)?.focus(),
    });
    navigate(Path.Home);
  }

  return (
    <Menu
      trigger={{
        label: t("recipes.page.actions"),
        icon: EllipsisIcon,
        isLabelHidden: true,
        size: ButtonSize.Small,
      }}
      items={[
        { value: Action.Duplicate, label: t("recipes.page.duplicate"), icon: CopyIcon },
        {
          value: Action.Delete,
          label: t("recipes.page.delete"),
          icon: Trash2Icon,
          tone: MenuItemTone.Danger,
        },
      ]}
      onChoose={(value) => {
        void (value === Action.Duplicate ? duplicate() : remove());
      }}
    />
  );
}
